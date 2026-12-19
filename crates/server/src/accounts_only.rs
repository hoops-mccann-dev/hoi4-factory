//! The accounts-only server: the accounts and sync router plus a health route, for a small
//! host that serves HOI4 Agentic Setup's account system and nothing else (D-403). No agent,
//! intake, workspace or Setup-adapter routes, no storage and no game reference.
//!
//! It reuses the full server's database connection, role posture check, CORS and hardening
//! layers. Configuration comes from the accounts variables (see `factory_accounts::config`)
//! plus `DATABASE_URL`, `DATABASE_MIGRATION_URL`, `FACTORY_LISTEN`, `FACTORY_MAX_BODY_BYTES`
//! and the `FACTORY_DB_*` pool limits. The pool defaults to 5 connections here.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use factory_accounts::{
    API_PREFIX, AccountsConfig, AccountsDeps, AccountsState, Clock, PoolSettings, Redacted,
    SystemClock,
};
use serde_json::json;
use sqlx::PgPool;

use crate::config::{ConfigError, cors_origins, validate_origins};
use crate::hardening::{catch_panic_layer, cors_layer, request_context, security_headers};
use crate::startup::{StartupError, connect};

const DB_PROBE_TIMEOUT: Duration = Duration::from_secs(2);
/// The pool is small by default: the host is small. `FACTORY_DB_MAX_CONNECTIONS` overrides it.
const DEFAULT_MAX_CONNECTIONS: &str = "5";

#[derive(Debug, Clone)]
pub struct AccountsOnlyConfig {
    pub accounts: AccountsConfig,
    pub listen: String,
    pub database_url: Redacted<String>,
    /// Table owner for migrations. Without it the application connection migrates.
    pub migration_database_url: Option<Redacted<String>>,
    pub pool: PoolSettings,
    pub max_body_bytes: usize,
    /// `FACTORY_SKIP_MIGRATIONS=true`: the serving process runs no migration. Run
    /// `setup-accounts migrate` as a separate step instead.
    pub skip_migrations: bool,
}

impl AccountsOnlyConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let accounts = AccountsConfig::from_lookup(&get)?;
        let non_empty = |key: &str| get(key).filter(|v| !v.trim().is_empty());
        let database_url = non_empty("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?;
        validate_origins(&accounts.allowed_origins)?;
        let max_body_bytes = match non_empty("FACTORY_MAX_BODY_BYTES") {
            None => 256 * 1024,
            Some(v) => v
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    ConfigError::Invalid(
                        "FACTORY_MAX_BODY_BYTES",
                        "expected a positive number".into(),
                    )
                })?,
        };
        let pool = PoolSettings::from_lookup(|key| {
            get(key).or_else(|| {
                (key == "FACTORY_DB_MAX_CONNECTIONS").then(|| DEFAULT_MAX_CONNECTIONS.to_owned())
            })
        })?;
        Ok(Self {
            accounts,
            listen: non_empty("FACTORY_LISTEN").unwrap_or_else(|| "127.0.0.1:8080".to_owned()),
            database_url: Redacted(database_url),
            migration_database_url: non_empty("DATABASE_MIGRATION_URL").map(Redacted),
            pool,
            max_body_bytes,
            skip_migrations: matches!(
                get("FACTORY_SKIP_MIGRATIONS").as_deref(),
                Some("true" | "1")
            ),
        })
    }

    pub fn is_development(&self) -> bool {
        self.accounts.environment == factory_accounts::Environment::Development
    }
}

/// Everything the router needs.
#[derive(Clone)]
pub struct AccountsOnlyState {
    pub accounts: AccountsState,
    pub pool: PgPool,
    pub development: bool,
    pub max_body_bytes: usize,
    pub cors_origins: Vec<String>,
}

pub async fn initialize(config: AccountsOnlyConfig) -> Result<AccountsOnlyState, StartupError> {
    initialize_with(config, None).await
}

/// `deps` replaces the mail, GitHub and rate-limit collaborators (tests).
pub async fn initialize_with(
    config: AccountsOnlyConfig,
    deps: Option<AccountsDeps>,
) -> Result<AccountsOnlyState, StartupError> {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let db = connect(&config.database_url.0, &config.pool, &clock).await?;

    if config.skip_migrations {
        tracing::info!("migrations skipped: FACTORY_SKIP_MIGRATIONS is set");
    } else {
        match &config.migration_database_url {
            Some(url) => {
                let settings = PoolSettings {
                    max_connections: 1,
                    min_connections: 0,
                    ..config.pool.clone()
                };
                let owner = connect(&url.0, &settings, &clock).await?;
                let result = factory_accounts::migrator().run(owner.pool()).await;
                owner.pool().close().await;
                result?
            }
            None => factory_accounts::migrator().run(db.pool()).await?,
        }
        tracing::info!("accounts migrations applied");
    }

    if config.is_development() {
        match db.rls_posture().await {
            Ok(posture) if posture.superuser || posture.bypass_rls => tracing::warn!(
                role = %posture.role,
                "the database role bypasses row-level security; acceptable in development only"
            ),
            Ok(_) => {}
            Err(err) => tracing::warn!(error = %err, "could not inspect the database role"),
        }
    } else {
        let posture = db.ensure_rls_enforced().await?;
        tracing::info!(role = %posture.role, "row-level security is enforced");
    }

    let deps = match deps {
        Some(deps) => deps,
        None => AccountsDeps::production(&config.accounts, &db)?,
    };
    if !config.accounts.mail_enabled {
        tracing::warn!("mail is off: password reset answers 503 and no verification mail is sent");
    }
    let accounts = AccountsState::new(db.clone(), config.accounts.clone(), deps)?;
    spawn_purge(accounts.clone());
    Ok(AccountsOnlyState {
        pool: db.pool().clone(),
        accounts,
        development: config.is_development(),
        max_body_bytes: config.max_body_bytes,
        cors_origins: cors_origins(&config.accounts.allowed_origins),
    })
}

/// `setup-accounts migrate`: applies the accounts migrations with the table-owner role in
/// `DATABASE_MIGRATION_URL` and returns. It needs nothing else from the environment, so the
/// owner password never has to be in the serving process's environment.
pub async fn migrate_from_env() -> Result<(), StartupError> {
    let url = std::env::var("DATABASE_MIGRATION_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| {
            StartupError::Database(sqlx::Error::Configuration(
                "DATABASE_MIGRATION_URL is not set".into(),
            ))
        })?;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let settings = PoolSettings {
        max_connections: 1,
        ..PoolSettings::default()
    };
    let owner = connect(&url, &settings, &clock).await?;
    let result = factory_accounts::migrator().run(owner.pool()).await;
    owner.pool().close().await;
    result?;
    tracing::info!("accounts migrations applied");
    Ok(())
}

/// Removes expired sessions and spent tokens once an hour.
fn spawn_purge(accounts: AccountsState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match accounts.purge_expired().await {
                Ok(n) if n > 0 => tracing::info!(removed = n, "purged expired sessions and tokens"),
                Ok(_) => {}
                Err(err) => tracing::warn!(error = %err, "purge of expired sessions failed"),
            }
        }
    });
}

pub fn build_app(state: AccountsOnlyState) -> Router {
    let api = factory_accounts::router(state.accounts.clone());
    let hsts = !state.development;
    let origins = state.cors_origins.clone();
    let body_limit = state.max_body_bytes;
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .with_state(state)
        .nest(API_PREFIX, api)
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(catch_panic_layer())
        .layer(cors_layer(&origins))
        .layer(from_fn_with_state(hsts, security_headers))
        .layer(from_fn(request_context))
}

async fn healthz() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn readyz(State(state): State<AccountsOnlyState>) -> Response {
    let ready = matches!(
        tokio::time::timeout(
            DB_PROBE_TIMEOUT,
            sqlx::query_scalar::<_, bool>(
                "SELECT to_regclass('public.sync_projects') IS NOT NULL
                 AND to_regclass('public.accounts') IS NOT NULL",
            )
            .fetch_one(&state.pool),
        )
        .await,
        Ok(Ok(true))
    );
    let code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        code,
        Json(json!({
            "status": if ready { "ok" } else { "unavailable" },
            "version": env!("CARGO_PKG_VERSION"),
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn the_pool_is_small_by_default_and_database_url_is_required() {
        assert!(matches!(
            AccountsOnlyConfig::from_lookup(lookup(&[("FACTORY_ENV", "development")])),
            Err(ConfigError::Missing("DATABASE_URL"))
        ));
        let base = [
            ("FACTORY_ENV", "development"),
            ("DATABASE_URL", "postgres://x@y/z"),
        ];
        let cfg = AccountsOnlyConfig::from_lookup(lookup(&base)).unwrap();
        assert_eq!(cfg.pool.max_connections, 5);
        assert_eq!(cfg.listen, "127.0.0.1:8080");
        let cfg = AccountsOnlyConfig::from_lookup(lookup(&[
            base[0],
            base[1],
            ("FACTORY_DB_MAX_CONNECTIONS", "9"),
        ]))
        .unwrap();
        assert_eq!(cfg.pool.max_connections, 9);
    }

    #[test]
    fn migrations_can_be_skipped_and_need_no_owner_url() {
        let base = [
            ("FACTORY_ENV", "development"),
            ("DATABASE_URL", "postgres://x@y/z"),
        ];
        assert!(
            !AccountsOnlyConfig::from_lookup(lookup(&base))
                .unwrap()
                .skip_migrations
        );
        let cfg = AccountsOnlyConfig::from_lookup(lookup(&[
            base[0],
            base[1],
            ("FACTORY_SKIP_MIGRATIONS", "true"),
        ]))
        .unwrap();
        assert!(cfg.skip_migrations && cfg.migration_database_url.is_none());
    }

    #[test]
    fn production_without_smtp_turns_mail_off() {
        let prod = [
            ("FACTORY_PUBLIC_URL", "https://accounts.example.org"),
            ("DATABASE_URL", "postgres://x@y/z"),
        ];
        let cfg = AccountsOnlyConfig::from_lookup(lookup(&prod)).unwrap();
        assert!(!cfg.accounts.mail_enabled);
        let with_smtp = AccountsOnlyConfig::from_lookup(lookup(&[
            prod[0],
            prod[1],
            ("FACTORY_SMTP_URL", "smtps://u:p@mail.example:465"),
        ]))
        .unwrap();
        assert!(with_smtp.accounts.mail_enabled);
        let off = AccountsOnlyConfig::from_lookup(lookup(&[
            prod[0],
            prod[1],
            ("FACTORY_SMTP_URL", "smtps://u:p@mail.example:465"),
            ("FACTORY_MAIL_DISABLED", "true"),
        ]))
        .unwrap();
        assert!(!off.accounts.mail_enabled);
    }
}

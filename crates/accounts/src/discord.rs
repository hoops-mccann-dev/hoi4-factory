//! The Discord link, the support sharing switch, Setup's per-project support state and the
//! support bot's read route.
//!
//! The link uses Discord OAuth2 with the `identify` scope only. The state is single use, lives
//! ten minutes and is bound to the account and the session that started the link, so the
//! callback works in a browser without the session cookie (the desktop app opens the system
//! browser). Discord's access token is used for one read and dropped.
//!
//! The bot asks by Discord user id with a service token. It gets data only when that user is
//! linked and has turned sharing on, and every answer it gets is logged for the account holder.

use std::time::Duration;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::config::DiscordOAuthConfig;
use crate::error::{ApiError, RetryClass};
use crate::ids::{AccountId, SessionId};
use crate::model::Account;
use crate::ratelimit;
use crate::service::{AccountsState, Principal};
use crate::sync::ProjectKey;
use crate::tokens::{hash_token, random_token};

/// How long a link state may wait for Discord's callback.
const STATE_TTL_SECONDS: i64 = 10 * 60;
/// Setup's support state for one project, serialised.
pub const MAX_SUPPORT_STATE_BYTES: usize = 32 * 1024;
/// The support state's format version.
pub const SUPPORT_STATE_SCHEMA: i64 = 1;
/// Reads kept in the log the account holder sees.
const SUPPORT_READS_KEPT: i64 = 50;
const MAX_CONTEXT_CHARS: usize = 200;
/// The HTTP client for Discord's token and user endpoints.
pub(crate) struct DiscordClient {
    pub(crate) config: DiscordOAuthConfig,
    pub(crate) http: reqwest::Client,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
}

#[derive(Deserialize)]
struct UserResponse {
    id: String,
    username: String,
}

impl DiscordClient {
    pub fn new(config: DiscordOAuthConfig) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("hoi4-factory/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self { config, http })
    }

    fn authorize_url(&self, state: &str) -> String {
        url::Url::parse_with_params(
            &self.config.authorize_url,
            &[
                ("client_id", self.config.client_id.as_str()),
                ("redirect_uri", self.config.redirect_uri.as_str()),
                ("response_type", "code"),
                ("scope", "identify"),
                ("state", state),
                ("prompt", "consent"),
            ],
        )
        .map(|u| u.to_string())
        .unwrap_or_else(|_| self.config.authorize_url.clone())
    }

    /// Exchanges the code and reads the user. `None` on any failure: the caller shows one
    /// message, and the reason goes to the log without token material.
    async fn identify(&self, code: &str) -> Option<(String, String)> {
        let token: TokenResponse = match self
            .http
            .post(&self.config.token_url)
            .form(&[
                ("client_id", self.config.client_id.as_str()),
                ("client_secret", self.config.client_secret.0.as_str()),
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", self.config.redirect_uri.as_str()),
            ])
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r.json().await.ok()?,
            Ok(r) => {
                tracing::warn!(status = %r.status(), "Discord refused the code exchange");
                return None;
            }
            Err(_) => {
                tracing::warn!("Discord could not be reached for the code exchange");
                return None;
            }
        };
        let access = token.access_token?;
        let user: UserResponse = match self
            .http
            .get(format!(
                "{}/users/@me",
                self.config.api_base.trim_end_matches('/')
            ))
            .bearer_auth(&access)
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r.json().await.ok()?,
            _ => {
                tracing::warn!("Discord user read failed");
                return None;
            }
        };
        drop(access);
        let id_ok = !user.id.is_empty()
            && user.id.len() <= 32
            && user.id.bytes().all(|b| b.is_ascii_digit());
        if !id_ok {
            return None;
        }
        let username: String = user.username.chars().take(64).collect();
        Some((user.id, username))
    }
}

/// How the callback ended, as the `reason` the site shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkResult {
    Linked,
    Expired,
    Denied,
    Taken,
    Failed,
}

impl LinkResult {
    fn query(self) -> &'static str {
        match self {
            LinkResult::Linked => "discord=linked",
            LinkResult::Expired => "discord=error&reason=expired",
            LinkResult::Denied => "discord=error&reason=denied",
            LinkResult::Taken => "discord=error&reason=taken",
            LinkResult::Failed => "discord=error&reason=failed",
        }
    }
}

fn not_configured() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "discord_not_configured",
        "Discord linking is not available on this server.",
        RetryClass::Terminal,
    )
}

fn not_shared() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "not_shared",
        "This person has not shared their setup state.",
        RetryClass::Terminal,
    )
}

fn unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

/// Checks Setup's support state: a JSON object with `"schema": 1`, at most 32 KiB.
pub fn check_support_state(value: &Value) -> Result<(), ApiError> {
    let field = |e: ApiError| e.with_id("field", "support_state");
    let object = value.as_object().ok_or_else(|| {
        field(ApiError::invalid_request(
            "The support state must be a JSON object.",
        ))
    })?;
    if object.get("schema").and_then(Value::as_i64) != Some(SUPPORT_STATE_SCHEMA) {
        return Err(field(ApiError::invalid_request(format!(
            "The support state needs \"schema\": {SUPPORT_STATE_SCHEMA}."
        ))));
    }
    let size = serde_json::to_vec(value)
        .map(|v| v.len())
        .unwrap_or(usize::MAX);
    if size > MAX_SUPPORT_STATE_BYTES {
        return Err(field(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload_too_large",
            format!(
                "The support state may be at most {} KiB.",
                MAX_SUPPORT_STATE_BYTES / 1024
            ),
            RetryClass::Terminal,
        )));
    }
    Ok(())
}

impl AccountsState {
    fn discord(&self) -> Result<&DiscordClient, ApiError> {
        self.inner.discord.as_ref().ok_or_else(not_configured)
    }

    async fn reload(&self, account: AccountId) -> Result<Account, ApiError> {
        Ok(self
            .inner
            .store
            .find_by_id(account)
            .await?
            .ok_or_else(ApiError::unauthenticated)?
            .view())
    }

    /// Starts a link for the signed-in caller and returns Discord's authorization URL.
    pub async fn discord_start(&self, principal: &Principal) -> Result<String, ApiError> {
        let client = self.discord()?;
        self.limit(
            ratelimit::DISCORD_ACCOUNT,
            &principal.account_id().to_string(),
        )?;
        let state = random_token();
        let now = self.now();
        let pool = self.db().pool();
        sqlx::query("DELETE FROM discord_link_states WHERE expires_at <= $1")
            .bind(now)
            .execute(pool)
            .await?;
        sqlx::query(
            "INSERT INTO discord_link_states (state_hash, account_id, session_id, expires_at)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(hash_token(&state))
        .bind(principal.account_id().0)
        .bind(principal.session_id.0)
        .bind(now + chrono::Duration::seconds(STATE_TTL_SECONDS))
        .execute(pool)
        .await?;
        Ok(client.authorize_url(&state))
    }

    /// Finishes a link from Discord's redirect and returns where to send the browser.
    pub async fn discord_callback(
        &self,
        code: Option<&str>,
        state: Option<&str>,
        error: Option<&str>,
    ) -> Result<String, ApiError> {
        let client = self.discord()?;
        let result = self.discord_link(client, code, state, error).await?;
        let base = &client.config.return_url;
        let sep = if base.contains('?') { '&' } else { '?' };
        Ok(format!("{base}{sep}{}", result.query()))
    }

    async fn discord_link(
        &self,
        client: &DiscordClient,
        code: Option<&str>,
        state: Option<&str>,
        error: Option<&str>,
    ) -> Result<LinkResult, ApiError> {
        let Some(state) = state.filter(|s| !s.is_empty() && s.len() <= 128) else {
            return Ok(LinkResult::Expired);
        };
        let now = self.now();
        let pool = self.db().pool();
        let bound = sqlx::query(
            "DELETE FROM discord_link_states WHERE state_hash = $1
             RETURNING account_id, session_id, expires_at",
        )
        .bind(hash_token(state))
        .fetch_optional(pool)
        .await?;
        let Some(bound) = bound else {
            return Ok(LinkResult::Expired);
        };
        let account = AccountId(bound.try_get::<Uuid, _>("account_id")?);
        let session = SessionId(bound.try_get::<Uuid, _>("session_id")?);
        let expires_at: DateTime<Utc> = bound.try_get("expires_at")?;
        if expires_at <= now {
            return Ok(LinkResult::Expired);
        }
        if error.is_some() {
            return Ok(LinkResult::Denied);
        }
        // The session that started the link must still be signed in.
        let live: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sessions s JOIN accounts a ON a.id = s.account_id
               WHERE s.id = $1 AND s.account_id = $2 AND s.expires_at > $3
                 AND a.disabled_at IS NULL AND a.deleted_at IS NULL)",
        )
        .bind(session.0)
        .bind(account.0)
        .bind(now)
        .fetch_one(pool)
        .await?;
        if !live {
            return Ok(LinkResult::Expired);
        }
        let Some(code) = code.filter(|c| !c.is_empty() && c.len() <= 512) else {
            return Ok(LinkResult::Failed);
        };
        let Some((user_id, username)) = client.identify(code).await else {
            return Ok(LinkResult::Failed);
        };
        // A different Discord user than before means the old consent does not carry over.
        // This route is not bound to the browser that started it (the desktop app opens the
        // system browser), so a Discord user linked here never becomes a way to sign in: a
        // link started by someone else and approved by a victim must not let the victim's
        // Discord sign in to that account. Only a browser-bound flow sets discord_signin.
        let written = sqlx::query(
            "UPDATE accounts SET
                 support_sharing = CASE WHEN discord_user_id = $2 THEN support_sharing ELSE false END,
                 discord_signin = CASE WHEN discord_user_id = $2 THEN discord_signin ELSE false END,
                 assistant_context = CASE WHEN discord_user_id = $2 THEN assistant_context ELSE NULL END,
                 assistant_context_at = CASE WHEN discord_user_id = $2 THEN assistant_context_at ELSE NULL END,
                 discord_user_id = $2, discord_username = $3, discord_linked_at = $4
             WHERE id = $1",
        )
        .bind(account.0)
        .bind(&user_id)
        .bind(&username)
        .bind(now)
        .execute(pool)
        .await;
        match written {
            Ok(_) => Ok(LinkResult::Linked),
            Err(e) if unique_violation(&e) => Ok(LinkResult::Taken),
            Err(e) => Err(e.into()),
        }
    }

    /// Removes the Discord link and turns sharing off. The last assistant context goes too.
    pub async fn discord_unlink(&self, principal: &Principal) -> Result<(), ApiError> {
        sqlx::query(
            "UPDATE accounts SET support_sharing = false, discord_user_id = NULL,
                 discord_username = NULL, discord_linked_at = NULL, discord_signin = false,
                 assistant_context = NULL, assistant_context_at = NULL
             WHERE id = $1",
        )
        .bind(principal.account_id().0)
        .execute(self.db().pool())
        .await?;
        Ok(())
    }

    /// The one consent switch. On needs a linked Discord user. Turning it off also drops the
    /// last assistant context, since nothing may be kept for the bot without consent.
    pub async fn set_support_sharing(
        &self,
        principal: &Principal,
        enabled: bool,
    ) -> Result<Account, ApiError> {
        let done = sqlx::query(
            "UPDATE accounts SET support_sharing = $2,
                 assistant_context = CASE WHEN $2 THEN assistant_context ELSE NULL END,
                 assistant_context_at = CASE WHEN $2 THEN assistant_context_at ELSE NULL END
             WHERE id = $1 AND (NOT $2 OR discord_user_id IS NOT NULL)",
        )
        .bind(principal.account_id().0)
        .bind(enabled)
        .execute(self.db().pool())
        .await?;
        if done.rows_affected() == 0 {
            return Err(ApiError::conflict(
                "discord_not_linked",
                "Link your Discord account first.",
            ));
        }
        self.reload(principal.account_id()).await
    }

    /// The bot's reads of this account, newest first.
    pub async fn support_reads(&self, account: AccountId) -> Result<Vec<Value>, ApiError> {
        let mut tx = self.scoped(account).begin().await?;
        let rows = sqlx::query(
            "SELECT read_at, context, projects FROM support_reads
             WHERE account_id = $1 ORDER BY id DESC LIMIT $2",
        )
        .bind(account.0)
        .bind(SUPPORT_READS_KEPT)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        rows.iter()
            .map(|r| {
                Ok(json!({
                    "at": r.try_get::<DateTime<Utc>, _>("read_at")?,
                    "context": r.try_get::<Option<String>, _>("context")?,
                    "projects": r.try_get::<i32, _>("projects")?,
                }))
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()
            .map_err(Into::into)
    }

    /// Stores Setup's support state of one synced project. Last write wins. The project's
    /// version and `updated_at` stay as they are, so this never conflicts with project edits.
    pub async fn put_support_state(
        &self,
        account: AccountId,
        project: ProjectKey,
        state: Value,
    ) -> Result<Value, ApiError> {
        check_support_state(&state)?;
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        let row = sqlx::query(
            "UPDATE sync_projects SET support_state = $3, support_state_updated_at = $4
             WHERE account_id = $1 AND id = $2
             RETURNING support_state, support_state_updated_at",
        )
        .bind(account.0)
        .bind(project.id())
        .bind(&state)
        .bind(now)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::not_found)?;
        tx.commit().await?;
        Ok(json!({
            "support_state": row.try_get::<Value, _>("support_state")?,
            "updated_at": row.try_get::<DateTime<Utc>, _>("support_state_updated_at")?,
        }))
    }

    /// The bot's read: the shared setup state of the account linked to `discord_user_id`.
    /// Any token problem is 401. Anything else that keeps the data back is one `not_shared`.
    pub async fn support_for_discord(
        &self,
        bearer: Option<&str>,
        discord_user_id: &str,
        context: Option<&str>,
    ) -> Result<Value, ApiError> {
        let Some(expected) = self.config().support_token_sha256.as_deref() else {
            return Err(ApiError::not_found());
        };
        let presented = bearer.map(hash_token).unwrap_or_default();
        if presented.len() != expected.len() || !bool::from(presented.ct_eq(expected)) {
            return Err(ApiError::unauthenticated());
        }
        let context: Option<String> = context
            .map(|c| c.trim().chars().take(MAX_CONTEXT_CHARS).collect::<String>())
            .filter(|c| !c.is_empty());
        let found = sqlx::query(
            "SELECT id, display_name, discord_linked_at FROM accounts
             WHERE discord_user_id = $1 AND support_sharing
               AND disabled_at IS NULL AND deleted_at IS NULL",
        )
        .bind(discord_user_id)
        .fetch_optional(self.db().pool())
        .await?
        .ok_or_else(not_shared)?;
        let account = AccountId(found.try_get::<Uuid, _>("id")?);
        let display_name: String = found.try_get("display_name")?;
        let linked_at: Option<DateTime<Utc>> = found.try_get("discord_linked_at")?;

        self.support_snapshot(account, display_name, linked_at, context)
            .await
    }

    /// The shared setup state of one account, as the bot sees it, logged as one read.
    /// Callers check the token, the link and the consent first.
    pub(crate) async fn support_snapshot(
        &self,
        account: AccountId,
        display_name: String,
        linked_at: Option<DateTime<Utc>>,
        context: Option<String>,
    ) -> Result<Value, ApiError> {
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        let preferences: Value =
            sqlx::query_scalar("SELECT preferences FROM account_preferences WHERE account_id = $1")
                .bind(account.0)
                .fetch_optional(&mut *tx)
                .await?
                .unwrap_or_else(|| json!({}));
        // The last place the person was in the web/app assistant, kept only while sharing is on.
        let mut last_assistant = Value::Null;
        if let Some(row) = sqlx::query(
            "SELECT assistant_context, assistant_context_at FROM accounts WHERE id = $1",
        )
        .bind(account.0)
        .fetch_optional(&mut *tx)
        .await?
        {
            let stored: Option<Value> = row.try_get("assistant_context")?;
            let at: Option<DateTime<Utc>> = row.try_get("assistant_context_at")?;
            if let (Some(Value::Object(mut map)), Some(at)) = (stored, at) {
                map.insert("updated_at".to_owned(), json!(at));
                last_assistant = Value::Object(map);
            }
        }
        // Never `config`, `preferences` or `git_remote` of a project: they may hold remotes
        // and paths.
        let rows = sqlx::query(
            "SELECT name, mod_folder, updated_at, support_state FROM sync_projects
             WHERE account_id = $1 ORDER BY updated_at DESC, id",
        )
        .bind(account.0)
        .fetch_all(&mut *tx)
        .await?;
        let projects = rows
            .iter()
            .map(|r| {
                Ok(json!({
                    "name": r.try_get::<String, _>("name")?,
                    "mod_folder": r.try_get::<String, _>("mod_folder")?,
                    "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at")?,
                    "support_state": r.try_get::<Option<Value>, _>("support_state")?,
                }))
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        sqlx::query(
            "INSERT INTO support_reads (account_id, read_at, context, projects)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(account.0)
        .bind(now)
        .bind(&context)
        .bind(i32::try_from(projects.len()).unwrap_or(i32::MAX))
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "DELETE FROM support_reads WHERE account_id = $1 AND id NOT IN
               (SELECT id FROM support_reads WHERE account_id = $1 ORDER BY id DESC LIMIT $2)",
        )
        .bind(account.0)
        .bind(SUPPORT_READS_KEPT)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(json!({
            "display_name": display_name,
            "linked_at": linked_at,
            "preferences": preferences,
            "last_assistant": last_assistant,
            "projects": projects,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_support_state_needs_an_object_with_schema_one_and_a_size_cap() {
        assert!(check_support_state(&json!({"schema": 1, "step": "components"})).is_ok());
        assert!(check_support_state(&json!([1])).is_err());
        assert!(check_support_state(&json!({"step": "x"})).is_err());
        assert!(check_support_state(&json!({"schema": 2})).is_err());
        let big = "x".repeat(MAX_SUPPORT_STATE_BYTES);
        let err = check_support_state(&json!({"schema": 1, "diagnostics": big})).unwrap_err();
        assert_eq!(err.status, StatusCode::PAYLOAD_TOO_LARGE);
    }
}

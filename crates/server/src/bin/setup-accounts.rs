//! `setup-accounts`: the accounts and sync server for HOI4 Agentic Setup. It serves only the
//! accounts router and a health route (see `factory_server::accounts_only`). Configuration
//! comes from the environment. `setup-accounts migrate` applies the migrations with
//! `DATABASE_MIGRATION_URL` and exits (the service then runs with `FACTORY_SKIP_MIGRATIONS=true`).
//! `setup-accounts healthcheck` probes `/readyz` on the local
//! listen port and exits 0 when it answers 200.

use std::process::ExitCode;

use factory_server::accounts_only::{AccountsOnlyConfig, build_app, initialize};
use factory_server::{logging, serve, shutdown_signal};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return if factory_server::healthcheck::run_from_env() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    logging::init();
    if std::env::args().nth(1).as_deref() == Some("migrate") {
        return match factory_server::accounts_only::migrate_from_env().await {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                tracing::error!(error = %err, "migration failed");
                ExitCode::FAILURE
            }
        };
    }
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            tracing::error!(error = %message, "the accounts server stopped");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let config = AccountsOnlyConfig::from_env().map_err(|e| e.to_string())?;
    let listen = config.listen.clone();
    let development = config.is_development();
    let state = initialize(config).await.map_err(|e| e.to_string())?;
    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind(&listen)
        .await
        .map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    tracing::info!(listen = %listen, development, "listening");
    serve(listener, app, shutdown_signal())
        .await
        .map_err(|e| e.to_string())
}

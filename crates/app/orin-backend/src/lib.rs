// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.585151
//+ Revised: 	2026/11/29 22:38:40.460981
// -----------------------------------------------------------------------------

//! The account service's composition root: settings, logging, wiring the stores and services into
//! the routes, and running until stopped.

pub mod config;
pub mod logging;
pub mod server;

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use orin_backend_accounts::{AccountStore, Clock, SESSION_LIFETIME};
use orin_backend_api_shared::{AppState, Limits};
use orin_backend_database::Database;
use orin_backend_passwords::Argon2Crypto;
use tokio::net::TcpListener;

use crate::config::Config;

/// Expired sessions are deleted this often.
const PURGE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// The real clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// The state every route reads, on `database`.
pub fn state(
    database: Database,
    max_accounts: i64,
    clock: Arc<dyn Clock>,
) -> Result<AppState, String> {
    let crypto = Argon2Crypto::new().map_err(|error| error.to_string())?;
    Ok(AppState {
        accounts: Arc::new(database.clone()),
        profiles: Arc::new(database.clone()),
        preferences: Arc::new(database),
        crypto: Arc::new(crypto),
        clock,
        limits: Arc::new(Limits::default()),
        max_accounts,
    })
}

/// Migrates, serves until a stop signal, then closes the pool.
pub async fn run(config: Config) -> Result<(), String> {
    let database = Database::connect(&config.database_url).map_err(|error| error.to_string())?;
    database
        .migrate()
        .await
        .map_err(|error| format!("The migrations failed: {error}"))?;
    let listener = TcpListener::bind(config.listen)
        .await
        .map_err(|error| format!("Can't listen on {}: {error}", config.listen))?;
    let state = state(database.clone(), config.max_accounts, Arc::new(SystemClock))?;
    let purge = tokio::spawn(purge_sessions(database.clone()));
    tracing::info!(target: "orin_backend", listen = %config.listen, version = env!("CARGO_PKG_VERSION"), "listening");
    let served = server::serve(listener, server::router(state), server::stop_signal()).await;
    purge.abort();
    database.close().await;
    tracing::info!(target: "orin_backend", "stopped");
    served.map_err(|error| format!("The server failed: {error}"))
}

/// Deletes sessions past their lifetime once a day, so tokens never used again don't stay forever.
async fn purge_sessions(database: Database) {
    let mut every = tokio::time::interval(PURGE_EVERY);
    loop {
        every.tick().await;
        match database.purge_sessions(Utc::now() - SESSION_LIFETIME).await {
            Ok(count) => tracing::info!(target: "orin_backend", count, "expired sessions deleted"),
            Err(error) => {
                tracing::error!(target: "orin_backend", %error, "expired sessions not deleted")
            }
        }
    }
}

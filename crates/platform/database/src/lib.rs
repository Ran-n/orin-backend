// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:05.041372
//+ Revised: 	2026/11/29 22:38:41.535829
// -----------------------------------------------------------------------------

//! PostgreSQL storage. [`Database`] implements the model's stores with plain `sqlx` queries; the
//! migrations under `migrations/` are built in and run at start-up.

mod accounts;
mod preferences;
mod profiles;

use std::time::Duration;

use orin_backend_accounts::{StoreError, StoreFuture};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

/// The service's memory is the limit, so it keeps at most two connections.
const MAX_CONNECTIONS: u32 = 2;
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../../migrations");

/// The pool, shared by every store.
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Connects lazily: the first query opens the first connection, so the service starts (and
    /// `/healthz` says 503) while the database is down.
    pub fn connect(url: &str) -> Result<Self, StoreError> {
        let pool = PgPoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .acquire_timeout(ACQUIRE_TIMEOUT)
            .connect_lazy(url)
            .map_err(unavailable)?;
        Ok(Self { pool })
    }

    /// Brings the schema up to date; running it again changes nothing.
    pub async fn migrate(&self) -> Result<(), StoreError> {
        MIGRATOR.run(&self.pool).await.map_err(unavailable)
    }

    /// Waits for the queries in flight and closes every connection.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Whether the database answers.
    pub fn ping(&self) -> StoreFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query("SELECT 1")
                .execute(&self.pool)
                .await
                .map(|_| ())
                .map_err(unavailable)
        })
    }
}

/// A database error, as the stores report it; a unique-key clash on a username is its own case.
pub(crate) fn unavailable(error: impl std::fmt::Display) -> StoreError {
    StoreError::Unavailable(error.to_string())
}

pub(crate) fn store_error(error: sqlx::Error) -> StoreError {
    match &error {
        sqlx::Error::RowNotFound => StoreError::NotFound,
        sqlx::Error::Database(database) if database.is_unique_violation() => {
            StoreError::UsernameTaken
        }
        _ => unavailable(error),
    }
}

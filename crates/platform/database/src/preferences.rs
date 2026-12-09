// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.601172
//+ Revised: 	2026/11/29 22:38:41.601172
// -----------------------------------------------------------------------------

//! [`PreferenceStore`] on PostgreSQL. A save is one statement that checks the revision as it
//! writes, so two devices saving the same revision can't both win.

use orin_backend_accounts::{AccountId, StoreError, StoreFuture};
use orin_backend_preferences::{Document, PreferenceStore, Preferences, Saved};
use serde_json::Value;
use sqlx::Row;
use sqlx::types::Json;

use crate::{Database, store_error};

impl PreferenceStore for Database {
    fn preferences(&self, account: AccountId) -> StoreFuture<'_, Preferences> {
        Box::pin(async move {
            let row =
                sqlx::query("SELECT document, revision FROM preferences WHERE account_id = $1")
                    .bind(account.0)
                    .fetch_optional(self.pool())
                    .await
                    .map_err(store_error)?;
            let Some(row) = row else {
                return Ok(Preferences {
                    revision: 0,
                    document: None,
                });
            };
            let document: Option<Json<Value>> = row.try_get("document").map_err(store_error)?;
            let document = document
                .map(|Json(value)| Document::parse(value))
                .transpose();
            Ok(Preferences {
                revision: row.try_get("revision").map_err(store_error)?,
                document: document.map_err(|error| StoreError::Unavailable(error.to_string()))?,
            })
        })
    }

    fn save(
        &self,
        account: AccountId,
        expected: i64,
        document: Document,
    ) -> StoreFuture<'_, Saved> {
        Box::pin(async move {
            let sql = if expected == 0 {
                "INSERT INTO preferences (account_id, document, revision) VALUES ($1, $3, 1) \
                 ON CONFLICT (account_id) DO NOTHING RETURNING revision"
            } else {
                "UPDATE preferences SET document = $3, revision = revision + 1 \
                 WHERE account_id = $1 AND revision = $2 RETURNING revision"
            };
            let saved: Option<i64> = sqlx::query_scalar(sql)
                .bind(account.0)
                .bind(expected)
                .bind(Json(document.into_value()))
                .fetch_optional(self.pool())
                .await
                .map_err(store_error)?;
            match saved {
                Some(revision) => Ok(Saved::Revision(revision)),
                None => Ok(Saved::Changed(self.preferences(account).await?)),
            }
        })
    }

    fn clear(&self, account: AccountId) -> StoreFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO preferences (account_id, document, revision) VALUES ($1, NULL, 1) \
                 ON CONFLICT (account_id) DO UPDATE SET document = NULL, revision = preferences.revision + 1",
            )
            .bind(account.0)
            .execute(self.pool())
            .await
            .map(|_| ())
            .map_err(store_error)
        })
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.663617
//+ Revised: 	2026/11/29 22:38:41.663617
// -----------------------------------------------------------------------------

//! [`ProfileStore`] on PostgreSQL.

use orin_backend_accounts::{Account, AccountId, StoreFuture};
use orin_backend_profiles::{DisplayName, Picture, ProfileStore, StoredPicture};
use sqlx::Row;

use crate::accounts::select_account;
use crate::{Database, store_error};

impl ProfileStore for Database {
    fn set_display_name(
        &self,
        account: AccountId,
        name: Option<DisplayName>,
    ) -> StoreFuture<'_, Account> {
        Box::pin(async move {
            let mut connection = self.pool().acquire().await.map_err(store_error)?;
            sqlx::query("UPDATE accounts SET display_name = $2 WHERE id = $1")
                .bind(account.0)
                .bind(name.as_ref().map(DisplayName::as_str))
                .execute(&mut *connection)
                .await
                .map_err(store_error)?;
            select_account(&mut connection, account).await
        })
    }

    fn put_picture(&self, account: AccountId, picture: Picture) -> StoreFuture<'_, Account> {
        Box::pin(async move {
            let mut connection = self.pool().acquire().await.map_err(store_error)?;
            sqlx::query(
                "INSERT INTO pictures (account_id, png, revision) VALUES ($1, $2, nextval('picture_revisions')) \
                 ON CONFLICT (account_id) DO UPDATE SET png = EXCLUDED.png, revision = EXCLUDED.revision",
            )
            .bind(account.0)
            .bind(picture.into_bytes())
            .execute(&mut *connection)
            .await
            .map_err(store_error)?;
            select_account(&mut connection, account).await
        })
    }

    fn picture(&self, account: AccountId) -> StoreFuture<'_, Option<StoredPicture>> {
        Box::pin(async move {
            let row = sqlx::query("SELECT png, revision FROM pictures WHERE account_id = $1")
                .bind(account.0)
                .fetch_optional(self.pool())
                .await
                .map_err(store_error)?;
            row.map(|row| {
                Ok(StoredPicture {
                    png: row.try_get("png").map_err(store_error)?,
                    revision: row.try_get("revision").map_err(store_error)?,
                })
            })
            .transpose()
        })
    }

    fn delete_picture(&self, account: AccountId) -> StoreFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query("DELETE FROM pictures WHERE account_id = $1")
                .bind(account.0)
                .execute(self.pool())
                .await
                .map(|_| ())
                .map_err(store_error)
        })
    }
}

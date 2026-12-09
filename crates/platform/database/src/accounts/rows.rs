// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:04.877499
//+ Revised: 	2026/11/29 22:38:41.407290
// -----------------------------------------------------------------------------

//! Reading rows into the model's types, and the two writes several store calls share.

use orin_backend_accounts::{
    Account, AccountId, Credentials, NewSession, SecretHash, SessionId, SessionInfo, SessionRow,
    StoreError,
};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use crate::store_error;

/// An account as the API shows it.
const SELECT_ACCOUNT: &str = "SELECT a.id, a.username, a.display_name, a.created_at, p.revision AS picture_revision \n     FROM accounts a LEFT JOIN pictures p ON p.account_id = a.id WHERE a.id = $1";

pub(super) async fn insert_session(
    connection: &mut PgConnection,
    account: AccountId,
    session: NewSession<'_>,
) -> Result<SessionId, StoreError> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO sessions (account_id, token_hash, device_name, created_at, last_used_at) \
         VALUES ($1, $2, $3, $4, $4) RETURNING id",
    )
    .bind(account.0)
    .bind(&session.token.0[..])
    .bind(session.device.as_str())
    .bind(session.now)
    .fetch_one(connection)
    .await
    .map_err(store_error)?;
    Ok(SessionId(id))
}

pub(crate) async fn select_account(
    connection: &mut PgConnection,
    account: AccountId,
) -> Result<Account, StoreError> {
    let row = sqlx::query(SELECT_ACCOUNT)
        .bind(account.0)
        .fetch_one(connection)
        .await
        .map_err(store_error)?;
    Ok(Account {
        id: AccountId(row.try_get("id").map_err(store_error)?),
        username: row.try_get("username").map_err(store_error)?,
        display_name: row.try_get("display_name").map_err(store_error)?,
        created_at: row.try_get("created_at").map_err(store_error)?,
        picture_revision: row.try_get("picture_revision").map_err(store_error)?,
    })
}

pub(super) fn credentials(row: &PgRow) -> Result<Credentials, StoreError> {
    Ok(Credentials {
        account: AccountId(row.try_get("id").map_err(store_error)?),
        password_hash: row.try_get("password_hash").map_err(store_error)?,
        recovery: hash(row, "recovery_hash")?,
    })
}

pub(super) fn session_row(row: &PgRow) -> Result<SessionRow, StoreError> {
    Ok(SessionRow {
        id: SessionId(row.try_get("id").map_err(store_error)?),
        account: AccountId(row.try_get("account_id").map_err(store_error)?),
        last_used_at: row.try_get("last_used_at").map_err(store_error)?,
    })
}

pub(super) fn session_info(row: &PgRow) -> Result<SessionInfo, StoreError> {
    Ok(SessionInfo {
        id: SessionId(row.try_get("id").map_err(store_error)?),
        device_name: row.try_get("device_name").map_err(store_error)?,
        created_at: row.try_get("created_at").map_err(store_error)?,
        last_used_at: row.try_get("last_used_at").map_err(store_error)?,
    })
}

fn hash(row: &PgRow, column: &str) -> Result<SecretHash, StoreError> {
    let bytes: Vec<u8> = row.try_get(column).map_err(store_error)?;
    bytes
        .try_into()
        .map(SecretHash)
        .map_err(|_| StoreError::Unavailable(format!("{column} is not 32 bytes")))
}

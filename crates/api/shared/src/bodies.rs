// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:39.970640
//+ Revised: 	2026/11/29 22:38:39.970640
// -----------------------------------------------------------------------------

//! The account as every route shows it.

use chrono::{DateTime, Utc};
use orin_backend_accounts::Account;
use serde::Serialize;

/// An account as every route shows it.
#[derive(Serialize)]
pub struct AccountBody {
    pub username: String,
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub picture_revision: Option<i64>,
}

impl From<Account> for AccountBody {
    fn from(account: Account) -> Self {
        Self {
            username: account.username,
            display_name: account.display_name,
            created_at: account.created_at,
            picture_revision: account.picture_revision,
        }
    }
}

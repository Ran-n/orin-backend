// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:01.285115
//+ Revised: 	2026/11/29 22:38:39.618531
// -----------------------------------------------------------------------------

//! The JSON the account routes read and write.

use chrono::{DateTime, Utc};
use orin_backend_accounts::{SessionId, SessionInfo};
use orin_backend_api_shared::AccountBody;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub device_name: String,
}

#[derive(Deserialize)]
pub struct RecoverBody {
    pub username: String,
    pub recovery_code: String,
    pub new_password: String,
    pub device_name: String,
}

#[derive(Deserialize)]
pub struct PasswordChange {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct PasswordOnly {
    pub password: String,
}

/// A new session: its token, and the recovery code when one was just made.
#[derive(Serialize)]
pub struct Signed {
    pub token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_code: Option<String>,
    pub account: AccountBody,
}

#[derive(Serialize)]
pub struct SessionBody {
    pub device_name: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: DateTime<Utc>,
    pub current: bool,
}

impl SessionBody {
    /// `session` as the device asking with session `asking` sees it.
    pub fn new(session: SessionInfo, asking: SessionId) -> Self {
        let current = session.id == asking;
        Self {
            device_name: session.device_name,
            created_at: session.created_at,
            last_used_at: session.last_used_at,
            current,
        }
    }
}

#[derive(Serialize)]
pub struct SessionList {
    pub sessions: Vec<SessionBody>,
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:01.535100
//+ Revised: 	2026/11/29 16:33:01.535100
// -----------------------------------------------------------------------------

//! `POST /v1/accounts`: a new account and its first session.

use axum::extract::State;
use axum::http::StatusCode;
use orin_backend_accounts::{DeviceName, NewAccount, NewSession, Password, Username};
use orin_backend_api_shared::{ApiError, AppState, ClientAddress, Json, LOG, lock};

use crate::bodies::{Credentials, Signed};

pub async fn register(
    State(state): State<AppState>,
    address: ClientAddress,
    Json(body): Json<Credentials>,
) -> Result<(StatusCode, axum::Json<Signed>), ApiError> {
    tracing::debug!(target: LOG, "registration attempt");
    let now = state.clock.now();
    lock(&state.limits.signups_by_address)
        .check(&address.0, now)
        .map_err(ApiError::too_many)?;
    let username = Username::parse(&body.username)?;
    let password = Password::new(&body.password, &username)?;
    let device = DeviceName::parse(&body.device_name)?;
    if state.accounts.count_accounts().await? >= state.max_accounts {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "registration_closed",
            "This server takes no new accounts.",
        ));
    }
    let (token, code) = (state.crypto.new_token()?, state.crypto.new_recovery_code()?);
    let new = NewAccount {
        username: &username,
        password_hash: state.crypto.hash_password(password).await?,
        recovery: code.hash(),
        session: NewSession {
            token: token.hash(),
            device: &device,
            now,
        },
    };
    let (account, _) = state.accounts.create_account(new).await?;
    lock(&state.limits.signups_by_address).record(&address.0, now);
    tracing::info!(target: LOG, account = account.id.0, "account created");
    let signed = Signed {
        token: token.encode(),
        recovery_code: Some(code.display()),
        account: account.into(),
    };
    Ok((StatusCode::CREATED, axum::Json(signed)))
}

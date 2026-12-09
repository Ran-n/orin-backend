// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:39.847036
//+ Revised: 	2026/11/29 22:38:39.847036
// -----------------------------------------------------------------------------

//! `/v1/account` display name and `/v1/account/picture`. Only the account's own sessions can read
//! its picture: there are no public profiles.

use axum::Router;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{patch, put};
use orin_backend_api_shared::{AccountBody, ApiError, AppState, Authenticated, Json, LOG};
use orin_backend_profiles::{DisplayName, PICTURE_LIMIT, Picture, PictureError};
use serde::Deserialize;

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/account", patch(rename)).route(
        "/v1/account/picture",
        put(upload)
            .get(download)
            .delete(remove)
            .layer(DefaultBodyLimit::max(PICTURE_LIMIT)),
    )
}

#[derive(Deserialize)]
struct Rename {
    display_name: Option<String>,
}

/// `PATCH /v1/account`: `null` puts the username back.
async fn rename(
    State(state): State<AppState>,
    Authenticated(session): Authenticated,
    Json(body): Json<Rename>,
) -> Result<axum::Json<AccountBody>, ApiError> {
    let name = body
        .display_name
        .as_deref()
        .map(DisplayName::parse)
        .transpose()?;
    let account = state
        .profiles
        .set_display_name(session.account, name)
        .await?;
    tracing::info!(target: LOG, account = account.id.0, "display name changed");
    Ok(axum::Json(account.into()))
}

/// `PUT /v1/account/picture` with `Content-Type: image/png`.
async fn upload(
    State(state): State<AppState>,
    Authenticated(session): Authenticated,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<axum::Json<AccountBody>, ApiError> {
    let body = body.map_err(|_| PictureError::TooLarge)?;
    if headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        != Some("image/png")
    {
        return Err(PictureError::NotPng.into());
    }
    let picture = Picture::parse(body.to_vec())?;
    let account = state.profiles.put_picture(session.account, picture).await?;
    tracing::info!(target: LOG, account = account.id.0, "picture changed");
    Ok(axum::Json(account.into()))
}

/// `GET /v1/account/picture`: the PNG, with its revision as `ETag`; a matching `If-None-Match`
/// answers 304.
async fn download(
    State(state): State<AppState>,
    Authenticated(session): Authenticated,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let Some(picture) = state.profiles.picture(session.account).await? else {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "no_picture",
            "This account has no picture.",
        ));
    };
    let etag = format!("\"{}\"", picture.revision);
    let tag = HeaderValue::from_str(&etag).map_err(|_| ApiError::not_found())?;
    if headers.get(header::IF_NONE_MATCH) == Some(&tag) {
        return Ok((StatusCode::NOT_MODIFIED, [(header::ETAG, tag)]).into_response());
    }
    let png = HeaderValue::from_static("image/png");
    Ok((
        [(header::CONTENT_TYPE, png), (header::ETAG, tag)],
        picture.png,
    )
        .into_response())
}

/// `DELETE /v1/account/picture`.
async fn remove(
    State(state): State<AppState>,
    Authenticated(session): Authenticated,
) -> Result<StatusCode, ApiError> {
    state.profiles.delete_picture(session.account).await?;
    tracing::info!(target: LOG, account = session.account.0, "picture deleted");
    Ok(StatusCode::NO_CONTENT)
}

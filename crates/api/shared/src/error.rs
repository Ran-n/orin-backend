// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.043258
//+ Revised: 	2026/11/29 22:38:40.104075
// -----------------------------------------------------------------------------

//! The one error answer: `{"error": {"code": "<snake_case>", "message": "<sentence>"}}`.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use orin_backend_accounts::{CryptoError, RetryAfter, RuleError, StoreError};
use orin_backend_preferences::DocumentError;
use orin_backend_profiles::{BadDisplayName, PictureError};
use serde_json::json;

use crate::LOG;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub retry_after: Option<u64>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            retry_after: None,
        }
    }

    pub fn wrong_credentials() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "wrong_credentials",
            "The username or password is wrong.",
        )
    }

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "There is nothing here.")
    }

    pub fn unavailable() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "The service can't reach its database; try again later.",
        )
    }

    pub fn too_many(retry: RetryAfter) -> Self {
        let mut error = Self::new(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
            "Too many attempts; wait and try again.",
        );
        error.retry_after = Some(retry.0);
        error
    }
}

impl From<RuleError> for ApiError {
    fn from(error: RuleError) -> Self {
        let status = match error {
            RuleError::BadToken | RuleError::BadRecoveryCode => StatusCode::UNAUTHORIZED,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        };
        Self::new(status, error.code(), error.to_string())
    }
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::UsernameTaken => Self::new(
                StatusCode::CONFLICT,
                "username_taken",
                "That username is taken.",
            ),
            StoreError::NotFound => Self::not_found(),
            StoreError::Unavailable(reason) => {
                tracing::error!(target: LOG, %reason, "database failed");
                Self::unavailable()
            }
        }
    }
}

impl From<CryptoError> for ApiError {
    fn from(error: CryptoError) -> Self {
        match error {
            CryptoError::Busy => {
                Self::new(StatusCode::SERVICE_UNAVAILABLE, "busy", error.to_string())
            }
            CryptoError::Failed(reason) => {
                tracing::error!(target: LOG, %reason, "password hashing failed");
                Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Something went wrong on the server.",
                )
            }
        }
    }
}

impl From<PictureError> for ApiError {
    fn from(error: PictureError) -> Self {
        let (status, code) = match error {
            PictureError::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "too_large"),
            PictureError::NotPng => (StatusCode::UNSUPPORTED_MEDIA_TYPE, "not_png"),
            PictureError::WrongSize => (StatusCode::UNPROCESSABLE_ENTITY, "wrong_size"),
        };
        Self::new(status, code, error.to_string())
    }
}

impl From<BadDisplayName> for ApiError {
    fn from(error: BadDisplayName) -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "bad_display_name",
            error.to_string(),
        )
    }
}

impl From<DocumentError> for ApiError {
    fn from(error: DocumentError) -> Self {
        let (status, code) = match error {
            DocumentError::NotAnObject => (StatusCode::UNPROCESSABLE_ENTITY, "not_an_object"),
            DocumentError::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "too_large"),
        };
        Self::new(status, code, error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({"error": {"code": self.code, "message": self.message}});
        let mut response = (self.status, axum::Json(body)).into_response();
        if let Some(seconds) = self.retry_after {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;

    #[tokio::test]
    async fn unit_an_error_answers_with_its_code_and_message() {
        let response = ApiError::too_many(RetryAfter(30)).into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(response.headers()[header::RETRY_AFTER], "30");
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["error"]["code"], "too_many_attempts");
        assert!(value["error"]["message"].is_string());
    }

    #[test]
    fn unit_rule_errors_keep_their_code() {
        assert_eq!(ApiError::from(RuleError::BadUsername).code, "bad_username");
        assert_eq!(
            ApiError::from(RuleError::BadUsername).status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ApiError::from(RuleError::BadToken).status,
            StatusCode::UNAUTHORIZED
        );
    }

    #[test]
    fn unit_a_database_failure_answers_503() {
        let error = ApiError::from(StoreError::Unavailable("down".into()));
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(!error.message.contains("down"));
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 22:38:40.755603
+ Revised: 	2026/12/24 03:17:47.350197
*/

//! Synced preferences: revisions, a stale save, clearing.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::support::{Answer, Service, code};

async fn save(service: &Service, token: &str, revision: Option<&str>, document: Value) -> Answer {
    let mut call = service.call(Method::PUT, "/v1/preferences").token(token);
    if let Some(revision) = revision {
        call = call.header("if-match", revision);
    }
    call.json(document).send().await
}

#[tokio::test]
async fn integration_preferences_start_empty_and_each_save_raises_the_revision() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let empty = service.get("/v1/preferences", &token).await;
    assert_eq!(empty.body, json!({"revision": 0, "document": null}));
    let first = save(&service, &token, Some("0"), json!({"theme": "light"})).await;
    assert_eq!(first.body, json!({"revision": 1}));
    let second = save(&service, &token, Some("\"1\""), json!({"theme": "dark"})).await;
    assert_eq!(second.body, json!({"revision": 2}));
    let read = service.get("/v1/preferences", &token).await;
    assert_eq!(
        read.body,
        json!({"revision": 2, "document": {"theme": "dark"}})
    );
}

#[tokio::test]
async fn integration_two_saves_of_one_revision_give_one_200_and_one_412() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    save(&service, &token, Some("0"), json!({"n": 0})).await;
    let left = save(&service, &token, Some("1"), json!({"n": 1}));
    let right = save(&service, &token, Some("1"), json!({"n": 2}));
    let (left, right) = tokio::join!(left, right);
    let mut statuses = [left.status, right.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::PRECONDITION_FAILED]);
    let lost = if left.status == StatusCode::OK {
        right
    } else {
        left
    };
    assert_eq!(code(&lost), "preferences_changed");
    assert_eq!(lost.body["current"]["revision"], 2);
    assert!(lost.body["current"]["document"]["n"].is_number());
}

#[tokio::test]
async fn integration_a_save_without_a_revision_or_of_a_non_object_is_refused() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let unnamed = save(&service, &token, None, json!({"theme": "light"})).await;
    assert_eq!(
        (unnamed.status, code(&unnamed)),
        (StatusCode::PRECONDITION_REQUIRED, "revision_required")
    );
    let list = save(&service, &token, Some("0"), json!([1, 2])).await;
    assert_eq!(
        (list.status, code(&list)),
        (StatusCode::UNPROCESSABLE_ENTITY, "not_an_object")
    );
    let big = save(
        &service,
        &token,
        Some("0"),
        json!({"k": "x".repeat(33 * 1024)}),
    )
    .await;
    assert_eq!(
        (big.status, code(&big)),
        (StatusCode::PAYLOAD_TOO_LARGE, "too_large")
    );
}

#[tokio::test]
async fn integration_clearing_keeps_a_higher_revision() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    save(&service, &token, Some("0"), json!({"theme": "light"})).await;
    let call = service
        .call(Method::DELETE, "/v1/preferences")
        .token(&token);
    assert_eq!(call.send().await.status, StatusCode::NO_CONTENT);
    let read = service.get("/v1/preferences", &token).await;
    assert_eq!(read.body, json!({"revision": 2, "document": null}));
    let stale = save(&service, &token, Some("1"), json!({"theme": "dark"})).await;
    assert_eq!(stale.status, StatusCode::PRECONDITION_FAILED);
}

/// serde_json caps nesting at 128, but text under its private raw-value key was once parsed with a fresh count, so a
/// body within the size limit could overflow the stack (RUSTSEC-2026-0650). Two levels show it without overflowing.
#[tokio::test]
async fn regression_nesting_hidden_in_a_raw_value_is_refused() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let mut hidden = "1".to_owned();
    for _ in 0..2 {
        let text = format!("{}{hidden}{}", "[".repeat(100), "]".repeat(100));
        hidden = json!({"$serde_json::private::RawValue": text}).to_string();
    }
    let answer = service
        .call(Method::PUT, "/v1/preferences")
        .token(&token)
        .header("if-match", "0")
        .bytes("application/json", format!(r#"{{"k":{hidden}}}"#).into())
        .send()
        .await;
    assert_eq!(
        (answer.status, code(&answer)),
        (StatusCode::BAD_REQUEST, "bad_request")
    );
    let read = service.get("/v1/preferences", &token).await;
    assert_eq!(read.body, json!({"revision": 0, "document": null}));
}

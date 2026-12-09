// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:40.826880
//+ Revised: 	2026/11/29 22:38:40.826880
// -----------------------------------------------------------------------------

//! The display name and the picture.

use axum::http::{Method, StatusCode, header};
use serde_json::json;

use crate::support::{PASSWORD, Service, code, png_of};

async fn upload(service: &Service, token: &str, png: Vec<u8>) -> crate::support::Answer {
    let call = service.call(Method::PUT, "/v1/account/picture");
    call.token(token).bytes("image/png", png).send().await
}

#[tokio::test]
async fn integration_the_display_name_is_set_refused_and_put_back() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let rename = |name: serde_json::Value| {
        let call = service.call(Method::PATCH, "/v1/account");
        call.token(&token)
            .json(json!({ "display_name": name }))
            .send()
    };
    let named = rename(json!("  Ran Hash ")).await;
    assert_eq!(named.body["display_name"], "Ran Hash");
    let bad = rename(json!("x".repeat(41))).await;
    assert_eq!(
        (bad.status, code(&bad)),
        (StatusCode::UNPROCESSABLE_ENTITY, "bad_display_name")
    );
    let back = rename(json!(null)).await;
    assert_eq!(back.body["display_name"], json!(null));
}

#[tokio::test]
async fn integration_a_picture_is_uploaded_cached_and_deleted() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let missing = service.get("/v1/account/picture", &token).await;
    assert_eq!(
        (missing.status, code(&missing)),
        (StatusCode::NOT_FOUND, "no_picture")
    );
    let png = png_of(256, 256);
    let uploaded = upload(&service, &token, png.clone()).await;
    let revision = uploaded.body["picture_revision"].as_i64().unwrap();
    let got = service.get("/v1/account/picture", &token).await;
    assert_eq!((got.status, got.bytes.clone()), (StatusCode::OK, png));
    assert_eq!(got.headers[header::CONTENT_TYPE], "image/png");
    let etag = got.headers[header::ETAG].to_str().unwrap().to_owned();
    assert_eq!(etag, format!("\"{revision}\""));
    let call = service
        .call(Method::GET, "/v1/account/picture")
        .token(&token);
    let cached = call.header("if-none-match", &etag).send().await;
    assert_eq!(cached.status, StatusCode::NOT_MODIFIED);
    let call = service
        .call(Method::DELETE, "/v1/account/picture")
        .token(&token);
    assert_eq!(call.send().await.status, StatusCode::NO_CONTENT);
    let again = upload(&service, &token, png_of(256, 256)).await;
    assert!(again.body["picture_revision"].as_i64().unwrap() > revision);
}

#[tokio::test]
async fn integration_a_wrong_picture_is_refused_with_its_code() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    let small = upload(&service, &token, png_of(255, 256)).await;
    assert_eq!(
        (small.status, code(&small)),
        (StatusCode::UNPROCESSABLE_ENTITY, "wrong_size")
    );
    let jpeg = upload(&service, &token, vec![0xff, 0xd8, 0xff, 0xe0, 0, 16]).await;
    assert_eq!(
        (jpeg.status, code(&jpeg)),
        (StatusCode::UNSUPPORTED_MEDIA_TYPE, "not_png")
    );
    let call = service
        .call(Method::PUT, "/v1/account/picture")
        .token(&token);
    let typed = call.bytes("image/jpeg", png_of(256, 256)).send().await;
    assert_eq!(code(&typed), "not_png");
    let big = upload(&service, &token, vec![0; 129 * 1024]).await;
    assert_eq!(
        (big.status, code(&big)),
        (StatusCode::PAYLOAD_TOO_LARGE, "too_large")
    );
}

#[tokio::test]
async fn integration_one_account_never_sees_another_s_picture() {
    let service = Service::start().await;
    let (owner, _) = service.register("ran").await;
    let (other, _) = service.register("other").await;
    upload(&service, &owner, png_of(256, 256)).await;
    let seen = service.get("/v1/account/picture", &other).await;
    assert_eq!(code(&seen), "no_picture");
}

#[tokio::test]
async fn integration_deleting_the_account_deletes_its_picture_and_preferences() {
    let service = Service::start().await;
    let (token, _) = service.register("ran").await;
    upload(&service, &token, png_of(256, 256)).await;
    let call = service.call(Method::PUT, "/v1/preferences").token(&token);
    call.header("if-match", "0")
        .json(json!({"theme": "light"}))
        .send()
        .await;
    let call = service.call(Method::DELETE, "/v1/account").token(&token);
    call.json(json!({ "password": PASSWORD })).send().await;
    assert_eq!(
        (
            service.rows("pictures").await,
            service.rows("preferences").await
        ),
        (0, 0)
    );
}

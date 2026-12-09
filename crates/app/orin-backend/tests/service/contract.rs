// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:03.109980
//+ Revised: 	2026/11/29 22:38:40.617596
// -----------------------------------------------------------------------------

//! Every route's answer matches its golden file in `contract/`. Orin copies these files, so the
//! service and the app can't drift apart without a failing test.
//!
//! Each file runs on a fresh service where `ran` is registered with the test password. In a
//! request, `<token>` and `<recovery_code>` become that account's; in an answer, `<token>`,
//! `<recovery_code>`, `<timestamp>`, `<etag>` and `<integer>` match any value of their shape. A
//! request's `png: [width, height]` sends a PNG of that size, and `if_match` the `If-Match` header.

use std::path::{Path, PathBuf};

use axum::http::Method;
use serde_json::Value;

use crate::support::Service;

fn contract_files() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../contract");
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("the contract folder")
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
}

#[tokio::test]
async fn contract_every_route_answers_as_its_golden_file_says() {
    let files = contract_files();
    assert!(files.len() >= 10, "one file per route");
    for file in files {
        let golden: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let service = Service::start().await;
        let (token, recovery) = service.register("ran").await;
        let fill = |text: &str| {
            text.replace("<token>", &token)
                .replace("<recovery_code>", &recovery)
        };
        let request = &golden["request"];
        let method = Method::from_bytes(request["method"].as_str().unwrap().as_bytes()).unwrap();
        let mut call = service.call(method, request["path"].as_str().unwrap());
        if let Some(bearer) = request["token"].as_str() {
            call = call.token(&fill(bearer));
        }
        if let Some(revision) = request["if_match"].as_str() {
            call = call.header("if-match", revision);
        }
        if let Some([width, height]) = request["png"].as_array().map(Vec::as_slice) {
            let side = |value: &Value| u32::try_from(value.as_u64().unwrap()).unwrap();
            call = call.bytes(
                "image/png",
                crate::support::png_of(side(width), side(height)),
            );
        }
        if !request["body"].is_null() {
            call = call.json(serde_json::from_str(&fill(&request["body"].to_string())).unwrap());
        }
        let answer = call.send().await;
        let name = file.display();
        assert_eq!(
            answer.status.as_u16(),
            golden["response"]["status"],
            "{name}: {}",
            answer.body
        );
        assert_matches(&golden["response"]["body"], &answer.body, &name.to_string());
    }
}

fn assert_matches(expected: &Value, actual: &Value, at: &str) {
    match (expected, actual) {
        (Value::String(pattern), Value::String(text)) if pattern.starts_with('<') => {
            assert!(
                shape_matches(pattern, text),
                "{at}: {text:?} is not a {pattern}"
            );
        }
        (Value::String(pattern), Value::Number(_)) if pattern == "<integer>" => {}
        (Value::Object(expected), Value::Object(actual)) => {
            let mut keys: Vec<_> = expected.keys().collect();
            let mut actual_keys: Vec<_> = actual.keys().collect();
            keys.sort();
            actual_keys.sort();
            assert_eq!(keys, actual_keys, "{at}: the keys differ");
            for (key, value) in expected {
                assert_matches(value, &actual[key], &format!("{at}.{key}"));
            }
        }
        (Value::Array(expected), Value::Array(actual)) => {
            assert_eq!(expected.len(), actual.len(), "{at}: the lengths differ");
            for (index, (left, right)) in expected.iter().zip(actual).enumerate() {
                assert_matches(left, right, &format!("{at}[{index}]"));
            }
        }
        _ => assert_eq!(expected, actual, "{at}"),
    }
}

fn shape_matches(pattern: &str, text: &str) -> bool {
    match pattern {
        "<token>" => text.len() == 43,
        "<recovery_code>" => text.len() == 39 && text.split('-').count() == 8,
        "<timestamp>" => chrono::DateTime::parse_from_rfc3339(text).is_ok(),
        "<etag>" => text.starts_with('"') && text.ends_with('"'),
        _ => panic!("unknown placeholder {pattern}"),
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:03.270010
//+ Revised: 	2026/11/29 16:33:03.270010
// -----------------------------------------------------------------------------

//! Starting and stopping: a bad setting stops the start, and a stop lets requests in flight finish.

use std::process::Command;
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use orin_backend::server;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const BINARY: &str = env!("CARGO_BIN_EXE_orin-backend");

#[test]
fn integration_version_prints_the_version() {
    let output = Command::new(BINARY).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        concat!("orin-backend ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn integration_each_bad_variable_stops_the_start_with_a_sentence() {
    let cases = [
        (vec![], "ORIN_BACKEND_DATABASE_URL"),
        (vec![("ORIN_BACKEND_LISTEN", "here")], "ORIN_BACKEND_LISTEN"),
        (
            vec![("ORIN_BACKEND_MAX_ACCOUNTS", "many")],
            "ORIN_BACKEND_MAX_ACCOUNTS",
        ),
        (vec![("ORIN_BACKEND_LOG", "[[[")], "ORIN_BACKEND_LOG"),
    ];
    for (variables, named) in cases {
        let mut command = Command::new(BINARY);
        command.env_clear().env(
            "SystemRoot",
            std::env::var("SystemRoot").unwrap_or_default(),
        );
        if !variables.is_empty() {
            command.env(
                "ORIN_BACKEND_DATABASE_URL",
                "postgres://nobody@127.0.0.1:1/none",
            );
        }
        command.envs(variables);
        let output = command.output().unwrap();
        assert!(!output.status.success(), "{named}");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(said.contains(named), "{named}: {said}");
    }
}

#[tokio::test]
async fn integration_a_stop_during_a_request_lets_it_finish() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let slow = Router::new().route(
        "/slow",
        get(|| async {
            tokio::time::sleep(Duration::from_millis(500)).await;
            "done"
        }),
    );
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let serving = tokio::spawn(server::serve(listener, slow, async {
        let _ = stopped.await;
    }));
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream
        .write_all(b"GET /slow HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    stop.send(()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    assert!(
        answer.starts_with("HTTP/1.1 200") && answer.ends_with("done"),
        "{answer}"
    );
    assert!(
        tokio::time::timeout(Duration::from_secs(2), serving)
            .await
            .unwrap()
            .unwrap()
            .is_ok()
    );
}

#[cfg(unix)]
#[tokio::test]
async fn integration_sigterm_stops_the_service_and_exits_0() {
    let db = crate::support::ScratchDb::new().await;
    let port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = tokio::process::Command::new(BINARY)
        .env("ORIN_BACKEND_DATABASE_URL", &db.url)
        .env("ORIN_BACKEND_LISTEN", format!("127.0.0.1:{port}"))
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let pid = child.id().unwrap().to_string();
    assert!(
        Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success()
    );
    let status = tokio::time::timeout(Duration::from_secs(15), child.wait())
        .await
        .unwrap()
        .unwrap();
    assert!(status.success(), "{status}");
}

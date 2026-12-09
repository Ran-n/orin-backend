// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.931978
//+ Revised: 	2026/11/29 22:38:40.537233
// -----------------------------------------------------------------------------

//! The router with its limits, and serving it until a stop signal.

use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use orin_backend_api_shared::{ApiError, AppState};
use tokio::net::TcpListener;

/// Bodies over this size answer 413; the picture and preferences routes set their own limits.
pub const BODY_LIMIT: usize = 16 * 1024;
/// After a stop signal, requests in flight get this long to finish.
pub const GRACE: Duration = Duration::from_secs(10);

/// Every route, with the body limit and JSON answers for unknown paths and methods.
pub fn router(state: AppState) -> Router {
    orin_backend_api_accounts::routes()
        .merge(orin_backend_api_profiles::routes())
        .merge(orin_backend_api_preferences::routes())
        .fallback(|| async { ApiError::not_found() })
        .method_not_allowed_fallback(|| async {
            ApiError::new(
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "That method isn't allowed here.",
            )
        })
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(state)
}

/// Serves `router` until `stop` resolves, then lets requests in flight finish for at most
/// [`GRACE`].
pub async fn serve(
    listener: TcpListener,
    router: Router,
    stop: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let (stopping, stopped) = tokio::sync::oneshot::channel::<()>();
    let signal = async move {
        stop.await;
        tracing::info!(target: "orin_backend", "stopping");
        let _ = stopping.send(());
    };
    let app = router.into_make_service_with_connect_info::<SocketAddr>();
    let serving = axum::serve(listener, app).with_graceful_shutdown(signal);
    let deadline = async move {
        if stopped.await.is_ok() {
            tokio::time::sleep(GRACE).await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    tokio::select! {
        served = serving => served,
        () = deadline => {
            tracing::warn!(target: "orin_backend", "requests still running after the grace period were cut");
            Ok(())
        }
    }
}

/// Ctrl+C, or SIGTERM where there is one.
pub async fn stop_signal() {
    let interrupt = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(target: "orin_backend", %error, "can't listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(target: "orin_backend", %error, "can't listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}

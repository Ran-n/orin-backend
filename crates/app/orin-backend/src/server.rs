/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 16:33:02.931978
+ Revised: 	2026/12/10 00:03:45.035868
*/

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

/// Ctrl+C, or SIGTERM where there is one. The handlers are registered here, when it is called,
/// not when the returned future is first polled: called before the port is bound, a stop sent
/// as soon as the port answers is never missed (the process would die of the signal instead).
pub fn stop_signal() -> impl Future<Output = ()> + Send + 'static {
    let interrupt = registered("Ctrl+C", interrupt_signal());
    let terminate = registered("SIGTERM", terminate_signal());
    async move {
        tokio::select! {
            () = interrupt => {}
            () = terminate => {}
        }
    }
}

/// The signal's next arrival, or, when it couldn't be registered, the error logged and a
/// future that never resolves.
fn registered(
    name: &'static str,
    signal: std::io::Result<std::pin::Pin<Box<dyn Future<Output = ()> + Send>>>,
) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> {
    match signal {
        Ok(arrival) => arrival,
        Err(error) => {
            tracing::error!(target: "orin_backend", %error, signal = name, "can't listen for the stop signal");
            Box::pin(std::future::pending())
        }
    }
}

#[cfg(unix)]
fn interrupt_signal() -> std::io::Result<std::pin::Pin<Box<dyn Future<Output = ()> + Send>>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(Box::pin(async move {
        interrupt.recv().await;
    }))
}

#[cfg(unix)]
fn terminate_signal() -> std::io::Result<std::pin::Pin<Box<dyn Future<Output = ()> + Send>>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(Box::pin(async move {
        terminate.recv().await;
    }))
}

#[cfg(windows)]
fn interrupt_signal() -> std::io::Result<std::pin::Pin<Box<dyn Future<Output = ()> + Send>>> {
    let mut interrupt = tokio::signal::windows::ctrl_c()?;
    Ok(Box::pin(async move {
        interrupt.recv().await;
    }))
}

/// Windows has no SIGTERM.
#[cfg(windows)]
fn terminate_signal() -> std::io::Result<std::pin::Pin<Box<dyn Future<Output = ()> + Send>>> {
    Ok(Box::pin(std::future::pending()))
}

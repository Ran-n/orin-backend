// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.847835
//+ Revised: 	2026/11/29 16:33:02.847835
// -----------------------------------------------------------------------------

//! `orin-backend`: reads its settings, starts logging and runs the service. `--version` prints the
//! version and exits.

use std::process::ExitCode;

use orin_backend::config::Config;

const WORKER_THREADS: usize = 2;
const BLOCKING_THREADS: usize = 4;

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("orin-backend {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("orin-backend: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<(), String> {
    let config =
        Config::read(|name| std::env::var(name).ok()).map_err(|error| error.to_string())?;
    orin_backend::logging::start(&config.log)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(WORKER_THREADS)
        .max_blocking_threads(BLOCKING_THREADS)
        .enable_all()
        .build()
        .map_err(|error| format!("The runtime didn't start: {error}"))?;
    let result = runtime.block_on(orin_backend::run(config));
    if let Err(reason) = &result {
        tracing::error!(target: "orin_backend", %reason, "start failed");
    }
    result
}

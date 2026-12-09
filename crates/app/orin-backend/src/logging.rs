// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.727352
//+ Revised: 	2026/11/29 16:33:02.727352
// -----------------------------------------------------------------------------

//! JSON log lines on standard error, filtered by `ORIN_BACKEND_LOG`. Lines name account ids, never
//! usernames, secrets or addresses.

use tracing_subscriber::EnvFilter;

/// Starts logging at `filter` (such as `info` or `orin_backend=debug`).
pub fn start(filter: &str) -> Result<(), String> {
    let filter = EnvFilter::try_new(filter)
        .map_err(|error| format!("ORIN_BACKEND_LOG is not a filter: {error}"))?;
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init()
        .map_err(|error| format!("Logging didn't start: {error}"))
}

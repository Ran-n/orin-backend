// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.210511
//+ Revised: 	2026/11/29 22:38:40.225961
// -----------------------------------------------------------------------------

//! What every route shares: the application state, the one error answer, JSON bodies, the bearer
//! token and the client's address.

mod auth;
mod bodies;
mod client;
mod error;
mod json;
mod state;

pub use auth::Authenticated;
pub use bodies::AccountBody;
pub use client::ClientAddress;
pub use error::ApiError;
pub use json::Json;
pub use state::{AppState, Limits, lock};

/// The log target every route writes to.
pub const LOG: &str = "orin_backend::api";

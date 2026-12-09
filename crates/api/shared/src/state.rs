// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.320458
//+ Revised: 	2026/11/29 22:38:40.366579
// -----------------------------------------------------------------------------

//! What every route reads: the stores, the services and the rate limits.

use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::TimeDelta;
use orin_backend_accounts::{AccountStore, Clock, Crypto, Limiter, Window};
use orin_backend_preferences::PreferenceStore;
use orin_backend_profiles::ProfileStore;

/// The limiter maps hold at most this many keys each.
const CAPACITY: usize = 10_000;

#[derive(Clone)]
pub struct AppState {
    pub accounts: Arc<dyn AccountStore>,
    pub profiles: Arc<dyn ProfileStore>,
    pub preferences: Arc<dyn PreferenceStore>,
    pub crypto: Arc<dyn Crypto>,
    pub clock: Arc<dyn Clock>,
    pub limits: Arc<Limits>,
    /// Past this many accounts, registration is closed.
    pub max_accounts: i64,
}

/// The rate limits, kept in memory.
pub struct Limits {
    /// Failed sign-ins and recoveries per username: 5 in 15 minutes.
    pub failures_by_name: Mutex<Limiter<String>>,
    /// The same per client address: 20 in 15 minutes.
    pub failures_by_address: Mutex<Limiter<IpAddr>>,
    /// New accounts per address: 5 a day.
    pub signups_by_address: Mutex<Limiter<IpAddr>>,
}

impl Default for Limits {
    fn default() -> Self {
        let fifteen_minutes = TimeDelta::minutes(15);
        Self {
            failures_by_name: limiter(5, fifteen_minutes),
            failures_by_address: limiter(20, fifteen_minutes),
            signups_by_address: limiter(5, TimeDelta::days(1)),
        }
    }
}

fn limiter<K: Clone + Eq + std::hash::Hash>(limit: usize, span: TimeDelta) -> Mutex<Limiter<K>> {
    Mutex::new(Limiter::new(Window { limit, span }, CAPACITY))
}

/// Locks a limiter. A panic while one was held leaves counts that are still counts, so a poisoned
/// lock is taken over rather than failing every later request.
pub fn lock<K>(limiter: &Mutex<Limiter<K>>) -> MutexGuard<'_, Limiter<K>> {
    limiter
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

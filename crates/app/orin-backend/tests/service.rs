// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:03.885556
//+ Revised: 	2026/11/29 22:38:40.996684
// -----------------------------------------------------------------------------

//! The service end to end: the real router on a real PostgreSQL, one scratch database per test.
//! Set `ORIN_BACKEND_TEST_DATABASE_URL` to a server where the user may create databases (CI's
//! PostgreSQL 17 service, or a local scratch cluster; see CONTRIBUTING.md).

#[path = "service/accounts.rs"]
mod accounts;
#[path = "service/contract.rs"]
mod contract;
#[path = "service/failures.rs"]
mod failures;
#[path = "service/lifecycle.rs"]
mod lifecycle;
#[path = "service/limits.rs"]
mod limits;
#[path = "service/migrations.rs"]
mod migrations;
#[path = "service/preferences.rs"]
mod preferences;
#[path = "service/profiles.rs"]
mod profiles;
#[path = "service/recovery.rs"]
mod recovery;
#[path = "service/sessions.rs"]
mod sessions;
#[path = "service/support.rs"]
mod support;

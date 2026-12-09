[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/29 16:33:05.993616 )
[//]: # (+ Revised: 	2026/11/29 22:38:41.861713 )
[//]: # ( ---------------------------------------------------------------------- )

# Design decisions

| # | Decision | Status |
|---|---|---|
| [001](#adr-001-rust-and-axum-for-a-small-server) | Rust and axum instead of the default FastAPI stack | Accepted |
| [002](#adr-002-username-and-password-without-email) | Username and password, without email | Accepted |
| [003](#adr-003-the-source-tree) | The source tree: the approved Rust + axum skeleton | Accepted |
| [004](#adr-004-secrets-and-hashing) | Argon2id one at a time; BLAKE3 for random secrets | Accepted |
| [005](#adr-005-pictures-and-preferences) | The app prepares pictures; preferences are one opaque document | Accepted |
| [006](#adr-006-deployment-without-installer-or-updater) | Static binaries and a deploy script, not an installer and updater | Accepted |

## ADR-001: Rust and axum for a small server

**Context.** The owner's default backend stack is Python with FastAPI and SQLAlchemy. This service runs on a small
home server (a Raspberry Pi 3B+ with 905 MiB) beside another service whose memory must stay free.
**Decision.** Rust with axum, tokio (two worker threads), sqlx (two connections) and PostgreSQL 17. A Python process
with its framework idles near 50 MiB; this service aims under 25 MiB idle and 60 MiB under load.
**Consequences.** One static binary per architecture; no interpreter on the server.

## ADR-002: Username and password, without email

**Context.** The owner (2026-11-25) wanted optional accounts: Orin works without one, and an account adds only a
profile picture and synced preferences. No email and no sign-in with other services.
**Decision.** A username and a password. The way back in after a lost password is a 160-bit recovery code, shown once
at registration and replaced on every use.
**Consequences.** No personal data beyond the name; nothing to send mail with. A person who loses both the password
and the code loses the account, and the app says so when it shows the code.

## ADR-003: The source tree

**Decision.** The approved Rust + axum skeleton (owner, 2026-11-29): the Rust + gpui tree with `api/` in place of
`ui/`. `crates/app/orin-backend` wires everything; `crates/model/*` holds the rules and the store traits they need;
`crates/api/*` the routes; `crates/platform/*` PostgreSQL and the password hash.
**Departure.** `platform/database` depends on `model/`, because it implements the model's store traits; the base
skeleton has `platform/` depend on the OS only. That keeps `sqlx` out of the model crates.
`crates/app/orin-backend/tests/boundaries.rs` enforces the directions.

## ADR-004: Secrets and hashing

**Decision.** Passwords: Argon2id at OWASP's minimum (19 MiB, 2 iterations, 1 lane), on the blocking pool behind a
semaphore of one, with at most 8 waiting (more answer 503 `busy`), so hashing never holds more than 19 MiB. An unknown
username is checked against a dummy hash, so it costs the same as a wrong password. Tokens (256 bits) and recovery
codes (160 bits) are random, so they are stored as BLAKE3 hashes: a slow hash adds nothing to a random secret.
Rate-limit counters live in memory, at most 10,000 keys per limit; a restart forgets them.

## ADR-005: Pictures and preferences

**Picture.** The app crops, resizes and re-encodes to a 256 x 256 PNG of at most 128 KiB; the server only checks it.
That keeps the server light (no image library resizing on a Pi), and location data in a photo never leaves the
computer. The size is read from the PNG header before anything is decoded, and decoding has a 2 MiB allocation limit,
so a small file can't declare a huge image. Revisions come from a sequence, so an upload after a delete never reuses a
number a cached copy holds. Only the account's own sessions read it: there are no public profiles.

**Preferences.** One JSON object per account, opaque to the server: it checks only that it is an object of at most
32 KiB. A new preference in Orin then needs no server release. `preferences.document` is a single attribute that
depends on the key alone, so the table is in BCNF; the server never queries inside it. A save names the revision it
replaces and is one `UPDATE … WHERE revision = $n`, so of two devices saving the same revision exactly one wins and the
other gets the winner's document to merge. Clearing keeps the row with a `null` document and a higher revision.

## ADR-006: Deployment without installer or updater

**Context.** Every Orin app ships a portable build and a per-user installer for each platform, and updates itself.
**Decision.** This service is a server process with no window and no user to click an update. It ships static musl
binaries for `aarch64` and `x86_64` Linux only, signed with Orin's release key, and `packaging/linux/deploy.sh`
replaces both the installer and the updater: it checks the BLAKE3 sum and the signature, installs beside the previous
release, switches, and switches back when `/healthz` doesn't answer within 30 s. `test-deploy.sh` proves each path.

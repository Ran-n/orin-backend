[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/29 16:33:06.073135 )
[//]: # (+ Revised: 	2026/11/30 00:57:42.056445 )
[//]: # ( ---------------------------------------------------------------------- )


<div align="center">

# Orin account service

**Optional accounts for [Orin](https://github.com/Ran-n/orin): a username, a profile picture and synced preferences.**

Live at `https://api.orin.breren.com`. Small enough for a home server: one static binary, PostgreSQL, a few tens of MiB.

</div>

---

## What it does

Orin works fully without an account. Signing in to one adds a profile picture and preferences that follow you to
another computer. This service keeps those accounts:

- **Register** with a username and a password; no email. You get a **recovery code** once, the only way back in if
  you forget the password.
- **Sign in** on several devices, see them listed, and sign the others out.
- **Recover** with the code: you choose a new password, get a new code, and every other device is signed out.
- **Show yourself**: a display name and a profile picture, seen only by your own devices.
- **Sync preferences**: one document per account, saved under a revision so two computers never overwrite each other.
- **Delete** the account and everything in it.

Every route, body and error code is in [docs/api.md](docs/api.md).

## Run it

You need Rust (the version in `rust-toolchain.toml`) and PostgreSQL 17.

```sh
cp .env.example .env            # then set ORIN_BACKEND_DATABASE_URL
set -a; . ./.env; set +a
cargo run --release --bin orin-backend
curl -s localhost:8090/healthz -o /dev/null -w '%{http_code}\n'   # 200
```

It runs its migrations at start-up, listens on loopback (`127.0.0.1:8090` by default) and stops cleanly on Ctrl+C or
SIGTERM, letting requests in flight finish for up to 10 seconds. `orin-backend --version` prints the version.

| Variable | Default | Meaning |
|---|---|---|
| `ORIN_BACKEND_DATABASE_URL` | (required) | PostgreSQL URL |
| `ORIN_BACKEND_LISTEN` | `127.0.0.1:8090` | Address and port |
| `ORIN_BACKEND_MAX_ACCOUNTS` | `1000` | Registration closes past this many accounts |
| `ORIN_BACKEND_LOG` | `info` | Log filter; logs are JSON lines on standard error |

## Memory

Measured on the release build (Windows 10 x86_64 working set, 2026-11-29; budgets 25 and 60 MiB):

| State | Resident memory |
|---|---|
| Idle | 8.4 MiB |
| 50 sign-ins at once | 28.6 MiB at the peak |
| 10 profile pictures uploaded at once (2026-11-30) | 28.9 MiB at the peak |

Password checks run one at a time with at most 8 waiting, so of 50 sign-ins sent at the same instant 9 are served and
41 answer `503 busy` at once; that cap is what keeps the peak flat.

## Documentation

| Document | What it covers |
|---|---|
| [API](docs/api.md) | Every route, body, answer and error code |
| [Deployment](docs/deployment.md) | Releases, the server set-up, deploying, backups |
| [Design decisions](docs/design-decisions.md) | Why Rust, why no email, the source tree, hashing |
| [Contributing](CONTRIBUTING.md) | Changes, tests, code and commit style |
| [Changelog](CHANGELOG.md) | What changed in each version |
| [Contributors](CONTRIBUTORS) | The ownership and revenue-share record |

**Built with** Rust, [axum](https://github.com/tokio-rs/axum), [sqlx](https://github.com/launchbadge/sqlx) and
PostgreSQL.

---

## License

[PayBack License (PBL) v2.0](LICENSE): free for personal and non-commercial use; commercial use is subject to the
license's revenue-sharing terms.

---

<div align="center">

<a href="https://breren.com"><img src="assets/branding/breren-logo.svg" alt="Breren logo: a hillfort seen from above" width="56" /></a>

Made by **[Breren](https://breren.com)**

</div>

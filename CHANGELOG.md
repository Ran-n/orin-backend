<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 16:33:06.156045
+ Revised: 	2026/12/24 03:18:27.666099
-->


# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-24

### Security

- Updated `serde_json` to 1.0.157: a signed-in client could stop the service with one crafted preferences body (RUSTSEC-2026-0650); such a body now gets 400 `bad_request`

### Fixed

- A rolled-back deploy names the release that failed, not the one it went back to

### Changed

- The checks run `cargo audit`, so a dependency with a known vulnerability stops a push
- Updated `serde` to 1.0.230, `sha2` to 0.11.3 and `pin-project-lite` to 0.2.19, because the versions used before were withdrawn from crates.io
- The checks are one script, `packaging/ci.sh`, run on the PC before each push; GitHub runs it only for pull requests, releases and by hand
- The deployment guide lists the checks to run on a server: rollback, database down, reboot and the edge rules
- The documentation names GitHub and GitLab only; the code and releases no longer go to Codeberg
- The deployment guide names the signing command, `orin-sign sign-other`, and how to check a signature before publishing

## [0.1.0] - 2026-12-10

### Added

- Deployment scripts for a small Linux server: a hardened systemd unit with memory limits, nightly backups keeping 14, and a deploy that checks the signature and rolls back when the new release doesn't answer
- Accounts have a display name, a profile picture and saved preferences
- First version of the account service: register with a username and password, sign in and out on several devices, recover with a one-time recovery code, change the password, delete the account

### Fixed

- A stop signal (SIGTERM, Ctrl+C) sent as soon as the service answers now stops it cleanly; the service used to listen for it only after it had started serving, so such a stop killed it
- The deploy script's rollback check reads as a plain if, so ShellCheck passes

### Changed

- The failure-limit test names the attempt and the service's answer when a sign-in isn't refused as unauthorized

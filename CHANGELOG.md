[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/29 16:33:06.156045 )
[//]: # (+ Revised: 	2026/11/29 22:38:46.108537 )
[//]: # ( ---------------------------------------------------------------------- )


# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Deployment scripts for a small Linux server: a hardened systemd unit with memory limits, nightly backups keeping 14, and a deploy that checks the signature and rolls back when the new release doesn't answer
- Accounts have a display name, a profile picture and saved preferences
- First version of the account service: register with a username and password, sign in and out on several devices, recover with a one-time recovery code, change the password, delete the account

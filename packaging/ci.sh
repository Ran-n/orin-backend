#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/23 23:21:56.542360
#+ Revised: 	2026/12/24 03:17:47.199318
# ------------------------------------------------------------------------------


# The checks to run before every push to main: `bash packaging/ci.sh`. GitHub runs them for pull requests, releases and
# by hand (.github/workflows/ci.yml), one job per part. Without a part: lint, coverage (which runs every test), audit and,
# on Linux, scripts.
#
#   lint      format, and Clippy with warnings as errors
#   test      every test; needs ORIN_BACKEND_TEST_DATABASE_URL (CONTRIBUTING.md, "Tests")
#   coverage  the same tests under cargo-llvm-cov with the line gate; needs that variable too
#   audit     cargo audit: known vulnerabilities in Cargo.lock
#   scripts   the deployment scripts and systemd units; Linux only, with shellcheck, minisign, b3sum and systemd
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

lint() {
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
}

# systemd-analyze checks that what a unit names exists, so stand-ins are installed on the runner.
units() {
    id orin_backend >/dev/null 2>&1 || sudo useradd --system --no-create-home orin_backend
    sudo install -d /opt/orin-backend/current /etc/orin-backend
    sudo install -m 0755 /bin/true /opt/orin-backend/current/orin-backend
    sudo install -m 0755 packaging/linux/backup.sh /opt/orin-backend/backup.sh
    sudo touch /etc/orin-backend/env
    systemd-analyze verify packaging/linux/orin-backend.service packaging/linux/orin-backend-backup.service \
        packaging/linux/orin-backend-backup.timer
}

scripts() {
    shellcheck -s sh packaging/linux/*.sh
    shellcheck packaging/ci.sh
    units
    sh packaging/linux/test-deploy.sh
}

case "${1:-}" in
    lint) lint ;;
    test) cargo test --locked --workspace ;;
    coverage) cargo coverage ;;
    audit) cargo audit ;;
    scripts) scripts ;;
    "")
        lint
        cargo coverage
        cargo audit
        if [[ "$(uname -s)" == Linux ]]; then scripts; else echo "ci.sh: scripts not run here (Linux only)"; fi
        ;;
    *) echo "usage: bash packaging/ci.sh [lint | test | coverage | audit | scripts]" >&2; exit 2 ;;
esac

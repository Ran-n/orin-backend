#!/bin/sh
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/30 04:43:46.425261
#+ Revised: 	2026/12/10 07:41:02.520683
# ------------------------------------------------------------------------------

# Tests deploy.sh --on-server in a scratch folder: an install, an upgrade, a rollback on a failing
# health check, and a refused signature and checksum. Needs b3sum and minisign. Deletes only the
# scratch folder it made.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${TMPDIR:-/tmp}/orin-backend-test-deploy.XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT INT TERM
export ORIN_DEPLOY_ROOT="$scratch/root" ORIN_DEPLOY_SYSTEMCTL=true ORIN_DEPLOY_WAIT=2
mkdir -p "$ORIN_DEPLOY_ROOT"

fail() {
    echo "test-deploy.sh: FAIL: $*" >&2
    exit 1
}

minisign -GW -p "$scratch/key.pub" -s "$scratch/key.sec" >/dev/null
minisign -GW -p "$scratch/other.pub" -s "$scratch/other.sec" >/dev/null

# A release folder as deploy.sh --host leaves it: a stand-in binary that says <version>.
release() {
    version=$1 folder="$scratch/upload-$1" key=${2:-key}
    mkdir -p "$folder"
    asset="$folder/orin-backend-$version-linux-x86_64-portable"
    printf '#!/bin/sh\necho "orin-backend %s"\n' "$version" >"$asset"
    (cd "$folder" && b3sum "$(basename "$asset")" >"$(basename "$asset").b3")
    minisign -Sqm "$asset" -s "$scratch/$key.sec" -x "$asset.minisig"
    cp "$scratch/key.pub" "$folder/release-key.pub"
    cp "$here/backup.sh" "$here/orin-backend.service" "$here/orin-backend-backup.service" \
        "$here/orin-backend-backup.timer" "$folder/"
    echo "$folder"
}

current() {
    readlink "$ORIN_DEPLOY_ROOT/opt/orin-backend/current"
}

ORIN_DEPLOY_HEALTH=true sh "$here/deploy.sh" --on-server "$(release 0.1.0)" >/dev/null
[ "$(current)" = "releases/0.1.0" ] || fail "the first install isn't current"
[ -f "$ORIN_DEPLOY_ROOT/etc/systemd/system/orin-backend.service" ] || fail "the unit isn't installed"

ORIN_DEPLOY_HEALTH=true sh "$here/deploy.sh" --on-server "$(release 0.2.0)" >/dev/null
[ "$(current)" = "releases/0.2.0" ] || fail "the upgrade isn't current"
[ -d "$ORIN_DEPLOY_ROOT/opt/orin-backend/releases/0.1.0" ] || fail "the previous release wasn't kept"

if ORIN_DEPLOY_HEALTH=false sh "$here/deploy.sh" --on-server "$(release 0.3.0)" 2>"$scratch/rollback.err"; then
    fail "a release that never answers was kept"
fi
[ "$(current)" = "releases/0.2.0" ] || fail "a failing release wasn't rolled back"
grep -q "0.3.0 didn't answer /healthz in time; rolled back to 0.2.0" "$scratch/rollback.err" ||
    fail "the rollback message doesn't name both releases: $(cat "$scratch/rollback.err")"

if ORIN_DEPLOY_HEALTH=true sh "$here/deploy.sh" --on-server "$(release 0.4.0 other)" 2>/dev/null; then
    fail "a release signed with another key was installed"
fi
[ ! -d "$ORIN_DEPLOY_ROOT/opt/orin-backend/releases/0.4.0" ] || fail "a refused release was unpacked"

tampered=$(release 0.5.0)
echo "# changed" >>"$tampered/orin-backend-0.5.0-linux-x86_64-portable"
if ORIN_DEPLOY_HEALTH=true sh "$here/deploy.sh" --on-server "$tampered" 2>/dev/null; then
    fail "a changed binary was installed"
fi
[ "$(current)" = "releases/0.2.0" ] || fail "a refused release changed what runs"

echo "test-deploy.sh: all checks passed"

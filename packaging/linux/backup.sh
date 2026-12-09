#!/bin/sh
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/30 04:43:46.228484
#+ Revised: 	2026/11/30 04:43:46.228484
# ------------------------------------------------------------------------------

# Dumps the service's database into <folder> (custom format, mode 0600) and keeps the newest 14.
# Usage: backup.sh <folder> [database]
set -eu

folder=${1:?usage: backup.sh <folder> [database]}
database=${2:-orin_backend}
keep=14

umask 077
stamp=$(date -u +%Y%m%d-%H%M%S)
target="$folder/orin-backend-$stamp.dump"
partial="$target.partial"

pg_dump --format=custom --file="$partial" "$database"
mv "$partial" "$target"
echo "backup.sh: wrote $target"

# The newest $keep dumps stay; older ones go. The names sort by time and hold no spaces.
find "$folder" -maxdepth 1 -name 'orin-backend-*.dump' | sort -r | tail -n +"$((keep + 1))" |
    while read -r dump; do
        rm -f -- "$dump"
        echo "backup.sh: removed $dump"
    done

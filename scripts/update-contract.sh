#!/usr/bin/env bash
# Refreshes the copy of KB4IT's contract, which the tests compare syspad with.
# Usage: scripts/update-contract.sh [KB4IT folder]   (without a folder, it downloads the one of the master branch)
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

FILE=kb4it/resources/themes/techdoc/contract.json
COPY=$ROOT/tests/fixtures/kb4it/contract.json
NEW=$(mktemp)
trap 'rm -f "$NEW"' EXIT

if [ $# -gt 0 ]; then
    [ -f "$1/$FILE" ] || die "no contract in $1"
    cp "$1/$FILE" "$NEW"
else
    curl -fsSL "https://raw.githubusercontent.com/t00m/KB4IT/master/$FILE" -o "$NEW" || die "could not download the contract"
fi
grep -q '"theme": "techdoc"' "$NEW" || die "that is not the contract of techdoc"
if cmp -s "$NEW" "$COPY"; then
    echo "The contract has not changed."
else
    install -m 644 "$NEW" "$COPY"
    echo "Updated $COPY. Run: cargo test contract"
fi

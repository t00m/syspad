#!/bin/sh
# Clones technotes on the branch syspad-test, then opens syspad on it.
# Sync pushes to syspad-test only, so main of technotes stays untouched.
set -e
dir="$HOME/technotes"
if [ ! -d "$dir/.git" ]; then
    git clone https://github.com/t00m/technotes "$dir"
    git -C "$dir" switch -c syspad-test
    git -C "$dir" push -u origin syspad-test
fi
export DISPLAY="${DISPLAY:-:1}"
cd "$(dirname "$0")/.."
exec cargo run -- --notes "$dir"

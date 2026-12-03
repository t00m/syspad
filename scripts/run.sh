#!/usr/bin/env bash
# Builds syspad from the sources and runs it, without installing it.
# Notes go to the notes folder of the repository. All arguments are passed to syspad.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
# rustup's folder is not always in PATH.
PATH=$PATH:${CARGO_HOME:-$HOME/.cargo}/bin
command -v cargo >/dev/null || { echo "run.sh: cargo is missing. Install Rust from https://rustup.rs" >&2; exit 1; }
exec cargo run --quiet --manifest-path "$root/Cargo.toml" -- --notes "$root/notes" "$@"

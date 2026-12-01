#!/usr/bin/env bash
# Builds release binaries for Linux and Windows into dist/.
# Linux is built in a UBI 8 container (glibc 2.28) so it runs on older distros.
set -euo pipefail
cd "$(dirname "$0")"

IMAGE=registry.access.redhat.com/ubi8/ubi:latest

podman run --rm \
    -v "$PWD":/src:Z -w /src \
    -v syspad-cargo:/root/.cargo -v syspad-rustup:/root/.rustup \
    "$IMAGE" bash -euc '
        dnf -y -q install gcc >/dev/null
        if [ ! -x /root/.cargo/bin/cargo ]; then
            curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
        fi
        /root/.cargo/bin/cargo build --release --target-dir target/ubi8
    '

cargo build --release --target x86_64-pc-windows-gnu

mkdir -p dist
cp target/ubi8/release/syspad dist/syspad
cp target/x86_64-pc-windows-gnu/release/syspad.exe dist/syspad.exe
ls -lh dist/

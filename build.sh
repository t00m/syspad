#!/usr/bin/env bash
# Builds release binaries into dist/. Without arguments it builds all of them.
# Usage: ./build.sh [x86_64 | aarch64 | armv7 | windows]...
# Linux is built in containers with an old glibc, so it runs on older distros too.
set -euo pipefail
cd "$(dirname "$0")"
PATH=$PATH:${CARGO_HOME:-$HOME/.cargo}/bin

# Runs a script in a container, with the Rust toolchain and the crates kept between builds
# in target/container, where CI can cache them too.
in_container() {
    mkdir -p target/container/cargo target/container/rustup
    podman run --rm \
        -v "$PWD":/src:Z -w /src \
        -v "$PWD/target/container/cargo":/root/.cargo:Z -v "$PWD/target/container/rustup":/root/.rustup:Z \
        "$1" bash -euc '
            '"$2"'
            if [ ! -x /root/.cargo/bin/cargo ]; then
                curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
            fi
            export PATH=$PATH:/root/.cargo/bin
            '"$3"
}

# Cross compiles for ARM. Needs glibc 2.31, as in Raspberry Pi OS 11.
arm() {
    local target=$1 gcc=$2 name=$3
    local var=${target^^}
    in_container docker.io/library/ubuntu:20.04 "
        export DEBIAN_FRONTEND=noninteractive
        apt-get -qq update
        apt-get -qq install -y --no-install-recommends ca-certificates curl gcc libc6-dev gcc-$gcc libc6-dev-$4-cross >/dev/null
    " "
        rustup -q target add $target
        export CARGO_TARGET_${var//-/_}_LINKER=$gcc-gcc
        cargo build --release --locked --target $target --target-dir target/ubuntu20
    "
    install -Dm755 "target/ubuntu20/$target/release/syspad" "dist/$name"
}

[ $# -gt 0 ] || set -- x86_64 aarch64 armv7 windows
for what in "$@"; do
    case $what in
        x86_64)
            # glibc 2.28
            in_container registry.access.redhat.com/ubi8/ubi:latest "dnf -y -q install gcc >/dev/null" \
                "cargo build --release --locked --target-dir target/ubi8"
            install -Dm755 target/ubi8/release/syspad dist/syspad-linux-x86_64
            ;;
        aarch64) arm aarch64-unknown-linux-gnu aarch64-linux-gnu syspad-linux-aarch64 arm64 ;;
        armv7) arm armv7-unknown-linux-gnueabihf arm-linux-gnueabihf syspad-linux-armv7 armhf ;;
        windows)
            cargo build --release --locked --target x86_64-pc-windows-gnu
            install -Dm755 target/x86_64-pc-windows-gnu/release/syspad.exe dist/syspad-windows-x86_64.exe
            ;;
        *)
            echo "build.sh: unknown target: $what" >&2
            exit 2
            ;;
    esac
done
ls -lh dist/

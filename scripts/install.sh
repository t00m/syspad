#!/usr/bin/env bash
# Installs syspad with its icon and desktop entry. See --help.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"

usage() {
    cat <<'END'
Usage: scripts/install.sh [--user | --system] [--binary FILE]

  --user         install for you, in ~/.local (default)
  --system       install for all users, in /usr/local; asks for sudo when needed
  --binary FILE  install this program, such as a downloaded release, instead of building it
  -h, --help     show this help

Run it again to update. Notes are never touched.
END
}

target=user
binary=
while [ $# -gt 0 ]; do
    case $1 in
        --user) target=user ;;
        --system) target=system ;;
        --binary)
            binary=${2:-}
            [ -f "$binary" ] || die "--binary needs a file"
            shift
            ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
    shift
done
[ "$(uname -s)" = Linux ] || die "this script is for Linux"
set_target "$target"
# These have a meaning in a desktop entry.
case $BIN in
    *[\"\`\$\\%\|\&]*) die "can't use a path with special characters: $BIN" ;;
esac

if [ -z "$binary" ]; then
    [ -z "${SUDO_USER:-}" ] || die "run this without sudo: it builds as you and asks for sudo later"
    # rustup's folder is not always in PATH.
    PATH=$PATH:${CARGO_HOME:-$HOME/.cargo}/bin
    command -v cargo >/dev/null || die "cargo is missing. Install Rust from https://rustup.rs or use --binary FILE"
    cargo build --release --locked --manifest-path "$ROOT/Cargo.toml" --target-dir "$ROOT/target"
    binary=$ROOT/target/release/syspad
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sed "s|@BIN@|$BIN|" "$ROOT/assets/syspad.desktop" >"$tmp/syspad.desktop"
sed "s|@BIN@|$BIN|" "$ROOT/assets/syspad-edit.desktop" >"$tmp/syspad-edit.desktop"
echo "Made by scripts/install.sh. syspad keeps notes in your home folder while this file is here." >"$tmp/installed"

umask 022
run install -Dm755 "$binary" "$BIN"
run install -Dm644 "$tmp/installed" "$MARKER"
run install -Dm644 "$tmp/syspad.desktop" "$ENTRY"
run install -Dm644 "$tmp/syspad-edit.desktop" "$EDIT_ENTRY"
run install -Dm644 "$ROOT/assets/icon.svg" "$ICONS/scalable/apps/syspad.svg"
for size in $SIZES; do
    png=$ROOT/assets/icons/$size.png
    [ "$size" != 256 ] || png=$ROOT/assets/icon.png
    run install -Dm644 "$png" "$ICONS/${size}x$size/apps/syspad.png"
done
refresh

echo "Installed $BIN"
case :$PATH: in
    *":$PREFIX/bin:"*) ;;
    *) echo "Note: $PREFIX/bin is not in your PATH. The menu entry works anyway." ;;
esac
if [ -d "$PREFIX/bin/notes" ] || [ -f "$PREFIX/bin/syspad.conf" ]; then
    echo "Note: an older syspad kept its notes or its choice of folder in $PREFIX/bin."
    echo "To use those notes, choose them in syspad with ☰ > Notes folder…"
fi

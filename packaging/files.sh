#!/usr/bin/env bash
# Puts the files of every package in a folder, as they go under /.
# Usage: packaging/files.sh BINARY FOLDER
set -euo pipefail
binary=$(realpath "$1")
mkdir -p "$2"
root=$(realpath "$2")
cd "$(dirname "${BASH_SOURCE[0]}")/.."

umask 022
share=$root/usr/share
icons=$share/icons/hicolor
install -Dm755 "$binary" "$root/usr/bin/syspad"
install -Dm644 assets/icon.svg "$icons/scalable/apps/syspad.svg"
for size in 16 24 32 48 64 128; do
    install -Dm644 assets/icons/$size.png "$icons/${size}x$size/apps/syspad.png"
done
install -Dm644 assets/icon.png "$icons/256x256/apps/syspad.png"
mkdir -p "$share/syspad" "$share/applications"
echo "Part of the package. syspad keeps notes in your home folder while this file is here." >"$share/syspad/installed"
for entry in syspad syspad-edit; do
    sed "s|@BIN@|/usr/bin/syspad|" assets/$entry.desktop >"$share/applications/$entry.desktop"
done
# Nothing here runs by itself: see the README in the folder.
cp -r packaging/omarchy "$share/syspad/omarchy"
chmod -R u=rwX,go=rX "$share/syspad/omarchy"

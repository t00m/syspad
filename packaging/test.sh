#!/usr/bin/env bash
# Installs a package like a user would, opens the window and removes the package again.
# It changes the system: run it as root in a fresh container.
# Usage: packaging/test.sh FILE.deb|FILE.rpm|FILE.pkg.tar.zst|FILE.AppImage [SCREENSHOT.png]
set -euo pipefail
file=$(realpath "$1")
shot=${2:-/tmp/syspad.png}
export DEBIAN_FRONTEND=noninteractive LC_ALL=C.UTF-8

fail() {
    echo "FAILED: $*" >&2
    exit 1
}

add() {
    if command -v apt-get >/dev/null; then
        apt-get -qq install -y --no-install-recommends "$@" >/dev/null
    elif command -v dnf >/dev/null; then
        dnf -y -q install --setopt=install_weak_deps=False "$@" >/dev/null
    elif command -v pacman >/dev/null; then
        # Files and package names need different commands.
        if [ -f "$1" ]; then pacman -U --noconfirm "$@" >/dev/null; else pacman -S --needed --noconfirm "$@" >/dev/null; fi
    else
        zypper -q -n install --no-recommends --allow-unsigned-rpm "$@" >/dev/null
    fi
}

# Debian 11 is out of support: its security updates are not on the normal server any more.
if grep -qs '^VERSION_CODENAME=bullseye' /etc/os-release; then
    sed -i '/security/d' /etc/apt/sources.list
fi
if command -v apt-get >/dev/null; then apt-get -qq update; fi
# Arch supports no mix of old and new packages.
if command -v pacman >/dev/null; then pacman -Syu --noconfirm >/dev/null; fi
if [[ $file == *.AppImage ]]; then
    # An AppImage uses the graphics libraries of the desktop.
    add libegl1 libgl1 libfontconfig1 libwayland-client0 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxkbcommon0 libxkbcommon-x11-0
    # Containers have no FUSE.
    export APPIMAGE_EXTRACT_AND_RUN=1
    install -m755 "$file" /usr/local/bin/syspad
    # QEMU refuses the AppImage mark in bytes 8 to 10 of the file; a real kernel ignores it.
    code=0
    /usr/local/bin/syspad --version >/dev/null 2>&1 || code=$?
    if [ $code -eq 126 ]; then
        echo "Emulated system: testing a copy without the AppImage mark"
        printf '\0\0\0' | dd of=/usr/local/bin/syspad bs=1 seek=8 conv=notrunc status=none
    fi
else
    # Only with what the package asks for, so a missing dependency shows.
    add "$file"
    for lib in EGL.so.1 GL.so.1 X11.so.6 X11-xcb.so.1 Xcursor.so.1 Xi.so.6 xkbcommon.so.0 xkbcommon-x11.so.0 wayland-client.so.0 fontconfig.so.1; do
        ldconfig -p | grep -q "lib$lib " || fail "the package does not bring lib$lib"
    done
fi

echo "== command line"
version=$(syspad --version)
[ "$version" = "syspad $(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../Cargo.toml" | head -1)" ] || fail "wrong version: $version"
# Small images lack these.
command -v runuser >/dev/null && command -v useradd >/dev/null || add util-linux shadow-utils
useradd -m tester
note=$(echo "# Package test" | runuser -u tester -- env HOME=/home/tester syspad -p pkg -)
[[ $note == /home/tester/.local/share/syspad/notes/*-pkg.md ]] || fail "note in the wrong place: $note"
[ "$(cat "$note")" = "# Package test" ] || fail "wrong text in the note"

echo "== window"
if command -v apt-get >/dev/null; then
    add xvfb xauth x11-utils imagemagick desktop-file-utils procps libgl1-mesa-dri
elif command -v dnf >/dev/null; then
    add xorg-x11-server-Xvfb xwininfo ImageMagick desktop-file-utils procps-ng mesa-dri-drivers
elif command -v pacman >/dev/null; then
    add xorg-server-xvfb xorg-xwininfo imagemagick desktop-file-utils procps-ng mesa
else
    add xorg-x11-server-Xvfb xwininfo ImageMagick desktop-file-utils procps Mesa-dri
fi
# The same user for both, as on a desktop: they share memory.
mkdir -p -m 1777 /tmp/.X11-unix
runuser -u tester -- Xvfb :7 -screen 0 1000x700x24 >/dev/null 2>&1 &
sleep 3
export DISPLAY=:7
runuser -u tester -- env HOME=/home/tester DISPLAY=:7 syspad >/tmp/syspad.log 2>&1 &
pid=$!
for _ in $(seq 60); do
    sleep 2
    kill -0 $pid 2>/dev/null || { cat /tmp/syspad.log; fail "syspad ended"; }
    xwininfo -root -tree | grep -q '"syspad"' || continue
    # The window is there before its first picture.
    import -window root "$shot"
    colors=$(identify -format %k "$shot")
    [ "$colors" -lt 50 ] || break
done
[ "${colors:-0}" -ge 50 ] || { cat /tmp/syspad.log; fail "the window is empty"; }
xwininfo -root -tree | grep '"syspad"'
pkill -x syspad || kill $pid

# Opens files given by the desktop and offers the import action.
check_entry() {
    desktop-file-validate "$1"
    for line in "Exec=$2 %F" 'MimeType=text/plain;text/markdown;' 'Actions=import;' '[Desktop Action import]' \
        'Name=Import into syspad' "Exec=$2 --import"; do
        grep -qxF "$line" "$1" || fail "the desktop entry lacks: $line"
    done
}

echo "== desktop entry"
if [[ $file == *.AppImage ]]; then
    dir=$(mktemp -d)
    (cd "$dir" && /usr/local/bin/syspad --appimage-extract >/dev/null)
    check_entry "$dir/squashfs-root/usr/share/applications/syspad.desktop" syspad
    rm -rf "$dir"
else
    check_entry /usr/share/applications/syspad.desktop '"/usr/bin/syspad"'
    desktop-file-validate /usr/share/applications/syspad-edit.desktop
    grep -qxF 'Exec="/usr/bin/syspad" --edit %F' /usr/share/applications/syspad-edit.desktop || fail "no entry to edit files"
fi

if [[ $file != *.AppImage ]]; then
    echo "== files"
    [ -f /usr/share/icons/hicolor/48x48/apps/syspad.png ] || fail "no icon"
    if command -v apt-get >/dev/null; then
        apt-get -qq remove -y syspad >/dev/null
    elif command -v pacman >/dev/null; then
        pacman -R --noconfirm syspad >/dev/null
    else
        rpm -e syspad
    fi
    [ ! -e /usr/bin/syspad ] && [ ! -e /usr/share/syspad ] || fail "files are left after removing the package"
    [ -f "$note" ] || fail "removing the package removed the notes"
fi
echo "OK: $(basename "$file")"

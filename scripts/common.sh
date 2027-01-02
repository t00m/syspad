# Shared by install.sh and uninstall.sh. Not a program.

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SIZES="16 24 32 48 64 128 256"

die() {
    echo "$(basename "$0"): $*" >&2
    exit 1
}

# Sets the folders for "user" or "system".
set_target() {
    AS_ROOT=()
    if [ "$1" = system ]; then
        PREFIX=/usr/local
        DATA=/usr/local/share
        if [ "$(id -u)" -ne 0 ]; then
            AS_ROOT=("$(command -v sudo || command -v doas)") || die "run this as root: sudo and doas are missing"
        fi
    else
        [ -z "${SUDO_USER:-}" ] || die "run this without sudo to use your own home folder"
        [ -n "${HOME:-}" ] || die "HOME is not set"
        PREFIX=$HOME/.local
        # Desktops look for entries and icons here.
        DATA=${XDG_DATA_HOME:-$HOME/.local/share}
    fi
    BIN=$PREFIX/bin/syspad
    # Tells syspad to keep notes in the user's home folder. Always next to bin.
    MARKER=$PREFIX/share/syspad/installed
    ENTRY=$DATA/applications/syspad.desktop
    EDIT_ENTRY=$DATA/applications/syspad-edit.desktop
    ICONS=$DATA/icons/hicolor
}

# Runs a command, as root for a system install.
run() {
    "${AS_ROOT[@]}" "$@"
}

# Tells desktops about the change. Those without these tools find the files by themselves.
refresh() {
    if command -v update-desktop-database >/dev/null; then
        run update-desktop-database -q "$DATA/applications" || true
    fi
    [ ! -d "$ICONS" ] || run touch "$ICONS" || true
    # An old cache hides new icons.
    if [ -f "$ICONS/icon-theme.cache" ] && command -v gtk-update-icon-cache >/dev/null; then
        run gtk-update-icon-cache -q -t -f "$ICONS" || true
    fi
}

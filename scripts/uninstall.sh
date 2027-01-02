#!/usr/bin/env bash
# Removes what install.sh installed. Notes and settings stay. See --help.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"

usage() {
    cat <<'END'
Usage: scripts/uninstall.sh [--user | --system]

  --user      remove the copy in ~/.local (default)
  --system    remove the copy in /usr/local; asks for sudo when needed
  -h, --help  show this help

Your notes and settings are kept.
END
}

target=user
while [ $# -gt 0 ]; do
    case $1 in
        --user) target=user ;;
        --system) target=system ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
    shift
done
set_target "$target"
# Without it, the program there was not put by install.sh.
[ -f "$MARKER" ] || die "syspad is not installed in $PREFIX"

files=("$BIN" "$ENTRY" "$EDIT_ENTRY" "$ICONS/scalable/apps/syspad.svg")
for size in $SIZES; do
    files+=("$ICONS/${size}x$size/apps/syspad.png")
done
# The marker goes last, so a failed run can be repeated.
run rm -f "${files[@]}"
run rm -f "$MARKER"
# Stays if it holds notes.
run rmdir "$(dirname "$MARKER")" 2>/dev/null || true
refresh
echo "Removed syspad from $PREFIX. Notes and settings are kept."

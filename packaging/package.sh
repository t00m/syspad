#!/usr/bin/env bash
# Makes the packages of one architecture from its binary in dist/.
# Usage: packaging/package.sh x86_64 | aarch64 | armv7
# Needs curl and mksquashfs. Downloads nfpm and the AppImage runtime, with fixed checksums.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

NFPM=2.49.0
NFPM_SHA=2afaa5ffb5e3493402e31e7c67a5a1fb42133e3f66fc315ca0051934125561c7
RUNTIME=20251108

case ${1:-} in
    x86_64)
        NFPM_ARCH=amd64 GLIBC=2.28 image=x86_64
        runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
        ;;
    aarch64)
        NFPM_ARCH=arm64 GLIBC=2.31 image=aarch64
        runtime_sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
        ;;
    armv7)
        NFPM_ARCH=arm7 GLIBC=2.31 image=armhf
        runtime_sha=e9060d37577b8a29914ec12d8740add24e19ff29012fb1fa0f60daf62db0688d
        ;;
    *)
        echo "Usage: packaging/package.sh x86_64 | aarch64 | armv7" >&2
        exit 2
        ;;
esac
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
binary=dist/syspad-linux-$1
[ -f "$binary" ] || { echo "package.sh: $binary is missing. Run ./build.sh $1" >&2; exit 1; }

# Downloads a file once and checks it.
fetch() {
    local file=target/tools/$1
    if ! echo "$2  $file" | sha256sum -c --status 2>/dev/null; then
        mkdir -p target/tools
        curl -fsSL --retry 3 -o "$file" "$3"
        echo "$2  $file" | sha256sum -c --quiet
    fi
}
fetch nfpm-$NFPM.tar.gz $NFPM_SHA \
    "https://github.com/goreleaser/nfpm/releases/download/v$NFPM/nfpm_${NFPM}_Linux_x86_64.tar.gz"
fetch runtime-$RUNTIME-$image $runtime_sha \
    "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME/runtime-$image"
tar -xzf target/tools/nfpm-$NFPM.tar.gz -C target/tools nfpm

umask 022
STAGE=target/package/$1
rm -rf "$STAGE"
share=$STAGE/usr/share
icons=$share/icons/hicolor
install -Dm755 "$binary" "$STAGE/usr/bin/syspad"
install -Dm644 assets/icon.svg "$icons/scalable/apps/syspad.svg"
for size in 16 24 32 48 64 128; do
    install -Dm644 assets/icons/$size.png "$icons/${size}x$size/apps/syspad.png"
done
install -Dm644 assets/icon.png "$icons/256x256/apps/syspad.png"
mkdir -p "$share/syspad" "$share/applications"
echo "Part of the package. syspad keeps notes in your home folder while this file is here." >"$share/syspad/installed"
sed "s|@BIN@|/usr/bin/syspad|" assets/syspad.desktop >"$share/applications/syspad.desktop"

# nfpm does not fill in variables in every field.
config=$STAGE.yaml
sed -e "s|\${VERSION}|$VERSION|" -e "s|\${NFPM_ARCH}|$NFPM_ARCH|" -e "s|\${GLIBC}|$GLIBC|" -e "s|\${STAGE}|$STAGE|" \
    packaging/nfpm.yaml >"$config"
target/tools/nfpm package -f "$config" -p deb -t dist/
# No distro with .rpm packages supports 32-bit ARM any more.
[ "$1" = armv7 ] || target/tools/nfpm package -f "$config" -p rpm -t dist/

# An AppImage is a small program followed by a disk image with the files.
# AppImage tools find the program through PATH, so Exec has no folder.
entry=$share/applications/syspad.desktop
sed -e '/^TryExec=/d' -e 's|"@BIN@"|syspad|' assets/syspad.desktop >"$entry"
for line in 'Exec=syspad %F' 'MimeType=text/plain;text/markdown;' 'Exec=syspad --import'; do
    grep -qxF "$line" "$entry" || { echo "The AppImage desktop entry lacks: $line" >&2; exit 1; }
done
install -Dm644 LICENSE "$share/doc/syspad/copyright"
ln -s usr/bin/syspad "$STAGE/AppRun"
ln -s usr/share/applications/syspad.desktop "$STAGE/syspad.desktop"
cp assets/icon.svg "$STAGE/syspad.svg"
cp assets/icon.png "$STAGE/.DirIcon"
out=dist/syspad-$VERSION-$image.AppImage
mksquashfs "$STAGE" "$STAGE.squashfs" -noappend -all-root -comp zstd -quiet -no-progress
cat "target/tools/runtime-$RUNTIME-$image" "$STAGE.squashfs" >"$out"
chmod 755 "$out"
rm "$STAGE.squashfs"
ls -lh dist/

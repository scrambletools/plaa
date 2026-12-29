#!/bin/bash
# Builds the FFmpeg plaa carries on iOS, into PREFIX, on a Mac with Xcode:
#
#   packaging/ios/ffmpeg.sh iphoneos|iphonesimulator PREFIX
#
# It is under the LGPL, version 2.1 or later, as the App Store edition's on
# macOS is (packaging/macos/ffmpeg.sh): H.264 and HEVC are encoded by
# VideoToolbox, and HTTPS goes through Secure Transport. Its libraries are
# static, linked into plaa, whose own source and build are public, so
# anyone can link plaa with another FFmpeg, as the license asks.
#
# The source is FFmpeg's own release, checked against its hash, unchanged,
# and stays beside the build as PREFIX/ffmpeg-VERSION.tar.xz.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
minimum=17.0

sdk=${1:?usage: ffmpeg.sh iphoneos|iphonesimulator PREFIX}
prefix=${2:?usage: ffmpeg.sh iphoneos|iphonesimulator PREFIX}
case $sdk in
    iphoneos) target=arm64-apple-ios$minimum ;;
    iphonesimulator) target=arm64-apple-ios$minimum-simulator ;;
    *) echo "ffmpeg.sh: no SDK called $sdk" >&2; exit 2 ;;
esac
mkdir -p "$prefix"
prefix=$(cd "$prefix" && pwd)
source="$prefix/ffmpeg-$version.tar.xz"
[ -f "$source" ] || curl -sSLf --retry 3 --retry-all-errors -o "$source" \
    "https://ffmpeg.org/releases/ffmpeg-$version.tar.xz"
echo "$sha256  $source" | shasum -a 256 -c - >/dev/null || {
    echo "ffmpeg.sh: $source is not FFmpeg $version's release" >&2
    rm -f "$source"
    exit 1
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xf "$source" -C "$work"
cd "$work/ffmpeg-$version"

# Only what is named goes in. The camera goes through AVFoundation in
# plaa itself, so FFmpeg's input for it stays out.
options=(
    --disable-autodetect
    --disable-debug
    --disable-doc
    --disable-programs
    --enable-static
    --disable-shared
    --enable-pic
    --enable-pthreads
    --enable-audiotoolbox
    --enable-bzlib
    --enable-iconv
    --enable-securetransport
    --enable-videotoolbox
    --enable-zlib
)
flags="-target $target -isysroot $(xcrun --sdk "$sdk" --show-sdk-path)"
./configure --prefix="$prefix" --enable-cross-compile --target-os=darwin --arch=arm64 \
    --cc="$(xcrun --sdk "$sdk" --find clang)" \
    --ar="$(xcrun --sdk "$sdk" --find ar)" \
    --ranlib="$(xcrun --sdk "$sdk" --find ranlib)" \
    --nm="$(xcrun --sdk "$sdk" --find nm)" \
    --strip="$(xcrun --sdk "$sdk" --find strip)" \
    --extra-cflags="$flags" --extra-ldflags="$flags" --extra-libs=-liconv \
    "${options[@]}" || { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$(sysctl -n hw.ncpu)"
make install

mkdir -p "$prefix/licenses"
cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

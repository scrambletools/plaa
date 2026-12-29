#!/bin/bash
# Builds the FFmpeg plaa carries on iOS, into PREFIX, on a Mac with Xcode:
#
#   packaging/ios/ffmpeg.sh iphoneos|iphonesimulator PREFIX
#
# It is under the LGPL, version 2.1 or later, as the App Store edition's on
# macOS is (packaging/macos/ffmpeg.sh): H.264 and HEVC are encoded by
# VideoToolbox, and HTTPS goes through Secure Transport. dav1d decodes the
# AV1 a device does not; it is built with meson and ninja. The libraries are
# static, linked into plaa, whose own source and build are public, so
# anyone can link plaa with another FFmpeg, as the license asks.
#
# The sources are the projects' own releases, checked against their hashes,
# unchanged, and stay beside the build.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
dav1d=1.6.0
dav1d_sha256=5df52713ac44bb3465aa423ff6000974a783ff09d6b0bff4099488ea30bdc061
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

# fetch FILE SHA256 URL: downloads FILE beside the build, if it is not there.
fetch() {
    [ -f "$prefix/$1" ] || curl -sSLf --retry 3 --retry-all-errors -o "$prefix/$1" "$3"
    echo "$2  $prefix/$1" | shasum -a 256 -c - >/dev/null || {
        echo "ffmpeg.sh: $1 is not the release" >&2
        rm -f "$prefix/$1"
        exit 1
    }
}
fetch "ffmpeg-$version.tar.xz" "$sha256" \
    "https://ffmpeg.org/releases/ffmpeg-$version.tar.xz"
fetch "dav1d-$dav1d.tar.bz2" "$dav1d_sha256" \
    "https://code.videolan.org/videolan/dav1d/-/archive/$dav1d/dav1d-$dav1d.tar.bz2"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xf "$prefix/ffmpeg-$version.tar.xz" -C "$work"
tar -xf "$prefix/dav1d-$dav1d.tar.bz2" -C "$work"
root=$(xcrun --sdk "$sdk" --show-sdk-path)
clang=$(xcrun --sdk "$sdk" --find clang)

cd "$work/dav1d-$dav1d"
cat >"$work/cross.txt" <<END
[binaries]
c = ['$clang', '-target', '$target', '-isysroot', '$root']
ar = '$(xcrun --sdk "$sdk" --find ar)'
strip = '$(xcrun --sdk "$sdk" --find strip)'
[host_machine]
system = 'darwin'
cpu_family = 'aarch64'
cpu = 'aarch64'
endian = 'little'
END
meson setup build --cross-file "$work/cross.txt" --prefix "$prefix" --libdir lib \
    --buildtype release --default-library static -Denable_tools=false \
    -Denable_tests=false
ninja -C build install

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
    --enable-libdav1d
    --enable-securetransport
    --enable-videotoolbox
    --enable-zlib
)
flags="-target $target -isysroot $root"
PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig" ./configure --prefix="$prefix" \
    --pkg-config=pkg-config --pkg-config-flags=--static \
    --enable-cross-compile --target-os=darwin --arch=arm64 \
    --cc="$clang" \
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
cp "$work/dav1d-$dav1d/COPYING" "$prefix/licenses/dav1d.txt"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

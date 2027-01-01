#!/bin/bash
# Builds the FFmpeg plaa carries on macOS, into PREFIX:
#
#   packaging/macos/ffmpeg.sh [--gpl] PREFIX
#
# The App Store's edition is under the LGPL, version 2.1 or later: its
# terms add to the GPL what it does not allow. --gpl adds x264, x265 and
# FFmpeg's own GPL filters, for the direct download.
#
# All encryption is macOS's: HTTPS goes through Secure Transport, with the
# certificates macOS trusts, and packaging/apple's patches have FFmpeg and
# SRT use CommonCrypto. The other libraries come from Homebrew:
#
#   brew install cmake dav1d fontconfig freetype harfbuzz lame libass \
#       libvpx opus pkgconf svt-av1 zimg (and x264 x265)
#
# The sources are the projects' own releases, checked against their
# hashes; PREFIX/licenses has the patches made to them.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433

srt=1.5.7
srt_sha256=017cd1e437ef2073a4dd10ddf7b55e86bc3d6ebac0393d13bd22f6a57055d32b

usage='usage: ffmpeg.sh [--gpl] PREFIX'
gpl=false
if [ "${1:-}" = --gpl ]; then gpl=true; shift; fi
prefix=${1:?$usage}
apple=$(cd "$(dirname "$0")/../apple" && pwd)
mkdir -p "$prefix/licenses"
prefix=$(cd "$prefix" && pwd)

fetch() {
    [ -f "$prefix/$1" ] || curl -sSLf --retry 3 --retry-all-errors -o "$prefix/$1" "$3"
    echo "$2  $prefix/$1" | shasum -a 256 -c - >/dev/null || {
        echo "ffmpeg.sh: $1 is not the release" >&2
        rm -f "$prefix/$1"
        exit 1
    }
}
fetch "ffmpeg-$version.tar.xz" "$sha256" "https://ffmpeg.org/releases/ffmpeg-$version.tar.xz"
fetch "srt-$srt.tar.gz" "$srt_sha256" "https://github.com/Haivision/srt/archive/refs/tags/v$srt.tar.gz"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xf "$prefix/ffmpeg-$version.tar.xz" -C "$work"
tar -xf "$prefix/srt-$srt.tar.gz" -C "$work"

cd "$work/srt-$srt"
patch -p1 <"$apple/srt.patch"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DCMAKE_POLICY_VERSION_MINIMUM=3.5 \
    -DCMAKE_INSTALL_PREFIX="$prefix" -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_INSTALL_NAME_DIR="$prefix/lib" \
    -DCMAKE_SHARED_LINKER_FLAGS=-Wl,-headerpad_max_install_names \
    -DENABLE_APPS=OFF -DENABLE_STATIC=OFF -DUSE_ENCLIB=commoncrypto
cmake --build build --parallel "$(sysctl -n hw.ncpu)"
cmake --install build
cp LICENSE "$prefix/licenses/srt.txt"
cp "$apple/srt.patch" "$prefix/licenses/"
echo "$srt" >"$prefix/srt-version.txt"

cd "$work/ffmpeg-$version"
patch -p1 <"$apple/ffmpeg.patch"

brew=$(brew --prefix)
# Only what is named goes in, not whatever the building Mac has.
options=(
    --disable-autodetect
    --disable-debug
    --disable-doc
    --disable-programs
    --disable-static
    --enable-shared
    --enable-pthreads
    --enable-audiotoolbox
    --enable-avfoundation
    --enable-bzlib
    --enable-coreimage
    --enable-iconv
    --enable-lzma
    --enable-securetransport
    --enable-videotoolbox
    --enable-zlib
    --enable-libdav1d
    --enable-libfontconfig
    --enable-libfreetype
    --enable-libharfbuzz
    --enable-libmp3lame
    --enable-libopus
    --enable-libsrt
    --enable-libsvtav1
    --enable-libvpx
    --enable-libxml2
    --enable-libzimg
    # Audible's old files, in a cipher macOS doesn't have.
    --disable-demuxer=aa
)
license=COPYING.LGPLv2.1
if $gpl; then
    options+=(--enable-gpl --enable-libx264 --enable-libx265)
    license=COPYING.GPLv2
fi
# lame has no pkg-config file, so its folders are named; configure finds
# iconv without its library, so that is named too; room is left for
# bundle.sh to write other library paths.
PKG_CONFIG_PATH="$prefix/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}" \
    ./configure --prefix="$prefix" --cc=clang "${options[@]}" \
    --extra-cflags="-I$brew/include" \
    --extra-libs=-liconv \
    --extra-ldflags="-L$brew/lib -Wl,-headerpad_max_install_names" ||
    { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$(sysctl -n hw.ncpu)"
make install

# What FFmpeg 9.1's own ciphers give.
clang -I"$prefix/include" "$apple/ciphers.c" -L"$prefix/lib" -lavutil -o "$work/ciphers"
[ "$("$work/ciphers")" = bc0bf49cfbb8b02d32019bba8261b350 ] || {
    echo "ffmpeg.sh: the ciphers differ from FFmpeg's own" >&2
    exit 1
}

cp "$license" LICENSE.md "$apple/ffmpeg.patch" "$prefix/licenses/"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

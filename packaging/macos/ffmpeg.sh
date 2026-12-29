#!/bin/bash
# Builds the FFmpeg the App Store edition of plaa carries, into PREFIX:
#
#   packaging/macos/ffmpeg.sh PREFIX
#
# Homebrew's FFmpeg is under the GPL, for x264 and x265 and FFmpeg's own
# GPL filters, and the App Store's terms add to the GPL what it does not
# allow. This one is under the LGPL, version 2.1 or later: H.264 and HEVC
# are encoded by VideoToolbox, macOS's own, and HTTPS goes through macOS's
# Secure Transport, with the certificates macOS trusts. The other
# libraries come from Homebrew:
#
#   brew install dav1d fontconfig freetype harfbuzz lame libass libvpx \
#       opus pkgconf srt svt-av1 zimg
#
# The source is FFmpeg's own release, checked against its hash, unchanged,
# and stays beside the build as PREFIX/ffmpeg-VERSION.tar.xz, to be given
# with the app as the license asks.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433

prefix=${1:?usage: ffmpeg.sh PREFIX}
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
)
# lame has no pkg-config file, so its folders are named; configure finds
# iconv without its library, so that is named too; room is left for
# bundle.sh to write other library paths.
./configure --prefix="$prefix" --cc=clang "${options[@]}" \
    --extra-cflags="-I$brew/include" \
    --extra-libs=-liconv \
    --extra-ldflags="-L$brew/lib -Wl,-headerpad_max_install_names" ||
    { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$(sysctl -n hw.ncpu)"
make install

mkdir -p "$prefix/licenses"
cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

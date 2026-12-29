#!/bin/bash
# Builds the FFmpeg plaa carries on Android, into PREFIX:
#
#   packaging/android/ffmpeg.sh arm64-v8a|x86_64 PREFIX
#
# It is under the LGPL, version 2.1 or later, as the App Store edition's on
# macOS is (packaging/macos/ffmpeg.sh), with the phone's own decoders and
# encoders through MediaCodec, and its libraries are shared. The source is
# FFmpeg's own release, checked against its hash, unchanged, and stays
# beside the build as PREFIX/ffmpeg-VERSION.tar.xz.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
usage="usage: ffmpeg.sh arm64-v8a|x86_64 PREFIX"
abi=${1:?$usage}
prefix=${2:?$usage}
. "$(dirname "$0")/ndk.sh"

mkdir -p "$prefix"
prefix=$(cd "$prefix" && pwd)
source="$prefix/ffmpeg-$version.tar.xz"
[ -f "$source" ] || curl -sSLf --retry 3 --retry-all-errors -o "$source" \
    "https://ffmpeg.org/releases/ffmpeg-$version.tar.xz"
echo "$sha256  $source" | sha256sum -c - >/dev/null || {
    echo "ffmpeg.sh: $source is not FFmpeg $version's release" >&2
    rm -f "$source"
    exit 1
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xf "$source" -C "$work"
cd "$work/ffmpeg-$version"

# Only what is named goes in. x86_64 is for emulators, and its assembly
# would need nasm.
options=(
    --disable-autodetect
    --disable-debug
    --disable-doc
    --disable-programs
    --disable-static
    --enable-shared
    --enable-jni
    --enable-mediacodec
    --enable-pthreads
    --enable-zlib
)
if [ "$arch" = x86_64 ]; then options+=(--disable-x86asm); fi
./configure --prefix="$prefix" --enable-cross-compile --target-os=android --arch="$arch" \
    --cc="$tools/$target$api-clang" --cxx="$tools/$target$api-clang++" \
    --ar="$tools/llvm-ar" --nm="$tools/llvm-nm" --ranlib="$tools/llvm-ranlib" \
    --strip="$tools/llvm-strip" --sysroot="$sysroot" \
    "${options[@]}" || { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$(nproc)"
make install

mkdir -p "$prefix/licenses"
cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

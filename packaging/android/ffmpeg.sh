#!/bin/bash
# Builds the FFmpeg plaa carries on Android, into PREFIX:
#
#   packaging/android/ffmpeg.sh arm64-v8a|x86_64 PREFIX
#
# It is under the LGPL, version 2.1 or later, as the App Store edition's on
# macOS is (packaging/macos/ffmpeg.sh), with the phone's own decoders and
# encoders through MediaCodec, and OpenSSL in it for https; its libraries are
# shared. The sources are FFmpeg's and OpenSSL's own releases, checked
# against their hashes, unchanged, and stay beside the build.
set -euo pipefail

version=9.1
sha256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
openssl=3.5.8
openssl_sha256=a8f84a39918ec6415ce765d9b429d313ba97b8143169c172e734b9514464f5b2
usage="usage: ffmpeg.sh arm64-v8a|x86_64 PREFIX"
abi=${1:?$usage}
prefix=${2:?$usage}
. "$(dirname "$0")/ndk.sh"

mkdir -p "$prefix"
prefix=$(cd "$prefix" && pwd)

# fetch FILE SHA256 URL: downloads FILE beside the build, if it is not there.
fetch() {
    [ -f "$prefix/$1" ] || curl -sSLf --retry 3 --retry-all-errors -o "$prefix/$1" "$3"
    echo "$2  $prefix/$1" | sha256sum -c - >/dev/null || {
        echo "ffmpeg.sh: $1 is not the release" >&2
        rm -f "$prefix/$1"
        exit 1
    }
}
fetch "ffmpeg-$version.tar.xz" "$sha256" \
    "https://ffmpeg.org/releases/ffmpeg-$version.tar.xz"
fetch "openssl-$openssl.tar.gz" "$openssl_sha256" \
    "https://github.com/openssl/openssl/releases/download/openssl-$openssl/openssl-$openssl.tar.gz"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xf "$prefix/ffmpeg-$version.tar.xz" -C "$work"
tar -xf "$prefix/openssl-$openssl.tar.gz" -C "$work"

cd "$work/openssl-$openssl"
case $abi in
    arm64-v8a) platform=android-arm64 ;;
    x86_64) platform=android-x86_64 ;;
esac
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" ./Configure "$platform" \
    "-D__ANDROID_API__=$api" --prefix="$work/openssl" --libdir=lib \
    no-shared no-tests no-apps no-docs no-engine no-legacy >/dev/null
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" make -s -j"$(nproc)" build_libs
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" make -s install_dev >/dev/null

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
    --enable-openssl
    --enable-pthreads
    --enable-zlib
)
if [ "$arch" = x86_64 ]; then options+=(--disable-x86asm); fi
PKG_CONFIG_LIBDIR="$work/openssl/lib/pkgconfig" ./configure --prefix="$prefix" \
    --pkg-config=pkg-config --pkg-config-flags=--static \
    --enable-cross-compile --target-os=android --arch="$arch" \
    --cc="$tools/$target$api-clang" --cxx="$tools/$target$api-clang++" \
    --ar="$tools/llvm-ar" --nm="$tools/llvm-nm" --ranlib="$tools/llvm-ranlib" \
    --strip="$tools/llvm-strip" --sysroot="$sysroot" \
    "${options[@]}" || { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$(nproc)"
make install

mkdir -p "$prefix/licenses"
cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/"
cp "$work/openssl-$openssl/LICENSE.txt" "$prefix/licenses/OpenSSL.txt"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo "$version" >"$prefix/version.txt"

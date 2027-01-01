#!/bin/bash
# An LGPL FFmpeg and libass, from unchanged, hash-checked sources.
set -euo pipefail

usage="usage: ffmpeg.sh arm64-v8a|x86_64 PREFIX"
abi=${1:?$usage}
prefix=${2:?$usage}
here=$(cd "$(dirname "$0")" && pwd)
. "$here/ndk.sh"

mkdir -p "$prefix"
prefix=$(cd "$prefix" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
deps="$work/deps"
jobs=$(nproc)
cxx=c++_shared
assembly=true
if [ "$arch" = x86_64 ]; then assembly=false; fi

openssl=3.5.8
openssl_sha256=a8f84a39918ec6415ce765d9b429d313ba97b8143169c172e734b9514464f5b2
archive="$prefix/openssl-$openssl.tar.gz"
[ -f "$archive" ] || curl -sSLf --retry 3 --retry-all-errors -o "$archive" \
    "https://github.com/openssl/openssl/releases/download/openssl-$openssl/openssl-$openssl.tar.gz"
echo "$openssl_sha256  $archive" | sha256sum -c - >/dev/null || {
    echo "ffmpeg.sh: $(basename "$archive") is not the release" >&2
    rm -f "$archive"
    exit 1
}
tar -xf "$archive" -C "$work"
cd "$work/openssl-$openssl"
case $abi in
    arm64-v8a) platform=android-arm64 ;;
    x86_64) platform=android-x86_64 ;;
esac
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" ./Configure "$platform" \
    "-D__ANDROID_API__=$api" --prefix="$deps" --libdir=lib \
    no-shared no-tests no-apps no-docs no-engine no-legacy >/dev/null
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" make -s -j"$jobs" build_libs
PATH="$tools:$PATH" ANDROID_NDK_ROOT="$ndk" make -s install_dev >/dev/null

cross="$work/cross.txt"
cat >"$cross" <<END
[binaries]
c = '$tools/$target$api-clang'
cpp = '$tools/$target$api-clang++'
ar = '$tools/llvm-ar'
strip = '$tools/llvm-strip'
pkg-config = 'pkg-config'
[host_machine]
system = 'android'
cpu_family = '$arch'
cpu = '$arch'
endian = 'little'
END
cmake=(
    "-DCMAKE_TOOLCHAIN_FILE=$ndk/build/cmake/android.toolchain.cmake"
    "-DANDROID_ABI=$abi" "-DANDROID_PLATFORM=android-$api" -DANDROID_STL=c++_shared
    "-DCMAKE_FIND_ROOT_PATH=$deps"
)
configure=(
    "--host=$target" "CC=$tools/$target$api-clang" "CXX=$tools/$target$api-clang++"
    "AR=$tools/llvm-ar" "RANLIB=$tools/llvm-ranlib"
)
srt_options=(-DUSE_ENCLIB=openssl-evp "-DOPENSSL_ROOT_DIR=$deps" -DOPENSSL_USE_STATIC_LIBS=ON)
. "$here/../mobile/libraries.sh"

meson_build libass --default-library shared -Dfontconfig=enabled "-Dasm=$([ $assembly = true ] && echo enabled || echo disabled)" \
    -Dlibunibreak=disabled -Dc_link_args=-Wl,--exclude-libs,ALL
mkdir -p "$prefix/lib"
"$tools/llvm-strip" -o "$prefix/lib/libass.so" "$deps/lib/libass.so"

cd "$work/ffmpeg"
options=(
    --disable-autodetect
    --disable-debug
    --disable-doc
    --disable-programs
    --disable-static
    --enable-shared
    --enable-jni
    --enable-libdav1d
    --enable-libfontconfig
    --enable-libfreetype
    --enable-libharfbuzz
    --enable-libmp3lame
    --enable-libopus
    --enable-libsrt
    --enable-libsvtav1
    --enable-libxml2
    --enable-libzimg
    --enable-mediacodec
    --enable-openssl
    --enable-pthreads
    --enable-zlib
)
if [ "$arch" = x86_64 ]; then options+=(--disable-x86asm); fi
./configure --prefix="$prefix" \
    --pkg-config=pkg-config --pkg-config-flags=--static \
    --enable-cross-compile --target-os=android --arch="$arch" \
    --cc="$tools/$target$api-clang" --cxx="$tools/$target$api-clang++" \
    --ar="$tools/llvm-ar" --nm="$tools/llvm-nm" --ranlib="$tools/llvm-ranlib" \
    --strip="$tools/llvm-strip" --sysroot="$sysroot" \
    --extra-cflags="-I$deps/include" --extra-ldflags="-L$deps/lib -Wl,--exclude-libs,ALL" \
    "${options[@]}" || { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$jobs"
make install

cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/"
cp "$work/openssl-$openssl/LICENSE.txt" "$prefix/licenses/OpenSSL.txt"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo 9.1 >"$prefix/version.txt"

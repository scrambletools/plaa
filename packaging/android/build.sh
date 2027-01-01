#!/bin/bash
# ANDROID_HOME is the SDK, ANDROID_NDK_HOME the NDK; PLAA_PRODUCTION=1 makes a release build.
set -euo pipefail

usage="usage: build.sh apk|aab FFMPEG ABI..."
kind=${1:?$usage}
ffmpegs=$(cd "${2:?$usage}" && pwd)
: "${3:?$usage}"
shift 2
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
main="$here/app/src/main"
built=${CARGO_TARGET_DIR:-$root/target}

rm -rf "$main/jniLibs" "$main/assets/licenses"
for abi in "$@"; do
    . "$here/ndk.sh"
    under=${target//-/_}
    upper=$(tr 'a-z-' 'A-Z_' <<<"$target")
    ffmpeg="$ffmpegs/$abi"
    env FFMPEG_DIR="$ffmpeg" \
        "CARGO_TARGET_${upper}_LINKER=$tools/$target$api-clang" \
        "CC_$under=$tools/$target$api-clang" \
        "CXX_$under=$tools/$target$api-clang++" \
        "AR_$under=$tools/llvm-ar" \
        "BINDGEN_EXTRA_CLANG_ARGS_$under=--target=$target$api --sysroot=$sysroot" \
        cargo build --release --locked --manifest-path "$root/Cargo.toml" --target "$target" \
        -p plaa --example plaa_android --features android
    mkdir -p "$main/jniLibs/$abi"
    cp "$built/$target/release/examples/libplaa_android.so" "$ffmpeg"/lib/*.so \
        "$main/jniLibs/$abi/"
    if "$tools/llvm-readelf" -d "$main/jniLibs/$abi/"*.so | grep 'libc++_shared' >/dev/null; then
        cp "$sysroot/usr/lib/$target/libc++_shared.so" "$main/jniLibs/$abi/"
    fi
done

licenses="$main/assets/licenses"
mkdir -p "$licenses/fonts" "$licenses/ffmpeg"
cp "$root/LICENSE" "$root/docs/THIRD-PARTY.md" "$root/docs/THIRD-PARTY-LICENSES.txt" "$licenses/"
cp "$root"/packaging/licenses/* "$licenses/fonts/"
cp "$ffmpegs/$1"/licenses/* "$ffmpegs/$1/options.txt" "$licenses/ffmpeg/"

cd "$here"
case $kind in
    apk) gradle --no-daemon --quiet assembleDebug; ls "$PWD"/app/build/outputs/apk/debug/*.apk ;;
    aab) gradle --no-daemon --quiet bundleRelease; ls "$PWD"/app/build/outputs/bundle/release/*.aab ;;
    *) echo "$usage" >&2; exit 2 ;;
esac

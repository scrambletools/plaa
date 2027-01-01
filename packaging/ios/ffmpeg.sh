#!/bin/bash
# ffmpeg.sh iphoneos|iphonesimulator PREFIX: a static FFmpeg under the LGPL.
set -euo pipefail

usage="usage: ffmpeg.sh iphoneos|iphonesimulator PREFIX"
sdk=${1:?$usage}
prefix=${2:?$usage}
minimum=17.0
here=$(cd "$(dirname "$0")" && pwd)
apple=$("$here/../apple/shared.sh")
case $sdk in
    iphoneos) target=arm64-apple-ios$minimum system=iPhoneOS ;;
    iphonesimulator) target=arm64-apple-ios$minimum-simulator system=iPhoneSimulator ;;
    *) echo "ffmpeg.sh: no SDK called $sdk" >&2; exit 2 ;;
esac
mkdir -p "$prefix"
prefix=$(cd "$prefix" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
deps=$prefix
jobs=$(sysctl -n hw.ncpu)
cxx=c++
assembly=true
root=$(xcrun --sdk "$sdk" --show-sdk-path)
tool() { xcrun --sdk "$sdk" --find "$1"; }
clang=$(tool clang)
flags="-target $target -isysroot $root"

cross="$work/cross.txt"
cat >"$cross" <<END
[binaries]
c = ['$clang', '-target', '$target', '-isysroot', '$root']
cpp = ['$(tool clang++)', '-target', '$target', '-isysroot', '$root']
objc = ['$clang', '-target', '$target', '-isysroot', '$root']
ar = '$(tool ar)'
strip = '$(tool strip)'
pkg-config = 'pkg-config'
[host_machine]
system = 'darwin'
subsystem = '$([ "$sdk" = iphoneos ] && echo ios || echo ios-simulator)'
cpu_family = 'aarch64'
cpu = 'aarch64'
endian = 'little'
END
cmake=(
    -DCMAKE_SYSTEM_NAME=iOS "-DCMAKE_OSX_SYSROOT=$sdk" -DCMAKE_OSX_ARCHITECTURES=arm64
    "-DCMAKE_OSX_DEPLOYMENT_TARGET=$minimum" -DCMAKE_MACOSX_BUNDLE=OFF "-DCMAKE_FIND_ROOT_PATH=$deps"
)
configure=(
    --host=aarch64-apple-darwin "CC=$clang $flags" "CXX=$(tool clang++) $flags"
    "AR=$(tool ar)" "RANLIB=$(tool ranlib)"
)
srt_options=(-DUSE_ENCLIB=commoncrypto)
patches() { (cd "$work/srt" && patch -p1 <"$apple/srt.patch"); }
. "$here/../mobile/libraries.sh"

meson_build libass --default-library shared -Dcoretext=enabled -Dfontconfig=disabled -Dasm=enabled \
    -Dlibunibreak=disabled "-Dc_link_args=-Wl,-headerpad_max_install_names"
# iOS loads libraries only from frameworks.
framework="$prefix/Frameworks/libass.framework"
rm -rf "$framework"
mkdir -p "$framework"
cp -L "$prefix/lib/libass.dylib" "$framework/libass"
rm "$prefix"/lib/libass*
install_name_tool -id @rpath/libass.framework/libass "$framework/libass"
strip -x "$framework/libass"
cat >"$framework/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>org.libass.libass</string>
    <key>CFBundleName</key><string>libass</string>
    <key>CFBundleExecutable</key><string>libass</string>
    <key>CFBundlePackageType</key><string>FMWK</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleShortVersionString</key><string>0.17.5</string>
    <key>CFBundleVersion</key><string>0.17.5</string>
    <key>CFBundleSupportedPlatforms</key><array><string>$system</string></array>
    <key>MinimumOSVersion</key><string>$minimum</string>
</dict>
</plist>
PLIST

cd "$work/ffmpeg"
patch -p1 <"$apple/ffmpeg.patch"

options=(
    --disable-demuxer=aa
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
    --enable-libfontconfig
    --enable-libfreetype
    --enable-libharfbuzz
    --enable-libmp3lame
    --enable-libopus
    --enable-libsrt
    --enable-libsvtav1
    --enable-libxml2
    --enable-libzimg
    --enable-securetransport
    --enable-videotoolbox
    --enable-zlib
)
./configure --prefix="$prefix" \
    --pkg-config=pkg-config --pkg-config-flags=--static \
    --enable-cross-compile --target-os=darwin --arch=arm64 \
    --cc="$clang" --ar="$(tool ar)" --ranlib="$(tool ranlib)" --nm="$(tool nm)" --strip="$(tool strip)" \
    --extra-cflags="$flags -I$prefix/include" --extra-ldflags="$flags -L$prefix/lib" --extra-libs=-liconv \
    "${options[@]}" || { tail -n 40 ffbuild/config.log >&2; exit 1; }
make -j"$jobs"
make install

cp COPYING.LGPLv2.1 LICENSE.md "$apple"/*.patch "$prefix/licenses/"
printf '%s\n' "${options[@]}" >"$prefix/options.txt"
echo 9.1 >"$prefix/version.txt"

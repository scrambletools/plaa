#!/bin/bash
# Builds plaa.app for iPhone and iPad, on a Mac with Xcode, linked with the
# FFmpeg that ffmpeg.sh put in the folder FFMPEG for the same SDK:
#
#   packaging/ios/bundle.sh iphoneos|iphonesimulator FFMPEG [--out DIR]
#
# The simulator's app is signed ad hoc, which is all it needs. A device's
# is not signed: it has to carry a provisioning profile.
#
# PLAA_BUILD is the build's number, the version unless given.
# PLAA_PRODUCTION=1 makes a release build, as in CI; without it the app is
# the development build, with a name and settings of its own.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
usage="usage: bundle.sh iphoneos|iphonesimulator FFMPEG [--out DIR]"
sdk=${1:?$usage}
ffmpeg=$(cd "${2:?$usage}" && pwd)
shift 2
out="$root/target/ios"
if [ "${1:-}" = --out ]; then out=$2; fi
minimum=17.0
case $sdk in
    iphoneos) target=aarch64-apple-ios; platform=iPhoneOS ;;
    iphonesimulator) target=aarch64-apple-ios-sim; platform=iPhoneSimulator ;;
    *) echo "bundle.sh: no SDK called $sdk" >&2; exit 2 ;;
esac

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
if [ -n "${PLAA_PRODUCTION:-}" ]; then
    name=plaa; id=run.plaa
else
    name=plaa-dev; id=run.plaa.dev
fi

path=$(xcrun --sdk "$sdk" --show-sdk-path)
export IPHONEOS_DEPLOYMENT_TARGET=$minimum FFMPEG_DIR="$ffmpeg"
# bindgen reads FFmpeg's headers with the SDK's.
export "BINDGEN_EXTRA_CLANG_ARGS_${target//-/_}=-isysroot $path"
# What FFmpeg's static libraries use of iOS, which nothing else names.
flags="-L$ffmpeg/lib"
for library in bz2 dav1d iconv z; do flags="$flags -l$library"; done
for framework in AudioToolbox CoreMedia CoreVideo Security VideoToolbox; do
    flags="$flags -framework $framework"
done
arguments=
for flag in $flags; do arguments="$arguments -C link-arg=$flag"; done
export "CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")_RUSTFLAGS=${arguments# }"
cargo build --release --locked -p plaa --bin plaa --manifest-path "$root/Cargo.toml" --target "$target"

app="$out/$sdk/$name.app"
rm -rf "$app"
mkdir -p "$app/licenses/fonts" "$app/licenses/ffmpeg"
cp "$root/target/$target/release/plaa" "$app/plaa"
cp "$root/LICENSE" "$root/docs/THIRD-PARTY.md" "$app/licenses/"
cp "$root"/packaging/licenses/* "$app/licenses/fonts/"
cp "$ffmpeg"/licenses/* "$ffmpeg/options.txt" "$app/licenses/ffmpeg/"

# The icon, which Xcode makes every size of from one, without the
# transparency the App Store refuses.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
icon="$work/Assets.xcassets/AppIcon.appiconset"
mkdir -p "$icon"
sips -s format jpeg -s formatOptions best "$root/data/icons/plaa-1024.png" --out "$work/icon.jpg" >/dev/null
sips -s format png "$work/icon.jpg" --out "$icon/icon.png" >/dev/null
echo '{"info":{"author":"xcode","version":1}}' >"$work/Assets.xcassets/Contents.json"
cat >"$icon/Contents.json" <<'JSON'
{
  "images": [{"filename": "icon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"}],
  "info": {"author": "xcode", "version": 1}
}
JSON
xcrun actool "$work/Assets.xcassets" --compile "$app" --platform "$sdk" \
    --minimum-deployment-target "$minimum" --target-device iphone --target-device ipad \
    --app-icon AppIcon --output-partial-info-plist "$work/icon.plist" >"$work/actool.log" ||
    { cat "$work/actool.log" >&2; exit 1; }

cp "$root/packaging/ios/PrivacyInfo.xcprivacy" "$app/"
cat >"$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$name</string>
    <key>CFBundleDisplayName</key><string>$name</string>
    <key>CFBundleIdentifier</key><string>$id</string>
    <key>CFBundleExecutable</key><string>plaa</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>${PLAA_BUILD:-$version}</string>
    <key>CFBundleSupportedPlatforms</key><array><string>$platform</string></array>
    <key>MinimumOSVersion</key><string>$minimum</string>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
    <key>UIRequiredDeviceCapabilities</key><array><string>arm64</string><string>metal</string></array>
    <key>UILaunchScreen</key><dict/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UISupportedInterfaceOrientations~ipad</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationPortraitUpsideDown</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UIBackgroundModes</key><array><string>audio</string></array>
    <key>UIFileSharingEnabled</key><true/>
    <key>LSSupportsOpeningDocumentsInPlace</key><true/>
    <key>NSMicrophoneUsageDescription</key><string>plaa records sound from the microphone when you ask it to record sound or the camera.</string>
    <key>NSCameraUsageDescription</key><string>plaa records the camera when you ask it to.</string>
    <key>NSLocalNetworkUsageDescription</key><string>plaa finds TVs and speakers to cast to, and plays streams on your network.</string>
    <key>NSHumanReadableCopyright</key><string>Copyright © 2026 Scramble Tools LLC</string>
    <key>UIApplicationSceneManifest</key>
    <dict>
        <key>UIApplicationSupportsMultipleScenes</key><false/>
        <key>UISceneConfigurations</key>
        <dict>
            <key>UIWindowSceneSessionRoleApplication</key>
            <array>
                <dict>
                    <key>UISceneConfigurationName</key><string>plaa</string>
                    <key>UISceneDelegateClassName</key><string>PlaaScene</string>
                </dict>
            </array>
        </dict>
    </dict>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key><string>Video</string>
            <key>CFBundleTypeRole</key><string>Viewer</string>
            <key>LSHandlerRank</key><string>Alternate</string>
            <key>LSItemContentTypes</key>
            <array>
                <string>public.movie</string>
                <string>org.matroska.mkv</string>
            </array>
        </dict>
        <dict>
            <key>CFBundleTypeName</key><string>Audio</string>
            <key>CFBundleTypeRole</key><string>Viewer</string>
            <key>LSHandlerRank</key><string>Alternate</string>
            <key>LSItemContentTypes</key>
            <array>
                <string>public.audio</string>
                <string>org.matroska.mka</string>
            </array>
        </dict>
        <dict>
            <key>CFBundleTypeName</key><string>Playlist</string>
            <key>CFBundleTypeRole</key><string>Viewer</string>
            <key>LSHandlerRank</key><string>Alternate</string>
            <key>LSItemContentTypes</key>
            <array>
                <string>public.m3u-playlist</string>
            </array>
        </dict>
    </array>
    <key>UTImportedTypeDeclarations</key>
    <array>
        <dict>
            <key>UTTypeIdentifier</key><string>org.matroska.mkv</string>
            <key>UTTypeDescription</key><string>Matroska video</string>
            <key>UTTypeConformsTo</key><array><string>public.movie</string></array>
            <key>UTTypeTagSpecification</key>
            <dict>
                <key>public.filename-extension</key><array><string>mkv</string><string>mk3d</string></array>
                <key>public.mime-type</key><array><string>video/x-matroska</string></array>
            </dict>
        </dict>
        <dict>
            <key>UTTypeIdentifier</key><string>org.matroska.mka</string>
            <key>UTTypeDescription</key><string>Matroska audio</string>
            <key>UTTypeConformsTo</key><array><string>public.audio</string></array>
            <key>UTTypeTagSpecification</key>
            <dict>
                <key>public.filename-extension</key><array><string>mka</string></array>
                <key>public.mime-type</key><array><string>audio/x-matroska</string></array>
            </dict>
        </dict>
    </array>
</dict>
</plist>
PLIST
/usr/libexec/PlistBuddy -c "Merge $work/icon.plist" "$app/Info.plist"
# What Xcode writes about how an app was built, which the App Store reads.
info() { plutil -replace "$1" -string "$2" "$app/Info.plist"; }
info DTPlatformName "$sdk"
info DTSDKName "$sdk$(xcrun --sdk "$sdk" --show-sdk-version)"
info DTPlatformVersion "$(xcrun --sdk "$sdk" --show-sdk-version)"
info DTSDKBuild "$(xcrun --sdk "$sdk" --show-sdk-build-version)"
info DTPlatformBuild "$(xcrun --sdk "$sdk" --show-sdk-build-version)"
info DTXcodeBuild "$(xcodebuild -version | awk '/^Build version/ {print $3}')"
info DTXcode "$(xcodebuild -version | awk '/^Xcode/ {split($2, v, "."); printf "%02d%d%d", v[1], v[2], v[3]}')"
plutil -convert binary1 "$app/Info.plist"

if [ "$sdk" = iphonesimulator ]; then
    codesign --force --sign - "$app"
fi
echo "$app"

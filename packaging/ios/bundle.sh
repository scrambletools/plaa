#!/bin/bash
# bundle.sh iphoneos|iphonesimulator FFMPEG [--out DIR]: plaa.app, a device's unsigned.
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
export "BINDGEN_EXTRA_CLANG_ARGS_${target//-/_}=-isysroot $path"
flags="-L$ffmpeg/lib"
for library in SvtAv1Enc bz2 c++ dav1d expat fontconfig freetype harfbuzz iconv mp3lame opus srt xml2 z zimg; do flags="$flags -l$library"; done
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
cp "$root/LICENSE" "$root/docs/THIRD-PARTY.md" "$root/docs/THIRD-PARTY-LICENSES.txt" "$app/licenses/"
cp "$root"/packaging/licenses/* "$app/licenses/fonts/"
cp "$root"/packaging/ios/OFL-*.txt "$app/licenses/fonts/"
cp "$ffmpeg"/licenses/* "$ffmpeg/options.txt" "$app/licenses/ffmpeg/"

# iOS has Chinese and emoji only in font formats plaa's text library can't draw.
fonts="$root/target/fonts"
mkdir -p "$app/fonts" "$fonts"
while read -r sum address; do
    font=$(basename "$address")
    [ -f "$fonts/$font" ] || curl -sSLf --retry 3 --retry-all-errors -o "$fonts/$font" \
        "https://raw.githubusercontent.com/$address"
    echo "$sum  $fonts/$font" | shasum -a 256 -c - >/dev/null || {
        echo "bundle.sh: $font is not the release" >&2
        rm -f "$fonts/$font"
        exit 1
    }
    cp "$fonts/$font" "$app/fonts/"
done <<END
faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9 notofonts/noto-cjk/Sans2.004/Sans/SubsetOTF/SC/NotoSansSC-Regular.otf
5bab0cb3c1cf89dde07c4a95a4054b195afbcfe784d69d75c340780712237537 notofonts/noto-cjk/Sans2.004/Sans/SubsetOTF/TC/NotoSansTC-Regular.otf
15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44 googlefonts/noto-emoji/v2026-09-24-unicode18_0/2D/fonts/NotoColorEmoji.ttf
END

# The App Store refuses an icon with transparency.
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
    <key>NSLocalNetworkUsageDescription</key><string>plaa plays streams on your network, and plays on its TVs and speakers.</string>
    <key>NSBonjourServices</key><array><string>_googlecast._tcp</string></array>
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
cp -R "$ffmpeg/Frameworks" "$app/"
"$root/packaging/apple/check-encryption.sh" "$app"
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
    codesign --force --sign - "$app"/Frameworks/*.framework
    codesign --force --sign - "$app"
fi
echo "$app"

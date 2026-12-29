#!/bin/bash
# Signs plaa's iOS app for the App Store and uploads it to App Store Connect,
# where it can go to testers in TestFlight. Nothing goes to review:
#
#   packaging/ios/app-store-upload.sh APP OUT
#
# APP is bundle.sh iphoneos's plaa.app, unsigned. Xcode signs it with the
# team's cloud-managed distribution certificate, making the provisioning
# profile where there is none, through the App Store Connect API key:
# API_KEY, its .p8 file in Base64, API_KEY_ID and API_ISSUER. APP_IDENTITY,
# the Developer ID identity, names the team. The signed app goes to OUT.
set -euo pipefail

source=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
team=$(sed -n 's/.*(\([A-Z0-9]*\))$/\1/p' <<<"${APP_IDENTITY:?}")
[ -n "$team" ] || { echo "APP_IDENTITY names no team" >&2; exit 1; }

work=$(mktemp -d)
keys="$HOME/.appstoreconnect/private_keys"
key="$keys/AuthKey_${API_KEY_ID:?}.p8"
trap 'rm -rf "$work" "$key"' EXIT
mkdir -p "$keys"
(umask 077 && printf '%s' "${API_KEY:?}" | base64 --decode >"$key")

# The app, in an archive as Xcode makes them.
archive="$work/plaa.xcarchive"
mkdir -p "$archive/Products/Applications"
app="$archive/Products/Applications/plaa.app"
ditto "$source" "$app"
# GitHub's artifacts keep no modes.
chmod +x "$app/plaa"
codesign --force --sign - "$app"
info() { plutil -extract "$1" raw "$app/Info.plist"; }
version=$(info CFBundleShortVersionString)
build=$(info CFBundleVersion)
cat >"$archive/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>ApplicationProperties</key>
    <dict>
        <key>ApplicationPath</key><string>Applications/plaa.app</string>
        <key>Architectures</key><array><string>arm64</string></array>
        <key>CFBundleIdentifier</key><string>$(info CFBundleIdentifier)</string>
        <key>CFBundleShortVersionString</key><string>$version</string>
        <key>CFBundleVersion</key><string>$build</string>
        <key>SigningIdentity</key><string>-</string>
        <key>Team</key><string>$team</string>
    </dict>
    <key>ArchiveVersion</key><integer>2</integer>
    <key>CreationDate</key><date>$(date -u +%Y-%m-%dT%H:%M:%SZ)</date>
    <key>Name</key><string>plaa</string>
    <key>SchemeName</key><string>plaa</string>
</dict>
</plist>
PLIST
cat >"$work/options.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>method</key><string>app-store-connect</string>
    <key>destination</key><string>export</string>
    <key>signingStyle</key><string>automatic</string>
    <key>teamID</key><string>$team</string>
    <key>manageAppVersionAndBuildNumber</key><false/>
</dict>
</plist>
PLIST
xcodebuild -exportArchive -archivePath "$archive" -exportPath "$work/signed" \
    -exportOptionsPlist "$work/options.plist" -allowProvisioningUpdates \
    -authenticationKeyPath "$key" -authenticationKeyID "$API_KEY_ID" \
    -authenticationKeyIssuerID "${API_ISSUER:?}"

signed="$out/plaa-$version-$build.ipa"
cp "$work"/signed/*.ipa "$signed"
ditto -x -k "$signed" "$work/check"
checked=$(find "$work/check/Payload" -maxdepth 1 -name '*.app')
codesign --verify --strict --deep "$checked"
codesign -dvv --entitlements - "$checked" 2>&1

for step in --validate-app --upload-app; do
    xcrun altool "$step" -f "$signed" -t ios --apiKey "$API_KEY_ID" --apiIssuer "$API_ISSUER"
done
echo "plaa $version, build $build, is in App Store Connect"

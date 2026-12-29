#!/bin/bash
# Signs the App Store edition for the store and uploads it to App Store
# Connect, without sending it to review:
#
#   packaging/macos/app-store-upload.sh PACKAGE OUT
#
# PACKAGE is bundle.sh --app-store's, signed ad hoc. Xcode signs it anew
# with the team's cloud-managed distribution certificates, making the
# provisioning profile where there is none, through the App Store Connect
# API key: API_KEY, its .p8 file, as it is or in Base64, API_KEY_ID and
# API_ISSUER. Apple lets only a key with the Admin role sign so.
# APP_IDENTITY, the Developer ID identity, names the team. The signed
# package goes to OUT.
set -euo pipefail

package=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
mkdir -p "$2"
out=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
team=$(sed -n 's/.*(\([A-Z0-9]*\))$/\1/p' <<<"${APP_IDENTITY:?}")
[ -n "$team" ] || { echo "APP_IDENTITY names no team" >&2; exit 1; }

work=$(mktemp -d)
keys="$HOME/.appstoreconnect/private_keys"
key="$keys/AuthKey_${API_KEY_ID:?}.p8"
trap 'rm -rf "$work" "$key"' EXIT
mkdir -p "$keys"
case ${API_KEY:?} in
    *BEGIN*) (umask 077 && printf '%s\n' "$API_KEY" >"$key") ;;
    *) (umask 077 && printf '%s' "$API_KEY" | base64 --decode >"$key") ;;
esac

# The app, in an archive as Xcode makes them.
pkgutil --expand-full "$package" "$work/package"
archive="$work/plaa.xcarchive"
mkdir -p "$archive/Products/Applications"
app="$archive/Products/Applications/plaa.app"
ditto "$(find "$work/package" -type d -name plaa.app | head -1)" "$app"
# Signed anew without what only a build signed ad hoc needs, as Xcode
# keeps the entitlements it finds.
codesign --force --options runtime --sign - --entitlements "$here/app-store.entitlements" "$app"
info() { plutil -extract "$1" raw "$app/Contents/Info.plist"; }
version=$(info CFBundleShortVersionString)
build=$(info CFBundleVersion)
architectures=$(lipo -archs "$app/Contents/MacOS/plaa" | xargs -n 1 printf '<string>%s</string>')
cat >"$archive/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>ApplicationProperties</key>
    <dict>
        <key>ApplicationPath</key><string>Applications/plaa.app</string>
        <key>Architectures</key><array>$architectures</array>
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

signed="$out/plaa-$version-$build-app-store.pkg"
cp "$work"/signed/*.pkg "$signed"
pkgutil --check-signature "$signed"
pkgutil --expand-full "$signed" "$work/check"
checked=$(find "$work/check" -type d -name plaa.app | head -1)
codesign --verify --strict --deep "$checked"
codesign -dvv --entitlements - "$checked" 2>&1
codesign -d --entitlements - --xml "$checked" 2>/dev/null | grep -q com.apple.security.app-sandbox || {
    echo "the signed app has no sandbox" >&2
    exit 1
}

for step in --validate-app --upload-app; do
    xcrun altool "$step" -f "$signed" -t macos --apiKey "$API_KEY_ID" --apiIssuer "$API_ISSUER"
done
echo "plaa $version, build $build, is in App Store Connect"

#!/bin/bash
# Signs bundle.sh's iphoneos app for the App Store: app-store-sign.sh APP OUT, with APP_STORE_P12, APP_STORE_P12_PASSWORD, APP_STORE_PROFILE_IOS and PLAA_BUILD set.
set -euo pipefail

source=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)

umask 077
work=$(mktemp -d)
keychain="$work/signing.keychain-db"
searched=()
while read -r one; do searched+=("$one"); done < <(security list-keychains -d user | sed 's/^ *"//; s/"$//')
finish() {
    security list-keychains -d user -s "${searched[@]}"
    security delete-keychain "$keychain" 2>/dev/null || true
    rm -rf "$work"
}
trap finish EXIT

password=$(openssl rand -hex 24)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 7200 "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf '%s' "${APP_STORE_P12:?}" | base64 --decode >"$work/identity.p12"
security import "$work/identity.p12" -k "$keychain" -f pkcs12 -P "${APP_STORE_P12_PASSWORD:?}" -T /usr/bin/codesign
rm "$work/identity.p12"
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" "${searched[@]}"

identity=$(security find-identity -v "$keychain" | awk '/"Apple Distribution:/ { print $2; exit }')
[ -n "$identity" ] || { echo "APP_STORE_P12 holds no valid Apple Distribution certificate" >&2; exit 1; }

app="$work/Payload/plaa.app"
mkdir -p "$work/Payload"
ditto "$source" "$app"
info() { plutil -extract "$1" raw "$app/Info.plist"; }
plutil -replace CFBundleVersion -string "${PLAA_BUILD:?}" "$app/Info.plist"
# Apple offers a build with TFInternalTestingOnly to internal testers only, never to the App Store.
if [ "${GITHUB_REF_TYPE:-}" != tag ]; then
    "$(dirname "$0")/../apple/check-encryption.sh" "$app"
    plutil -replace TFInternalTestingOnly -bool true "$app/Info.plist"
    plutil -replace ITSAppUsesNonExemptEncryption -bool false "$app/Info.plist"
fi

profile="$app/embedded.mobileprovision"
printf '%s' "${APP_STORE_PROFILE_IOS:?}" | base64 --decode >"$profile"
security cms -D -i "$profile" -o "$work/profile.plist"
allowed() { /usr/libexec/PlistBuddy -c "Print :$1" "$work/profile.plist" 2>/dev/null; }
team=$(allowed Entitlements:com.apple.developer.team-identifier)
id="$team.$(info CFBundleIdentifier)"
[ "$(allowed Entitlements:application-identifier)" = "$id" ] || { echo "APP_STORE_PROFILE_IOS is not for $id" >&2; exit 1; }
if allowed ProvisionedDevices >/dev/null || [ "$(allowed Entitlements:get-task-allow)" != false ]; then
    echo "APP_STORE_PROFILE_IOS is not an App Store profile" >&2
    exit 1
fi

entitlements="$work/plaa.entitlements"
/usr/libexec/PlistBuddy -c "Add :application-identifier string $id" \
    -c "Add :com.apple.developer.team-identifier string $team" \
    -c "Add :beta-reports-active bool true" \
    -c "Add :get-task-allow bool false" "$entitlements" >/dev/null

chmod -R u+rwX,go+rX "$app"
# GitHub's artifacts keep no modes.
chmod 755 "$app/plaa" "$app"/Frameworks/*.framework/libass
xattr -cr "$app"
codesign --force --keychain "$keychain" --sign "$identity" "$app"/Frameworks/*.framework
codesign --force --keychain "$keychain" --sign "$identity" --entitlements "$entitlements" "$app"

signed="$out/plaa-$(info CFBundleShortVersionString)-$(info CFBundleVersion).ipa"
rm -f "$signed"
(cd "$work" && zip -qry "$signed" Payload)

ditto -x -k "$signed" "$work/check"
codesign --verify --strict --deep "$work/check/Payload/plaa.app"
codesign -dvv "$work/check/Payload/plaa.app"
chmod 644 "$signed"
echo "$signed"

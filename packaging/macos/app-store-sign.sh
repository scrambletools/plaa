#!/bin/bash
# Signs bundle.sh --app-store's package for the App Store: app-store-sign.sh PACKAGE OUT, with APP_STORE_P12, APP_STORE_P12_PASSWORD, APP_STORE_PROFILE and PLAA_BUILD set.
set -euo pipefail

package=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
mkdir -p "$2"
out=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)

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
security import "$work/identity.p12" -k "$keychain" -f pkcs12 -P "${APP_STORE_P12_PASSWORD:?}" \
    -T /usr/bin/codesign -T /usr/bin/productbuild
rm "$work/identity.p12"
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" "${searched[@]}"

security find-identity -v "$keychain" >"$work/identities"
identity() { awk -v name="$1" 'index($0, "\"" name ":") { print $2; exit }' "$work/identities"; }
application=$(identity "Apple Distribution")
installer=$(identity "3rd Party Mac Developer Installer")
[ -n "$application" ] || { echo "APP_STORE_P12 holds no valid Apple Distribution certificate" >&2; exit 1; }
[ -n "$installer" ] || { echo "APP_STORE_P12 holds no valid Mac Installer Distribution certificate" >&2; exit 1; }

pkgutil --expand-full "$package" "$work/package"
app="$work/plaa.app"
ditto "$(find "$work/package" -type d -name plaa.app | head -1)" "$app"
info() { plutil -extract "$1" raw "$app/Contents/Info.plist"; }
plutil -replace CFBundleVersion -string "${PLAA_BUILD:?}" "$app/Contents/Info.plist"
# Apple offers a build with TFInternalTestingOnly to internal testers only, never to the App Store.
if [ "${GITHUB_REF_TYPE:-}" != tag ]; then
    "$(dirname "$0")/../apple/check-encryption.sh" "$app"
    plutil -replace TFInternalTestingOnly -bool true "$app/Contents/Info.plist"
    plutil -replace ITSAppUsesNonExemptEncryption -bool false "$app/Contents/Info.plist"
fi

profile="$app/Contents/embedded.provisionprofile"
printf '%s' "${APP_STORE_PROFILE:?}" | base64 --decode >"$profile"
security cms -D -i "$profile" -o "$work/profile.plist"
allowed() { /usr/libexec/PlistBuddy -c "Print :Entitlements:$1" "$work/profile.plist"; }
team=$(allowed com.apple.developer.team-identifier)
id="$team.$(info CFBundleIdentifier)"
[ "$(allowed com.apple.application-identifier)" = "$id" ] || { echo "APP_STORE_PROFILE is not for $id" >&2; exit 1; }

entitlements="$work/plaa.entitlements"
cp "$here/app-store.entitlements" "$entitlements"
/usr/libexec/PlistBuddy -c "Add :com.apple.application-identifier string $id" \
    -c "Add :com.apple.developer.team-identifier string $team" "$entitlements"

chmod -R u+rwX,go+rX "$app"
xattr -cr "$app"
sign=(--force --options runtime --timestamp --keychain "$keychain" --sign "$application")
for library in "$app"/Contents/Frameworks/*.dylib; do
    codesign "${sign[@]}" "$library"
done
codesign "${sign[@]}" --entitlements "$entitlements" "$app"

signed="$out/plaa-$(info CFBundleShortVersionString)-$(info CFBundleVersion)-app-store.pkg"
productbuild --component "$app" /Applications --sign "$installer" --keychain "$keychain" "$signed"

pkgutil --check-signature "$signed"
pkgutil --expand-full "$signed" "$work/check"
checked=$(find "$work/check" -type d -name plaa.app | head -1)
codesign --verify --strict --deep "$checked"
codesign -d --entitlements - --xml "$checked" 2>/dev/null >"$work/signed.plist"
[ "$(/usr/libexec/PlistBuddy -c 'Print :com.apple.security.app-sandbox' "$work/signed.plist")" = true ] || {
    echo "the signed app has no sandbox" >&2
    exit 1
}
echo "TFInternalTestingOnly $(plutil -extract TFInternalTestingOnly raw "$checked/Contents/Info.plist" 2>/dev/null || echo unset)"
chmod 644 "$signed"
echo "$signed"

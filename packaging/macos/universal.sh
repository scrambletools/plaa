#!/bin/bash
# Joins the App Store edition's packages for Apple Silicon and for Intel,
# which bundle.sh --app-store made of the same commit, into one package
# whose app runs on both, as the App Store takes one app for every Mac:
#
#   packaging/macos/universal.sh ARM64_PACKAGE X86_64_PACKAGE OUT
#
# OUT gets the package, named as bundle.sh names it. Joining breaks the
# signatures, so all of it is signed ad hoc again, with the entitlements
# the app had. Each half must carry the same libraries: one that only one
# of them has, as when Homebrew moved on between the two builds, stops it.
set -euo pipefail

usage='usage: universal.sh ARM64_PACKAGE X86_64_PACKAGE OUT'
arm_package=${1:?$usage}
intel_package=${2:?$usage}
out=${3:?$usage}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "universal.sh: $*" >&2; exit 1; }

# unpack PACKAGE ARCH: the app in it, which must be for ARCH.
unpack() {
    pkgutil --expand-full "$1" "$work/$2"
    local app
    app=$(find "$work/$2" -type d -name 'plaa*.app' | head -1)
    [ -n "$app" ] || fail "$1 has no app"
    [ "$(lipo -archs "$app/Contents/MacOS/plaa")" = "$2" ] || fail "$1 is not for $2"
    echo "$app"
}
arm=$(unpack "$arm_package" arm64)
intel=$(unpack "$intel_package" x86_64)

info() { plutil -extract "$2" raw "$1/Contents/Info.plist"; }
for key in CFBundleIdentifier CFBundleShortVersionString CFBundleVersion; do
    [ "$(info "$arm" $key)" = "$(info "$intel" $key)" ] || fail "the two packages differ in $key"
done
libraries() { (cd "$1/Contents/Frameworks" && find . -type f | sort); }
diff <(libraries "$arm") <(libraries "$intel") >&2 || fail "the two apps carry different libraries, above"

mkdir -p "$out"
app="$work/$(basename "$arm")"
ditto "$arm" "$app"
while read -r file; do
    lipo -create "$arm/$file" "$intel/$file" -output "$app/$file"
    lipo "$app/$file" -verify_arch arm64 x86_64 || fail "$file is not for both"
done < <(echo Contents/MacOS/plaa; cd "$arm" && find Contents/Frameworks -type f)

# The newer of the macOS versions the two need.
minimum=$(printf '%s\n' "$(info "$arm" LSMinimumSystemVersion)" "$(info "$intel" LSMinimumSystemVersion)" |
    sort -t. -k1,1n -k2,2n | tail -1)
plutil -replace LSMinimumSystemVersion -string "$minimum" "$app/Contents/Info.plist"

# The Intel half's libraries can be of other versions, with licenses of
# their own.
licenses=Contents/Resources/licenses
diff -q "$arm/$licenses/libraries.txt" "$intel/$licenses/libraries.txt" >/dev/null ||
    cp "$intel/$licenses/libraries.txt" "$app/$licenses/libraries-intel.txt"
(cd "$intel/$licenses" && find . -type f) | while read -r file; do
    [ -e "$app/$licenses/$file" ] && continue
    mkdir -p "$(dirname "$app/$licenses/$file")"
    cp "$intel/$licenses/$file" "$app/$licenses/$file"
done

codesign -d --entitlements - --xml "$arm" 2>/dev/null >"$work/plaa.entitlements"
plutil -lint "$work/plaa.entitlements" >/dev/null
xattr -cr "$app"
for library in "$app"/Contents/Frameworks/*.dylib; do
    codesign --force --options runtime --sign - "$library"
done
codesign --force --options runtime --sign - --entitlements "$work/plaa.entitlements" "$app"
codesign --verify --strict --deep "$app"
"$app/Contents/MacOS/plaa" --version

package="$out/$(basename "$arm_package")"
rm -f "$package"
productbuild --component "$app" /Applications "$package" >/dev/null
echo "$package, for macOS $minimum and later, on $(lipo -archs "$app/Contents/MacOS/plaa")"

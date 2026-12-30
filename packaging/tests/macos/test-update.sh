#!/bin/bash
# Updates plaa on this Mac with its own button and Apple's Installer, for a CI runner only, as it opens up the Mac's security:
#
#   packaging/tests/macos/test-update.sh OLD_PACKAGE NEW_VERSION [DRAFT_DIR]
#
# DRAFT_DIR, a release's files, is served in github.com's place; PLAA_TEST_KEEP, a folder, gets pictures and logs.
set -euo pipefail

[ "${GITHUB_ACTIONS:-}" = true ] || { echo "only for GitHub's Macs" >&2; exit 1; }
old=${1:?usage: test-update.sh OLD_PACKAGE NEW_VERSION [DRAFT_DIR]}
new=${2:?usage: test-update.sh OLD_PACKAGE NEW_VERSION [DRAFT_DIR]}
draft=${3:-}
here=$(cd "$(dirname "$0")" && pwd)
app=/Applications/plaa.app
keep=${PLAA_TEST_KEEP:-$(mktemp -d)}/to-$new
updates=$(getconf DARWIN_USER_TEMP_DIR)/plaa-update
helper_log=$updates/helper.log
work=$(mktemp -d)
mkdir -p "$keep"
server=

section() { printf '\n== %s\n' "$*"; }
picture() { screencapture -x "$keep/$1.png" || true; }
fail() {
    picture failed
    for name in plaa Installer SecurityAgent; do
        echo "$name shows:"
        "$work/screen" read "$name" | sed 's/^/  /' || true
    done
    [ ! -f "$helper_log" ] || { cp "$helper_log" "$keep/"; cat "$helper_log"; }
    sips -s format jpeg -s formatOptions 40 -Z 1000 "$keep/failed.png" --out "$work/failed.jpg" >/dev/null 2>&1 &&
        { echo "the screen, as a base64 JPEG:"; base64 -i "$work/failed.jpg"; }
    printf 'FAIL: %s\n' "$*" >&2
    exit 1
}
report() { echo "$*" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"; }
until_true() {
    local tries=$1
    shift
    for _ in $(seq "$tries"); do
        "$@" && return 0
        sleep 1
    done
    return 1
}
version() { plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist" 2>/dev/null; }
quit_plaa() {
    pkill -x plaa || true
    until_true 15 not_running || fail "plaa did not quit"
}
not_running() { ! pgrep -x plaa >/dev/null; }
shows() { "$work/screen" find plaa "$1"; }
relaunched() { grep -q '^relaunch:' "$helper_log" 2>/dev/null; }
cleanup() {
    [ -z "$server" ] || sudo kill "$server" || true
    [ ! -f "$work/hosts" ] || sudo cp "$work/hosts" /etc/hosts
    [ ! -f "$work/ca.crt" ] || sudo security remove-trusted-cert -d "$work/ca.crt" || true
}
trap cleanup EXIT

section "macOS $(sw_vers -productVersion), $(uname -m): $(basename "$old") to $new"
xcrun swiftc -O -o "$work/screen" "$here/screen.swift"
for right in system.install.software system.install.apple-software system.install.root.user system.install.root.admin; do
    sudo security authorizationdb write "$right" allow 2>/dev/null || true
done
sudo installer -pkg "$old" -target /
before=$(version)
[ "$before" != "$new" ] || fail "$(basename "$old") is already $new"

if [ -n "$draft" ]; then
    section "The draft's files, in github.com's place"
    openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=plaa update test" \
        -keyout "$work/ca.key" -out "$work/ca.crt" 2>/dev/null
    openssl req -newkey rsa:2048 -nodes -subj "/CN=github.com" \
        -keyout "$work/server.key" -out "$work/server.csr" 2>/dev/null
    printf 'subjectAltName=DNS:github.com\nextendedKeyUsage=serverAuth\n' >"$work/extensions"
    openssl x509 -req -days 2 -in "$work/server.csr" -CA "$work/ca.crt" -CAkey "$work/ca.key" \
        -CAcreateserial -extfile "$work/extensions" -out "$work/server.crt" 2>/dev/null
    sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain "$work/ca.crt"
    cp /etc/hosts "$work/hosts"
    echo "127.0.0.1 github.com" | sudo tee -a /etc/hosts >/dev/null
    sudo dscacheutil -flushcache
    sudo python3 "$here/serve-release.py" "$draft" "$work/server.crt" "$work/server.key" &
    server=$!
    until_true 20 curl -fsS -o /dev/null https://github.com/scrambletools/plaa/releases/latest/download/update.json ||
        fail "the draft's files are not served"
fi

section "The update, started in plaa's settings"
rm -f "$helper_log"
open "$app"
until_true 60 "$work/screen" windows plaa || fail "plaa's window did not open"
sleep 5
picture 1-opened
if [ -z "$("$work/screen" read plaa)" ]; then
    echo "Vision reads nothing in plaa's window, so Tesseract does"
    brew install --quiet tesseract >/dev/null
    export PLAA_TESSERACT=1
fi
"$work/screen" read plaa
open "$app"
sleep 2
"$work/screen" settings
sleep 3
# From 0.9.0 on the tabs are icons, so General's is found from the heading.
"$work/screen" press plaa General || "$work/screen" beside plaa Settings 0.643 54 ||
    fail "plaa's settings did not open"
sleep 2
for _ in $(seq 20); do
    shows "Check for Updates" && break
    "$work/screen" scroll plaa 5
    sleep 1
done
"$work/screen" click plaa "Check for Updates" || fail "no Check for Updates in plaa's settings"
until_true 60 shows "is available" || fail "plaa did not offer $new"
picture 2-offered
"$work/screen" click plaa "Update and Restart" || fail "no Update and Restart in plaa's settings"
until_true 300 "$work/screen" windows Installer || fail "plaa did not open its package in Apple's Installer"
report "- plaa $before found $new, checked its signature and notarization, and opened it in Apple's Installer."
picture 3-installer

section "Apple's Installer"
clicked=0
for _ in $(seq 90); do
    relaunched && break
    for button in Agree Continue Install Close Keep; do
        "$work/screen" press Installer "$button" && clicked=$((clicked + 1)) && break
    done
    if [ "$("$work/screen" windows SecurityAgent | wc -l)" -gt 0 ]; then
        echo "macOS asks for a password"
        picture 4-password
        break
    fi
    sleep 2
done
picture 5-installed

if relaunched && [ "$(version)" = "$new" ]; then
    until_true 60 "$work/screen" windows plaa || fail "plaa $new did not open again by itself"
    sleep 5
    picture 6-reopened
    report "- Installer put $new in, and plaa opened again by itself."
else
    picture 5-stopped
    "$work/screen" read Installer | sed 's/^/  Installer: /' || true
    pkill -x SecurityAgent || true
    pkill -x Installer || true
    until_true 60 relaunched || fail "plaa's updater did not end"
    quit_plaa
    package=$(find "$updates/files" -name '*.pkg' | head -1)
    [ -n "$package" ] || fail "no downloaded package to finish with"
    sudo installer -pkg "$package" -target /
    [ "$(version)" = "$new" ] || fail "installed $(version), not $new"
    open "$app"
    until_true 60 "$work/screen" windows plaa || fail "plaa $new did not open"
    report "- PARTIAL: after $clicked clicks Installer was not finished, so the installer command put $new in. Installer's own steps and plaa opening again by itself are untried."
    echo "::warning title=Partial test::Installer could not be clicked through for $new"
fi
cp "$helper_log" "$keep/" 2>/dev/null || true
running=$("$app/Contents/MacOS/plaa" --version)
echo "$running"
[[ $running == "plaa $new"* ]] || fail "this is not $new"
pgrep -x plaa >/dev/null || fail "plaa quit after the update"
quit_plaa
section "Done: $before to $new"

#!/bin/bash
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); out=$PWD/shots; mkdir -p "$out"; work=$(mktemp -d)
sw_vers
xcrun swiftc -O -o "$work/ocr" "$here/ocr.swift"
shot() { screencapture -x "$out/$1.png"; echo "== $1"; "$work/ocr" "$out/$1.png"; }
timed() { perl -e 'alarm shift; exec @ARGV' "$@"; }
events() { timed 40 osascript -e "tell application \"System Events\" to $1"; }
brew install --quiet ffmpeg >/dev/null 2>&1
ffmpeg -v error -y -f lavfi -i testsrc=s=1280x720:d=5 -pix_fmt yuv420p -c:v libx264 "$HOME/Movies/plaa probe.mp4"
ls -l "$HOME/Movies"

echo "== Photos"
open -a Photos; sleep 15; shot photos-first
events 'keystroke return'; sleep 8; shot photos-second
open -a Photos "$HOME/Movies/plaa probe.mp4"; sleep 12; shot photos-import
events 'keystroke return'; sleep 10; shot photos-imported
killall Photos; sleep 4

panel() {
    open -a /Applications/plaa.app; sleep 12
    events 'tell process "plaa" to set frontmost to true'
    events 'keystroke "o" using command down'; sleep 10; shot "$1-open"
    timed 90 osascript "$here/panel.applescript" plaa; sleep 12; shot "$1-photos"
    pkill -x plaa; sleep 3
}
curl -fsSL -o "$work/direct.pkg" https://github.com/scrambletools/plaa/releases/download/v0.9.0/plaa-0.9.0-arm64.pkg
sudo installer -pkg "$work/direct.pkg" -target /; panel direct
sudo mv /Applications/plaa.app "$work/direct.app"
sudo installer -pkg packages/*.pkg -target /; panel app-store

build() {
    app="$work/$1.app"; mkdir -p "$app/Contents/MacOS"
    xcrun swiftc -O -o "$app/Contents/MacOS/$1" "$here/$2.swift"
    plutil -create xml1 "$app/Contents/Info.plist"
    for pair in CFBundleIdentifier=run.plaa.$2 CFBundleExecutable=$1 CFBundleName=$1 CFBundlePackageType=APPL; do
        plutil -insert "${pair%%=*}" -string "${pair#*=}" "$app/Contents/Info.plist"
    done
    codesign --force --options runtime --sign - --entitlements "$here/../packaging/macos/app-store.entitlements" "$app"
    open --stderr "$out/$1.log" "$app"; sleep 15
}
build Opener open; shot opener
timed 90 osascript "$here/panel.applescript" Opener; sleep 12; shot opener-photos
cat "$out/Opener.log"; pkill -x Opener
build Picker picker; shot picker
cat "$out/Picker.log"

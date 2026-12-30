#!/bin/bash
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); out=$PWD/shots; mkdir -p "$out"; work=$(mktemp -d)
sw_vers
xcrun swiftc -O -o "$work/ocr" "$here/ocr.swift"
shot() { screencapture -x "$out/$1.png"; echo "== $1"; "$work/ocr" "$out/$1.png"; }
timed() { perl -e 'alarm shift; exec @ARGV' "$@"; }
events() { timed 40 osascript -e "tell application \"System Events\" to $1"; }
ffmpeg -v error -y -f lavfi -i testsrc=s=1280x720:d=5 -pix_fmt yuv420p -c:v libx264 "$HOME/Movies/plaa probe.mp4"
ls -l "$HOME/Movies"

echo "== Photos"
open -a Photos; sleep 15; shot photos-first
events 'keystroke return'; sleep 8; shot photos-second
timed 90 osascript -e "tell application \"Photos\" to import {POSIX file \"$HOME/Movies/plaa probe.mp4\"} skip check duplicates yes"; sleep 8; shot photos-imported
timed 20 osascript -e 'tell application "Photos" to count media items'
timed 20 osascript -e 'tell application "Photos" to quit'; sleep 4

panel() {
    open -a /Applications/plaa.app; sleep 12
    events 'tell process "plaa" to set frontmost to true'
    events 'keystroke "o" using command down'; sleep 10; shot "$1-open"
    timed 90 osascript "$here/panel.applescript"; sleep 12; shot "$1-photos"
    pkill -x plaa; sleep 3
}
curl -fsSL -o "$work/direct.pkg" https://github.com/scrambletools/plaa/releases/download/v0.9.0/plaa-0.9.0-arm64.pkg
sudo installer -pkg "$work/direct.pkg" -target /; panel direct
sudo mv /Applications/plaa.app "$work/direct.app"
sudo installer -pkg packages/*.pkg -target /; panel app-store

app="$work/Picker.app"; mkdir -p "$app/Contents/MacOS"
xcrun swiftc -O -o "$app/Contents/MacOS/Picker" "$here/picker.swift"
plutil -create xml1 "$app/Contents/Info.plist"
for pair in CFBundleIdentifier=run.plaa.picker CFBundleExecutable=Picker CFBundleName=Picker CFBundlePackageType=APPL; do
    plutil -insert "${pair%%=*}" -string "${pair#*=}" "$app/Contents/Info.plist"
done
codesign --force --options runtime --sign - --entitlements "$here/../packaging/macos/app-store.entitlements" "$app"
open --stderr "$out/picker.log" "$app"; sleep 15; shot picker
cat "$out/picker.log"

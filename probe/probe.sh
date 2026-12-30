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
    size=$(timed 20 osascript -e 'tell application "Finder" to get bounds of window of desktop')
    [ -n "$size" ] || size="0, 0, 1024, 768"
    x=$(echo "$size" | awk -F', ' '{print int($3*0.31)}'); y=$(echo "$size" | awk -F', ' '{print int($4*0.36)}')
    echo "screen $size, click $x $y"
    swift -e "import CoreGraphics; import Foundation
for kind in [CGEventType.leftMouseDown, .leftMouseUp] { CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: CGPoint(x: $x, y: $y), mouseButton: .left)?.post(tap: .cghidEventTap); usleep(80000) }"
    sleep 3; shot "$1-chosen"
    events 'keystroke return'; sleep 12; shot "$1-playing"
    pkill -x plaa; sleep 3
}
curl -fsSL -o "$work/direct.pkg" https://github.com/scrambletools/plaa/releases/download/v0.9.0/plaa-0.9.0-arm64.pkg
sudo installer -pkg "$work/direct.pkg" -target /; panel direct
sudo mv /Applications/plaa.app "$work/direct.app"
sudo installer -pkg packages/*.pkg -target /; panel app-store


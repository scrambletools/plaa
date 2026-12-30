#!/bin/bash
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); out=$PWD/shots; mkdir -p "$out"; work=$(mktemp -d)
sw_vers
xcrun swiftc -O -o "$work/ocr" "$here/ocr.swift"
xcrun swiftc -O -o "$work/tap" "$here/tap.swift"
tap() { "$work/tap" "$out/$1.png" "$2" "$3" "$4"; sleep 3; }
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
    open -a "$2" --stderr "$out/$1.log"; sleep 12
    events 'tell process "plaa" to set frontmost to true'
    events 'tell process "plaa" to click menu item "Photo Library…" of menu "File" of menu bar 1'; sleep 12; shot "$1-library"
    tap "$1-library" 0:05 0 -40; shot "$1-library-chosen"
    tap "$1-library-chosen" Add 0 0; sleep 9; shot "$1-library-playing"
    events 'keystroke "e" using command down'; sleep 3; shot "$1-library-export"
    events 'keystroke return'; sleep 5; shot "$1-library-export-to"
    events 'key code 53'; sleep 2; events 'key code 53'; sleep 2
    ls -lR "$TMPDIR/run.plaa.library" "$HOME/Library/Containers/run.plaa/Data/tmp" 2>&1 | head -20
    pkill -x plaa; sleep 3
    open -a "$2"; sleep 12
    events 'tell process "plaa" to set frontmost to true'
    events 'keystroke "o" using command down'; sleep 8
    timed 90 osascript "$here/panel.applescript" plaa | tail -1; sleep 10; shot "$1-files-photos"
    tap "$1-files-photos" 0:05 0 -40; shot "$1-files-chosen"
    tap "$1-files-chosen" Open 0 0; sleep 9; shot "$1-files-playing"
    pkill -x plaa; sleep 3
}
panel direct "$PWD/dist/direct/plaa.app"
panel app-store "$PWD/dist/store/plaa.app"

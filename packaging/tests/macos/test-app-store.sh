#!/bin/bash
# Installs the App Store edition's package on this Mac and checks it: the
# sandbox and what it opens, that nothing it carries is under the GPL or
# uses macOS's private functions, that AVB and what else the App Store
# does not allow is out, and in the sandbox, a video opened as Finder
# opens it, played, and exported. For a Mac with nothing to lose, such as
# a CI runner: it replaces any installed plaa.app and its settings, and
# needs sudo.
#
#   packaging/tests/macos/test-app-store.sh PACKAGE
#
# PLAA_TEST_KEEP, a folder, gets the window's picture and plaa's log when
# a test fails.
set -euo pipefail

package=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
id=run.plaa
app=/Applications/plaa.app
plaa="$app/Contents/MacOS/plaa"
container="$HOME/Library/Containers/$id/Data"
work=$(mktemp -d)

section() { printf '\n== %s\n' "$*"; }
fail() {
    printf 'FAIL: %s\n' "$*" >&2
    if [ -n "${PLAA_TEST_KEEP:-}" ]; then
        mkdir -p "$PLAA_TEST_KEEP"
        cp "$work"/*.log "$work"/*.png "$PLAA_TEST_KEEP/" 2>/dev/null || true
        /usr/bin/log show --last 10m --style compact \
            --predicate 'eventMessage CONTAINS "plaa" AND (eventMessage CONTAINS "deny" OR process == "sandboxd" OR process == "amfid" OR process == "secinitd")' \
            >"$PLAA_TEST_KEEP/system.log" 2>&1 || true
        cp "$HOME"/Library/Logs/DiagnosticReports/plaa* "$PLAA_TEST_KEEP/" 2>/dev/null || true
    fi
    exit 1
}
# What is wrong but lets the rest be tried; the test fails at its end.
problems=0
problem() {
    printf 'PROBLEM: %s\n' "$*" >&2
    problems=$((problems + 1))
}
quit_plaa() {
    pkill -x plaa || true
    for _ in $(seq 20); do
        pgrep -x plaa >/dev/null || return 0
        sleep 0.5
    done
}

section "macOS $(sw_vers -productVersion), $(uname -m)"
quit_plaa
sudo rm -rf "$app"
sudo installer -pkg "$package" -target /
[ -d "$app" ] || fail "$app is missing"
codesign --verify --strict --deep "$app" || fail "the app's signature does not hold"

section "The sandbox"
codesign -d --entitlements - --xml "$app" 2>/dev/null >"$work/entitlements.plist"
plutil -p "$work/entitlements.plist"
grep -q 'com.apple.security.app-sandbox' "$work/entitlements.plist" || fail "the app has no sandbox"

section "What it carries"
binaries=("$plaa" "$app"/Contents/Frameworks/*.dylib)
for binary in "${binaries[@]}"; do
    lipo "$binary" -verify_arch arm64 x86_64 || problem "$(basename "$binary") is not for both processors"
    otool -arch all -L "$binary" | awk '/^\t/ {print $1}' >"$work/links"
    if grep -vE '^(/usr/lib/|/System/Library/Frameworks/|@rpath/)' "$work/links"; then
        problem "$(basename "$binary") links what macOS does not have, or keeps to itself"
    fi
    # The window server's functions, which macOS keeps to itself.
    nm -arch all -u "$binary" >"$work/symbols"
    if grep -E '^_(CGS[A-Z]|SLS[A-Z]|_LS)' "$work/symbols"; then
        problem "$(basename "$binary") uses private functions"
    fi
    strings -a -arch all "$binary" >"$work/strings"
    if grep -E 'CGSMainConnectionID|CGSSetWindowBackgroundBlurRadius|PrivateFrameworks' "$work/strings"; then
        problem "$(basename "$binary") names private functions"
    fi
    LC_ALL=C grep -aoE '_wantsKeyDownForEvent:|busyButClickableCursor|_(help|zoom|move|wait|window)[A-Za-z]*Cursor' "$binary" | sort -u >"$work/methods" || true
    if [ -s "$work/methods" ]; then
        cat "$work/methods"
        problem "$(basename "$binary") names private methods"
    fi
done
strings -a "$app"/Contents/Frameworks/libavutil.*.dylib >"$work/avutil"
grep -m1 'LGPL version' "$work/avutil" || problem "its FFmpeg is not under the LGPL"
grep -q -- '--enable-gpl' "$work/avutil" && problem "its FFmpeg is built with GPL parts"
ls "$app/Contents/Frameworks" | grep -E 'x26[45]' && problem "it carries x264 or x265"
[ -e /Library/LaunchDaemons/$id.bpf.plist ] && problem "the package installed the AVB helper"
echo "$((${#binaries[@]} - 1)) libraries"
grep -E '^[^ ]' "$app/Contents/Resources/licenses/libraries.txt" | tail -n +2
[ -f "$app/Contents/Resources/licenses/THIRD-PARTY-LICENSES.txt" ] || problem "the crates' licenses are missing"

section "Its version"
printed=$("$plaa" --version) || fail "plaa --version failed"
echo "$printed"

xcrun swiftc -O -o "$work/windows" "$here/windows.swift"
plaa_windows() { "$work/windows" list | awk -F '\t' '$2 == "plaa" {print $1}'; }

section "The window"
open --stderr "$work/first.log" "$app"
for _ in $(seq 60); do
    [ -n "$(plaa_windows)" ] && break
    sleep 0.5
done
[ -n "$(plaa_windows)" ] || fail "plaa's window did not open"
sleep 3
pgrep -x plaa >/dev/null || fail "plaa quit after opening its window"
[ -d "$container" ] || fail "macOS made no container, so plaa is not in the sandbox"
quit_plaa

# Outside programs' tools show what plaa opened, and export.
settings="$container/Library/Application Support/plaa"
mkdir -p "$settings"
cat >"$settings/plaa.toml" <<'TOML'
outside-control = true
allowed-agents = ["plaa-test"]

[ask-before]
reading = false
playing = false
opening = false
editing = false
TOML
ask() { python3 "$here/mcp.py" "$plaa" plaa-test "$@"; }

section "A video, opened as Finder opens it"
clip="$work/test-clip.webm"
cp "$here/../media/test-clip.webm" "$clip"
open --env PLAA_FFMPEG_LOG=1 --stderr "$work/plaa.log" -a "$app" "$clip"
seen=0
for _ in $(seq 40); do
    sleep 0.5
    window=$(plaa_windows | head -1)
    [ -n "$window" ] || continue
    screencapture -x -o -l "$window" "$work/video.png" 2>/dev/null || continue
    seen=$("$work/windows" bars "$work/video.png")
    [ "$seen" -ge 100 ] && break
done
[ "$seen" -ge 100 ] || { tail -n 40 "$work/plaa.log"; fail "the video's pictures did not show"; }
echo "it played"
ask list_windows >"$work/windows.json" || fail "plaa --mcp did not reach plaa"
# What list_windows says of the window playing the file named.
of_file() {
    python3 -c 'import json, sys
for window in json.load(open(sys.argv[1]))["windows"]:
    if window["source"].endswith("/" + sys.argv[2]):
        print(window[sys.argv[3]])' "$work/windows.json" "$1" "$2"
}
window=$(of_file test-clip.webm window)
[ -n "$window" ] || fail "plaa does not say it plays the video"

section "The sandbox keeps other files out"
cp "$clip" "$HOME/Desktop/plaa-test-other.webm"
ask open "{\"source\": \"$HOME/Desktop/plaa-test-other.webm\"}" || true
sleep 2
ask list_windows >"$work/windows.json"
state=$(of_file plaa-test-other.webm state)
echo "a file nobody chose: $state"
[ "$state" = failed ] || problem "plaa opened a file outside what the sandbox gives it"
rm -f "$HOME/Desktop/plaa-test-other.webm"

cat >"$work/encoder.swift" <<'SWIFT'
import VideoToolbox
let codec = CommandLine.arguments[1] == "h264" ? kCMVideoCodecType_H264 : kCMVideoCodecType_HEVC
let hardware = [kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder: true] as CFDictionary
var session: VTCompressionSession?
let status = VTCompressionSessionCreate(
    allocator: nil, width: 640, height: 360, codecType: codec, encoderSpecification: hardware,
    imageBufferAttributes: nil, compressedDataAllocator: nil, outputCallback: nil, refcon: nil,
    compressionSessionOut: &session)
exit(status == noErr ? 0 : 1)
SWIFT
xcrun swiftc -O -o "$work/encoder" "$work/encoder.swift"

section "Exports into Movies"
for format in h264 hevc av1 gif aac mp3 opus; do
    case $format in gif) end=gif ;; h264 | hevc | av1) end=mp4 ;; aac) end=m4a ;; *) end=$format ;; esac
    file="$HOME/Movies/plaa-test-$format.$end"
    rm -f "$file"
    if ask export "{\"window\": $window, \"file\": \"$file\", \"format\": \"$format\"}" && [ -s "$file" ]; then
        echo "$format: $(stat -f %z "$file") bytes"
        rm -f "$file"
    elif [[ $format == h264 || $format == hevc ]] && ! "$work/encoder" "$format"; then
        echo "::warning::$format not tested: this Mac has no hardware encoder for it"
    else
        failed="${failed:-} $format"
    fi
done
[ -z "${failed:-}" ] || problem "did not export:$failed"
quit_plaa

[ "$problems" -eq 0 ] || fail "$problems problems, above"
section "Passed: $(basename "$package")"

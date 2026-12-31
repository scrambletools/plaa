#!/bin/bash
# ios.sh APP SHOTS: tries plaa.app in the iPhone and iPad simulators; needs ffmpeg and xcodegen.
set -euo pipefail

app=$(cd "$1" && pwd)
[ -f "$app/licenses/THIRD-PARTY-LICENSES.txt" ] || { echo "the crates' licenses are missing" >&2; exit 1; }
mkdir -p "$2"
shots=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
id=$(plutil -extract CFBundleIdentifier raw "$app/Info.plist")
work=$(mktemp -d)
xcrun swiftc -O -o "$work/windows" "$here/macos/windows.swift"

runtime=$(xcrun simctl list runtimes -j | python3 -c '
import json, sys
found = [r for r in json.load(sys.stdin)["runtimes"] if r["isAvailable"] and r["platform"] == "iOS"]
found.sort(key=lambda r: [int(n) for n in r["version"].split(".")])
print(found[-1]["identifier"])')
echo "$runtime"

newest() {
    xcrun simctl list runtimes -j | python3 -c '
import json, re, sys
runtime, kind = sys.argv[1:]
types = next(r for r in json.load(sys.stdin)["runtimes"] if r["identifier"] == runtime)["supportedDeviceTypes"]
name = re.compile(r"iPhone (\d+) Pro$" if kind == "iPhone" else r"iPad Pro 13-inch \(M(\d+)\)")
named = [(int(name.match(t["name"])[1]), t["identifier"]) for t in types if name.match(t["name"])]
print(max(named)[1] if named else [t["identifier"] for t in types if t["productFamily"] == kind][-1])' "$runtime" "$1"
}

problems=0
problem() {
    printf 'PROBLEM: %s\n' "$*" >&2
    problems=$((problems + 1))
}

ffmpeg -v error -y -f lavfi -i "color=red:s=320x360:r=30:d=60" \
    -f lavfi -i "color=blue:s=320x360:r=30:d=60" -f lavfi -i "sine=440:d=60" \
    -filter_complex "[0][1]hstack" -c:v libx264 -pix_fmt yuv420p -c:a aac "$work/touch.mp4"
ffmpeg -v error -y -stream_loop 9 -i "$here/media/test-clip.webm" \
    -c:v libx264 -pix_fmt yuv420p -c:a aac "$work/library.mp4"
cp -R "$here/ios" "$work/by-touch"
xcodegen generate --quiet --spec "$work/by-touch/project.yml"

saved() {
    local streams stream
    if [ ! -f "$2" ]; then
        problem "$1: plaa did not save $(basename "$2")"
        return
    fi
    streams=$(ffprobe -v error -show_entries stream=codec_name,width,height,duration -of csv=p=0 "$2")
    echo "$(basename "$2"): $(tr '\n' ' ' <<<"$streams")"
    for stream in $3; do
        grep -q "$stream" <<<"$streams" || problem "$1: $(basename "$2") has no $stream"
    done
}

by_touch() {
    local kind=$1 device=$2 documents="$3/Documents" length
    cp "$work/touch.mp4" "$documents/"
    xcrun simctl privacy "$device" grant microphone "$id"
    TEST_RUNNER_PLAA=$id TEST_RUNNER_KIND=$kind TEST_RUNNER_SHOTS=$shots \
        TEST_RUNNER_VIDEO="$documents/touch.mp4" \
        xcodebuild test -quiet -project "$work/by-touch/Touch.xcodeproj" -scheme Touch \
        -destination "id=$device" -derivedDataPath "$work/touch" >"$shots/$kind-touch.log" 2>&1 ||
        problem "$kind: using plaa by touch failed"
    ls -l "$documents"
    [ "$("$work/windows" bars "$shots/$kind-from-library.png")" -ge 100 ] ||
        problem "$kind: the video from the photo library did not show"
    [ "$kind" = iPhone ] || return 0
    saved "$kind" "$documents/touch edited.mp4" "h264 aac"
    length=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$documents/touch edited.mp4" || echo 0)
    awk -v length_="$length" 'BEGIN { exit !(length_ > 20 && length_ < 45) }' ||
        problem "$kind: the export is $length seconds long, not as it was trimmed"
    saved "$kind" "$documents/Sound recording.m4a" aac
    ls "$documents/"*" export.mp4" || problem "$kind: the export of the library's video is not with plaa's documents"
}

light() {
    ffmpeg -v error -i "$1" -vf "scale=1:1,format=gray" -f rawvideo - | od -An -tu1 | tr -d ' '
}

try() {
    local kind=$1 device seen=0 data dark light told
    device=$(newest "$kind")
    echo "== $kind: $device"
    device=$(xcrun simctl create "plaa-$kind" "$device" "$runtime")
    xcrun simctl bootstatus "$device" -b >/dev/null
    xcrun simctl install "$device" "$app"
    xcrun simctl addmedia "$device" "$work/library.mp4"
    xcrun simctl ui "$device" appearance dark

    xcrun simctl launch --terminate-running-process \
        --stdout="$shots/$kind-first.log" --stderr="$shots/$kind-first.log" "$device" "$id"
    sleep 12
    xcrun simctl io "$device" screenshot "$shots/$kind-first.png"
    told=$(xcrun simctl ui "$device" appearance)
    xcrun simctl spawn "$device" launchctl list >"$work/running"
    grep -q "$id" "$work/running" || problem "$kind: plaa quit after it opened"
    xcrun simctl ui "$device" appearance light
    sleep 3
    xcrun simctl io "$device" screenshot "$shots/$kind-light.png"
    dark=$(light "$shots/$kind-first.png") light=$(light "$shots/$kind-light.png")
    echo "$kind: $dark of 255 in the dark, $light in the light"
    [ "$dark" -lt 100 ] || problem "$kind: plaa is light on a $told $kind"
    [ "$light" -gt 155 ] || problem "$kind: plaa stays dark as the $kind turns light"

    kill -TERM "$(awk -v id="$id" 'index($3, id) { print $1; exit }' "$work/running")"
    sleep 3
    ! grep -A2 panicked "$shots/$kind-first.log" || problem "$kind: plaa crashed as the system ended it"

    data=$(xcrun simctl get_app_container "$device" "$id" data)
    cp "$here/media/test-clip.webm" "$data/Documents/"
    SIMCTL_CHILD_PLAA_FFMPEG_LOG=1 xcrun simctl launch --terminate-running-process \
        --stdout="$shots/$kind-video.log" --stderr="$shots/$kind-video.log" "$device" "$id" \
        "$data/Documents/test-clip.webm"
    for _ in $(seq 20); do
        sleep 1
        xcrun simctl io "$device" screenshot "$shots/$kind-video.png" 2>/dev/null
        seen=$("$work/windows" bars "$shots/$kind-video.png")
        [ "$seen" -ge 100 ] && break
    done
    [ "$seen" -ge 100 ] || problem "$kind: the video's pictures did not show"
    by_touch "$kind" "$device" "$data"
    xcrun simctl shutdown "$device"
    cp "$HOME"/Library/Logs/DiagnosticReports/plaa* "$shots/" 2>/dev/null || true
}

try iPhone
try iPad
[ "$problems" -eq 0 ]

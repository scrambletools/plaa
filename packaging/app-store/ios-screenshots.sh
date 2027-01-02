#!/bin/bash
# ios-screenshots.sh APP SHOTS: the App Store's iPhone and iPad screenshots; needs ffmpeg and xcodegen.
#
# They show Big Buck Bunny, (c) 2008 Blender Foundation, under CC BY 3.0, which it downloads.
set -euo pipefail

app=$(cd "$1" && pwd)
mkdir -p "$2"
shots=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
id=$(plutil -extract CFBundleIdentifier raw "$app/Info.plist")
work=$(mktemp -d)
device=
failed=
trap '[ -z "$device" ] || xcrun simctl delete "$device"; rm -rf "$work"' EXIT

curl -fsSL --retry 5 -o "$work/film.zip" \
    https://download.blender.org/demo/movies/BBB/bbb_sunflower_2160p_30fps_normal.mp4.zip
unzip -q "$work/film.zip" -d "$work/film"
rm "$work/film.zip"
mv "$work"/film/*.mp4 "$work/film.mp4"
# scene FOLDER CROP [SCALE]: a scene cut to the shape of the room it gets on the screen.
scene() {
    mkdir -p "$work/$1"
    ffmpeg -v error -y -ss 78 -i "$work/film.mp4" -t 60 -map 0:v:0 -map 0:a:0 -ac 2 -vf "crop=$2,scale=${3:-iw:ih}" \
        -c:v libx264 -preset fast -crf 16 -pix_fmt yuv420p -c:a aac "$work/$1/Big Buck Bunny.mp4"
}
scene iPhone 994:2160:940:0 1080:-2
scene iPhone/Films 2592:2160:130:0
scene iPad 2880:2160:200:0
scene iPad/Films 2208:2160:320:0
ffmpeg -v error -y -ss 67 -i "$work/film.mp4" -frames:v 1 -vf 'crop=ih:ih,scale=1600:-1' "$work/cover.jpg"
ffmpeg -v error -y -ss 110 -i "$work/film.mp4" -i "$work/cover.jpg" -map 0:a:0 -map 1:v -t 120 \
    -c:a aac -b:a 192k -ac 2 -c:v copy -disposition:v attached_pic -metadata title='Big Buck Bunny' \
    -metadata artist='Jan Morgenstern' "$work/Big Buck Bunny.m4a"
rm "$work/film.mp4"
cp -R "$here/ios" "$work/project"
xcodegen generate --quiet --spec "$work/project/project.yml"

take() {
    local kind=$1 type=$2 data shot
    device=$(xcrun simctl create "plaa-shots-$kind" "$type")
    xcrun simctl bootstatus "$device" -b >/dev/null
    xcrun simctl ui "$device" appearance light
    xcrun simctl status_bar "$device" override --time 9:41 --dataNetwork wifi --wifiMode active \
        --wifiBars 3 --cellularMode active --cellularBars 4 --batteryState discharging --batteryLevel 100
    xcrun simctl install "$device" "$app"
    data=$(xcrun simctl get_app_container "$device" "$id" data)
    mkdir -p "$data/Library/Application Support/"{plaa,plaa-dev}
    cp -R "$work/Big Buck Bunny.m4a" "$work/${kind%-large}/" "$data/Documents/"
    TEST_RUNNER_PLAA=$id TEST_RUNNER_KIND=$kind TEST_RUNNER_SHOTS=$shots \
        TEST_RUNNER_DOCUMENTS="$data/Documents" \
        TEST_RUNNER_SETTINGS="$data/Library/Application Support" \
        xcodebuild test -retry-tests-on-failure -test-iterations 3 -project "$work/project/Shots.xcodeproj" -scheme Shots \
        -destination "id=$device" -derivedDataPath "$work/derived" >"$work/$kind.log" 2>&1 || {
        failed="$failed $kind"
        grep -E "error:|Test Case|crash" "$work/$kind.log" || true
        find "$HOME/Library/Logs/DiagnosticReports" -name 'plaa*.ips' -newer "$work/cover.jpg" -exec cat {} + || true
    }
    xcrun simctl delete "$device"
    device=
    for shot in "$shots/$kind"-[0-9]*.png; do
        # The App Store takes no transparency.
        ffmpeg -v error -y -i "$shot" -pix_fmt rgb24 "$work/flat.png"
        mv "$work/flat.png" "$shot"
        sips -g pixelWidth -g pixelHeight "$shot"
    done
}

# The App Store asks for 1206x2622 and 2752x2064, and takes 1320x2868 for large iPhones.
take iPhone "iPhone 17 Pro"
take iPhone-large "iPhone 17 Pro Max"
take iPad "iPad Pro 13-inch (M5)"
[ -z "$failed" ] || { echo "Not all taken:$failed" >&2; exit 1; }

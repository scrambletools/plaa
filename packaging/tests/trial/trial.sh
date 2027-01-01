#!/bin/bash
# trial.sh APP SHOTS: the iPad's small window, from plaa and from a small app of its own.
set -uxo pipefail
app=$(cd "$1" && pwd); mkdir -p "$2"; shots=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd); work=$(mktemp -d); id=run.plaa.dev
runtime=$(xcrun simctl list runtimes -j | python3 -c 'import json,sys; print([r["identifier"] for r in json.load(sys.stdin)["runtimes"] if r["isAvailable"] and r["platform"]=="iOS"][-1])')
type=$(xcrun simctl list devicetypes -j | python3 -c 'import json,sys; print([t["identifier"] for t in json.load(sys.stdin)["devicetypes"] if "iPad-Pro-13-inch-M5" in t["identifier"]][0])')
device=$(xcrun simctl create trial "$type" "$runtime")
xcrun simctl bootstatus "$device" -b >/dev/null

mkdir "$work/Probe.app"
xcrun -sdk iphonesimulator swiftc -target arm64-apple-ios17.0-simulator -O -o "$work/Probe.app/Probe" "$here/main.swift"
cat >"$work/Probe.app/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>tools.scramble.probe</string>
<key>CFBundleExecutable</key><string>Probe</string>
<key>CFBundleName</key><string>Probe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>MinimumOSVersion</key><string>17.0</string>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
<key>UIBackgroundModes</key><array><string>audio</string></array>
</dict></plist>
P
codesign -s - "$work/Probe.app"
xcrun simctl install "$device" "$work/Probe.app"
for how in front covered; do
    xcrun simctl launch --terminate-running-process "$device" tools.scramble.probe $how
    sleep 12
    xcrun simctl io "$device" screenshot "$shots/probe-$how.png"
    cat "$(xcrun simctl get_app_container "$device" tools.scramble.probe data)/Documents/probe.txt" | tail -8
done
xcrun simctl terminate "$device" tools.scramble.probe

ffmpeg -v error -y -f lavfi -i "color=red:s=320x360:r=30:d=60" -f lavfi -i "color=blue:s=320x360:r=30:d=60" \
    -f lavfi -i "sine=440:d=60" -filter_complex "[0][1]hstack" -c:v libx264 -pix_fmt yuv420p -c:a aac "$work/touch.mp4"
xcrun simctl install "$device" "$app"
data=$(xcrun simctl get_app_container "$device" $id data)
mkdir -p "$data/Documents"; cp "$work/touch.mp4" "$data/Documents/"
cp -R "$here/../ios" "$work/by-touch"
xcodegen generate --quiet --spec "$work/by-touch/project.yml"
for front in "" 1; do
    mkdir -p "$shots/$front"
    TEST_RUNNER_PLAA=$id TEST_RUNNER_KIND=iPad TEST_RUNNER_SHOTS="$shots" TEST_RUNNER_FRONT=$front \
        TEST_RUNNER_VIDEO="$data/Documents/touch.mp4" TEST_RUNNER_STREAMS= \
        xcodebuild test -quiet -project "$work/by-touch/Touch.xcodeproj" -scheme Touch -only-testing:Touch/Touch/testSmallWindow \
        -destination "id=$device" -derivedDataPath "$work/touch" 2>&1 | tail -20
    for name in floating small-window small-window-back; do mv "$shots/iPad-$name.png" "$shots/plaa${front:+-front}-$name.png"; done
    cat "$data/Documents/pip.txt"; rm -f "$data/Documents/pip.txt"
done
xcrun simctl spawn "$device" log show --last 3m --predicate 'process == "plaa" OR process == "Probe"' --style compact 2>/dev/null | grep -iE 'pictureinpicture|pip|samplebuffer|PGPegasus' | tail -60 | cut -c1-300

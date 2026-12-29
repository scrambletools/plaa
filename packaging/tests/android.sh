#!/bin/bash
# Opens plaa in Google's Android emulator, from its start view and with a
# video, and checks that it stays up and that the video's pictures show:
#
#   packaging/tests/android.sh APK SHOTS
#
# ANDROID_HOME is the Android SDK. SHOTS is a folder for the screenshots
# and the phone's log.
set -euo pipefail

apk=${1:?usage: android.sh APK SHOTS}
shots=${2:?usage: android.sh APK SHOTS}
mkdir -p "$shots"
image="system-images;android-35;google_apis;x86_64"
bin="$ANDROID_HOME/cmdline-tools/latest/bin"
adb="$ANDROID_HOME/platform-tools/adb"
app=run.plaa.dev
# One place for both the tool that makes the phone and the emulator.
export ANDROID_AVD_HOME="$HOME/.android/avd"
mkdir -p "$ANDROID_AVD_HOME"

# Yes to each license.
printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --install emulator platform-tools "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name plaa --package "$image" --device pixel_7
"$ANDROID_HOME/emulator/emulator" -avd plaa -no-window -no-audio -no-snapshot \
    -no-boot-anim -gpu swiftshader_indirect >"$shots/emulator.txt" 2>&1 &
emulator=$!
finish() {
    timeout 20 "$adb" logcat -d >"$shots/log.txt" 2>/dev/null || true
    # Where plaa's threads are, in case it hangs, and what it said.
    pid=$(timeout 5 "$adb" shell pidof "$app" | tr -d '\r') || true
    if [ -n "${pid:-}" ]; then
        timeout 20 "$adb" root >/dev/null 2>&1 || true
        sleep 2
        timeout 30 "$adb" shell debuggerd -b "$pid" >"$shots/threads.txt" 2>&1 || true
        echo "plaa's log:"
        grep -E " +$pid +[0-9]+ [A-Z] " "$shots/log.txt" | grep -v 'gralloc\|HWUI\|EGL_emul' | tail -n 80 || true
    fi
    tail -n 20 "$shots/emulator.txt"
    kill "$emulator" 2>/dev/null || true
}
trap finish EXIT
timeout 300 "$adb" wait-for-device || { echo "the emulator did not start" >&2; exit 1; }
for _ in $(seq 150); do
    [ "$("$adb" shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break
    sleep 2
done

"$adb" install "$apk"
"$adb" logcat -c || true

# Bars of the test picture: red to the left, blue to the right.
ffmpeg -v error -y -f lavfi -i "color=red:s=320x360:r=30:d=60" \
    -f lavfi -i "color=blue:s=320x360:r=30:d=60" -f lavfi -i "sine=440:d=60" \
    -filter_complex "[0][1]hstack" -c:v libx264 -pix_fmt yuv420p -c:a aac "$shots/video.mp4"
"$adb" push "$shots/video.mp4" /sdcard/Movies/plaa-test.mp4
"$adb" shell content call --uri content://media --method scan_volume --arg external_primary

shot() {
    "$adb" exec-out screencap -p >"$shots/$1.png"
    "$adb" shell pidof "$app" >/dev/null || { echo "plaa stopped: $1" >&2; exit 1; }
}

"$adb" shell am start -W -n "$app/run.plaa.PlaaActivity"
sleep 10
shot start

id=$("$adb" shell content query --uri content://media/external/video/media \
    --projection _id --where "_display_name=\'plaa-test.mp4\'" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)
[ -n "$id" ] || { echo "the test video is not in the phone's library" >&2; exit 1; }
"$adb" shell am start -W -a android.intent.action.VIEW -t video/mp4 \
    -d "content://media/external/video/media/$id" --grant-read-uri-permission \
    -n "$app/run.plaa.PlaaActivity"
sleep 8
shot video
"$adb" shell input tap 540 1800
sleep 2
shot controls

# Behind the home screen it plays on, and Android has its controls.
"$adb" shell input keyevent KEYCODE_HOME
sleep 3
session() { "$adb" shell dumpsys media_session | grep -A 25 "plaa $app" | grep -m1 'state=PlaybackState'; }
playing=$(session) || { echo "Android has no media session of plaa's" >&2; exit 1; }
echo "behind the home screen: $playing"
grep -qE 'state=(PLAYING|3)' <<<"$playing" || { echo "plaa does not play on" >&2; exit 1; }
"$adb" shell cmd statusbar expand-notifications
sleep 2
shot notification
"$adb" shell cmd media_session dispatch pause
sleep 2
paused=$(session)
echo "paused: $paused"
grep -qE 'state=(PAUSED|2)' <<<"$paused" || { echo "plaa did not pause" >&2; exit 1; }
"$adb" shell cmd statusbar collapse
"$adb" shell am start -W -n "$app/run.plaa.PlaaActivity"
sleep 3
shot again
"$adb" shell input keyevent KEYCODE_BACK
sleep 2
shot back

# Files to open, and recording, with leave to use what it needs.
"$adb" shell input tap 540 1184
sleep 4
shot picker
"$adb" shell input keyevent KEYCODE_BACK
sleep 2
"$adb" shell pm grant "$app" android.permission.RECORD_AUDIO
"$adb" shell pm grant "$app" android.permission.CAMERA
"$adb" shell input tap 540 1541
sleep 4
shot sound
"$adb" shell input keyevent KEYCODE_BACK
sleep 2
"$adb" shell input tap 540 1720
sleep 8
shot camera
"$adb" shell input keyevent KEYCODE_BACK
sleep 2

# The picture's middle, left and right of its seam.
colors=$(ffmpeg -v error -i "$shots/video.png" -vf \
    "crop=iw/2:20:iw/4:(ih-20)/2,scale=2:1:flags=area,format=rgb24" -f rawvideo - | od -An -tu1)
echo "colors: $colors"
read -r r1 g1 b1 r2 g2 b2 <<<"$colors"
if [ "$r1" -gt 150 ] && [ "$b1" -lt 90 ] && [ "$b2" -gt 150 ] && [ "$r2" -lt 90 ]; then
    echo "the video shows"
else
    echo "the video does not show" >&2
    exit 1
fi

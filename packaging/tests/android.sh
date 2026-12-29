#!/bin/bash
# Opens plaa in Google's Android emulator, from its start view and with a
# video, and checks that it stays up and that the video's pictures show:
#
#   packaging/tests/android.sh APK SHOTS
#
# ANDROID_HOME is the Android SDK. SHOTS is a folder for the screenshots
# and the phone's log. With a film in PLAA_STORE_FILM and its sound, with a
# cover, in PLAA_STORE_SOUND, it also takes the pictures for Google Play, into
# SHOTS/store.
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
        grep -E " +$pid +[0-9]+ [A-Z] " "$shots/log.txt" | grep -v 'MESA\|gralloc\|HWUI\|EGL_emul' | tail -n 80 || true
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

"$adb" shell pm grant "$app" android.permission.RECORD_AUDIO
"$adb" shell pm grant "$app" android.permission.CAMERA
# fresh: plaa started over, at its start view.
fresh() {
    "$adb" shell am force-stop "$app"
    "$adb" shell am start -W -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 5
}
# tap X Y WAIT NAME: taps there, on this phone's 1080x2400, waits and shoots.
tap() {
    "$adb" shell input tap "$1" "$2"
    sleep "$3"
    shot "$4"
}
# saved FOLDER STREAMS: the newest file plaa saved there, with those streams.
saved() {
    local folder name
    streams=
    folder="/sdcard/$1/plaa-dev"
    name=$("$adb" shell "ls -t $folder" | head -1 | tr -d '\r') || true
    "$adb" shell ls -l "$folder" || true
    if [ -z "$name" ] || ! "$adb" pull "$folder/$name" "$shots/saved" >/dev/null; then
        echo "nothing was saved in $folder" >&2
        failed=1
        return
    fi
    streams=$(ffprobe -v error -show_entries stream=codec_name,width,height,duration -of csv=p=0 "$shots/saved")
    echo "$folder/$name: $(tr '\n' ' ' <<<"$streams")"
    for stream in $2; do
        grep -q "$stream" <<<"$streams" || { echo "$name has no $stream" >&2; failed=1; }
    done
    rm "$shots/saved"
    # Gone, so it is not taken for what is saved next.
    "$adb" shell "rm $folder/*"
}
failed=0

# The assistant's keys, in Android's Keystore.
keys=$("$adb" shell am instrument -w "$app/run.plaa.TryKeys" | tr -d '\r')
echo "$keys"
grep -q 'keys=good$' <<<"$keys" || { echo "keys are not kept" >&2; failed=1; }

fresh
tap 540 1184 4 picker

fresh
tap 1005 208 4 settings
tap 854 653 4 assistant

fresh
tap 540 1541 4 sound
tap 540 1740 4 recording
tap 540 1740 4 recorded
saved Music aac

fresh
tap 540 1720 8 camera
tap 540 1670 6 filming
tap 540 1670 5 filmed
saved Movies "h264 aac"
# What the phone's encoder said, for when it fails.
"$adb" logcat -d | grep -i 'RustStd\|avc.enc\|h264.enc\| E .*[cC]odec' | tail -n 30 || true

# play: plaa started over with the test video, its bars staying as it is
# paused.
play() {
    fresh
    "$adb" shell am start -W -a android.intent.action.VIEW -t video/mp4 \
        -d "content://media/external/video/media/$id" --grant-read-uri-permission \
        -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 5
    "$adb" shell cmd media_session dispatch pause
    sleep 2
}

# Trimmed to about its first half, then exported.
play
tap 540 1800 2 paused
tap 322 261 3 edits
tap 440 397 3 trimming
"$adb" shell input swipe 852 2021 560 2021 800
sleep 2
shot shorter
tap 940 2210 3 trimmed
tap 540 1800 2 again-paused
tap 436 261 3 export
tap 843 1643 3 exporting
for _ in $(seq 30); do
    # plaa writes beside it, and gives the file its name once whole.
    if "$adb" shell ls /sdcard/Movies/plaa-dev | grep -q '^plaa-test edited.mp4'; then
        break
    fi
    sleep 3
done
sleep 1
shot exported
saved Movies "h264 aac"
if awk -F, '/h264/ { exit !($4 > 20 && $4 < 45) }' <<<"$streams"; then
    echo "the export is as long as it was trimmed"
else
    echo "the export is not as long as it was trimmed" >&2
    failed=1
fi

play
tap 540 1800 2 paused
tap 954 2206 4 full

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
# Google Play takes pictures at most twice as tall as wide.
if [ -n "${PLAA_STORE_FILM:-}" ]; then
    mkdir -p "$shots/store"
    "$adb" shell wm size 1080x1920
    "$adb" shell settings put secure immersive_mode_confirmations confirmed
    "$adb" shell settings put global sysui_demo_allowed 1
    demo() { "$adb" shell am broadcast -a com.android.systemui.demo "$@" >/dev/null; }
    demo -e command enter
    demo -e command clock -e hhmm 1000
    demo -e command notifications -e visible false
    demo -e command battery -e level 100 -e plugged false
    demo -e command network -e wifi show -e fully true -e level 4 -e mobile hide
    "$adb" push "$PLAA_STORE_FILM" "/sdcard/Movies/Big Buck Bunny.mp4" >/dev/null
    "$adb" push "$PLAA_STORE_SOUND" "/sdcard/Music/Big Buck Bunny.m4a" >/dev/null
    "$adb" shell content call --uri content://media --method scan_volume --arg external_primary >/dev/null
    # media KIND NAME: the address of that file, as Files gives it.
    media() {
        echo "content://media/external/$1/media/$("$adb" shell content query \
            --uri "content://media/external/$1/media" --projection _id:_display_name |
            grep "$2" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)"
    }
    # show KIND NAME SECONDS: plays that file for so long, then pauses it.
    show() {
        fresh
        "$adb" shell am start -W -a android.intent.action.VIEW -t "$1/mp4" \
            -d "$(media "$1" "$2")" --grant-read-uri-permission \
            -n "$app/run.plaa.PlaaActivity" >/dev/null
        sleep "$3"
        [ "$1" = audio ] || "$adb" shell cmd media_session dispatch pause
        sleep 2
    }
    fresh
    shot store/6-start
    show video 'Big Buck Bunny' 9
    tap 540 1350 2 store/1-playing
    tap 954 1726 5 store/2-full-screen
    show video 'Big Buck Bunny' 12
    tap 540 1350 2 paused
    tap 436 261 3 store/4-export
    "$adb" shell input keyevent KEYCODE_BACK
    sleep 1
    tap 322 261 3 edits
    tap 440 397 5 trimming
    "$adb" shell input swipe 852 1541 640 1541 800
    "$adb" shell input swipe 235 1541 330 1541 800
    sleep 2
    shot store/3-trimming
    show audio 'Big Buck Bunny' 12
    shot store/5-sound
    demo -e command exit
fi

if "$adb" logcat -d | grep 'a call to Java'; then
    failed=1
fi
exit "$failed"

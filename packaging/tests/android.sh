#!/bin/bash
# PLAA_STORE_FILM and PLAA_STORE_SOUND also make Google Play's pictures, in SHOTS/store.
# PLAA_ASSIST_TESTS is plaa-assist's test program for Android, to run too.
set -euo pipefail

apk=${1:?usage: android.sh APK SHOTS}
shots=${2:?usage: android.sh APK SHOTS}
mkdir -p "$shots"
image="system-images;android-35;google_apis;x86_64"
bin="$ANDROID_HOME/cmdline-tools/latest/bin"
adb="$ANDROID_HOME/platform-tools/adb"
app=run.plaa.dev
export ANDROID_AVD_HOME="$HOME/.android/avd"
mkdir -p "$ANDROID_AVD_HOME"

printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --install emulator platform-tools "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name plaa --package "$image" --device pixel_7
"$ANDROID_HOME/emulator/emulator" -avd plaa -no-window -no-audio -no-snapshot \
    -no-boot-anim -gpu swiftshader_indirect >"$shots/emulator.txt" 2>&1 &
emulator=$!
finish() {
    timeout 20 "$adb" logcat -d >"$shots/log.txt" 2>/dev/null || true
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
fresh() {
    "$adb" shell am force-stop "$app"
    "$adb" shell am start -W -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 5
}
tap() {
    "$adb" shell input tap "$1" "$2"
    sleep "$3"
    shot "$4"
}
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
    "$adb" shell "rm $folder/*"
}
failed=0

if [ -n "${PLAA_STORE_FILM:-}" ]; then
    mkdir -p "$shots/store"
    "$adb" shell wm size 1080x1920
    "$adb" shell settings put secure theme_customization_overlay_packages \
        "'{\"android.theme.customization.system_palette\":\"7048E8\",\"android.theme.customization.accent_color\":\"7048E8\",\"android.theme.customization.color_source\":\"preset\",\"android.theme.customization.theme_style\":\"TONAL_SPOT\"}'"
    sleep 6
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
    media() {
        echo "content://media/external/$1/media/$("$adb" shell content query \
            --uri "content://media/external/$1/media" --projection _id:_display_name |
            grep "$2" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)"
    }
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

    "$adb" shell wm size 2560x1440
    "$adb" shell wm density 320
    sleep 5
    fresh
    bar() {
        "$adb" shell dumpsys window | tr -d '\r' |
            sed -n "s/.*type=$1 frame=\[[0-9]*,\([0-9]*\)\]\[[0-9]*,\([0-9]*\)\].*/\1 \2/p" |
            awk '$2 > $1 { print $2 - $1; exit }'
    }
    top=$(bar statusBars)
    bottom=$(bar navigationBars)
    echo "the tablet's bars: ${top:=48} and ${bottom:=48}"
    up() { "$adb" shell input tap $(($1 * 2)) $(($2 * 2 + top)); }
    ends=$((672 * 2 - bottom))
    demo -e command clock -e hhmm 1000
    shot store/tablet-5-start
    show video 'Big Buck Bunny' 14
    up 640 300
    sleep 8
    shot store/tablet-1-playing
    up 838 48
    sleep 10
    shot store/tablet-3-export
    show video 'Big Buck Bunny' 14
    up 640 300
    sleep 8
    up 794 48
    sleep 5
    up 839 100
    sleep 12
    "$adb" shell input swipe 2096 "$ends" 1700 "$ends" 4000
    sleep 5
    "$adb" shell input swipe 276 "$ends" 660 "$ends" 4000
    sleep 8
    shot store/tablet-2-trimming
    show audio 'Big Buck Bunny' 12
    shot store/tablet-4-sound
    demo -e command exit
fi

if "$adb" logcat -d | grep 'a call to Java'; then
    failed=1
fi
exit "$failed"

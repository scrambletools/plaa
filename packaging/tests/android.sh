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
helpers=()
finish() {
    [ ${#helpers[@]} -eq 0 ] || kill "${helpers[@]}" 2>/dev/null || true
    timeout 20 "$adb" logcat -d >"$shots/log.txt" 2>/dev/null || true
    pid=$(timeout 5 "$adb" shell pidof "$app" | tr -d '\r') || true
    if [ -n "${pid:-}" ]; then
        timeout 20 "$adb" root >/dev/null 2>&1 || true
        sleep 2
        timeout 30 "$adb" shell debuggerd -b "$pid" >"$shots/threads.txt" 2>&1 || true
        echo "plaa's log:"
        grep -E " +$pid +[0-9]+ [A-Z] " "$shots/log.txt" | grep -v 'MESA\|gralloc\|HWUI\|EGL_emul' | tail -n 80 || true
    fi
    if grep -q 'AndroidRuntime: FATAL\|F DEBUG' "$shots/log.txt"; then
        echo "the crash:"
        grep 'AndroidRuntime\|F DEBUG\|F libc\|RustStd\|RustPanic\|linker' "$shots/log.txt" | head -n 60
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
at() { session | sed -n 's/.*, position=\([0-9]*\).*/\1/p'; }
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
"$adb" shell pm grant "$app" android.permission.POST_NOTIFICATIONS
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

keys=$("$adb" shell am instrument -w "$app/run.plaa.TryKeys" | tr -d '\r')
echo "$keys"
grep -q 'keys=good$' <<<"$keys" || { echo "keys are not kept" >&2; failed=1; }

if [ -n "${PLAA_ASSIST_TESTS:-}" ]; then
    "$adb" push "$PLAA_ASSIST_TESTS" /data/local/tmp/assist-tests >/dev/null
    "$adb" shell 'cd /data/local/tmp && chmod 755 assist-tests &&
        for file in /apex/com.android.conscrypt/cacerts/*; do cat "$file"; echo; done >authorities.pem &&
        SSL_CERT_FILE=$PWD/authorities.pem ./assist-tests --include-ignored --nocapture web::' ||
        { echo "the assistant does not reach a provider over https" >&2; failed=1; }
fi

press() {
    local spot left top right bottom
    "$adb" shell uiautomator dump /sdcard/window.xml >/dev/null || true
    spot=$("$adb" shell cat /sdcard/window.xml | tr '>' '\n' | grep -E "text=\"($1)\"" | head -1 |
        sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p') || true
    [ -n "$spot" ] || { echo "$1 is not on the screen" >&2; failed=1; return 1; }
    read -r left top right bottom <<<"$spot"
    tap $(((left + right) / 2)) $(((top + bottom) / 2)) 4 "$2"
}
choose() {
    local front
    press "$1" "$2" || return 0
    front=$("$adb" shell dumpsys activity activities | grep 'ResumedActivity') || true
    echo "$1: $front"
    if [ -z "$front" ] || grep -q "$app/" <<<"$front"; then
        echo "$1 opened nothing" >&2
        failed=1
    fi
}
fresh
tap 540 1095 3 open
choose Files picker
fresh
tap 540 1095 3 open
choose "Photo Library" library

fresh
tap 1005 208 4 settings
tap 854 653 4 assistant

color() {
    ffmpeg -v error -i "$shots/$1.png" -vf "crop=$2,scale=1:1:flags=area,format=rgb24" -f rawvideo - |
        od -An -tu1 | xargs
}
brightness() {
    local red green blue
    read -r red green blue <<<"$(color "$1" "${2:-40:40:20:300}")"
    echo $((red + green + blue))
}
fresh
shot light
"$adb" shell cmd uimode night yes
sleep 3
shot dark
fresh
shot dark-start
"$adb" shell settings put secure theme_customization_overlay_packages \
    "'{\"android.theme.customization.system_palette\":\"00B050\",\"android.theme.customization.accent_color\":\"00B050\",\"android.theme.customization.color_source\":\"preset\",\"android.theme.customization.theme_style\":\"VIBRANT\"}'"
sleep 6
shot green
"$adb" shell cmd uimode night no
sleep 3
shot light-again
for name in light dark dark-start green light-again; do
    echo "$name: brightness $(brightness "$name")"
done
if [ "$(brightness light)" -lt 600 ] || [ "$(brightness light-again)" -lt 600 ] ||
    [ "$(brightness dark)" -gt 200 ] || [ "$(brightness dark-start)" -gt 200 ]; then
    echo "plaa does not follow Android's dark theme" >&2
    failed=1
fi
below() { ffmpeg -v error -i "$shots/$1.png" -vf crop=iw:ih-400:0:200 -f md5 -; }
if [ "$(below dark-start)" = "$(below green)" ]; then
    echo "plaa does not follow Android's colors" >&2
    failed=1
fi

fresh
tap 540 1452 4 sound
tap 540 1740 4 recording
tap 540 1740 4 recorded
saved Music aac

fresh
tap 540 1810 8 camera
tap 540 1670 6 filming
tap 540 1670 5 filmed
saved Movies "h264 aac"

fresh
tap 540 1631 4 sharing
press 'Next|Start|Start now|Share screen|Start recording' shared || true
tap 540 1670 4 screen-recording
"$adb" shell dumpsys activity services "$app" | grep -m1 'ScreenService' || { echo "no screen is being recorded" >&2; failed=1; }
"$adb" shell dumpsys notification --noredact | grep "NotificationRecord.*$app" | grep -q 'channel=recording' ||
    { echo "no notification to stop the recording with" >&2; failed=1; }
"$adb" shell input swipe 540 1800 540 900 300
sleep 2
"$adb" shell am start -W -n "$app/run.plaa.PlaaActivity" >/dev/null
sleep 3
shot screen-recorder
tap 540 1545 6 screen-recorded
saved Movies h264
"$adb" logcat -d | grep -i 'RustStd\|avc.enc\|h264.enc\| E .*[cC]odec' | tail -n 30 || true

play() {
    fresh
    "$adb" shell am start -W -a android.intent.action.VIEW -t video/mp4 \
        -d "content://media/external/video/media/$id" --grant-read-uri-permission \
        -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 5
    "$adb" shell cmd media_session dispatch pause
    sleep 2
}

panel() {
    sleep 2
    shot "$1"
    if [ "$(brightness "$1" 60:60:200:1500)" -gt 600 ]; then is=open; else is=closed; fi
    echo "$1: the panel is $is"
    [ "$is" = "$2" ] || { echo "$1: the panel is not $2" >&2; failed=1; }
}
play
"$adb" shell input swipe 540 1500 540 900 250
panel swept-up open
"$adb" shell input swipe 540 400 540 800 250
panel swept-down closed
"$adb" shell input swipe 540 1500 540 900 250
panel swept-again open
"$adb" shell input tap 995 1050
panel crossed closed
"$adb" shell input swipe 540 1500 540 900 250
sleep 2
"$adb" shell input tap 450 1990
sleep 3
shot keyboard
"$adb" shell dumpsys input_method | grep -m1 -o 'mInputShown=[a-z]*' || true
"$adb" shell input keyevent KEYCODE_BACK
panel keyboard-gone open
"$adb" shell input keyevent KEYCODE_BACK
panel gone-back closed
"$adb" shell cmd media_session dispatch play
sleep 1
session | grep -qE 'state=(PLAYING|3)' || { echo "Back closed the video too" >&2; failed=1; }

clock() {
    local low high
    shot "$1"
    read -r low high <<<"$(ffmpeg -v error -i "$shots/$1.png" -vf crop=150:50:80:40,format=gray -f rawvideo - |
        od -An -v -tu1 -w1 | sort -n | sed -n '1p;$p' | xargs)"
    echo "$1: the clock is from $low to $high"
    [ $((high - low)) -gt 130 ] || { echo "$1: the clock is hard to read" >&2; failed=1; }
}
play
clock floating-light
"$adb" shell cmd uimode night yes
sleep 3
clock floating-dark
"$adb" shell cmd uimode night no
fresh
tap 1005 208 4 floating
tap 880 1640 3 docked
play
clock docked-light
"$adb" shell input swipe 540 1500 540 900 250
sleep 2
clock docked-panel-light
"$adb" shell cmd uimode night yes
sleep 3
clock docked-panel-dark
play
clock docked-dark
"$adb" shell cmd uimode night no
fresh
tap 1005 208 4 docked-settings
tap 880 1640 3 floating-again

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

here=$(cd "$(dirname "$0")" && pwd)
web=$(mktemp -d)
cp "$here/media/styled.ass" "$web/"
ffmpeg -v error -y -i "$shots/video.mp4" -i "$web/styled.ass" -map 0 -map 1 -c copy \
    -disposition:s:0 default "$web/styled.mkv"
ffmpeg -v error -y -i "$shots/video.mp4" -c copy -f dash "$web/video.mpd"
python3 -m http.server -d "$web" 8000 >"$shots/web.txt" 2>&1 &
helpers+=($!)
stream() {
    fresh
    "$adb" shell am start -W -a android.intent.action.VIEW -d "$1" -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 10
    shot "$2"
    read -r red green blue <<<"$(color "$2" 300:60:100:1300)"
    echo "$2: $red $green $blue"
    [ "$red" -gt 150 ] && [ "$green" -lt 90 ] || { echo "$2 does not play" >&2; failed=1; }
}
stream http://10.0.2.2:8000/styled.mkv styled
read -r red green blue <<<"$(color styled 800:60:100:940)"
echo "the styled box: $red $green $blue"
[ "$green" -gt 150 ] && [ "$red" -lt 90 ] || { echo "styled subtitles do not show" >&2; failed=1; }
stream http://10.0.2.2:8000/video.mpd dash
ffmpeg -v error -re -stream_loop -1 -i "$shots/video.mp4" -c copy -f mpegts \
    "srt://127.0.0.1:9000?mode=listener" >"$shots/srt.txt" 2>&1 &
helpers+=($!)
stream srt://10.0.2.2:9000 srt

python3 "$here/renderer.py" 8099 "$shots/tv.txt" "'$adb' shell -T nc {0} {1}" &
helpers+=($!)
play
tap 540 1800 1 cast-bars
tap 840 261 1 more
tap 869 681 7 cast-menu
tap 929 817 12 casting
cat "$shots/tv.txt" || true
if ! grep -q "^fetched $(stat -c %s "$shots/video.mp4")$" "$shots/tv.txt"; then
    echo "the TV did not get the video" >&2
    failed=1
fi

play
tap 540 1800 1 speed-bars
tap 837 2206 2 speed
tap 800 2069 2 next-frame
"$adb" shell cmd media_session dispatch play
sleep 2
floats() {
    "$adb" shell dumpsys activity activities | grep 'mode=pinned\|WindowingMode=pinned\|windowingMode=pinned' >/dev/null
}
# A slow emulator may hide the bars again before the menu opens.
for _ in 1 2 3; do
    "$adb" shell input tap 540 1800
    sleep 0.5
    tap 840 261 1 more-again
    tap 869 954 4 small-window
    if floats; then break; fi
    sleep 5
done
floats || { echo "plaa has no small window" >&2; failed=1; }
session | grep -qE 'state=(PLAYING|3)' || { echo "the small window does not play" >&2; failed=1; }
sleep 8
shot small-window-later
ffmpeg -v error -i "$shots/small-window-later.png" -vf "crop=iw:ih/2:0:ih/2,format=rgb24" -f rawvideo - | python3 -c '
import sys
pixels = sys.stdin.buffer.read()
red = sum(r > 200 and g < 60 and b < 60 for r, g, b in zip(pixels[0::3], pixels[1::3], pixels[2::3]))
print("the small window has", red, "red pixels")
sys.exit(red < 20000)' || { echo "the small window does not show the video" >&2; failed=1; }
"$adb" shell am start -W -n "$app/run.plaa.PlaaActivity" >/dev/null
sleep 3
shot small-window-back

"$adb" push "$shots/video.mp4" /sdcard/Movies/plaa-left.mp4 >/dev/null
"$adb" shell content call --uri content://media --method scan_volume --arg external_primary >/dev/null
left=$("$adb" shell content query --uri content://media/external/video/media \
    --projection _id --where "_display_name=\'plaa-left.mp4\'" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)
id=$left play
"$adb" shell cmd media_session dispatch play
sleep 15
"$adb" shell cmd media_session dispatch pause
sleep 2
was=$(at)
"$adb" shell input keyevent KEYCODE_HOME
sleep 2
id=$left play
now=$(at)
echo "left at $was ms, opened again at $now ms"
if [ "${was:-0}" -lt 12000 ] || [ "${now:-0}" -lt "$was" ]; then
    echo "plaa forgets where it was when Android ends it" >&2
    failed=1
fi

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
    up 794 48
    sleep 10
    shot store/tablet-3-export
    show video 'Big Buck Bunny' 14
    up 640 300
    sleep 8
    up 750 48
    sleep 5
    up 795 100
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

#!/bin/bash
# Google Play's pictures of plaa in each LANGUAGE, in OUT/LANGUAGE.
set -uo pipefail

apk=${1:?usage: android-pictures.sh APK FILM SOUND OUT LANGUAGE...}
film=$2
sound=$3
out=$4
shift 4
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
image="system-images;android-35;google_apis;x86_64"
bin="$ANDROID_HOME/cmdline-tools/latest/bin"
adb="$ANDROID_HOME/platform-tools/adb"
app=run.plaa.dev
export ANDROID_AVD_HOME="$HOME/.android/avd"
mkdir -p "$ANDROID_AVD_HOME"

printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --install emulator platform-tools "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name pictures --package "$image" --device pixel_tablet
"$ANDROID_HOME/emulator/emulator" -avd pictures -no-window -no-audio -no-snapshot -no-boot-anim \
    -cores 4 -memory 6144 -gpu swiftshader_indirect >"$out/emulator.txt" 2>&1 &
emulator=$!
trap '"$adb" logcat -d | grep -E "RustStd|AndroidRuntime: FATAL|F DEBUG" | tail -n 30; kill $emulator' EXIT
sh() { "$adb" shell "$@"; }
booted() {
    timeout 300 "$adb" wait-for-device || exit 1
    for _ in $(seq 150); do
        [ "$(sh getprop sys.boot_completed | tr -d '\r')" = 1 ] && break
        sleep 2
    done
    sleep 15
}
booted
sh settings put global enable_freeform_support 1
sh settings put global force_resizable_activities 1
"$adb" reboot
sleep 5
booted
"$adb" root >/dev/null
sleep 3
"$adb" wait-for-device

"$adb" install "$apk"
"$adb" push "$film" "/sdcard/Movies/Big Buck Bunny.mp4" >/dev/null
"$adb" push "$sound" "/sdcard/Music/Big Buck Bunny.m4a" >/dev/null
sh content call --uri content://media --method scan_volume --arg external_primary >/dev/null
sh settings put secure theme_customization_overlay_packages \
    "'{\"android.theme.customization.system_palette\":\"757575\",\"android.theme.customization.accent_color\":\"757575\",\"android.theme.customization.color_source\":\"preset\",\"android.theme.customization.theme_style\":\"MONOCHROMATIC\"}'"
sh settings put secure immersive_mode_confirmations confirmed
sh settings put global sysui_demo_allowed 1
demo() { sh am broadcast -a com.android.systemui.demo "$@" >/dev/null; }

media() {
    echo "content://media/external/$1/media/$(sh content query \
        --uri "content://media/external/$1/media" --projection _id:_display_name |
        grep 'Big Buck Bunny' | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)"
}
video=$(media video)
audio=$(media audio)

window=
fresh() {
    sh am force-stop $app
    sh am start -W ${window:+--windowingMode 5} -n "$app/run.plaa.PlaaActivity" >/dev/null
    sleep 5
    place
}
place() {
    [ -n "$window" ] || return 0
    local task
    task=$(sh am stack list | grep "$app/" | head -1 | sed -n 's/.*taskId=\([0-9]*\).*/\1/p')
    sh am task resize "$task" $window
    sleep 2
}
open() {
    sh am force-stop $app
    sh su 2000 am start -W ${window:+--windowingMode 5} -a android.intent.action.VIEW -t "$1/mp4" -d "$2" \
        --grant-read-uri-permission -n "$app/run.plaa.PlaaActivity" >/dev/null
    place
    for _ in $(seq 20); do
        sh dumpsys media_session | grep -A 25 "plaa $app" | grep -q 'state=PLAYING\|state=3' && break
        sleep 0.5
    done
    sleep "$3"
    [ "$1" = audio ] || sh cmd media_session dispatch pause
    sleep 2
}
tap() {
    local x=$1
    [ -z "$mirrored" ] || x=$((right + left - $1))
    sh input tap "$x" "$2"
}
# A button of the toolbar by its distance from the toolbar's end, and what lies under it.
button() { tap $((right - $1 * density / 160)) $((bar + ${2:-0} * density / 160)); }
shot() {
    "$adb" exec-out screencap -p >"$out/$language/$1.png"
    echo "$language $1 $(sh pidof $app)"
}
trim() {
    button 530
    sleep 4
    button 485 52
    sleep 7
    drag
}
drag() {
    "$adb" exec-out screencap -p >"$out/trim.png"
    local from to y
    read -r from to y < <(python3 "$here/trim-handles.py" "$out/trim.png")
    echo "$language handles ${from:-none} ${to:-} ${y:-}"
    [ -n "${from:-}" ] || return 0
    local part=$(((to - from) / 5))
    sh input swipe "$to" "$y" $((to - part)) "$y" 2000
    sleep 3
    sh input swipe "$from" "$y" $((from + part)) "$y" 2000
    sleep 5
}
screen() {
    sh wm size "$1"
    sh wm density "$2"
    density=$2
    left=$3
    right=$4
    bar=$5
    sleep 6
    demo -e command exit
    demo -e command enter
    demo -e command clock -e hhmm 1000
    demo -e command notifications -e visible false
    demo -e command battery -e level 100 -e plugged false
    demo -e command network -e wifi show -e fully true -e level 4 -e mobile hide
}
large() {
    open video "$video" 7
    tap 1280 600
    sleep 4
    shot "$1-1-playing"
    open video "$video" 11
    tap 1280 600
    sleep 3
    button 486
    sleep 6
    shot "$1-3-export"
    open video "$video" 11
    tap 1280 600
    sleep 3
    trim
    shot "$1-2-trimming"
}

sh input keyevent KEYCODE_HOME
for language in "$@"; do
    mkdir -p "$out/$language"
    mirrored=
    case $language in
        iw-IL) locale=he-IL ;;
        no-NO) locale=nb-NO ;;
        *) locale=$language ;;
    esac
    case $language in ar | fa | iw-IL | ur) mirrored=1 ;; esac
    sh setprop persist.sys.locale "$locale"

    window=
    screen 1080x1920 420 0 1080 187
    fresh
    shot phone-6-start
    open video "$video" 7
    tap 540 1350
    sleep 2
    shot phone-1-playing
    tap 954 1726
    sleep 6
    shot phone-2-full-screen
    open video "$video" 11
    tap 540 1350
    sleep 2
    button 245
    sleep 4
    shot phone-4-export
    open video "$video" 11
    tap 540 1350
    sleep 2
    button 289
    sleep 3
    button 244 52
    sleep 4
    drag
    shot phone-3-trimming
    open audio "$audio" 10
    shot phone-5-sound
    [ -z "${PHONE_ONLY:-}" ] || continue

    screen 2560x1440 320 0 2560 144
    fresh
    shot tablet-5-start
    large tablet
    open audio "$audio" 10
    shot tablet-4-sound

    screen 2560x1440 267 200 2360 226
    window="200 78 2360 1361"
    large desktop
    open video "$video" 7
    tap 1280 600
    sleep 3
    button 270
    sleep 6
    shot desktop-4-inspector
    open audio "$audio" 10
    shot desktop-5-sound
done

for language in "$@"; do
    for picture in "$out/$language"/desktop-*.png; do
        convert "$picture" -crop 2160x1283+200+78 +repage \
            \( -size 2160x1283 xc:black -fill white -draw 'roundrectangle 0,0,2159,1282,24,24' \) \
            -alpha off -compose CopyOpacity -composite "$out/window.png"
        convert "$here/../app-store/background.png" -resize 2560x1440! \
            \( "$out/window.png" -background black -shadow 60x30+0+20 \) -geometry +140+38 -composite \
            "$out/window.png" -geometry +200+78 -composite "$picture"
    done
    for picture in "$out/$language"/*.png; do
        convert "$picture" -quality 90 "${picture%.png}.jpg" && rm "$picture"
    done
done
rm -f "$out/window.png" "$out/trim.png"

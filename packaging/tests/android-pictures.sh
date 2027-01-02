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
    sleep "$3"
    [ "$1" = audio ] || sh cmd media_session dispatch pause
    sleep 2
}
keys() { sh input keycombination KEYCODE_CTRL_LEFT "KEYCODE_$1"; }
tap() { sh input tap "$1" "$2"; }
shot() {
    "$adb" exec-out screencap -p >"$out/$language/$1.png"
    echo "$language $1 $(sh pidof $app)"
}
trim() {
    keys T
    sleep 7
    "$adb" exec-out screencap -p >"$out/trim.png"
    local left right y
    read -r left right y < <(python3 "$here/trim-handles.py" "$out/trim.png")
    echo "$language handles ${left:-none} ${right:-} ${y:-}"
    [ -n "${left:-}" ] || return 0
    local part=$(((right - left) / 5))
    sh input swipe "$right" "$y" $((right - part)) "$y" 2000
    sleep 3
    sh input swipe "$left" "$y" $((left + part)) "$y" 2000
    sleep 5
}
screen() {
    sh wm size "$1"
    sh wm density "$2"
    sleep 6
    demo -e command enter
    demo -e command clock -e hhmm 1000
    demo -e command notifications -e visible false
    demo -e command battery -e level 100 -e plugged false
    demo -e command network -e wifi show -e fully true -e level 4 -e mobile hide
}
large() {
    open video "$video" "$wait"
    tap "$1" "$2"
    sleep 4
    shot "$3-1-playing"
    keys E
    sleep 5
    shot "$3-3-export"
    open video "$video" "$wait"
    tap "$1" "$2"
    sleep 3
    trim
    shot "$3-2-trimming"
}

sh input keyevent KEYCODE_HOME
wait=14
for language in "$@"; do
    mkdir -p "$out/$language"
    sh setprop persist.sys.locale "$language"

    window=
    screen 1080x1920 420
    fresh
    shot phone-6-start
    open video "$video" 9
    tap 540 1350
    sleep 2
    shot phone-1-playing
    sh input keyevent KEYCODE_F
    sleep 6
    shot phone-2-full-screen
    open video "$video" 12
    tap 540 1350
    sleep 2
    keys E
    sleep 4
    shot phone-4-export
    sh input keyevent KEYCODE_BACK
    sleep 2
    trim
    shot phone-3-trimming
    open audio "$audio" 12
    shot phone-5-sound

    screen 2560x1440 320
    fresh
    shot tablet-5-start
    large 1280 600 tablet
    open audio "$audio" 12
    shot tablet-4-sound

    screen 2560x1440 213
    window="200 120 2360 1380"
    large 1280 600 desktop
    open video "$video" "$wait"
    tap 1280 600
    sleep 2
    keys I
    sleep 5
    shot desktop-4-inspector
    open audio "$audio" 12
    shot desktop-5-sound
done

for language in "$@"; do
    for picture in "$out/$language"/desktop-*.png; do
        convert "$picture" -crop 2160x1260+200+120 +repage \
            \( -size 2160x1260 xc:black -fill white -draw 'roundrectangle 0,0,2159,1259,24,24' \) \
            -alpha off -compose CopyOpacity -composite "$out/window.png"
        convert "$here/../app-store/background.png" -resize 2560x1440! \
            \( "$out/window.png" -background black -shadow 60x30+0+20 \) -geometry +140+50 -composite \
            "$out/window.png" -geometry +200+90 -composite "$picture"
    done
    for picture in "$out/$language"/*.png; do
        convert "$picture" -quality 90 "${picture%.png}.jpg" && rm "$picture"
    done
done
rm -f "$out/window.png" "$out/trim.png"

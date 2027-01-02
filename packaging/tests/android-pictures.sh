#!/bin/bash
# Google Play's pictures of plaa in each LANGUAGE, in OUT/LANGUAGE/images. DEVICES picks some, and TWELFTHS sets how large the large ones are: film stays black in the emulator above 9.
set -uo pipefail

apk=${1:?usage: android-pictures.sh APK FILMS OUT LANGUAGE...}
films=$2
devices=${DEVICES:-phone tablet desktop}
out=$3
shift 3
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
    -cores 4 -memory 8192 -gpu swiftshader_indirect >"$out/emulator.txt" 2>&1 &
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
ffmpeg -v error -y -i "$films/wide.mp4" -vf scale=-2:1080 -preset veryfast -crf 18 -c:a copy "$out/small.mp4"
sh mkdir -p /sdcard/Movies/Tall /sdcard/Movies/Small
"$adb" push "$films/wide.mp4" "/sdcard/Movies/Big Buck Bunny.mp4" >/dev/null
"$adb" push "$films/tall.mp4" "/sdcard/Movies/Tall/Big Buck Bunny.mp4" >/dev/null
"$adb" push "$out/small.mp4" "/sdcard/Movies/Small/Big Buck Bunny.mp4" >/dev/null
"$adb" push "$films/sound.m4a" "/sdcard/Music/Big Buck Bunny.m4a" >/dev/null
sh content call --uri content://media --method scan_volume --arg external_primary >/dev/null
sh settings put secure immersive_mode_confirmations confirmed
sh settings put global sysui_demo_allowed 1
demo() { sh am broadcast -a com.android.systemui.demo -e command "$@" >/dev/null; }

media() {
    echo "content://media/external/$1/media/$(sh content query --uri "content://media/external/$1/media" \
        --projection _id:_data | grep "$2/Big Buck Bunny" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1)"
}
wide=$(media video Movies)
tall=$(media video Tall)
small=$(media video Small)
sound=$(media audio Music)

# Opens a file, VISUALIZER and APPEARANCE set, and pauses a film after SECONDS.
open() {
    local kind=$1 uri=$2 seconds=$3 visualizer=${4:-spectrum} appearance=${5:-light} home
    sh am force-stop $app
    home=$(sh run-as $app pwd | tr -d '\r')
    cat >"$out/settings.toml" <<TOML
appearance = "$appearance"
system-accent = false
accent-color = "#757575"
overlay-delay = 10.0
animations = false
resume = false
folder-playlists = false
visualizer = "$visualizer"
TOML
    "$adb" push "$out/settings.toml" /data/local/tmp/settings.toml >/dev/null
    sh run-as $app mkdir -p files/.config
    sh chmod 644 /data/local/tmp/settings.toml
    sh run-as $app cp /data/local/tmp/settings.toml files/.config/plaa-dev.toml
    sh su 2000 am start -W ${window:+--windowingMode 5} -a android.intent.action.VIEW -t "$kind/mp4" -d "$uri" \
        --grant-read-uri-permission -n "$app/run.plaa.PlaaActivity" >/dev/null
    if [ -n "$window" ]; then
        sh am task resize "$(sh am stack list | grep "$app/" | head -1 |
            sed -n 's/.*taskId=\([0-9]*\).*/\1/p')" $window
    fi
    for _ in $(seq 40); do
        sh dumpsys media_session | grep -A 25 "plaa $app" | grep -q 'state=PLAYING\|state=3' && break
        sleep 0.5
    done
    sleep "$seconds"
    visible
    [ "$kind" = audio ] || sh cmd media_session dispatch pause
    visible || sh "logcat -d -t 200 --pid=\$(pidof $app)"
}
visible() {
    for _ in $(seq 10); do
        sleep "$slow"
        "$adb" exec-out screencap -p >"$out/trim.png"
        [ "$(convert "$out/trim.png" -gravity center -crop 50%x50%+0+0 -resize 1x1! -format '%[fx:int(255*mean)]' info:)" -gt 6 ] &&
            return
    done
    return 1
}
# Places are in dp, from the window's end and from the toolbar's middle.
tap() {
    local x=$((right - $1 * density / 160))
    [ -z "$mirrored" ] || x=$((right + left - x))
    sh input tap "$x" $((bar + $2 * density / 160))
    sleep $((slow * ${3:-2}))
}
# Opens a film and stops it at SECONDS of its minute.
film() {
    open video "$1" 2
    tap $((width / 2)) 250
    tap $((width - from - (to - from) * $2 / 60)) "$slider" 8
}
shot() {
    local file="$out/$language/images/$folder/$1.png"
    mkdir -p "$(dirname "$file")"
    "$adb" exec-out screencap -p >"$file"
    echo "$language $folder $1 $(sh pidof $app) $(identify -format '%wx%h' "$file")"
}
drag() {
    sh input motionevent DOWN "$1" "$3"
    for place in 1 2 3 4; do
        sh input motionevent MOVE $(($1 + ($2 - $1) * place / 4)) "$3"
        sleep 1
    done
    sh input motionevent UP "$2" "$3"
}
handles() {
    "$adb" exec-out screencap -p >"$out/trim.png"
    local first last y
    read -r first last y < <(python3 "$here/trim-handles.py" "$out/trim.png" $(((density + 160) / 320)))
    echo "$language handles ${first:-none} ${last:-} ${y:-}"
    [ -n "${first:-}" ] || return 0
    local step=$(((last - first) / 5))
    drag "$last" $((last - step)) "$y"
    sleep $((slow * 4))
    drag "$first" $((first + step)) "$y"
    sleep $((slow * 8))
}
# SIZE DENSITY LEFT RIGHT TOOLBAR WIDTH, then the slider: FROM TO HEIGHT
screen() {
    local size
    size="$((${1%x*} * part / 12))x$((${1#*x} * part / 12))"
    sh wm size "$size"
    density=$(($2 * part / 12)) left=$(($3 * part / 12)) right=$(($4 * part / 12)) bar=$(($5 * part / 12))
    width=$6 from=$7 to=$8 slider=$9
    sh wm density "$density"
    sleep 10
    sh wm size
    demo exit
    demo enter
    demo clock -e hhmm 1000
    demo notifications -e visible false
    demo battery -e level 100 -e plugged false
    demo network -e wifi show -e fully true -e level 4 -e mobile hide
}
pictures() {
    local film=$1 moment=$2
    shift 2
    [ "$film" = "$tall" ] && export=$tall || export=$small
    film "$film" "$moment"
    shot 1-playing
    film "$film" 12
    tap "$1" 0
    tap "$2" 52 4
    handles
    shot 2-trimming
    film "$export" 15
    tap "$3" 0 8
    shot 3-export
    for _ in 1 2 3; do
        film "$wide" 11
        [ -z "${5:-}" ] || tap "$5" 0 3
        tap "$4" "${6:-0}" 3
        "$adb" exec-out screencap -p >"$out/trim.png"
        [ "$(convert "$out/trim.png" -crop "50x200+$((right - 150))+$((bar + 400 * density / 160))" -resize 1x1! \
            -format '%[fx:int(255*mean)]' info:)" -gt 190 ] && break
    done
    shot 4-inspector
    open audio "$sound" 4 prism dark
    tap $((width / 2)) 250 1
    shot 5-prism
    [ "$folder" != phoneScreenshots ] || sh wm density 660
    open audio "$sound" 12
    tap $((width / 2)) 250 1
    [ "$folder" = phoneScreenshots ] || tap $(($4 - 44)) 0 3
    shot 6-sound
}

sh input keyevent KEYCODE_HOME
for language in "$@"; do
    mirrored=
    case $language in
        iw-IL) locale=he-IL ;;
        no-NO) locale=nb-NO ;;
        *) locale=$language ;;
    esac
    case $language in ar | fa | iw-IL | ur) mirrored=1 ;; esac
    sh setprop persist.sys.locale "$locale"

    window=
    part=12
    if [[ $devices = *phone* ]]; then
        folder=phoneScreenshots
        slow=3
        screen 2160x3840 840 0 2160 374 411 70 336 516
        pictures "$tall" 40 289 244 245 80 88 212
    fi

    part=${TWELFTHS:-9}
    slow=5
    if [[ $devices = *tablet* ]]; then
        folder=tenInchScreenshots
        screen 7680x4320 960 0 7680 432 1280 210 983 568
        pictures "$wide" 40 530 485 486 270
    fi

    [[ $language = en-US && $devices = *desktop* ]] || continue
    folder=desktopScreenshots
    screen 7680x4320 801 600 7080 678 1294 200 987 631
    at() { echo $(($1 * part / 12)); }
    window="$(at 600) $(at 234) $(at 7080) $(at 4083)"
    pictures "$wide" 40 530 485 486 270
    for picture in "$out/$language/images/$folder"/*.png; do
        convert "$picture" -crop "$(at 6480)x$(at 3849)+$(at 600)+$(at 234)" +repage \
            \( -size "$(at 6480)x$(at 3849)" xc:black -fill white \
            -draw "roundrectangle 0,0,$(at 6479),$(at 3848),$(at 72),$(at 72)" \) \
            -alpha off -compose CopyOpacity -composite "$out/window.png"
        convert "$here/../app-store/background.png" -resize "$(at 7680)x$(at 4320)!" \
            \( "$out/window.png" -background black -shadow "60x$(at 90)+0+$(at 60)" \) \
            -geometry "+$(at 420)+$(at 114)" -composite \
            "$out/window.png" -geometry "+$(at 600)+$(at 234)" -composite "$picture"
    done
done
find "$out" -path '*/images/*' -name '*.png' | while read -r picture; do
    convert "$picture" -sampling-factor 4:2:0 -quality 88 "${picture%.png}.jpg" && rm "$picture"
done
for folder in "$out"/*/images/tenInchScreenshots; do
    [ -d "$folder" ] || continue
    mkdir -p "$folder/../sevenInchScreenshots"
    for picture in "$folder"/*.jpg; do
        convert "$picture" -resize 3840x2160 -quality 90 "$folder/../sevenInchScreenshots/$(basename "$picture")"
    done
done
rm -f "$out/small.mp4" "$out/window.png" "$out/trim.png" "$out/settings.toml"

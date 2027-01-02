#!/bin/bash
set -uo pipefail
apk=$1; shots=$2; film=$3; mkdir -p "$shots"
image="system-images;android-35;google_apis;x86_64"
bin="$ANDROID_HOME/cmdline-tools/latest/bin"; adb="$ANDROID_HOME/platform-tools/adb"; app=run.plaa.dev
export ANDROID_AVD_HOME="$HOME/.android/avd"; mkdir -p "$ANDROID_AVD_HOME"
printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --install emulator platform-tools "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name plaa --package "$image" --device pixel_7
"$ANDROID_HOME/emulator/emulator" -avd plaa -no-window -no-audio -no-snapshot -no-boot-anim -cores 4 -memory 6144 -gpu swiftshader_indirect >"$shots/emulator.txt" 2>&1 &
emulator=$!; trap '"$adb" logcat -d | grep -E "RustStd|AndroidRuntime|F DEBUG| W plaa|E plaa" | tail -n 60; kill $emulator' EXIT
timeout 300 "$adb" wait-for-device || exit 1
for _ in $(seq 150); do [ "$("$adb" shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break; sleep 2; done
sh() { "$adb" shell "$@"; }
sleep 20
"$adb" install "$apk"
"$adb" push "$film" "/sdcard/Movies/Big Buck Bunny.mp4" >/dev/null
sh content call --uri content://media --method scan_volume --arg external_primary >/dev/null
sh settings put global heads_up_notifications_enabled 0
sh settings put system show_touches 1
sh settings put secure immersive_mode_confirmations confirmed
sh settings put global sysui_demo_allowed 1
demo() { sh am broadcast -a com.android.systemui.demo "$@" >/dev/null; }
demo -e command enter; demo -e command clock -e hhmm 1000; demo -e command battery -e level 100 -e plugged false; demo -e command network -e wifi show -e fully true -e level 4 -e mobile hide

for key in $(sh cmd notification list | tr -d '\r' | grep '|android|'); do sh "cmd notification snooze --for 7200000 '$key'"; done
live=; started=
shot() { [ -n "$live" ] || { "$adb" exec-out screencap -p >"$shots/$take-$1.png"; echo "== $take-$1 $(sh pidof $app)"; }; }
mark() { [ -z "$live" ] || echo "mark $take $(echo "$(date +%s.%N) - $started" | bc) $*"; }
since() { echo "$(date +%s.%N) - $started" | bc; }
touch_() {
    local from; from=$([ -z "$live" ] || since)
    sh input tap $1 $2; [ -z "$live" ] || echo "mark $take tap $from $(since) $1 $2"
}
find() {
    local l t r b
    for _ in 1 2 3 4 5 6; do
        sh uiautomator dump /sdcard/w.xml >/dev/null 2>&1
        read -r l t r b < <(sh cat /sdcard/w.xml | tr '>' '\n' | grep -E "(text|content-desc)=\"($1)\"" | head -1 | sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p')
        if [ -n "${l:-}" ]; then
            echo "$take $1 at $(((l + r) / 2)) $(((t + b) / 2))"; touch_ $(((l + r) / 2)) $(((t + b) / 2)); return
        fi
        sleep 1
    done
    echo "no $1 on the screen; there is: $(sh cat /sdcard/w.xml | grep -oE '(text|content-desc)="[^"]+"' | tr '\n' ' ' | cut -c1-900)"
}
playback() {
    take=playback
    mark "plaa opens"; sh am start -W -n $app/run.plaa.PlaaActivity >/dev/null; sleep 5; shot start
    mark "The user taps Open and picks a video"; touch_ 540 1095; sleep 2; shot open
    touch_ 400 1228; sleep 5; shot library
    find 'Big Buck Bunny.mp4'; sleep 2; mark "The video plays"; sleep 6; shot playing
    mark "The user leaves plaa: it plays on, with its controls in the notifications"; sh input keyevent KEYCODE_HOME; sleep 4; shot home
    sh cmd statusbar expand-notifications; sleep 6; shot shade
    sh dumpsys activity services $app | grep -E 'ServiceRecord|isForeground|types=' | head -6
    mark "Pausing and playing from the notification"; touch_ 932 747; sleep 3; shot paused
    touch_ 932 747; sleep 4; shot resumed
    mark "Tapping it opens plaa again"; touch_ 400 690; sleep 6; shot back
    mark "Pausing in plaa ends playback in the background"; touch_ 540 1300; sleep 2; touch_ 237 2203; sleep 4; shot controls
    mark end
}
recording() {
    take=recording
    sh am start -W -n $app/run.plaa.PlaaActivity >/dev/null; mark "The user taps Record Screen"; sleep 3; shot start
    touch_ 540 1631; sleep 4; shot notifications
    mark "Android asks about notifications, then about sharing the screen"; find 'Allow'; sleep 4; shot sharing
    find 'Start|Share screen|Next'; sleep 6; shot recorder
    mark "The user adds the microphone"; touch_ 540 1316; sleep 3; shot sounds
    touch_ 540 1640; sleep 4; shot microphone
    find 'While using the app'; sleep 6; shot hearing
    mark "Record starts it, and plaa goes behind"; touch_ 540 1771; sleep 6; shot recording
    sh dumpsys activity services $app | grep -E 'ServiceRecord|isForeground|types=' | head -6
    mark "The screen and the microphone are recorded while other apps are used"
    sh am start -a android.settings.SETTINGS >/dev/null; sleep 5; sh input swipe 540 1700 540 700 600; sleep 3; shot drawer
    sh input keyevent KEYCODE_HOME; sleep 2
    mark "The notification shows for as long as it records, and stops it"
    sh cmd statusbar expand-notifications; sleep 4; shot shade
    sh dumpsys notification --noredact | grep "NotificationRecord.*$app"
    find 'Stop recording'; sleep 3; shot stopped
    sh cmd statusbar collapse; sleep 1
    mark "The recording is saved on the phone"
    sh am start -W -n $app/run.plaa.PlaaActivity >/dev/null; sleep $((live ? 10 : 5)); shot saved
    mark end
}
refused() {
    take=refused
    sh am start -W -n $app/run.plaa.PlaaActivity >/dev/null; sleep 4
    touch_ 540 1631; sleep 3; find 'Allow'; sleep 3; find 'Start'; sleep 6
    touch_ 540 1316; sleep 3; touch_ 540 1640; sleep 4
    find 'Don.t allow'; sleep 4; shot after
}
clean() { sh am force-stop $app; sh pm clear $app >/dev/null; sh "rm -rf /sdcard/Movies/plaa*"; sh input keyevent KEYCODE_HOME; sleep 3; }
for flow in playback recording; do
    clean; $flow
    sh "ls -lR /sdcard/Movies"
    for file in $(sh "ls /sdcard/Movies/plaa*/* 2>/dev/null" | tr -d '\r' | tr ' ' '?'); do "$adb" exec-out "cat $file" >"$shots/saved.mp4"; ffprobe -v error -show_entries stream=codec_name,duration -of csv=p=0 "$shots/saved.mp4"; done
    clean; live=1
    "$adb" shell screenrecord --bit-rate 8000000 --time-limit 170 /sdcard/take.mp4 & rec=$!
    sleep 2; started=$(date +%s.%N)
    $flow
    sh pkill -INT screenrecord; wait $rec; sleep 2
    "$adb" pull /sdcard/take.mp4 "$shots/$flow-raw.mp4" >/dev/null; live=
    ffprobe -v error -show_entries format=duration -of csv=p=0 "$shots/$flow-raw.mp4" | sed "s/^/length $flow /"
    ffmpeg -v error -y -i "$shots/$flow-raw.mp4" -vf scale=720:-2,fps=30 -c:v libx264 -crf 23 -preset slow -pix_fmt yuv420p "$shots/$flow.mp4"
done
clean; refused
exit 0

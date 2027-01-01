#!/bin/bash
set -uo pipefail
apk=$1; shots=$2; mkdir -p "$shots"
kind=$3; channel=$4; shift 4
if [ $kind = desktop0 ]; then image="system-images;android-37.0;android-desktop;x86_64"; device=desktop_medium; elif [ $kind = desktop ]; then image="system-images;android-37.1;android-desktop;x86_64"; device=desktop_medium; else image="system-images;android-35;google_apis;x86_64"; device=pixel_tablet; fi
bin="$ANDROID_HOME/cmdline-tools/latest/bin"; adb="$ANDROID_HOME/platform-tools/adb"; app=run.plaa.dev
export ANDROID_AVD_HOME="$HOME/.android/avd"; mkdir -p "$ANDROID_AVD_HOME"
printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --channel=$channel --install emulator platform-tools "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name desk --package "$image" --device $device
sed -i "/^hw.lcd\.\(width\|height\|density\)=/d;/^hw.cpu.ncore/d;/^hw.keyboard=/d;/^disk.dataPartition.size/d" "$ANDROID_AVD_HOME/desk.avd/config.ini"
printf "hw.lcd.width=1920\nhw.lcd.height=1200\nhw.lcd.density=160\nhw.cpu.ncore=4\nhw.keyboard=yes\ndisk.dataPartition.size=4G\n" >>"$ANDROID_AVD_HOME/desk.avd/config.ini"
"$ANDROID_HOME/emulator/emulator" -avd desk -no-window -no-audio -no-snapshot -no-boot-anim -memory 6144 "$@" >"$shots/emulator.txt" 2>&1 &
emulator=$!
trap '"$adb" logcat -d >"$shots/log.txt"; grep -E "RustStd|AndroidRuntime|F DEBUG|plaa" "$shots/log.txt" | tail -n 120; grep -iE "F system_server|FATAL EXCEPTION|F DEBUG|Abort message|watchdog|gralloc.*rror|vulkan.*rror|System zygote died" "$shots/log.txt" | head -60; tail -20 "$shots/emulator.txt"; kill $emulator' EXIT
timeout 400 "$adb" wait-for-device || exit 1
for _ in $(seq 200); do [ "$("$adb" shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break; sleep 2; done
echo "booted after $SECONDS s"; sleep 20
sh() { "$adb" shell "$@"; }
shot() { "$adb" exec-out screencap -p >"$shots/$1.png"; echo "== $1 alive: $(sh pidof $app)"; }
if [ $kind = tablet ]; then sh settings put global enable_freeform_support 1; sh settings put global force_resizable_activities 1; sh wm set-display-windowing-mode 5; fi
sh wm size; sh wm density; sh pm list features | grep -iE 'pc|desktop|freeform|touch|picture'; sh getprop ro.build.version.release_or_codename
"$adb" root; sleep 5; "$adb" wait-for-device
pid=$(sh pidof system_server); shot 00-health; sleep 20; shot 00-health
n=$("$adb" logcat -d | grep -c 'hasReadColorBufferDma')
echo "HEALTH server $pid -> $(sh pidof system_server) aborts $n shot $(stat -c %s "$shots/00-health.png")"
{ [ "$n" = 0 ] && [ -n "$pid" ] && [ "$pid" = "$(sh pidof system_server)" ]; } || exit 3
"$adb" install "$apk"
ffmpeg -v error -y -f lavfi -i "testsrc2=s=1280x720:r=30:d=120" -f lavfi -i "sine=440:d=120" -c:v libx264 -pix_fmt yuv420p -c:a aac "$shots/video.mp4"
"$adb" push "$shots/video.mp4" /sdcard/Movies/plaa-test.mp4
sh content call --uri content://media --method scan_volume --arg external_primary
shot 01-home
sh am start -W -n $app/run.plaa.PlaaActivity; sleep 12; shot 02-start
task() { sh dumpsys activity activities | grep -m1 -oE "Task\{[^}]*$app[^}]*\}"; }
tid() { sh am stack list | grep -B0 "$app/" | head -1 | sed -n 's/.*taskId=\([0-9]*\).*/\1/p'; }
echo "TASK $(task)"; sh am stack list | grep -B2 "$app/"; t=$(tid); echo "tid=$t"
sh dumpsys window displays | grep -E "$app|mBounds|captionBar|caption" | head -30
sh dumpsys window windows | grep -A12 "Window{.*$app" | head -60
sh dumpsys input | grep -iE "^ *[0-9]+: |mouse|pointer" | head -40
for s in "100 100 1700 1000" "200 100 800 900" "100 100 540 500" "0 0 1920 1080"; do
  sh am task resize "$t" $s; sleep 4; shot "03-size-$(tr ' ' - <<<"$s")"
  sh am stack list | grep -B2 "$app/" | head -4
done
sh am task resize "$t" 200 100 1500 900; sleep 3
id=$(sh content query --uri content://media/external/video/media --projection _id --where "_display_name=\'plaa-test.mp4\'" | sed -n 's/.*_id=\([0-9]*\).*/\1/p' | head -1); echo "id=$id"
sh am start -W -a android.intent.action.VIEW -t video/mp4 -d content://media/external/video/media/$id --grant-read-uri-permission -n $app/run.plaa.PlaaActivity
sleep 10; shot 04-video
state() { sh dumpsys media_session | grep -A 25 "$app" | grep -m1 'state=PlaybackState' | grep -oE 'state=[A-Z0-9()]*|position=[0-9]*' | xargs; }
echo "playing: $(state)"
sh input keyevent KEYCODE_SPACE; sleep 2; echo "space: $(state)"; shot 05-space
sh input keyevent KEYCODE_SPACE; sleep 1; echo "space: $(state)"
sh input keyevent KEYCODE_DPAD_RIGHT; sleep 2; echo "right: $(state)"
sh input keyevent KEYCODE_F; sleep 3; shot 06-key-f
sh input keyevent KEYCODE_ESCAPE; sleep 3; shot 07-escape; task
sleep 4; shot 08-idle
sh input mouse tap 850 500; sleep 1; echo "left click: $(state)"; shot 09-left-click
sleep 5
sh 'input mouse scroll 850 500 --axis VSCROLL,-3'; sleep 1; shot 10-wheel
cat >"$shots/ui.py" <<'P'
import json,sys
print(json.dumps({"id":1,"command":"register","name":"Mouse","vid":0x18d1,"pid":0xabcd,"bus":"usb","configuration":[{"type":"UI_SET_EVBIT","data":["EV_KEY","EV_REL"]},{"type":"UI_SET_KEYBIT","data":["BTN_LEFT","BTN_RIGHT","BTN_MIDDLE"]},{"type":"UI_SET_RELBIT","data":["REL_X","REL_Y","REL_WHEEL"]}]}))
def ev(*e): print(json.dumps({"id":1,"command":"inject","events":[x for a in e for x in a]+["EV_SYN","SYN_REPORT",0]}))
def wait(ms): print(json.dumps({"id":1,"command":"delay","duration":ms}))
wait(1500)
for _ in range(30): ev(["EV_REL","REL_X",3],["EV_REL","REL_Y",2]); wait(20)
wait(3000)
ev(["EV_REL","REL_WHEEL",1]); wait(1500)
ev(["EV_KEY","BTN_RIGHT",1]); wait(80); ev(["EV_KEY","BTN_RIGHT",0]); wait(4000)
for _ in range(20): ev(["EV_REL","REL_X",-3]); wait(20)
wait(3000)
P
python3 "$shots/ui.py" >"$shots/mouse.json"; "$adb" push "$shots/mouse.json" /data/local/tmp/mouse.json
sleep 4; shot 11-before-hover
( sh 'uinput /data/local/tmp/mouse.json' & ) ; sleep 3.5; shot 12-hover; sh dumpsys input | grep -iE "cursor|pointerIcon|Pointer.*position" | head -12; sleep 2.5; shot 13-wheel-real; sleep 2; shot 14-right-click
sleep 8
sh input keyevent KEYCODE_ESCAPE; sleep 2
sh input keycombination KEYCODE_CTRL_LEFT KEYCODE_O; sleep 5; shot 15-ctrl-o; sh dumpsys activity activities | grep ResumedActivity
sh uiautomator dump /sdcard/w.xml; sh cat /sdcard/w.xml | tr '>' '\n' | grep -oE 'text="[^"]+"|content-desc="[^"]+"' | head -40
sh input keyevent KEYCODE_ESCAPE; sleep 2; shot 16-after
sh am start -W -n $app/run.plaa.PlaaActivity -f 0x18080000; sleep 4; sh am stack list | grep -c "$app/"; shot 17-second
sh cmd package query-activities --brief -a android.intent.action.VIEW -t video/mp4 -d content://x/y
sh 'am start -W -a android.intent.action.VIEW -t vnd.android.document/directory -d content://com.android.externalstorage.documents/document/primary:Movies'; sleep 6; shot 18-files
sh uiautomator dump /sdcard/w.xml; sh cat /sdcard/w.xml | tr '>' '\n' | grep -i plaa-test

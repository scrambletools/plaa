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
"$ANDROID_HOME/emulator/emulator" -avd desk -no-window -no-audio -no-snapshot -no-boot-anim -verbose -memory 6144 "$@" >"$shots/emulator.txt" 2>&1 &
emulator=$!
trap '"$adb" logcat -d >"$shots/log.txt"; grep -E "RustStd|AndroidRuntime|F DEBUG|plaa" "$shots/log.txt" | tail -n 120; grep -iE "F system_server|FATAL EXCEPTION|F DEBUG|Abort message|watchdog|gralloc.*rror|vulkan.*rror|System zygote died" "$shots/log.txt" | head -60; tail -20 "$shots/emulator.txt"; kill $emulator' EXIT
timeout 400 "$adb" wait-for-device || exit 1
head -c 20000000 "$shots/emulator.txt" | grep -iE "version|feature|directmem|vulkan|renderer|gles|gpu" | head -80
sleep 25; n=$("$adb" logcat -d | grep -c hasReadColorBufferDma); echo "early aborts $n"; [ "$n" = 0 ] || { grep -iE "directmem|renderer|ReadColor|feature" "$shots/emulator.txt" | head -80; exit 4; }
for _ in $(seq 200); do [ "$("$adb" shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break; sleep 2; done
echo "booted after $SECONDS s"; sleep 20
sh() { "$adb" shell "$@"; }
shot() { "$adb" exec-out screencap -p >"$shots/$1.png"; echo "== $1 alive: $(sh pidof $app)"; }
sh settings put global enable_freeform_support 1; sh settings put global force_resizable_activities 1; sh settings put secure immersive_mode_confirmations confirmed
[ $kind = tablet ] && { "$adb" reboot; sleep 5; "$adb" wait-for-device; for _ in $(seq 100); do [ "$(sh getprop sys.boot_completed | tr -d '\r')" = 1 ] && break; sleep 2; done; sleep 15; }
sh wm size; sh wm density; sh pm list features | grep -iE 'pc|desktop|freeform|touch|picture'; sh getprop ro.build.version.release_or_codename
pid=$(sh pidof system_server); shot 00-health; sleep 20; shot 00-health
n=$("$adb" logcat -d | grep -c 'hasReadColorBufferDma')
echo "HEALTH server $pid -> $(sh pidof system_server) aborts $n shot $(stat -c %s "$shots/00-health.png")"
{ [ "$n" = 0 ] && [ -n "$pid" ] && [ "$pid" = "$(sh pidof system_server)" ]; } || exit 3
"$adb" install "$apk"; sh pm grant $app android.permission.POST_NOTIFICATIONS
ffmpeg -v error -y -f lavfi -i "testsrc2=s=1280x720:r=30:d=300" -f lavfi -i "sine=440:d=300" -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac "$shots/video.mp4"
"$adb" push "$shots/video.mp4" /data/local/tmp/plaa-test.mp4 >/dev/null
me=$(sh am get-current-user | tr -d '\r'); echo "user $me"
ffmpeg -v error -y -i "$shots/video.mp4" -t 60 -c:v mpeg4 -q:v 4 -c:a copy "$shots/soft.mp4"; ffmpeg -v error -y -i "$shots/video.mp4" -t 60 -vn -c:a copy "$shots/sound.mp4"; "$adb" push "$shots/sound.mp4" /data/local/tmp/plaa-sound.mp4 >/dev/null; "$adb" push "$shots/soft.mp4" /data/local/tmp/plaa-soft.mp4 >/dev/null
"$adb" root >/dev/null; sleep 4; "$adb" wait-for-device
sh "mkdir -p /data/media/$me/Movies; cp /data/local/tmp/plaa-*.mp4 /data/media/$me/Movies/; chown -R media_rw:media_rw /data/media/$me/Movies; chmod 664 /data/media/$me/Movies/*.mp4; ls -l /data/media/$me/Movies"
"$adb" unroot >/dev/null; sleep 4; "$adb" wait-for-device
sh content call --user $me --uri content://media --method scan_volume --arg external_primary >/dev/null
free=; [ $kind = tablet ] && free="--windowingMode 5"
tid() { sh am stack list | grep "$app/" | head -1 | sed -n 's/.*taskId=\([0-9]*\).*/\1/p'; }
bounds() { sh am stack list | grep "$app/" | grep -oE 'bounds=[^ ]*' | tr '\n' ' '; }
state() { sh dumpsys media_session | grep -A 25 "$app" | grep -m1 'state=PlaybackState' | grep -oE 'PLAYING|PAUSED|STOPPED|NONE|position=[0-9]*' | head -2 | xargs; }
sh am start -W $free -n $app/run.plaa.PlaaActivity; sleep 12; shot 02-start; t=$(tid); echo "tid=$t $(bounds)"
for s in "100 100 1700 1000" "200 100 800 900" "100 100 540 700" "100 100 400 400"; do
  sh am task resize "$t" $s; sleep 4; shot "03-size-$(tr ' ' - <<<"$s")"; echo "$(bounds)"
done
sh am task resize "$t" 200 100 1500 900; sleep 3
find() { sh uiautomator dump /data/local/tmp/w.xml >/dev/null 2>&1; sh cat /data/local/tmp/w.xml | tr '>' '\n' | grep -E "text=\"$1\"" | grep -oE 'bounds="[^"]*"' | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}'; }
words() { sh uiautomator dump /data/local/tmp/w.xml >/dev/null 2>&1; sh cat /data/local/tmp/w.xml | tr '>' '\n' | grep -oE 'text="[^"]+"' | tr '\n' ' '; echo; }
sh 'am start -W -a android.intent.action.VIEW -t vnd.android.document/directory -d content://com.android.externalstorage.documents/document/primary:Movies' >/dev/null; sleep 6; shot 04-files
at=$(find plaa-test.mp4); echo "file at $at"; words
sh input tap $at; sleep 6; shot 04-opening; words
for w in "plaa dev" "Just once" "JUST ONCE"; do at=$(find "$w"); [ -n "$at" ] && { sh input tap $at; sleep 4; }; done
sleep 6; shot 04-video; echo "opened: $(state) $(bounds)"
"$adb" logcat -d | grep -iE "goldfish|ccodec|mediacodec|c2\.|gralloc|RustStd" | tail -60
open() { sh 'am start -W -a android.intent.action.VIEW -t vnd.android.document/directory -d content://com.android.externalstorage.documents/document/primary:Movies' >/dev/null; sleep 5; sh input tap $(find "$1"); sleep 6; sh input tap $(find "$2"); sleep 3; at=$(find "Just once"); [ -n "$at" ] && sh input tap $at; sleep 9; }
sh getprop | grep -iE "vulkan|egl|gralloc|hwui|angle"; sh cmd gpu vkjson | grep -E "deviceName|driverInfo|driverName|apiVersion" | head; sh dumpsys SurfaceFlinger | grep -m3 GLES
"$adb" root >/dev/null; sleep 4; "$adb" wait-for-device
for b in vulkan gl; do
  sh am force-stop $app; sh "setprop wrap.$app 'WGPU_BACKEND=$b'"; sh getprop wrap.$app
  open plaa-soft.mp4 "plaa dev"; shot 20-$b; p=$(sh pidof $app | tr -d '\r'); sh "tr '\\\\0' '\\\\n' </proc/$p/environ | grep WGPU; grep -oE '[^/]*(vulkan|lvp|GLES|EGL|angle|swiftshader|gfxstream)[^/]*\.so' /proc/$p/maps | sort -u | tr '\\\\n' ' '"; echo
  sh input keyevent KEYCODE_SPACE; sleep 2
done
exit 0
t=$(tid)
for s in "100 100 1700 1000" "200 100 800 900" "100 100 540 700" "200 100 1500 900"; do
  sh am task resize "$t" $s; sleep 3; shot "05-video-$(tr ' ' - <<<"$s")"; echo "$(bounds) $(state)"
done
key() { sh input keyevent "$1"; sleep 2; echo "$1: $(state)"; }
key KEYCODE_SPACE; key KEYCODE_SPACE; key KEYCODE_DPAD_RIGHT; key KEYCODE_DPAD_RIGHT; key KEYCODE_K; key KEYCODE_SPACE
key KEYCODE_F; sleep 3; shot 07-key-f; echo "$(bounds)"; key KEYCODE_ESCAPE; sleep 3; shot 08-escape; echo "$(bounds)"
key KEYCODE_TAB; key KEYCODE_TAB; shot 08-tab
cat >"$shots/ui.py" <<'PY'
import json
def out(o): print(json.dumps(o))
out({"id":1,"command":"register","name":"Mouse","vid":0x18d1,"pid":0xabcd,"bus":"usb","configuration":[{"type":"UI_SET_EVBIT","data":["EV_KEY","EV_REL"]},{"type":"UI_SET_KEYBIT","data":["BTN_LEFT","BTN_RIGHT","BTN_MIDDLE"]},{"type":"UI_SET_RELBIT","data":["REL_X","REL_Y","REL_WHEEL"]}]})
def ev(*e): out({"id":1,"command":"inject","events":[x for a in e for x in a]+["EV_SYN","SYN_REPORT",0]})
def wait(ms): out({"id":1,"command":"delay","duration":ms})
def move(x,y,n=30):
    for _ in range(n): ev(["EV_REL","REL_X",x],["EV_REL","REL_Y",y]); wait(20)
def click(b): ev(["EV_KEY",b,1]); wait(80); ev(["EV_KEY",b,0])
wait(3000); move(-2,1); wait(6000)
for _ in range(5): ev(["EV_REL","REL_WHEEL",1]); wait(100)
wait(6000); click("BTN_RIGHT"); wait(6000); click("BTN_LEFT"); wait(6000); click("BTN_LEFT"); wait(100); click("BTN_LEFT"); wait(8000)
PY
python3 "$shots/ui.py" >"$shots/mouse.json"; "$adb" push "$shots/mouse.json" /data/local/tmp/mouse.json
sleep 4; shot 09-before-mouse
sh 'uinput /data/local/tmp/mouse.json' & u=$!
sleep 7; shot 10-hover; echo "hover $(state)"; sleep 4; shot 11-wheel; echo "wheel $(state)"; sleep 6; shot 12-right; echo "right $(state)"; sleep 5; shot 13-left; echo "left $(state)"; sleep 5; shot 14-double; echo "double $(state)"
wait $u; sleep 3
sh input keyevent KEYCODE_ESCAPE; sleep 2; shot 15-settled
for k in O COMMA I; do sh input keycombination KEYCODE_CTRL_LEFT KEYCODE_$k; sleep 5; shot "16-ctrl-$k"; sh dumpsys activity activities | grep topResumedActivity; sh input keyevent KEYCODE_ESCAPE; sleep 2; done
sh am start -W $free -n $app/run.plaa.PlaaActivity -f 0x18080000; sleep 4; echo "windows $(sh am stack list | grep -c "$app/")"; shot 18-second

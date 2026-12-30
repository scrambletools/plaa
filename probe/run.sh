#!/bin/bash
cd "$(dirname "$0")" || exit 1
sw_vers
p=/System/Library/Sandbox/Profiles
echo "== frameworks.sb around AVB"; sed -n '40,100p' $p/frameworks.sb
echo "== definitions in frameworks.sb"; grep -n '^(define' $p/frameworks.sb | head -80
name=$(awk '/^\(define/ {d=$2} /IOAVB17221ACMPServiceUserClient/ {print d; exit}' $p/frameworks.sb | tr -d '()')
echo "== who uses $name"; grep -rn -- "($name" $p | head -40
echo "== who loads frameworks.sb"; grep -rn 'frameworks.sb' $p | head -20
echo "== timesync in the app sandbox"; for l in 446 702 729; do sed -n "$((l - 25)),$((l + 8))p" $p/appsandbox-common.sb; echo --; done
w=$(mktemp -d)
clang -fobjc-arc -framework Foundation -framework IOKit -framework AudioVideoBridging -o "$w/open" open.m || exit 1
app() {
  a="$w/$1.app"; mkdir -p "$a/Contents/MacOS"; cp "$w/open" "$a/Contents/MacOS/$1"
  printf '<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>run.plaa.%s</string><key>CFBundleExecutable</key><string>%s</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>' "$1" "$1" >"$a/Contents/Info.plist"
  printf '<?xml version="1.0"?><plist version="1.0"><dict>%s</dict></plist>' "$2" >"$w/e.plist"
  codesign -f -s - --entitlements "$w/e.plist" "$a" 2>/dev/null
  echo "== $1"; "$a/Contents/MacOS/$1" IOAVBNub IOTimeSyncClockManager IOTimeSyncgPTPManager IOAVBValidate
}
app avbplain ''
app avbboxed '<key>com.apple.security.app-sandbox</key><true/><key>com.apple.security.network.client</key><true/><key>com.apple.security.network.server</key><true/>'
app avbentitled '<key>com.apple.security.app-sandbox</key><true/><key>com.apple.security.network.client</key><true/><key>com.apple.security.network.server</key><true/><key>com.apple.security.device.audio-video-bridging</key><true/>'
codesign -d --entitlements - "$w/avbentitled.app" 2>&1 | tail -20
sleep 3
echo "== denied"; sudo log show --last 1m --style compact --predicate 'eventMessage CONTAINS "avb" AND eventMessage CONTAINS "deny"' | cut -c1-260 | tail -20
true

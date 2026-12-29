#!/bin/bash
cd "$(dirname "$0")" || exit 1
w=$(mktemp -d)
name=$(route -n get default | awk '/interface:/{print $2}')
clang -o "$w/helper" helper.c
a="$w/Probe.app"
mkdir -p "$a/Contents/MacOS"
clang -o "$a/Contents/MacOS/probe" app.c
cat >"$a/Contents/Info.plist" <<P
<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>run.plaa.probe</string><key>CFBundleExecutable</key><string>probe</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>
P
cat >"$w/e.plist" <<P
<?xml version="1.0"?><plist version="1.0"><dict><key>com.apple.security.app-sandbox</key><true/><key>com.apple.security.network.client</key><true/><key>com.apple.security.network.server</key><true/></dict></plist>
P
codesign -f -s - --entitlements "$w/e.plist" "$a"
sudo mkdir -p "/Library/Application Support/plaa-probe"
socks=(/var/run/plaa-probe.sock "/Library/Application Support/plaa-probe/s.sock")
for s in "${socks[@]}"; do sudo "$w/helper" at "$s" "$name" & done
sleep 1
"$a/Contents/MacOS/probe" "$name" "${socks[@]}" >"$w/out" 2>&1 &
p=$!
for _ in $(seq 60); do
    l=$(sed -n 's/^LISTEN //p' "$w/out")
    [ -n "$l" ] && break
    sleep 0.5
done
sudo "$w/helper" to "$l" "$name"
wait $p
cat "$w/out"
sudo log show --last 2m --style compact --predicate 'eventMessage CONTAINS "deny" AND eventMessage CONTAINS "probe"' | tail -20
true

#!/bin/bash
cd "$(dirname "$0")" || exit 1
sw_vers
w=$(mktemp -d)
profiles=/System/Library/Sandbox/Profiles
echo "== profiles"; ls $profiles | grep -iE 'application|avb|audio|timesync'
echo "== AVB and time in every profile"; grep -rniE 'avb|17221|timesync|gptp|1722' $profiles | cut -c1-240
echo "== iokit in application.sb"; grep -nE -A60 'iokit-open' $profiles/application.sb | cut -c1-200 | head -260
echo "== kernel classes"; ioclasscount | grep -iE 'avb|1722|ptp|timesync' | head -60
echo "== extensions"; ls /System/Library/Extensions | grep -iE 'avb|timesync|ptp'
clang -fobjc-arc -framework Foundation -o "$w/strings" strings.m
"$w/strings" /System/Library/Frameworks/AudioVideoBridging.framework/AudioVideoBridging >"$w/avb"
echo "== classes and services the framework names"; grep -E '^(IO|AVB|com\.apple)[A-Za-z0-9.]*$|UserClient|sandbox|entitle' "$w/avb" | sort -u | head -120
"$w/strings" /System/Library/PrivateFrameworks/TimeSync.framework/TimeSync >"$w/ts"
echo "== and TimeSync"; grep -E '^(IO|com\.apple)[A-Za-z0-9.]*$|UserClient|entitle|mach' "$w/ts" | sort -u | head -60
true

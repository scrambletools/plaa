#!/bin/bash
# Takes the App Store's screenshots, 2880x1800, of the App Store edition
# on a Mac with nothing to lose, such as a CI runner: it replaces any
# installed plaa.app and its settings, and needs sudo and ffmpeg.
#
#   packaging/app-store/screenshots.sh PACKAGE OUT
#
# They show Big Buck Bunny, (c) 2008 Blender Foundation, under CC BY 3.0,
# which it downloads. display.m adds a screen as sharp as a MacBook's,
# which GitHub's Macs lack.
set -euo pipefail

package=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
mkdir -p "$2"
out=$(cd "$2" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
app=/Applications/plaa.app
plaa="$app/Contents/MacOS/plaa"
settings="$HOME/Library/Containers/run.plaa/Data/Library/Application Support/plaa"
film="$HOME/Movies/Big Buck Bunny.mp4"
sound="$HOME/Music/Big Buck Bunny.m4a"
parts="$HOME/Music/Big Buck Bunny"
work=$(mktemp -d)

xcrun clang -fobjc-arc -framework Cocoa -framework CoreGraphics -o "$work/display" "$here/display.m"
xcrun swiftc -O -o "$work/pointer" "$here/pointer.swift"

if [ ! -f "$film" ]; then
    curl -fsSL --retry 5 -o "$work/film.zip" \
        https://download.blender.org/demo/movies/BBB/bbb_sunflower_2160p_30fps_normal.mp4.zip
    unzip -q "$work/film.zip" -d "$work/film"
    mkdir -p "$HOME/Movies" "$HOME/Music"
    mv "$work"/film/*.mp4 "$film"
    rm "$work/film.zip"
fi
# Its sound alone, with a still as the cover.
ffmpeg -v error -y -ss 110 -i "$film" -frames:v 1 -vf 'crop=ih:ih,scale=1200:-1' "$work/cover.jpg"
ffmpeg -v error -y -i "$film" -i "$work/cover.jpg" -map 0:a:0 -map 1:v -t 240 -c:a aac -b:a 192k -ac 2 \
    -c:v copy -disposition:v attached_pic -metadata title='Big Buck Bunny' \
    -metadata artist='Jan Morgenstern' "$sound"
# And in parts, for a playlist.
mkdir -p "$parts"
for part in $(seq 13); do
    ffmpeg -v error -y -ss $(((part - 1) * 45)) -t 45 -i "$film" -i "$work/cover.jpg" -map 0:a:0 -map 1:v \
        -c:a aac -b:a 192k -ac 2 -c:v copy -disposition:v attached_pic \
        -metadata title="Big Buck Bunny, part $part" -metadata artist='Jan Morgenstern' \
        "$parts/$(printf 'Big Buck Bunny, part %02d.m4a' "$part")"
done

defaults write com.apple.dock autohide -bool true
killall Dock || true
"$work/display" "$here/background.png" &
display=$!
trap 'kill "$display" 2>/dev/null; pkill -x plaa; rm -rf "$work"' EXIT
sleep 8

pkill -x plaa || true
sudo rm -rf "$app"
sudo installer -pkg "$package" -target /

ask() { python3 "$here/../tests/macos/mcp.py" "$plaa" screenshots "$@" >"$work/answer" || { cat "$work/answer"; return 1; }; }
keys() { osascript -e "tell application \"System Events\" to keystroke \"$1\" using command down"; }

# show APPEARANCE VISUALIZER FILE...: opens files in plaa's only window.
overlay=true
show() {
    local appearance=$1 visualizer=$2
    shift 2
    pkill -x plaa || true
    sleep 2
    mkdir -p "$settings"
    cat >"$settings/plaa.toml" <<TOML
appearance = "$appearance"
language = "en"
system-accent = false
accent-color = "#757575"
overlay-delay = 10.0
resume = false
folder-playlists = false
visualizer = "$visualizer"
overlay = $overlay
outside-control = true
allowed-agents = ["screenshots"]

[ask-before]
reading = false
playing = false
opening = false
editing = false
TOML
    open --stderr "$work/plaa.log" -a "$app" "$@"
    for _ in $(seq 60); do
        sleep 1
        ask get_status 2>/dev/null && break
    done
    sleep 3
    osascript -e 'tell application "System Events" to tell process "plaa"
        set frontmost to true
        set position of window 1 to {40, 64}
        delay 1
        set size of window 1 to {1360, 793}
    end tell'
    sleep 1
}
take() {
    sleep "${2:-3}"
    screencapture -x -D 1 "$work/shot.png"
    # The App Store takes no transparency.
    ffmpeg -v error -y -i "$work/shot.png" -pix_fmt rgb24 "$out/$1.png"
    sips -g pixelWidth -g pixelHeight "$out/$1.png"
}

show light spectrum "$film"
ask pause
ask seek '{"to": 290}'
"$work/pointer" 700 400
take 1-playing 6

ask seek '{"to": 420}'
sleep 2
keys y
sleep 2
ask seek '{"to": 270}'
sleep 2
keys y
sleep 2
ask seek '{"to": 400}'
take 2-trimming 20

show light spectrum "$film"
ask pause
ask seek '{"to": 290}'
keys e
take 3-export 6

show light spectrum "$film"
ask pause
ask seek '{"to": 290}'
keys i
take 4-inspector 6

show dark prism "$sound"
ask seek '{"to": 155}'
"$work/pointer" 700 400
take 5-prism 5

# In the third part, the film's first loud one, without the bars and with them docked.
sound() {
    show light spectrum "$parts"/*.m4a
    for _ in 1 2; do
        osascript -e 'tell application "System Events" to keystroke "n"'
        sleep 2
    done
    keys p
    sleep 2
    ask seek '{"to": 24}'
    "$work/pointer" "$1" "$2"
}
sound 700 890
take 6-sound 5
overlay=false
sound 500 400
take 7-sound-docked 5

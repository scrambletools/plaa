#!/bin/bash
# Takes plaa.run's tour pictures, 2880x1800, on a Linux machine with nothing to lose, as root.
#
#   packaging/site/screenshots.sh PLAA FILM OUT [PICTURE...]
#
# Needs sway, grim, wtype, ffmpeg, PulseAudio, PipeWire, WirePlumber, ALSA's plugins, iproute2, python3 and
# avb-endpointd. They show Big Buck Bunny, (c) 2008 Blender Foundation, under CC BY 3.0.
set -euo pipefail

if [ "${1:-}" != --inside ]; then
    mkdir -p "$3"
    exec unshare -nmu bash "$0" --inside "$(realpath "$1")" "$(realpath "$2")" "$(realpath "$3")" \
        "${@:4}"
fi
plaa=$2 film=$3 out=$4
shift 4
wanted=" $* "
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)

hostname studio
mount -t tmpfs tmpfs /mnt
mount -t sysfs sysfs /sys
mkdir -p /run/gptpd /home/studio
mount -t tmpfs tmpfs /run/gptpd
mount -t tmpfs tmpfs /home/studio
export HOME=/home/studio XDG_RUNTIME_DIR=/mnt/run DBUS_SESSION_BUS_ADDRESS=disabled:
export XDG_CONFIG_HOME=$HOME/.config XDG_DATA_HOME=$HOME/.local/share XDG_CACHE_HOME=$HOME/.cache
mkdir -p "$HOME/Movies" "$HOME/Music" "$XDG_CONFIG_HOME/avb-endpointd" "$XDG_CONFIG_HOME/scramble" /mnt/stub
mkdir -m 700 "$XDG_RUNTIME_DIR"
video="$HOME/Movies/Big Buck Bunny.mp4"
touch "$video"
mount --bind "$film" "$video"
printf '#!/bin/sh\nexit 0\n' >/mnt/stub/systemctl
printf '#!/bin/sh\nexit 1\n' >/mnt/stub/busctl
chmod +x /mnt/stub/*
export PATH=/mnt/stub:$PATH
unset HTTPS_PROXY HTTP_PROXY https_proxy http_proxy
trap 'kill $(jobs -p) 2>/dev/null; pkill -P $$ || true' EXIT

ip link set lo up
ip link add v0 type veth peer name v1
ip addr add 192.168.4.20/24 dev v0
ip link set v0 up
ip link set v1 up
ip route add default dev v0

printf 'pcm.!default pulse\nctl.!default pulse\n' >"$HOME/.asoundrc"
pulseaudio --exit-idle-time=-1 --daemonize=no -n -L module-native-protocol-unix \
    -L 'module-null-sink sink_name=speakers sink_properties=device.description=Speakers' \
    -L 'module-remap-source source_name=microphone master=speakers.monitor source_properties=device.description=Microphone' \
    >/mnt/pulse.log 2>&1 &

mkdir -p "$HOME/.icons/none/cursors"
python3 - "$HOME/.icons/none/cursors" <<'PYTHON'
import struct
import sys

picture = struct.pack("<9I", 36, 0xFFFD0002, 24, 1, 1, 1, 0, 0, 0) + bytes(4)
cursor = b"Xcur" + struct.pack("<6I", 16, 0x10000, 1, 0xFFFD0002, 24, 28) + picture
for name in "default left_ptr pointer hand2 text xterm grab grabbing".split():
    open(f"{sys.argv[1]}/{name}", "wb").write(cursor)
PYTHON
export XCURSOR_THEME=none XCURSOR_PATH=$HOME/.icons

python3 "$root/packaging/tests/renderer.py" 8099 /mnt/tv.log '' 'Living Room TV' &
python3 "$root/packaging/tests/renderer.py" 8098 /mnt/speaker.log '' 'Kitchen Speaker' &
python3 "$here/model.py" 8080 &
ffmpeg -v error -y -ss 110 -t 60 -i "$film" -vn -ac 2 -af loudnorm=I=-14 /mnt/sound.wav

settings() {
    local suffix
    for suffix in '' -dev; do
        cat >"$XDG_CONFIG_HOME/plaa$suffix.toml" <<TOML
appearance = "light"
language = "en"
system-accent = false
accent-color = "#757575"
overlay-delay = 10.0
resume = false
folder-playlists = false
outside-control = true
allowed-agents = ["screenshots"]
assistant-model = "local"
${1:-}

[ask-before]
reading = false
playing = false
opening = false
editing = false
TOML
        cat >"$XDG_CONFIG_HOME/scramble/assistant$suffix.toml" <<TOML
[[models]]
id = "local"
provider = "open-ai-compatible"
model = "local-model"
address = "http://localhost:8080/v1"
vision = true
TOML
    done
}

avb() {
    [ -z "${daemons:-}" ] || return 0
    daemons=1
    for conf in pipewire client; do
        mkdir -p "$XDG_CONFIG_HOME/pipewire/$conf.conf.d"
        echo 'context.properties = { module.rt = false }' >"$XDG_CONFIG_HOME/pipewire/$conf.conf.d/no-rt.conf"
    done
    mkdir -p "$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d"
    cat >"$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d/no-hardware.conf" <<'CONF'
wireplumber.profiles = {
  main = {
    monitor.alsa = disabled
    monitor.alsa-midi = disabled
    monitor.bluez = disabled
    monitor.bluez-midi = disabled
    monitor.libcamera = disabled
    monitor.v4l2 = disabled
  }
}
CONF
    for program in pipewire wireplumber; do
        "$program" >"/mnt/$program.log" 2>&1 &
        sleep 1
    done
    local instance=1 name conf program
    printf 'destinations = "pinned"\nsources = "pinned"\ndestination_talkers = 0\nsource_listeners = 0\n' \
        >"$XDG_CONFIG_HOME/avb-endpointd/v1.toml"
    for name in 'Living Room' 'Kitchen' 'Studio Monitors' 'Stage Box'; do
        cat >>"$XDG_CONFIG_HOME/avb-endpointd/v1.toml" <<TOML

[[endpoint]]
instance = $instance
default = $([ "$instance" = 1 ] && echo true || echo false)
model = "avb-endpointd"
name = "$name"

[[endpoint.stream]]
direction = "in"
name = "Speakers"
channels = 2
audio = "ring"

[[endpoint.stream]]
direction = "out"
name = "Line in"
channels = 2
audio = "ring"
TOML
        instance=$((instance + 1))
    done
    for name in v0 v1; do
        mkdir -p "/mnt/net/$name/device/ptp/ptp0"
        cp -r --no-preserve=all "/sys/class/net/$name/." "/mnt/net/$name" 2>/dev/null || true
        mount --bind "/mnt/net/$name" "/sys/devices/virtual/net/$name"
        printf 'avb_lite = "off"\n' | cat - "$XDG_CONFIG_HOME/avb-endpointd/$name.toml" 2>/dev/null >/mnt/avb.toml || true
        mv /mnt/avb.toml "$XDG_CONFIG_HOME/avb-endpointd/$name.toml"
    done
    python3 "$here/gptpd.py" v0 v1 &
    sleep 1
    avb-endpointd --interface v1 >/mnt/v1.log 2>&1 &
    avb-endpointd --interface v0 >/mnt/v0.log 2>&1 &
}

ask() { python3 "$root/packaging/tests/macos/mcp.py" "$plaa" screenshots "$@"; }

# show SCALE [FILE]: plaa alone on a screen of that scale.
show() {
    local scale=$1
    shift
    close
    rm -f "$XDG_RUNTIME_DIR"/sway-ipc.* "$XDG_RUNTIME_DIR"/wayland-*
    cat >/mnt/sway.conf <<CONF
output HEADLESS-1 resolution 2880x1800 scale $scale
output HEADLESS-1 background #e4e4e4 solid_color
default_border none
default_floating_border none
seat * xcursor_theme none 24
CONF
    WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
        sway --unsupported-gpu -c /mnt/sway.conf >/mnt/sway.log 2>&1 &
    sway=$!
    for _ in $(seq 50); do
        sleep 0.2
        WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-[0-9] 2>/dev/null | head -1) || true
        SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1) || true
        [ -n "$WAYLAND_DISPLAY" ] && [ -n "$SWAYSOCK" ] && break
    done
    export WAYLAND_DISPLAY SWAYSOCK
    exec {pointer}> >(exec python3 "$here/pointer.py" 960 600)
    "$plaa" "$@" >>/mnt/plaa.log 2>&1 &
    player=$!
    for _ in $(seq 60); do
        sleep 1
        ask list_windows >/dev/null 2>&1 && break
    done
    sleep 4
}
close() {
    [ -z "${player:-}" ] || { kill "$player"; wait "$player" || true; } 2>/dev/null
    [ -z "${pointer:-}" ] || exec {pointer}>&-
    [ -z "${sway:-}" ] || { kill "$sway"; wait "$sway" || true; } 2>/dev/null
    player= sway= pointer=
}
# Where things are on a screen of 960x600.
point() { echo "$*" >&"$pointer"; }
click() {
    point "$1" "$2" click
    sleep "${3:-1}"
}
take() {
    [ -z "${3:-}" ] || point $3
    sleep "${2:-3}"
    grim -t png "$out/$1.png"
    echo "took $1"
}
want() { [ "$wanted" = "  " ] || [[ $wanted == *" $1 "* ]]; }


shot_start() {
    show 3
    take start
}

shot_playing() {
    show 2 "$video"
    ask pause
    ask seek '{"to": 290}'
    sleep 3
    point 480 567
    take playing 2
}

shot_cast() {
    show 2 "$video"
    ask pause
    ask seek '{"to": 290}'
    click 767 32 6
    click 797 93 8
    click 767 32
    take cast 6
}

shot_record() {
    paplay /mnt/sound.wav &
    show 3
    click 281 392 3
    click 480 493
    take record 8 '100 300'
}

shot_connect() {
    settings 'avb-interface = "v0"
avb-talker = true'
    avb
    show 3
    click 640 324
    take connect 6
}

shot_network() {
    settings 'avb-interface = "v0"
avb-talker = true'
    avb
    show 2 "$video"
    ask seek '{"to": 95}'
    click 780 32
    click 928 139 5
    click 820 139 3
    take network 8 '350 300'
}

shot_assistant() {
    show 2 "$video"
    ask pause
    ask seek '{"to": 101}'
    click 840 32 2
    click 800 534
    wtype -s 1000 'Make the colors warmer and richer, and cut the first 20 seconds'
    sleep 1
    click 934 534 8
    take assistant 6 '350 300'
}

shot_settings() {
    show 2 "$video"
    ask pause
    ask seek '{"to": 290}'
    sleep 2
    click 928 32
    take settings 3 '100 300'
}

shot_updates() {
    show 2 "$video"
    ask pause
    ask seek '{"to": 290}'
    sleep 2
    click 928 32
    click 543 152
    point 480 300
    sleep 1
    point 480 300 down
    take updates 3 '100 300'
}

for name in start playing cast record assistant settings updates connect network; do
    want "$name" || continue
    settings
    "shot_$name"
done
close

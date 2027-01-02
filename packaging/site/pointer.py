#!/usr/bin/env python3
"""pointer.py WIDTH HEIGHT: a mouse for the Wayland display, which reads "X Y [click|down]" lines."""
import os
import socket
import struct
import sys
import time

width, height = int(sys.argv[1]), int(sys.argv[2])
display = socket.socket(socket.AF_UNIX)
display.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]))
REGISTRY, SYNC, SEAT, MANAGER, POINTER = 2, 3, 4, 5, 6


def send(item, request, body=b""):
    display.sendall(struct.pack("<IHH", item, request, 8 + len(body)) + body)


def text(value):
    data = value.encode() + b"\0"
    return struct.pack("<I", len(data)) + data + b"\0" * (-len(data) % 4)


def now():
    return int(time.monotonic() * 1000) & 0xFFFFFFFF


send(1, 1, struct.pack("<I", REGISTRY))
send(1, 0, struct.pack("<I", SYNC))
waiting, names = b"", {}
while SYNC not in names:
    waiting += display.recv(65536)
    while len(waiting) >= 8:
        item, event, size = struct.unpack("<IHH", waiting[:8])
        if len(waiting) < size:
            break
        body, waiting = waiting[8:size], waiting[size:]
        if item == REGISTRY and event == 0:
            name, length = struct.unpack("<II", body[:8])
            names[body[8 : 7 + length].decode()] = name
        elif item == SYNC:
            names[SYNC] = 0
for interface, item in (("wl_seat", SEAT), ("zwlr_virtual_pointer_manager_v1", MANAGER)):
    send(REGISTRY, 0, struct.pack("<I", names[interface]) + text(interface) + struct.pack("<II", 1, item))
send(MANAGER, 0, struct.pack("<II", SEAT, POINTER))
for line in sys.stdin:
    x, y, *act = line.split()
    for step in (int(x) - 1, int(x)):
        send(POINTER, 1, struct.pack("<IIIII", now(), step, int(y), width, height))
        send(POINTER, 4)
        time.sleep(0.1)
    if act == ["down"]:
        send(POINTER, 3, struct.pack("<IIi", now(), 0, 3000 * 256))
        send(POINTER, 4)
    elif act:
        for pressed in (1, 0):
            send(POINTER, 2, struct.pack("<III", now(), 0x110, pressed))
            send(POINTER, 4)
            time.sleep(0.1)

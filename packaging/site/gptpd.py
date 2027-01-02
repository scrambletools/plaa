#!/usr/bin/env python3
"""gptpd.py INTERFACE...: gptpd's time and status for interfaces with no hardware clock."""
import os
import socket
import struct
import sys
import threading
import time
import zlib

CLOCK = 0x8C1F64FFFE36C0FF
OFFSET = 1_700_000_000_000_000_000
STATUS = """version 1
clock 8c1f64.fffe.36c102
domain 0
priority1 255
profile gptp
fallback none
grandmaster 8c1f64.fffe.36c0ff
grandmaster.priority1 248
grandmaster.clock_class 248
grandmaster.clock_accuracy 254
grandmaster.offset_scaled_log_variance 17258
grandmaster.priority2 248
grandmaster.steps_removed 1
grandmaster.is_us false
path 8c1f64.fffe.36c0ff 8c1f64.fffe.36c102
generation 1
residual 0
port {0}
port.up {0} true
port.as_capable {0} true
port.role {0} timereceiver
port.link_delay {0} 300
counters.grandmaster_changes 0
counters.link_ups 1
counters.link_downs 0
counters.sync_timeouts 0

"""


def tell(client, interface):
    try:
        while True:
            client.sendall(STATUS.format(interface).encode())
            time.sleep(1)
    except OSError:
        pass


def serve(interface):
    path = f"/run/gptpd/{interface}.sock"
    server = socket.socket(socket.AF_UNIX)
    server.bind(path)
    server.listen()
    while True:
        client, _ = server.accept()
        threading.Thread(target=tell, args=(client, interface), daemon=True).start()


interfaces = sys.argv[1:]
records = [os.open(f"/run/gptpd/{name}.time", os.O_CREAT | os.O_WRONLY) for name in interfaces]
for name in interfaces:
    threading.Thread(target=serve, args=(name,), daemon=True).start()
sequence = 0
while True:
    now = time.monotonic_ns()
    there = (now + OFFSET).to_bytes(16, "little")
    record = struct.pack("<4sHHIIBBhQqq", b"GPTM", 1, 120, sequence, 1, 1, 2, 0, CLOCK, now, now)
    record += there + struct.pack("<d", 1) + now.to_bytes(16, "little") + there + struct.pack("<dq", 1, 0)
    record += struct.pack("<I", zlib.crc32(record))
    for file in records:
        os.pwrite(file, record, 0)
    sequence += 1
    time.sleep(0.125)

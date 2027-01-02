"""renderer.py PORT LOG [FETCH [NAME]]: a TV on the network that fetches what it is told to play.

FETCH is a command that connects its input and output to port {1} of {0}, for a device that
this computer can't reach; empty, it fetches by itself.
"""
import re
import socket
import subprocess
import sys
import threading
import time
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

port, log = int(sys.argv[1]), sys.argv[2]
fetch = sys.argv[3] if len(sys.argv) > 3 else None
name = sys.argv[4] if len(sys.argv) > 4 else "Test TV"
identity = "plaa-" + name.lower().replace(" ", "-")
state = "STOPPED"

SERVICE = "urn:schemas-upnp-org:service:%s:1"
DEVICE = """<?xml version="1.0"?>
<root xmlns="urn:schemas-upnp-org:device-1-0"><device>
<deviceType>urn:schemas-upnp-org:device:MediaRenderer:1</deviceType>
<friendlyName>%s</friendlyName><UDN>uuid:%s</UDN><serviceList>
<service><serviceType>%s</serviceType><controlURL>/control</controlURL></service>
<service><serviceType>%s</serviceType><controlURL>/control</controlURL></service>
</serviceList></device></root>""" % (name, identity, SERVICE % "AVTransport", SERVICE % "RenderingControl")


def note(text):
    with open(log, "a") as file:
        file.write(text + "\n")


def take(address):
    try:
        if fetch:
            host, their_port, path = re.fullmatch(r"http://([^:/]+):(\d+)(/.*)", address).groups()
            answer = subprocess.run(
                fetch.format(host, their_port),
                shell=True,
                input=("GET %s HTTP/1.1\r\nHost: tv\r\nConnection: close\r\n\r\n" % path).encode(),
                stdout=subprocess.PIPE,
                timeout=40,
            ).stdout
            file = answer.partition(b"\r\n\r\n")[2]
        else:
            direct = urllib.request.build_opener(urllib.request.ProxyHandler({}))
            file = direct.open(address, timeout=20).read()
        note("fetched %d" % len(file))
    except (OSError, subprocess.SubprocessError) as error:
        note("failed %s" % error)


class Handler(BaseHTTPRequestHandler):
    def answer(self, text):
        body = text.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/xml")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        note("described")
        self.answer(DEVICE)

    def do_POST(self):
        global state
        body = self.rfile.read(int(self.headers["Content-Length"])).decode()
        action = self.headers["SOAPACTION"].strip('"').split("#")[1]
        values = ""
        if action == "SetAVTransportURI":
            address = re.search("<CurrentURI>(.*?)</CurrentURI>", body)[1]
            note("told to play")
            threading.Thread(target=take, args=(address,)).start()
            # As slow as some TVs, which look at the video first.
            time.sleep(6)
        elif action == "Play":
            state = "PLAYING"
        elif action == "Pause":
            state = "PAUSED_PLAYBACK"
        elif action == "Stop":
            state = "STOPPED"
        elif action == "GetTransportInfo":
            values = "<CurrentTransportState>%s</CurrentTransportState>" % state
        elif action == "GetPositionInfo":
            values = "<TrackDuration>0:01:00</TrackDuration><RelTime>0:00:03</RelTime>"
        self.answer(
            '<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/">'
            '<s:Body><u:%sResponse xmlns:u="x">%s</u:%sResponse></s:Body></s:Envelope>'
            % (action, values, action)
        )

    def log_message(self, *_):
        pass


def search():
    asked = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    asked.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    asked.bind(("", 1900))
    everyone = socket.inet_aton("239.255.255.250") + socket.inet_aton("0.0.0.0")
    try:
        asked.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, everyone)
    except OSError as error:
        note("no multicast: %s" % error)
    while True:
        text, whom = asked.recvfrom(2048)
        if b"M-SEARCH" not in text:
            continue
        note("searched for")
        host = re.search(rb"HOST: ([0-9.]+)", text)[1].decode()
        if host.startswith("239."):
            toward = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            toward.connect(whom)
            host = toward.getsockname()[0]
        asked.sendto(
            (
                "HTTP/1.1 200 OK\r\nLOCATION: http://%s:%d/device.xml\r\n"
                "ST: urn:schemas-upnp-org:device:MediaRenderer:1\r\nUSN: uuid:%s\r\n\r\n"
                % (host, port, identity)
            ).encode(),
            whom,
        )


threading.Thread(target=search, daemon=True).start()
ThreadingHTTPServer(("", port), Handler).serve_forever()

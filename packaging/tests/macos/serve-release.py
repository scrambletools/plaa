#!/usr/bin/env python3
"""Serves DIR's files as github.com would: serve-release.py DIR CERTIFICATE KEY."""

import http.server
import os
import ssl
import sys

folder, certificate, key = sys.argv[1:4]


class Release(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        return os.path.join(folder, os.path.basename(path.split("?")[0]))


server = http.server.ThreadingHTTPServer(("127.0.0.1", 443), Release)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(certificate, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()

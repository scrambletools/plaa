#!/bin/bash
# check-encryption.sh APP: fails if the app carries encryption that isn't Apple's.
set -euo pipefail

python3 - "${1:?usage: check-encryption.sh APP}" <<'END'
import pathlib
import re
import sys

APP = pathlib.Path(sys.argv[1])
LIBRARIES = ("libcrypto", "libssl", "libgnutls", "libgcrypt", "libnettle", "libhogweed", "libmbed", "libsodium", "libbotan")
AES = bytes.fromhex("637c777bf26b6fc53001672bfed7ab76")
MARKS = {
    "AES's table": [AES, b"".join(byte.to_bytes(4, "little") for byte in AES)],
    "AES's round table": [bytes.fromhex("c66363a5f87c7c84"), bytes.fromhex("a56363c6847c7cf8")],
    "ChaCha20": [b"expand 32-byte k"],
    "rustls": [b"rustls-0.", b"tls13 "],
    "aws-lc": [b"aws-lc-sys-", b"aws_lc_", b"AWS-LC"],
    "ring": [b"/ring-0."],
    "OpenSSL": [b"OpenSSL 1.", b"OpenSSL 3.", b"OpenSSL 4."],
    "FFmpeg's ciphers": [b"_av_rc4_init", b"_av_blowfish_init", b"_av_twofish_init", b"_av_camellia_init",
                         b"_av_cast5_init", b"_av_tea_init", b"_av_xtea_init"],
}
# A round of AES on ARM's chips and on Intel's.
INSTRUCTIONS = re.compile(
    rb"[\x00-\xff][\x48-\x4b]\x28\x4e[\x00-\xff][\x68-\x6b]\x28\x4e"
    rb"|[\x00-\xff][\x58-\x5b]\x28\x4e[\x00-\xff][\x78-\x7b]\x28\x4e"
    rb"|(?:\x66[\x40-\x4f]?\x0f\x38[\xdc\xde].{1,9}?){2}", re.DOTALL)
MAGIC = {bytes.fromhex(magic) for magic in ("cffaedfe", "cafebabe", "cafebabf")}

found = []
checked = 0
common_crypto = False
for path in sorted(APP.rglob("*")):
    if path.is_symlink() or not path.is_file():
        continue
    content = path.read_bytes()
    if content[:4] not in MAGIC:
        continue
    checked += 1
    uses = b"_CCCrypt\0" in content
    common_crypto |= uses
    if path.name.startswith("libavutil") and not uses:
        found.append(f"{path.name} has FFmpeg's AES")
    if path.name.startswith(LIBRARIES):
        found.append(f"{path.name} is an encryption library")
    found += [
        f"{path.name} has {name}"
        for name, marks in MARKS.items()
        if any(mark in content for mark in marks)
    ]
    if INSTRUCTIONS.search(content):
        found.append(f"{path.name} has AES's instructions")
if not checked:
    sys.exit(f"check-encryption.sh: no programs in {APP}")
if not common_crypto:
    found.append("FFmpeg's AES isn't CommonCrypto's")
if found:
    sys.exit("check-encryption.sh: not only Apple's encryption:\n  " + "\n  ".join(found))
print(f"only Apple's encryption in {checked} programs and libraries")
END

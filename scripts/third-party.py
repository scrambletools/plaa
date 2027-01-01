"""Writes docs/THIRD-PARTY.md, the libraries and fonts plaa is built from
or carries, and docs/THIRD-PARTY-LICENSES.txt, the license texts of the
Rust crates. Run from the repository root after changing dependencies:

    python3 scripts/third-party.py

With --rust it first reads the notices of the installed Rust's standard
library into packaging/rust-library.json, to run again for a new Rust.
With --folders IN OUT it writes the license texts found in each folder of
IN to OUT instead, as packaging/windows/ffmpeg-sources.sh does.
With --check it writes nothing and fails when either is out of date,
as CI runs it.
"""

import html
import json
import re
import subprocess
import sys
import textwrap
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "docs" / "THIRD-PARTY.md"
TEXTS = ROOT / "docs" / "THIRD-PARTY-LICENSES.txt"
RUST = ROOT / "packaging" / "rust-library.json"

# What is built in or carried but not a Rust crate, or a crate patched.
BUNDLED = [
    ("FFmpeg", "GPL-3.0-or-later, as built with its GPL parts", "plays, decodes and encodes; the system's on Linux, carried on Windows (BtbN's build), and on macOS and iOS (plaa's own, with scramble-media's apple/ffmpeg.patch) with the libraries it is built with, each package naming them and carrying their licenses", "https://ffmpeg.org"),
    ("SRT", "MPL-2.0", "SRT streams; carried on macOS, iOS and Android, with scramble-media's apple/srt.patch on macOS and iOS", "https://github.com/Haivision/srt"),
    ("libass", "ISC", "ASS and SSA subtitles; the system's on Linux, carried on Windows, macOS, iOS and Android", "https://github.com/libass/libass"),
    ("FreeType", "FTL OR GPL-2.0-or-later", "glyphs for libass; carried on Windows, macOS, iOS and Android", "https://freetype.org"),
    ("HarfBuzz", "MIT", "text shaping for libass; carried on Windows, macOS, iOS and Android", "https://harfbuzz.github.io"),
    ("FriBidi", "LGPL-2.1-or-later", "right to left text for libass; carried on Windows, macOS, iOS and Android", "https://github.com/fribidi/fribidi"),
    ("Fontconfig", "HPND", "finds fonts for libass; carried on iOS and Android", "https://gitlab.freedesktop.org/fontconfig/fontconfig"),
    ("Expat", "MIT", "reads Fontconfig's settings; carried on iOS and Android", "https://github.com/libexpat/libexpat"),
    ("libxml2", "MIT", "DASH streams; carried on iOS and Android", "https://gitlab.gnome.org/GNOME/libxml2"),
    ("dav1d", "BSD-2-Clause", "decodes AV1; carried on iOS and Android", "https://code.videolan.org/videolan/dav1d"),
    ("SVT-AV1", "BSD-3-Clause-Clear", "encodes AV1; carried on iOS and Android", "https://gitlab.com/AOMediaCodec/SVT-AV1"),
    ("Opus", "BSD-3-Clause", "encodes Opus; carried on iOS and Android", "https://github.com/xiph/opus"),
    ("LAME", "LGPL-2.0-or-later", "encodes MP3; carried on iOS and Android", "https://lame.sourceforge.io"),
    ("zimg", "WTFPL", "turns HDR colors into SDR; carried on iOS and Android", "https://github.com/sekrit-twc/zimg"),
    ("Microsoft Visual C++ runtime", "Microsoft Visual Studio license, distributable code", "DLLs that libass and the libraries it needs load, carried on Windows as Microsoft signs them", "https://learn.microsoft.com/cpp/windows/redistributing-visual-cpp-files"),
    ("Roboto Flex", "OFL-1.1", "interface font, from scramble-ui", "https://github.com/googlefonts/roboto-flex"),
    ("Noto Sans SC, Noto Sans TC", "OFL-1.1", "Chinese text, carried on iOS", "https://github.com/notofonts/noto-cjk"),
    ("Noto Color Emoji", "OFL-1.1", "emoji, carried on iOS", "https://github.com/googlefonts/noto-emoji"),
    ("Material Symbols Rounded", "Apache-2.0", "icons, from scramble-ui", "https://github.com/google/material-design-icons"),
    ("smithay-clipboard", "MIT", "vendored with a drag and drop patch, see vendor/PATCHES.md", "https://github.com/Smithay/smithay-clipboard"),
    ("iced_graphics, iced_wgpu, iced_widget", "MIT", "with patches, from scramble-ui's vendor/", "https://github.com/iced-rs/iced"),
    ("winit", "Apache-2.0", "with patches from scramble-ui's vendor/", "https://github.com/rust-windowing/winit"),
    ("KDE's window blur protocol", "LGPL-2.1-or-later", "the description winit's wayland-protocols-plasma is generated from, on Linux", "https://github.com/KDE/plasma-wayland-protocols"),
]

OWN = {"plaa", "plaa-assist", "plaa-cast", "plaa-store"}


def dependencies():
    """Every package plaa is built from, on any system, but plaa's own."""
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked"], cwd=ROOT
        )
    )
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    root = next(
        package_id for package_id, package in packages.items() if package["name"] == "plaa"
    )
    seen, stack = set(), [root]
    while stack:
        package_id = stack.pop()
        if package_id in seen:
            continue
        seen.add(package_id)
        for dependency in nodes[package_id]["deps"]:
            # Build scripts and normal dependencies end up in the programs
            # or shape them; development dependencies do not.
            if any(kind["kind"] in (None, "build") for kind in dependency["dep_kinds"]):
                stack.append(dependency["pkg"])
    return sorted(
        (packages[package_id] for package_id in seen if packages[package_id]["name"] not in OWN),
        key=lambda package: (package["name"], package["version"]),
    )


LICENSE_FILE = re.compile(r"(un)?licen[cs]e|copying|copyright|notice", re.I)
NOT_TEXT = {".c", ".go", ".h", ".html", ".json", ".py", ".rs", ".toml"}
RULE = "=" * 78

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""

BSD_2 = """Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""


def tidy(text):
    lines = [line.rstrip() for line in text.lstrip("\ufeff").splitlines()]
    return "\n".join(lines).strip("\n")


def shipped(folder):
    """The license texts a component carries, those of code inside it too."""
    return {
        text
        for path in folder.rglob("*")
        if LICENSE_FILE.match(path.name) and path.suffix.lower() not in NOT_TEXT and path.is_file()
        if (text := tidy(path.read_text(encoding="utf-8", errors="replace")))
    }


def repository(package):
    url = (package.get("repository") or package["name"]).lower()
    return "/".join(url.split("://")[-1].removesuffix(".git").split("/")[:3])


def standard(package, texts):
    """A crate without a license file: its declared license's own text."""
    license = package["license"]
    names = [author.split(" <")[0] for author in package["authors"]]
    holder = f"Copyright (c) {', '.join(names) or 'the ' + repository(package).split('/')[-1] + ' authors'}\n\n"
    if re.search(r"\bMIT\b", license):
        return {holder + MIT}
    if "Apache-2.0" in license:
        return {tidy((ROOT / "packaging/licenses/LICENSE-MaterialSymbols.txt").read_text())}
    if license == "CC0-1.0":
        return {"CC0 1.0 Universal: dedicated to the public domain.\nhttps://creativecommons.org/publicdomain/zero/1.0/legalcode"}
    if license == "BSD-2-Clause":
        return {holder + BSD_2}
    for other, found in texts:
        if other["license"] == license and found:
            return found
    sys.exit(f"{package['name']} {package['version']} carries no license text: {license}")


def read_rust():
    """The notices of the crates built into Rust's standard library."""
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    page = Path(sysroot, "share/doc/rust/COPYRIGHT-library.html").read_text(encoding="utf-8")
    users = defaultdict(set)
    for section in page.split("<h3>\U0001f4e6 ")[1:]:
        name, version = section.split("</h3>")[0].split("-", 1)
        while not version[0].isdigit():
            more, version = version.split("-", 1)
            name += "-" + more
        for text in re.findall(r"<pre>(.*?)</pre>", section, re.S):
            users[tidy(html.unescape(text))].add(f"{name} {version}")
    notices = sorted([sorted(names), text] for text, names in users.items())
    RUST.write_text(json.dumps(notices, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


def license_texts(crates):
    texts = [(package, shipped(Path(package["manifest_path"]).parent)) for package in crates]
    users = defaultdict(set)
    users["Copyright (c) The Rust Project contributors\n\n" + MIT].add("the Rust standard library")
    for names, text in json.loads(RUST.read_text(encoding="utf-8")):
        users[text].update(names)
    for package, found in texts:
        folder = Path(package["manifest_path"]).parent
        if not any(LICENSE_FILE.match(path.name) for path in folder.iterdir()):
            siblings = [
                more for other, more in texts if more and repository(other) == repository(package)
            ]
            found = found | (min(siblings, key=len) if siblings else standard(package, texts))
        for text in found:
            users[text].add(f'{package["name"]} {package["version"]}')
    for text in users:
        if "LLVM Exceptions to the Apache 2.0 License" in text:
            users[text].add("LLVM's libunwind and compiler-rt")
    return listing(
        "The licenses of the Rust crates plaa and Rust's standard library are built\n"
        "from, on every system, each text once, after the names it covers.\n"
        "THIRD-PARTY.md lists plaa's crates by license. A crate published without a\n"
        "license file has the text its repository's other crates carry, or its\n"
        "license's standard text.",
        users,
    )


def listing(heading, users):
    parts = [heading]
    for names, text in sorted((sorted(names), text) for text, names in users.items()):
        parts.append(f"{RULE}\n{textwrap.fill(', '.join(names), 78, break_on_hyphens=False)}\n{RULE}\n\n{text}")
    return "\n\n".join(parts) + "\n"


def folder_texts(root):
    users = defaultdict(set)
    for folder in sorted(path for path in root.iterdir() if path.is_dir()):
        for text in shipped(folder):
            users[text].add(folder.name)
    return listing(
        "The licenses of the libraries inside the FFmpeg build that plaa's Windows and\n"
        "Arch Linux packages carry, as found in their sources, each text once, after\n"
        "the libraries it covers.",
        users,
    )


def document(crates):
    by_license = defaultdict(list)
    for package in crates:
        license = package.get("license") or "see the crate"
        by_license[license].append(f'{package["name"]} {package["version"]}')
    lines = [
        "# Third-party components",
        "",
        "plaa is licensed under the GNU General Public License, version 3 or",
        "later (see LICENSE). It is built from the components below, each",
        "under its own license. This file is generated by",
        "`scripts/third-party.py`.",
        "",
        "## Bundled libraries and fonts",
        "",
        "| Component | License | Use |",
        "|---|---|---|",
    ]
    for name, license, use, url in BUNDLED:
        lines.append(f"| [{name}]({url}) | {license} | {use} |")
    lines += [
        "",
        f"## Rust crates ({len(crates)})",
        "",
        "Grouped by license, as each crate declares it.",
        "",
    ]
    for license in sorted(by_license, key=lambda license: (-len(by_license[license]), license)):
        lines.append(f"### {license}")
        lines.append("")
        lines.append(", ".join(by_license[license]))
        lines.append("")
    return "\n".join(lines)


def main():
    if "--folders" in sys.argv[1:]:
        source, out = sys.argv[2:]
        Path(out).write_text(folder_texts(Path(source)), encoding="utf-8")
        return
    if "--rust" in sys.argv[1:]:
        read_rust()
    crates = dependencies()
    outputs = {OUTPUT: document(crates), TEXTS: license_texts(crates)}
    if "--check" in sys.argv[1:]:
        old = [
            str(path.relative_to(ROOT))
            for path, text in outputs.items()
            if not path.exists() or path.read_text(encoding="utf-8") != text
        ]
        if old:
            sys.exit(f"{' and '.join(old)} out of date: run python3 scripts/third-party.py")
        return
    for path, text in outputs.items():
        path.write_text(text, encoding="utf-8")
        print(f"wrote {path.relative_to(ROOT)}: {len(crates)} crates")


if __name__ == "__main__":
    main()

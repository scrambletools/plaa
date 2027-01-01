#!/bin/bash
# Prints the folder with scramble-media's scripts for Apple's systems, at the commit Cargo.toml pins.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
pin=$(sed -n 's/^scramble-media = .*rev = "\([0-9a-f]\{40\}\)".*/\1/p' "$root/Cargo.toml")
[ -n "$pin" ] || { echo "shared.sh: Cargo.toml pins no scramble-media" >&2; exit 1; }
copy=$root/target/scramble-media/$pin
if [ ! -d "$copy" ]; then
    mkdir -p "$root/target/scramble-media"
    work=$(mktemp -d "$root/target/scramble-media/new.XXXXXX")
    git init -q "$work"
    git -C "$work" fetch -q --depth 1 https://github.com/scrambletools/scramble-media "$pin"
    git -C "$work" -c advice.detachedHead=false checkout -q FETCH_HEAD
    mv "$work" "$copy"
fi
echo "$copy/apple"

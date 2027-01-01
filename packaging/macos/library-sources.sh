#!/bin/bash
# Fetches the source of each library that the app's libraries.txt files name, with the patches and the script FFmpeg and SRT are built with, into one archive.
set -euo pipefail

usage='usage: library-sources.sh ARCHIVE LIST...'
archive=${1:?$usage}
shift
[ $# -gt 0 ] || { echo "$usage" >&2; exit 2; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
shared=$("$(dirname "$0")/../apple/shared.sh")
cp "$@" "$shared"/*.patch "$shared/ffmpeg.sh" "$work/"
urls=$(awk '$1 ~ /^https?:/ {print $1}' "$@" | sort -u)
[ -n "$urls" ] || { echo "library-sources.sh: no addresses in $*" >&2; exit 1; }

get() { curl -sSLf --retry 3 --retry-all-errors -o "$1" "$2"; }
while read -r url; do
    file="$work/$(basename "$url")"
    # Projects may name their archives alike, such as v1.0.tar.gz.
    [ ! -e "$file" ] || file="$work/$(cksum <<<"$url" | cut -d' ' -f1)-$(basename "$url")"
    # GNU's addresses lead to a mirror picked at random, so if one fails, take GNU's own copy.
    path=${url#*://ftpmirror.gnu.org/}
    if ! get "$file" "$url"; then
        [ "$path" != "$url" ] || exit 1
        get "$file" "https://ftp.gnu.org/gnu/${path#gnu/}"
    fi
done <<<"$urls"
tar -cf "$archive" -C "$work" .
echo "$archive: the sources of $(wc -l <<<"$urls" | tr -d ' ') libraries"

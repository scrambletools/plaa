#!/usr/bin/env bash
# Puts each Linux package in DIR in one download with the avb-endpointd and gptpd it needs.
set -euo pipefail
shopt -s nullglob

here=$(cd "$(dirname "$0")" && pwd)
dir=${1:?usage: downloads.sh DIR VERSION}
version=${2:?usage: downloads.sh DIR VERSION}
fail() { echo "downloads.sh: $*" >&2; exit 1; }

bundle() {
    local system=$1 arch=$2 package=$3 helper matches files
    shift 3
    files=("$package")
    for helper; do
        matches=("$dir"/$helper)
        [ ${#matches[@]} -eq 1 ] || fail "${#matches[@]} files match $helper"
        files+=("$(basename "${matches[0]}")")
    done
    local name="plaa-$version-$system-$arch"
    tar -czf "$dir/$name.tar.gz" --owner=0 --group=0 --transform "s,^,$name/," -C "$dir" "${files[@]}" -C "$here" install.sh
    echo "$name.tar.gz: ${files[*]}"
    made=$((made + 1))
}

made=0
for path in "$dir"/plaa_"$version"-1[.~]*.deb; do
    package=$(basename "$path")
    rest=${package#"plaa_$version-1"?}
    rest=${rest%.deb}
    arch=${rest##*_}
    bundle "${rest%_*}" "$arch" "$package" "gptpd_*_$arch.deb" "avb-endpointd_*_$arch.deb"
done
for path in "$dir"/plaa-"$version"-1.fc*.rpm; do
    package=$(basename "$path")
    rest=${package#"plaa-$version-1."}
    rest=${rest%.rpm}
    system=${rest%%.*}
    arch=${rest#*.}
    bundle "fedora${system#fc}" "$arch" "$package" "gptpd-*.$arch.rpm" "avb-endpointd-*.$arch.rpm"
done
for path in "$dir"/plaa-"$version"-1-*.pkg.tar.*; do
    package=$(basename "$path")
    rest=${package#"plaa-$version-1-"}
    arch=${rest%%.*}
    bundle arch "$arch" "$package" "gptpd-*-$arch.pkg.tar.*" "avb-endpointd-*-$arch.pkg.tar.*"
done
[ "$made" -gt 0 ] || fail "no plaa packages for $version in $dir"

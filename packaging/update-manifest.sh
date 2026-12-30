#!/usr/bin/env bash
# Writes and signs DIR/update.json, which plaa's updater reads, from the
# release's files in DIR, with scramble-ui's scripts/update-manifest.py:
#
#   packaging/update-manifest.sh SCRIPT DIR VERSION KEY
#
# Each .deb, .rpm and Arch target lists avb-endpointd's and gptpd's packages of
# its processor too, as no repository carries them.
set -euo pipefail
script=${1:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
dir=${2:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
version=${3:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
key=${4:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
shopt -s nullglob

fail() { echo "update-manifest.sh: $*" >&2; exit 1; }

# The one file in DIR that matches a pattern.
one() {
    local matches=("$dir"/$1)
    [ ${#matches[@]} -eq 1 ] || fail "${#matches[@]} files match $1"
    basename "${matches[0]}"
}

# The processor as Rust names it, from a package's name for it.
rust_arch() {
    case $1 in
    amd64 | x64 | x86_64) echo x86_64 ;;
    arm64 | aarch64) echo aarch64 ;;
    riscv64) echo riscv64 ;;
    *) fail "no processor for $1" ;;
    esac
}

targets=()
for arch in x64 arm64; do
    rust=$(rust_arch "$arch")
    msi=$(one "plaa-$version-$arch.msi")
    zip=$(one "plaa-$version-$arch-windows.zip")
    targets+=("windows-$rust-msi=$msi" "windows-$rust-zip=$zip")
done
for arch in arm64 x86_64; do
    rust=$(rust_arch "$arch")
    pkg=$(one "plaa-$version-$arch.pkg")
    targets+=("macos-$rust-pkg=$pkg")
done
debs=0
for path in "$dir"/plaa_"$version"-1.*_*.deb; do
    name=$(basename "$path")
    rest=${name#"plaa_$version-1."}
    rest=${rest%.deb}
    flavor=${rest%_*}
    arch=${rest##*_}
    rust=$(rust_arch "$arch")
    endpointd=$(one "avb-endpointd_*_$arch.deb")
    gptpd=$(one "gptpd_*_$arch.deb")
    targets+=("linux-$rust-deb-$flavor=$name,$endpointd,$gptpd")
    debs=$((debs + 1))
done
rpms=0
for path in "$dir"/plaa-"$version"-1.*.rpm; do
    name=$(basename "$path")
    rest=${name#"plaa-$version-1."}
    rest=${rest%.rpm}
    flavor=${rest%.*}
    arch=${rest##*.}
    rust=$(rust_arch "$arch")
    endpointd=$(one "avb-endpointd-*.$arch.rpm")
    gptpd=$(one "gptpd-*.$arch.rpm")
    targets+=("linux-$rust-rpm-$flavor=$name,$endpointd,$gptpd")
    rpms=$((rpms + 1))
done
archs=0
for path in "$dir"/plaa-"$version"-1-*.pkg.tar.*; do
    name=$(basename "$path")
    rest=${name#"plaa-$version-1-"}
    arch=${rest%%.*}
    rust=$(rust_arch "$arch")
    endpointd=$(one "avb-endpointd-*-$arch.pkg.tar.*")
    gptpd=$(one "gptpd-*-$arch.pkg.tar.*")
    targets+=("linux-$rust-pacman=$name,$endpointd,$gptpd")
    archs=$((archs + 1))
done
[ "$debs" -gt 0 ] || fail "no plaa .deb for $version in $dir"
[ "$rpms" -gt 0 ] || fail "no plaa .rpm for $version in $dir"
[ "$archs" -gt 0 ] || fail "no plaa Arch package for $version in $dir"
python3 "$script" write --app plaa --version "$version" --tag "v$version" --key "$key" \
    "$dir" "${targets[@]}"

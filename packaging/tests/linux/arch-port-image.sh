#!/usr/bin/env bash
# Makes a Docker image of an Arch port, which Docker Hub's archlinux does not cover.
set -euo pipefail

arch=${1:?usage: arch-port-image.sh ARCH IMAGE}
image=${2:?usage: arch-port-image.sh ARCH IMAGE}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

case $arch in
aarch64)
    key=68B3537F39A313B3E574D06777193F152BDBE6A6
    keyring=https://raw.githubusercontent.com/archlinuxarm/PKGBUILDs/master/core/archlinuxarm-keyring/archlinuxarm.gpg
    system=http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz
    fetch=(curl -sSLf --retry 5 --retry-all-errors)
    "${fetch[@]}" -o system.tar.gz "$system"
    "${fetch[@]}" -o system.tar.gz.sig "$system.sig"
    "${fetch[@]}" -o keyring.gpg "$keyring"
    mkdir -m 700 gnupg
    gpg --homedir gnupg -q --import keyring.gpg
    status=$(gpg --homedir gnupg --status-fd 1 --verify system.tar.gz.sig system.tar.gz 2>/dev/null || true)
    grep -Eq "^\[GNUPG:\] VALIDSIG .*$key" <<<"$status" || { echo "$system is not signed by $key" >&2; exit 1; }
    platform=linux/arm64
    populate=archlinuxarm
    ;;
*)
    echo "arch-port-image.sh: no Arch port for $arch" >&2
    exit 2
    ;;
esac

docker import --platform "$platform" system.tar.gz arch-port-system >/dev/null
docker build --platform "$platform" -t "$image" - <<DOCKERFILE
FROM arch-port-system
RUN sed -i 's/^CheckSpace/#CheckSpace/; s/^\[options\]/&\\nDisableSandbox/' /etc/pacman.conf && \\
    pacman-key --init && pacman-key --populate $populate && \\
    { pacman -Qq | grep -E '^linux-(aarch64|firmware)' | xargs -r pacman -Rdd --noconfirm; } && \\
    pacman -Syu --noconfirm && rm -rf /var/cache/pacman/pkg/*
CMD ["/bin/bash"]
DOCKERFILE

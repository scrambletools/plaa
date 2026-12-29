#!/usr/bin/env bash
# Makes a Docker image of an Arch port, as Docker Hub's archlinux is for
# x86_64 alone, for build-arch.sh and run.sh to work in:
#
#   packaging/tests/linux/arch-port-image.sh ARCH IMAGE
#
# ARCH is aarch64, for Arch Linux ARM, from the system it offers, checked
# against the signature of its build key. It is for a machine of that
# architecture. Its kernel and firmware are left out.
set -euo pipefail

arch=${1:?usage: arch-port-image.sh ARCH IMAGE}
image=${2:?usage: arch-port-image.sh ARCH IMAGE}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

case $arch in
aarch64)
    # Arch Linux ARM Build System <builder@archlinuxarm.org>, whose
    # fingerprint archlinuxarm.org's downloads page gives.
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
# CheckSpace cannot tell a container's file system.
docker build --platform "$platform" -t "$image" - <<DOCKERFILE
FROM arch-port-system
RUN sed -i 's/^CheckSpace/#CheckSpace/' /etc/pacman.conf && \\
    pacman-key --init && pacman-key --populate $populate && \\
    { pacman -Qq | grep -E '^linux-(aarch64|firmware)' | xargs -r pacman -Rdd --noconfirm; } && \\
    pacman -Syu --noconfirm && rm -rf /var/cache/pacman/pkg/*
CMD ["/bin/bash"]
DOCKERFILE

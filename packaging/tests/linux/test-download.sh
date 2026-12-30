#!/usr/bin/env bash
# Installs a Linux download in a fresh container, over helpers newer than its own and over none:
#
#   test-download.sh DOWNLOAD [older|newer|none]
set -euo pipefail

download=$(readlink -f "${1:?usage: test-download.sh DOWNLOAD [older|newer|none]}")
helpers=${2:-none}
work=$(mktemp -d)
fail() { echo "FAIL: $*" >&2; exit 1; }
case $(basename "$download") in
*-fedora*) kind=rpm answer=y ;;
*-arch-*) kind=arch answer= ;;
*) kind=deb answer=y ;;
esac
if [ $kind = deb ]; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q >/dev/null
fi
if [ $kind = rpm ]; then dnf install -y rpm-build tar >/dev/null; fi
if [ $kind = arch ]; then pacman -Syu --noconfirm --needed tar fakeroot >/dev/null; fi

# A stand-in for helper $1 at version $2, with nothing in it.
stand_in() {
    local root=$work/$1 file
    mkdir -p "$root"
    case $kind in
    deb)
        mkdir "$root/DEBIAN"
        printf 'Package: %s\nVersion: %s-1\nArchitecture: all\nMaintainer: test\nDescription: test\n' "$1" "$2" \
            >"$root/DEBIAN/control"
        file=$work/$1.deb
        dpkg-deb -b "$root" "$file" >/dev/null
        dpkg -i "$file"
        ;;
    rpm)
        printf 'Name: %s\nVersion: %s\nRelease: 1\nSummary: test\nLicense: MIT\nBuildArch: noarch\n%%description\ntest\n%%files\n' \
            "$1" "$2" >"$work/$1.spec"
        rpmbuild -bb --quiet --define "_rpmdir $work/rpms" "$work/$1.spec"
        rpm -i "$work"/rpms/noarch/"$1"-*.rpm
        ;;
    arch)
        printf 'pkgname = %s\npkgver = %s-1\npkgdesc = test\nurl = test\nbuilddate = 1\npackager = test\nsize = 0\narch = any\n' \
            "$1" "$2" >"$root/.PKGINFO"
        tar -C "$root" -cf "$work/$1.pkg.tar" .PKGINFO
        pacman -U --noconfirm "$work/$1.pkg.tar"
        ;;
    esac
}
installed() {
    case $kind in
    deb) dpkg-query -W -f '${Version}' "$1" ;;
    rpm) rpm -q --qf '%{VERSION}-%{RELEASE}' "$1" ;;
    arch) pacman -Q "$1" | cut -d' ' -f2 ;;
    esac
}

install_download() {
    sh "$folder/install.sh" < <(yes "$answer" 2>/dev/null)
}

case $helpers in
older) have=0.0.1 ;;
newer) have=99.0.0 ;;
none) have= ;;
*) fail "not older, newer or none: $helpers" ;;
esac
if [ -n "$have" ]; then
    stand_in gptpd $have
    stand_in avb-endpointd $have
fi

tar -xf "$download" -C "$work"
folder=$work/$(basename "$download" .tar.gz)
if [ -n "${PLAA_TEST_PLAIN:-}" ]; then
    cd "$folder"
    case $kind in
    deb) apt-get install -y ./*.deb ;;
    rpm) dnf install -y ./*.rpm ;;
    arch) pacman -U --noconfirm ./*.pkg.tar.* ;;
    esac
else
    install_download
fi
for helper in gptpd avb-endpointd; do
    version=$(installed $helper)
    echo "$helper $version"
    case $helpers in
    newer) [ "$version" = $have-1 ] || fail "$helper $have became $version" ;;
    *) [ "$version" != 0.0.1-1 ] || fail "$helper was not upgraded" ;;
    esac
done
plaa --version
install_download || fail "installing again failed"
echo "Passed: $(basename "$download"), helpers before: $helpers"

#!/usr/bin/env bash
# Prepares a release's packages for Omarchy, whose repository is
# omacom/omarchy-pkgs: plaa's, and avb-endpointd's and gptpd's of the
# versions the release carries, which no distribution has. Each one Omarchy
# lacks, or has an older version of, gets a branch named PACKAGE-VERSION
# with one commit, on Omarchy's master. Nothing is pushed or sent.
#
#   packaging/omarchy/prepare.sh TAG CHECKOUT OUT
#
# CHECKOUT is a clone of omacom/omarchy-pkgs. OUT gets each branch as a
# patch, "branches" with their names in the order they have to go in, and
# "summary.md" with a link for each, which opens its pull request filled in
# once the branch is on the fork. It needs gh signed in, and Docker, as
# Omarchy's list of who makes which package is written with makepkg.
set -euo pipefail

tag=${1:?usage: prepare.sh TAG CHECKOUT OUT}
checkout=$(readlink -f "${2:?usage: prepare.sh TAG CHECKOUT OUT}")
out=${3:?usage: prepare.sh TAG CHECKOUT OUT}
here=$(cd "$(dirname "$0")" && pwd)
fork=scrambletools:omarchy-pkgs
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "$tag is not a release's tag" >&2; exit 1; }
mkdir -p "$out"
out=$(readlink -f "$out")
: >"$out/branches"

git() { command git -C "$checkout" "$@"; }
base=$(git rev-parse origin/master)

# The versions of the daemons this release carries, from its files' names.
files=$(gh release view "$tag" -R scrambletools/plaa --json assets --jq '.assets[].name' 2>/dev/null ||
    gh api "repos/scrambletools/plaa/releases/tags/$tag" --jq '.assets[].name')
carried() {
    local version
    version=$(sed -n "s/^$1_\([0-9.]*\)-[0-9]*_amd64\.deb$/\1/p" <<<"$files")
    [ -n "$version" ] || { echo "$tag carries no $1" >&2; exit 1; }
    echo "$version"
}
gptpd=$(carried gptpd)
endpointd=$(carried avb-endpointd)

# prepare PACKAGE VERSION REPOSITORY RELEASE ABOUT
prepare() {
    local package=$1 version=$2 repository=$3 release=$4 about=$5
    local directory="pkgbuilds/$package" branch="$1-$2" has title body
    has=$(git show "$base:$directory/PKGBUILD" 2>/dev/null | sed -n 's/^pkgver=//p' || true)
    if [ -n "$has" ] && [ "$(printf '%s\n' "$has" "$version" | sort -V | tail -1)" = "$has" ]; then
        echo "- $package: Omarchy has $has already." >>"$out/summary.md"
        return
    fi

    git checkout -q -B "$branch" "$base"
    mkdir -p "$checkout/$directory/.omarchy"
    # The recipe the release carries, its checksum filled in. Omarchy
    # builds for x86_64 and aarch64 alone.
    local url="https://github.com/scrambletools/$repository/releases/download/$release" install
    curl -sSLf "$url/PKGBUILD" | sed "/^arch=/s/ 'riscv64'//" >"$checkout/$directory/PKGBUILD"
    grep -qx "pkgver=$version" "$checkout/$directory/PKGBUILD" ||
        { echo "$release's PKGBUILD is not $package $version" >&2; exit 1; }
    ! grep -q SKIP "$checkout/$directory/PKGBUILD" ||
        { echo "$release's PKGBUILD has no checksum" >&2; exit 1; }
    install=$(sed -n 's/^install=//p' "$checkout/$directory/PKGBUILD")
    [ -z "$install" ] || curl -sSLf "$url/$install" -o "$checkout/$directory/$install"
    # What Omarchy has recorded there since, it keeps.
    [ -e "$checkout/$directory/.omarchy/package.json" ] ||
        cp "$here/$package.json" "$checkout/$directory/.omarchy/package.json"
    docker run --rm -v "$checkout:/work" -w /work archlinux:base-devel bash -c "
        set -e
        pacman -Sy --noconfirm --needed git jq python >/dev/null
        useradd -m builder
        git config --system --add safe.directory /work
        chown builder release release/owners.json
        runuser -u builder -- bin/release-owners $package
        chown --reference=/work release release/owners.json"
    git add "$directory" release/owners.json
    if [ -n "$has" ]; then title="$package: update to $version"; else title="Add $package $version"; fi
    git -c user.name='Scramble Tools' \
        -c user.email='162384439+scrambletoolsdev@users.noreply.github.com' \
        commit -q -m "$title"
    git format-patch -q -1 --stdout >"$out/$branch.patch"
    echo "$branch" >>"$out/branches"

    body="$about

https://github.com/scrambletools/$repository/releases/tag/$release

Tested by building it with \`bin/build\` for x86_64 and aarch64."
    [ -n "$has" ] || body="$body

\`\"sync\": false\`: we send each new version ourselves, as a pull request, once we have approved it."
    echo "- $package $version: [open the pull request](https://github.com/omacom/omarchy-pkgs/compare/master...$fork:$branch?expand=1&title=$(jq -rn --arg v "$title" '$v|@uri')&body=$(jq -rn --arg v "$body" '$v|@uri'))" >>"$out/summary.md"
}

{
    echo "## plaa $tag for Omarchy"
    echo
    echo "Nothing is sent until you open a pull request. Open them in this order, each once the one before is merged and published, as each package needs the one above it."
    echo
} >"$out/summary.md"
prepare gptpd "$gptpd" gptp "v$gptpd" \
    "gptpd keeps IEEE 802.1AS (gPTP) time for AVB audio without moving a clock. avb-endpointd, which plaa plays to AVB speakers through, depends on it."
prepare avb-endpointd "$endpointd" Linux-AVB-Endpoint "avb-endpointd-v$endpointd" \
    "avb-endpointd puts a computer on an AVB or Milan audio network, through PipeWire. plaa depends on it to play to AVB speakers and amplifiers. It depends on gptpd, which goes in first."
prepare plaa "${tag#v}" plaa "$tag" \
    "plaa is a fast, lightweight player for video and audio files and streams, on FFmpeg, Vulkan and Wayland. It follows the Omarchy theme as it changes. https://plaa.run

It depends on avb-endpointd, which goes in first, and links FFmpeg, so it is rebuilt when FFmpeg moves."
git checkout -q --detach "$base"
cat "$out/summary.md"

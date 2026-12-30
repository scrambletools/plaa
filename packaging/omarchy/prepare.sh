#!/usr/bin/env bash
# Makes a branch and patch that put a release of plaa in Omarchy's repository; see docs/RELEASING.md.
set -euo pipefail

tag=${1:?usage: prepare.sh TAG CHECKOUT OUT}
checkout=$(readlink -f "${2:?usage: prepare.sh TAG CHECKOUT OUT}")
out=${3:?usage: prepare.sh TAG CHECKOUT OUT}
here=$(cd "$(dirname "$0")" && pwd)
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "$tag is not a release's tag" >&2; exit 1; }
version=${tag#v}
branch="plaa-$version"
directory=pkgbuilds/plaa
recipe="$checkout/$directory/PKGBUILD"
mkdir -p "$out"
out=$(readlink -f "$out")
: >"$out/branches"

git() { command git -C "$checkout" "$@"; }
base=$(git rev-parse origin/master)
has=$(git show "$base:$directory/PKGBUILD" 2>/dev/null | sed -n 's/^pkgver=//p' || true)
if [ -n "$has" ] && [ "$(printf '%s\n' "$has" "$version" | sort -V | tail -1)" = "$has" ]; then
    echo "Omarchy has plaa $has already." | tee "$out/summary.md"
    exit
fi

git checkout -q -B "$branch" "$base"
mkdir -p "$checkout/$directory/.omarchy"
curl -sSLf "https://github.com/scrambletools/plaa/releases/download/$tag/PKGBUILD" |
    sed -f "$here/recipe.sed" >"$recipe"
grep -qx "pkgver=$version" "$recipe" || { echo "$tag's PKGBUILD is not plaa $version" >&2; exit 1; }
! grep -q SKIP "$recipe" || { echo "$tag's PKGBUILD has no checksum" >&2; exit 1; }
[ -e "$checkout/$directory/.omarchy/package.json" ] ||
    cp "$here/plaa.json" "$checkout/$directory/.omarchy/package.json"
docker run --rm -v "$checkout:/work" -w /work archlinux:base-devel bash -c "
    set -e
    pacman -Sy --noconfirm --needed git jq python >/dev/null
    useradd -m builder
    git config --system --add safe.directory /work
    chown builder release release/owners.json
    runuser -u builder -- bin/release-owners plaa
    chown --reference=/work release release/owners.json"
git add "$directory" release/owners.json
if [ -n "$has" ]; then title="plaa: update to $version"; else title="Add plaa $version"; fi
git -c user.name='Scramble Tools' \
    -c user.email='162384439+scrambletoolsdev@users.noreply.github.com' \
    commit -q -m "$title"
git format-patch -q -1 --stdout >"$out/$branch.patch"
echo "$branch" >>"$out/branches"

body="plaa is a fast, lightweight player for video and audio files and streams, on FFmpeg, Vulkan and Wayland. It follows the Omarchy theme as it changes. https://plaa.run

It links FFmpeg, so it is rebuilt when FFmpeg moves. Everything it requires is in Arch's repositories; only sending to AVB speakers takes packages of our own, which are optional.

https://github.com/scrambletools/plaa/releases/tag/$tag

Tested by building it with \`bin/build\` for x86_64 and aarch64."
[ -n "$has" ] || body="$body

\`\"sync\": false\`: we send each new version ourselves, as a pull request, once we have approved it."
{
    echo "## plaa $tag for Omarchy"
    echo
    echo "Nothing is sent until you [open the pull request](https://github.com/omacom/omarchy-pkgs/compare/master...scrambletools:omarchy-pkgs:$branch?expand=1&title=$(jq -rn --arg v "$title" '$v|@uri')&body=$(jq -rn --arg v "$body" '$v|@uri'))."
} >"$out/summary.md"
git checkout -q --detach "$base"
cat "$out/summary.md"

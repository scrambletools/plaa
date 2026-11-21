#!/usr/bin/env bash
# Assembles plaa's website (plaa.run) into OUT: the pages in site/, in
# every language the app speaks, with the latest release's downloads,
# plus the icon, from the repository.
#
#   scripts/build-site.sh [OUT]
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/site}

rm -rf "$out"
mkdir -p "$out"
cp -r "$root"/site/. "$out/"
# The translations go into the pages rather than beside them.
rm -rf "$out/i18n"
# The latest release, whose files fill in the download table, and its
# PKGBUILD, whose arch=() the Arch row lists; gh needs to be signed in,
# as GH_TOKEN in CI.
release=$(mktemp)
pkgbuild=$(mktemp)
trap 'rm -f "$release" "$pkgbuild"' EXIT
gh api repos/scrambletools/plaa/releases/latest >"$release"
gh release download "$(jq -r .tag_name "$release")" --repo scrambletools/plaa \
    --pattern PKGBUILD --output "$pkgbuild" --clobber
python3 "$root/scripts/site-i18n.py" build "$out" "$release" "$pkgbuild"
cp "$root/data/icons/hicolor/scalable/apps/run.plaa.svg" "$out/icon.svg"
echo "Built the site in $out"

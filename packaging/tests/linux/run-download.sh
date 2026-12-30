#!/usr/bin/env bash
# Makes the Linux download from the packages in each DIR and tests it in fresh containers of IMAGE:
#
#   run-download.sh IMAGE DIR...
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
image=${1:?usage: run-download.sh IMAGE DIR...}
shift
work=$(mktemp -d)
for dir; do cp "$dir"/*.{deb,rpm,pkg.tar.*} "$work" 2>/dev/null || true; done
for file in "$work"/*~*; do
    if [ -e "$file" ]; then mv "$file" "${file//'~'/.}"; fi
done
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../../../Cargo.toml" | head -1)
"$here/../../linux/downloads.sh" "$work" "$version"
download=$(basename "$work"/*.tar.gz)

declare -A tests
for helpers in newer older none; do
    docker run --rm --network host -v "$here:/tests:ro" -v "$work:/downloads:ro" "$image" \
        bash /tests/test-download.sh "/downloads/$download" $helpers >"$work/$helpers.log" 2>&1 &
    tests[$helpers]=$!
done
failed=0
for helpers in "${!tests[@]}"; do
    wait "${tests[$helpers]}" || failed=1
    echo "== helpers before: $helpers"
    tail -n 40 "$work/$helpers.log"
done
exit $failed

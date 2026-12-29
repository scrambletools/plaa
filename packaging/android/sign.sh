#!/bin/bash
# Signs a bundle for Google Play with plaa's upload key, which Play knows
# plaa's bundles by; Google signs what phones install with a key it keeps.
#
#   packaging/android/sign.sh BUNDLE OUT
#
# The key is in the file ANDROID_KEYSTORE under ANDROID_KEY_ALIAS, and both
# are opened with ANDROID_KEYSTORE_PASSWORD.
set -euo pipefail

bundle=${1:?usage: sign.sh BUNDLE OUT}
out=${2:?usage: sign.sh BUNDLE OUT}
: "${ANDROID_KEYSTORE:?}" "${ANDROID_KEY_ALIAS:?}" "${ANDROID_KEYSTORE_PASSWORD:?}"
export ANDROID_KEYSTORE_PASSWORD

jarsigner -keystore "$ANDROID_KEYSTORE" -storepass:env ANDROID_KEYSTORE_PASSWORD \
    -sigalg SHA256withRSA -digestalg SHA-256 -signedjar "$out" "$bundle" "$ANDROID_KEY_ALIAS" >/dev/null
# It is read back, as jarsigner answers well for a jar without a signature.
if ! jarsigner -verify "$out" | grep -q '^jar verified'; then
    echo "$out is not signed" >&2
    exit 1
fi
echo "Signed $out"

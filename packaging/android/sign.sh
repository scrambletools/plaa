#!/bin/bash
# Reads ANDROID_KEYSTORE, ANDROID_KEYSTORE_PASSWORD and ANDROID_KEY_ALIAS.
set -euo pipefail

bundle=${1:?usage: sign.sh BUNDLE OUT}
out=${2:?usage: sign.sh BUNDLE OUT}
: "${ANDROID_KEYSTORE:?}" "${ANDROID_KEY_ALIAS:?}" "${ANDROID_KEYSTORE_PASSWORD:?}"
export ANDROID_KEYSTORE_PASSWORD

jarsigner -keystore "$ANDROID_KEYSTORE" -storepass:env ANDROID_KEYSTORE_PASSWORD \
    -sigalg SHA256withRSA -digestalg SHA-256 -signedjar "$out" "$bundle" "$ANDROID_KEY_ALIAS" >/dev/null
# jarsigner also succeeds on a jar without a signature.
if ! jarsigner -verify "$out" | grep -q '^jar verified'; then
    echo "$out is not signed" >&2
    exit 1
fi
echo "Signed $out"

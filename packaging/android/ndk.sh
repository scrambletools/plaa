# The NDK's tools for an ABI, sourced by the scripts here after `abi` is set.
# ANDROID_NDK_HOME is the NDK, r28 or later, whose libraries suit phones
# with 16 KB pages, as Google Play asks.
# Android 11, the first where files saved among the phone's videos, music
# and pictures need no permission.
api=30
case $abi in
    arm64-v8a) target=aarch64-linux-android; arch=aarch64 ;;
    x86_64) target=x86_64-linux-android; arch=x86_64 ;;
    *) echo "no ABI called $abi: arm64-v8a or x86_64" >&2; exit 2 ;;
esac
ndk=${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to the Android NDK}
tools=$(echo "$ndk"/toolchains/llvm/prebuilt/*/bin)
sysroot=$(dirname "$tools")/sysroot

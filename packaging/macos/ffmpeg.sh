#!/bin/bash
# Builds the FFmpeg plaa carries on macOS, into PREFIX:
#
#   packaging/macos/ffmpeg.sh [--gpl] PREFIX
#
# The App Store's edition is under the LGPL, version 2.1 or later: its
# terms add to the GPL what it does not allow. --gpl adds x264, x265 and
# FFmpeg's own GPL filters, for the direct download.
#
# scramble-media's script builds it, with SRT, so that all encryption is
# macOS's. The other libraries come from Homebrew:
#
#   brew install cmake dav1d fontconfig freetype harfbuzz lame libass \
#       libvpx opus pkgconf svt-av1 zimg (and x264 x265)
set -euo pipefail

usage='usage: ffmpeg.sh [--gpl] PREFIX'
options=(
    --enable-coreimage
    --enable-lzma
    --enable-libdav1d
    --enable-libfontconfig
    --enable-libfreetype
    --enable-libharfbuzz
    --enable-libmp3lame
    --enable-libopus
    --enable-libsvtav1
    --enable-libvpx
    --enable-libxml2
    --enable-libzimg
)
if [ "${1:-}" = --gpl ]; then
    options+=(--enable-gpl --enable-libx264 --enable-libx265)
    shift
fi
prefix=${1:?$usage}

shared=$("$(dirname "$0")/../apple/shared.sh")
brew=$(brew --prefix)
# lame has no pkg-config file, so its folders are named. Homebrew's
# libraries are shared, so what they need themselves isn't.
"$shared/ffmpeg.sh" macos "$prefix" srt -- "${options[@]}" \
    "--extra-cflags=-I$brew/include" "--extra-ldflags=-L$brew/lib" --pkg-config-flags=

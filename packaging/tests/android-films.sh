#!/bin/bash
# The films android-pictures.sh shows, in OUT: Big Buck Bunny, (c) 2008 Blender Foundation, CC BY 3.0.
set -euo pipefail

out=${1:?usage: android-films.sh OUT}
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl -fsSL --retry 5 -o "$work/film.zip" \
    https://download.blender.org/demo/movies/BBB/bbb_sunflower_2160p_30fps_normal.mp4.zip
unzip -q "$work/film.zip" -d "$work/film"
rm "$work/film.zip"
film=$(ls "$work"/film/*.mp4)
cut() {
    ffmpeg -v error -y -ss 75 -i "$film" -t 60 -map 0:v:0 -map 0:a:0 -ac 2 "${@:2}" \
        -c:v libx264 -preset veryfast -crf 18 -pix_fmt yuv420p -c:a aac "$out/$1.mp4"
}
cut wide
cut tall -vf 'crop=ih*9/16:ih:iw*0.37-ow/2:0'
ffmpeg -v error -y -ss 67 -i "$film" -frames:v 1 -vf 'crop=ih:ih' -q:v 2 "$work/cover.jpg"
ffmpeg -v error -y -ss 110 -i "$film" -i "$work/cover.jpg" -map 0:a:0 -map 1:v -t 120 \
    -c:a aac -b:a 192k -ac 2 -c:v copy -disposition:v attached_pic -metadata title='Big Buck Bunny' \
    -metadata artist='Jan Morgenstern' "$out/sound.m4a"
for name in wide tall; do
    ffmpeg -v error -y -i "$out/$name.mp4" -vf 'fps=1/2,scale=-2:180,tile=8x4' -frames:v 1 "$out/$name.jpg"
done

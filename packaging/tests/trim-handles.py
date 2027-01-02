import subprocess
import sys

name = sys.argv[1]
scale = int(sys.argv[2])
size = subprocess.check_output(
    ["ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", name], text=True
)
width, height = (int(side) // scale for side in size.strip().split(","))
data = subprocess.check_output(
    ["ffmpeg", "-v", "error", "-i", name, "-vf", f"scale={width}:{height}:flags=neighbor"]
    + ["-pix_fmt", "rgb24", "-f", "rawvideo", "-"]
)


def same(at, other):
    return all(abs(data[at + i] - data[other + i]) < 8 for i in range(3))


runs = {}
for y in range(height // 2, height):
    start = 3 * y * width
    for x in range(width + 1):
        at = 3 * (y * width + x)
        if x < width and same(at, start):
            continue
        length = (at - start) // 3
        if width // 6 < length < width and data[start + 1] < 140:
            runs[y] = (start // 3 - y * width, length)
        start = at


def like(y, run):
    return y in runs and all(abs(a - b) < 6 for a, b in zip(runs[y], run))


for y, run in runs.items():
    below = next((d for d in range(40, 200) if like(y + d, run)), None)
    if below and not any(like(y + d, run) for d in range(below // 3, below - 12)):
        print(*(scale * place for place in (run[0] + 8, sum(run) - 8, y + below // 2)))
        break

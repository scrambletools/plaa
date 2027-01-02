import subprocess
import sys

name = sys.argv[1]
size = subprocess.check_output(
    ["ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", name], text=True
)
width, height = map(int, size.strip().split(","))
data = subprocess.check_output(["ffmpeg", "-v", "error", "-i", name, "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])


def accent(at):
    r, g, b = data[at : at + 3]
    return b - g > 35 and 60 < r < 130 and b < 190


best = (0, 0, 0)
for y in range(height // 2, height):
    start = None
    for x in range(width + 1):
        if x < width and accent(3 * (y * width + x)):
            start = x if start is None else start
        elif start is not None:
            best = max(best, (x - start, start, y))
            start = None
length, left, top = best
if length > width // 4:
    print(left + 8, left + length - 8, top + 50)

"""Assembles the images of the filmed clips into the GIFs of the showcase page.

    python make_gif.py <frames dir> <out dir>

<frames dir> holds one folder per clip (editor, frames), each with fNNN.png images and a
frames.log whose tags set how long an image stays. <out dir> receives, for each clip,
<clip>.gif and <clip>-poster.png (the first settled image). Exits with an error when a clip is
missing, a log does not match its images, or a GIF is larger than MAX_BYTES.
"""
import os
import re
import sys

from PIL import Image

CLIPS = ("editor", "frames")
MAX_BYTES = 4_000_000
MIN_DELAY_MS = 20  # browsers raise any shorter delay to 100 ms


def delay_ms(tag: str) -> int:
    """How long an image stays, from its tag: an explicit @ms, else by kind of image."""
    explicit = re.search(r"@(\d+)", tag)
    if explicit:
        delay = int(explicit.group(1))
    elif "hold" in tag or "start" in tag:
        delay = 700
    elif "settled" in tag:
        delay = 350
    elif "(down)" in tag or "stroke down" in tag:
        delay = 120
    else:
        delay = 100
    return max(delay, MIN_DELAY_MS)


def read_clip(folder: str):
    log = open(os.path.join(folder, "frames.log"), encoding="utf-8").read().splitlines()
    names = sorted(n for n in os.listdir(folder) if n.endswith(".png"))
    if len(names) != len(log):
        raise SystemExit(f"{folder}: {len(names)} images but {len(log)} lines in frames.log")
    tags = [line.split(" ", 1)[1] for line in log]
    images = [Image.open(os.path.join(folder, n)).convert("RGB") for n in names]
    return images, tags


def build(clip: str, frames_dir: str, out_dir: str) -> None:
    images, tags = read_clip(os.path.join(frames_dir, clip))
    delays = [delay_ms(tag) for tag in tags]
    # One palette per image: the interface has few colors, the drawing many, and a shared
    # palette would band one of them.
    quantized = [
        im.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        for im in images
    ]
    path = os.path.join(out_dir, f"{clip}.gif")
    quantized[0].save(
        path,
        save_all=True,
        append_images=quantized[1:],
        duration=delays,
        loop=0,
        optimize=True,
        disposal=1,
    )
    poster = next((i for i, tag in enumerate(tags) if "settled" in tag), 0)
    images[poster].save(os.path.join(out_dir, f"{clip}-poster.png"), optimize=True)
    size = os.path.getsize(path)
    print(f"{clip}.gif: {size / 1e6:.2f} MB, {len(images)} images, {sum(delays) / 1000:.1f} s")
    if size > MAX_BYTES:
        raise SystemExit(f"{clip}.gif is {size} bytes, over the {MAX_BYTES} bytes allowed")


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    frames_dir, out_dir = sys.argv[1], sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)
    for clip in CLIPS:
        build(clip, frames_dir, out_dir)


if __name__ == "__main__":
    main()

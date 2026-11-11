"""Assembles the images of the filmed clips into the GIFs of the showcase page.

    python make_gif.py <frames dir> <out dir>

<frames dir> holds one folder per clip (the CLIPS below), each with fNNN.png
images and a frames.log whose tags set how long an image stays. <out dir> receives, for each
clip, <clip>.gif and <clip>-poster.png (the image tagged poster, else the first settled one).
Exits with an error when a clip is missing, a log does not match its images, a GIF is larger
than MAX_BYTES, or a GIF read back does not show the filmed images for as long as they last
(check).
"""
import bisect
import itertools
import os
import re
import sys

from PIL import Image, ImageChops, ImageSequence

CLIPS = ("editor", "frames", "timelapse", "glyph", "replace", "layers-film")
MAX_BYTES = 4_000_000
MIN_DELAY_MS = 20  # browsers raise any shorter delay to 100 ms
TRANSPARENT = 255  # the palette index the 255-color quantization leaves free
# A frame read back may differ from its filmed image by the rounding of 255 colors, not more:
# at most this share of its pixels further than FAR in one channel. Measured on 2026-10-17: a
# good GIF stays under 0.02 % (the gradients of the color picker), a frame missing or shown
# without its transparency puts 2.8 % or more off.
FAR = 96
MAX_FAR_SHARE = 0.005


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


def centiseconds(delays: list[int]) -> list[int]:
    """GIF delays count in hundredths of a second, and an encoder drops the rest: each delay is
    rounded down to that unit and what is lost is carried to the next, so the clip lasts its
    full time. A delay of 20 ms or more stays at 20 ms or more."""
    out, shown, elapsed = [], 0, 0
    for delay in delays:
        elapsed += delay
        target = elapsed // 10 * 10
        out.append(target - shown)
        shown = target
    return out


def unchanged(a: Image.Image, b: Image.Image) -> Image.Image:
    """A mask, 255 where two images have the very same pixel."""
    r, g, b2 = ImageChops.difference(a, b).split()
    return ImageChops.lighter(ImageChops.lighter(r, g), b2).point(lambda v: 255 if v == 0 else 0)


def encode(images: list[Image.Image]) -> list[Image.Image]:
    """One palette per image: the interface has few colors, the drawing many, and a shared
    palette would band one of them. From the second image on, the pixels that did not change
    are transparent, so a frame only carries what moved (the pointer crossing the window would
    otherwise rewrite all it crossed)."""
    frames = []
    for i, im in enumerate(images):
        frame = im.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        # A full table, so that the transparent index exists however few colors the image has.
        palette = frame.getpalette()
        frame.putpalette(palette + [0] * (768 - len(palette)))
        if i:
            frame.paste(TRANSPARENT, mask=unchanged(im, images[i - 1]))
            frame.info["transparency"] = TRANSPARENT
        frames.append(frame)
    return frames


def check(path: str, images: list[Image.Image], delays: list[int]) -> None:
    """Reads the GIF back: when each of its frames starts, it must show the filmed image due at
    that moment (a decoder joins identical frames), and the whole must last as long."""
    starts = list(itertools.accumulate([0] + delays[:-1]))
    elapsed = 0
    for frame in ImageSequence.Iterator(Image.open(path)):
        due = images[bisect.bisect_right(starts, elapsed) - 1]
        r, g, b = ImageChops.difference(frame.convert("RGB"), due).split()
        far = ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda v: 255 if v > FAR else 0)
        share = far.histogram()[255] / (due.width * due.height)
        if share > MAX_FAR_SHARE:
            raise SystemExit(f"{path}: at {elapsed} ms, {share:.2%} of the pixels are off the filmed image")
        elapsed += frame.info["duration"]
    if elapsed != sum(delays):
        raise SystemExit(f"{path} lasts {elapsed} ms instead of {sum(delays)} ms")


def build(clip: str, frames_dir: str, out_dir: str) -> None:
    images, tags = read_clip(os.path.join(frames_dir, clip))
    delays = centiseconds([delay_ms(tag) for tag in tags])
    frames = encode(images)
    path = os.path.join(out_dir, f"{clip}.gif")
    # No optimizing: it would renumber the palettes, transparent index included.
    frames[0].save(
        path,
        save_all=True,
        append_images=frames[1:],
        duration=delays,
        loop=0,
        optimize=False,
        disposal=1,
    )
    check(path, images, delays)
    settled = next((i for i, tag in enumerate(tags) if "settled" in tag), 0)
    poster = next((i for i, tag in enumerate(tags) if "poster" in tag), settled)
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

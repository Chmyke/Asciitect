"""Assemble the frames of the scripted scenario into GIFs, to judge the result."""
import os
import re
import sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
FRAMES = os.path.join(HERE, "frames")
log = open(os.path.join(HERE, "frames.log"), encoding="utf-8").read().splitlines()


def delay_ms(line: str) -> int:
    if "hold" in line or "start" in line:
        return 700
    if "settled" in line:
        return 350
    if "(down)" in line or "stroke down" in line:
        return 120
    return 100


names = sorted(f for f in os.listdir(FRAMES) if f.endswith(".png"))
assert len(names) == len(log), (len(names), len(log))
delays = [delay_ms(l) for l in log]


def build(scale: float, out_name: str, global_palette: bool):
    imgs = []
    for n in names:
        im = Image.open(os.path.join(FRAMES, n)).convert("RGB")
        if scale != 1.0:
            im = im.resize((round(im.width * scale), round(im.height * scale)), Image.LANCZOS)
        imgs.append(im)
    if global_palette:
        # One palette from a mosaic of a few frames, so colours do not flicker between frames.
        picks = imgs[:: max(1, len(imgs) // 8)]
        w, h = picks[0].size
        mosaic = Image.new("RGB", (w, h * len(picks)))
        for i, p in enumerate(picks):
            mosaic.paste(p, (0, i * h))
        pal = mosaic.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        frames = [im.quantize(palette=pal, dither=Image.Dither.NONE) for im in imgs]
    else:
        frames = [im.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE) for im in imgs]
    path = os.path.join(HERE, out_name)
    frames[0].save(
        path,
        save_all=True,
        append_images=frames[1:],
        duration=delays,
        loop=0,
        optimize=False,
        disposal=1,
    )
    print(out_name, f"{os.path.getsize(path) / 1e6:.2f} MB", imgs[0].size, len(frames), "frames", sum(delays) / 1000, "s")


build(1.0, "demo_full_perframe.gif", False)
build(1.0, "demo_full_globalpal.gif", True)
build(0.75, "demo_960_perframe.gif", False)

# A contact sheet to look at the whole sequence at once (small).
thumbs = []
for n in names:
    im = Image.open(os.path.join(FRAMES, n)).convert("RGB")
    thumbs.append(im.resize((320, 200), Image.LANCZOS))
cols = 6
rows = (len(thumbs) + cols - 1) // cols
sheet = Image.new("RGB", (cols * 320, rows * 200))
for i, t in enumerate(thumbs):
    sheet.paste(t, ((i % cols) * 320, (i // cols) * 200))
sheet.save(os.path.join(HERE, "contact_sheet.png"))
print("contact_sheet.png", sheet.size)

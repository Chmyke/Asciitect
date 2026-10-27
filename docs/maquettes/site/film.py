"""Film an animated board: render it frozen at successive times with headless Edge
(the page reads "#t=<ms>"), then cut regions of those frames into looping GIFs.

    python film.py ascii-atelier-2 --step 100 --until 7600 --clip hero:0,40,1440,980 ...
"""
import argparse
import concurrent.futures
import pathlib
import subprocess
import tempfile

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"


def frame(page: pathlib.Path, t: int, height: int, out: pathlib.Path) -> Image.Image:
    shot = out / f"f{t:06d}.png"
    subprocess.run(
        [EDGE, "--headless=new", "--hide-scrollbars", "--disable-gpu", f"--user-data-dir={out / f'p{t}'}",
         f"--window-size=1440,{height}", "--virtual-time-budget=3000", f"--screenshot={shot}",
         page.as_uri() + f"#t={t}"],
        check=True, capture_output=True, timeout=120)
    return Image.open(shot).convert("RGB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("name")
    ap.add_argument("--step", type=int, default=100)
    ap.add_argument("--start", type=int, default=0)
    ap.add_argument("--until", type=int, default=6000)
    ap.add_argument("--height", type=int, default=5000)
    ap.add_argument("--clip", action="append", default=[], help="label:x,y,w,h")
    ap.add_argument("--scale", type=float, default=1.0)
    a = ap.parse_args()
    page = HERE / f"{a.name}.html"
    times = list(range(a.start, a.until, a.step))
    with tempfile.TemporaryDirectory() as tmp:
        out = pathlib.Path(tmp)
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            frames = list(pool.map(lambda t: frame(page, t, a.height, out), times))
    for clip in a.clip:
        label, box = clip.split(":")
        x, y, w, h = map(int, box.split(","))
        cut = [f.crop((x, y, x + w, y + h)) for f in frames]
        if a.scale != 1:
            cut = [c.resize((round(w * a.scale), round(h * a.scale)), Image.LANCZOS) for c in cut]
        pal = [c.quantize(colors=128, method=Image.MEDIANCUT, dither=Image.Dither.NONE) for c in cut]
        dest = HERE / f"{a.name}-{label}.gif"
        pal[0].save(dest, save_all=True, append_images=pal[1:], duration=a.step, loop=0, optimize=True, disposal=1)
        print(label, dest.name, f"{dest.stat().st_size // 1024} KB", len(cut), "frames")


if __name__ == "__main__":
    main()

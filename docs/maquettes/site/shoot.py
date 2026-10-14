"""Render each board with headless Edge, trim the empty tail, and build small previews."""
import pathlib
import subprocess
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
TALL = 7000
BG = (13, 17, 23)


def shoot(name: str) -> Image.Image:
    raw = HERE / f"{name}-raw.png"
    subprocess.run(
        [EDGE, "--headless=new", "--hide-scrollbars", "--disable-gpu", f"--window-size=1440,{TALL}",
         "--virtual-time-budget=4000", f"--screenshot={raw}", (HERE / f"{name}.html").as_uri()],
        check=True, capture_output=True, timeout=120)
    image = Image.open(raw).convert("RGB")
    # The page ends where the rows stop differing from a plain background row.
    pixels = image.load()
    bottom = image.height - 1
    while bottom > 0 and all(pixels[x, bottom] == pixels[0, bottom] for x in range(0, image.width, 7)):
        bottom -= 1
    image = image.crop((0, 0, image.width, min(image.height, bottom + 2)))
    raw.unlink()
    return image


def main(names: list[str]) -> None:
    boards = []
    for name in names:
        image = shoot(name)
        image.save(HERE / f"planche-{name.upper()}.png", optimize=True)
        small = image.resize((520, round(image.height * 520 / image.width)), Image.LANCZOS)
        small.save(HERE / f"{name}-small.jpg", quality=72)
        boards.append(image)
        print(name, image.size)
    if len(boards) > 1:
        width, gap = 620, 40
        scaled = [b.resize((width, round(b.height * width / b.width)), Image.LANCZOS) for b in boards]
        sheet = Image.new("RGB", (gap + (width + gap) * len(scaled), max(s.height for s in scaled) + 2 * gap), (0, 0, 0))
        for index, board in enumerate(scaled):
            sheet.paste(board, (gap + index * (width + gap), gap))
        sheet.save(HERE / "planches-vue-ensemble.png", optimize=True)
        print("sheet", sheet.size)


if __name__ == "__main__":
    main(sys.argv[1:] or ["a1", "a2", "a3"])

"""Render the two-sites board: the online app mock first (the showcase embeds it), then the
showcase v4, then the side-by-side board that puts them together."""
import subprocess

from PIL import Image

from shoot import EDGE, HERE, shoot


def shoot_fixed(name: str, out: str, width: int, height: int, fragment: str = "") -> Image.Image:
    path = HERE / out
    subprocess.run(
        [EDGE, "--headless=new", "--hide-scrollbars", "--disable-gpu", f"--window-size={width},{height}",
         "--virtual-time-budget=3000", f"--screenshot={path}", (HERE / f"{name}.html").as_uri() + fragment],
        check=True, capture_output=True, timeout=120)
    return Image.open(path).convert("RGB")


def main() -> None:
    app = shoot_fixed("app-en-ligne", "app-en-ligne.png", 1280, 831)
    shoot_fixed("app-en-ligne", "app-en-ligne-unsupported.png", 1280, 331, "#unsupported")
    # Both ends of the strip at true size, side by side, so the text is readable on the board.
    left, right = app.crop((0, 0, 318, 31)), app.crop((1280 - 318, 0, 1280, 31))
    zoom = Image.new("RGB", (640, 31), (0, 0, 0))
    zoom.paste(left, (0, 0))
    zoom.paste(right, (322, 0))
    zoom = zoom.resize((1280, 62), Image.NEAREST)
    zoom.save(HERE / "bandeau-zoom.png")
    shoot("vitrine-v4").save(HERE / "vitrine-v4.png", optimize=True)
    board = shoot("deux-sites")
    board.save(HERE / "planche-DEUX-SITES.png", optimize=True)
    print("board", board.size)


if __name__ == "__main__":
    main()

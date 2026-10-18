"""Writes the test JPEGs of tests/image_import.rs; run once, the outputs are committed.

All are 16 x 8 pixels, at the highest quality and without chroma subsampling so that a corner
stays close to its color:

* `plain.jpg`: a red 4 x 4 square in the top-left corner, white elsewhere, no EXIF.
* `orient6.jpg`: the same, with the EXIF orientation 6 (rotate 90 degrees clockwise to show it
  upright): read as it is stored it is 16 x 8, shown upright it is 8 x 16 with the red square in
  the top-right corner.
* `gray.jpg`: a black square in the same place on white, one component instead of three.
* `cmyk.jpg`: the red square on white again, in four components (Adobe CMYK), a kind some
  decoders turn into garbage when asked for RGBA.

Usage: python make_jpegs.py   (needs Pillow; it writes next to this script)
"""

from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ORIENTATION = 0x0112
SQUARE = (0, 0, 4, 4)


def picture(mode: str, ground, square) -> Image.Image:
    image = Image.new(mode, (16, 8), ground)
    image.paste(square, SQUARE)
    return image


def main() -> None:
    options = {"format": "JPEG", "quality": 100, "subsampling": 0}
    rgb = picture("RGB", (255, 255, 255), (255, 0, 0))
    rgb.save(HERE / "plain.jpg", **options)
    exif = Image.Exif()
    exif[ORIENTATION] = 6
    rgb.save(HERE / "orient6.jpg", exif=exif, **options)
    picture("L", 255, 0).save(HERE / "gray.jpg", **options)
    # Ink amounts: no ink is white, full magenta and yellow without cyan or black is red.
    picture("CMYK", (0, 0, 0, 0), (0, 255, 255, 0)).save(HERE / "cmyk.jpg", **options)


if __name__ == "__main__":
    main()

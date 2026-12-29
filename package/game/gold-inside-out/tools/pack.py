"""Pack the pictures that bake made: PNG in, lossless WebP out, a quarter smaller.

Run after the generator from the draw target (needs Pillow).
"""
import pathlib
from concurrent.futures import ProcessPoolExecutor
from PIL import Image

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "pictures"

def pack(src):
    img, out = Image.open(src), OUT / (src.stem + ".webp")
    img.save(out, lossless=True, exact=True, quality=60, method=4)
    assert Image.open(out).convert(img.mode).tobytes() == img.tobytes(), f"{out} differs"
    return f"{out.name}: {src.stat().st_size} -> {out.stat().st_size}"

if __name__ == "__main__":
    with ProcessPoolExecutor() as p:
        print(*p.map(pack, sorted([*OUT.glob("colour_*.png"), *OUT.glob("surface_*.png")])), sep="\n")

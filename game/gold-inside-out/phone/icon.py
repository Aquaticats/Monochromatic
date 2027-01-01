"""Makes the app's icon from the game's own pictures. Run it in this folder."""
import math
from PIL import Image, ImageDraw, ImageFilter

BIG, N = 1728, 432
back = Image.new("RGB", (BIG, BIG))
px = ImageDraw.Draw(back)
for y in range(BIG):
    k = y / BIG
    px.line([(0, y), (BIG, y)], fill=tuple(int(a + (b - a) * k) for a, b in zip((30, 12, 62), (92, 34, 120))))
# A landing pad, lit at night.
lit = Image.new("RGBA", (BIG, BIG), (0, 0, 0, 0))
d = ImageDraw.Draw(lit)
c = BIG / 2
def ring(r, w, col):
    d.ellipse([c - r, c - r, c + r, c + r], outline=col, width=w)
ring(500, 32, (90, 245, 220, 255))
ring(380, 12, (245, 185, 80, 255))
for i in range(12):
    a = i * math.pi / 6 + 0.26
    x, y = c + 545 * math.cos(a), c + 545 * math.sin(a)
    d.ellipse([x - 24, y - 24, x + 24, y + 24], fill=(255, 110, 190, 255))
glow = lit.filter(ImageFilter.GaussianBlur(46))
out = back.convert("RGBA")
for layer in (glow, glow, lit):
    out.alpha_composite(layer)
out.convert("RGB").resize((N, N), Image.LANCZOS).save("res/mipmap-xxxhdpi/icon_back.png", optimize=True)

sheet = Image.open("../assets/pictures/colour_0.webp").convert("RGBA")
i, j, size = 3, 3, 384
slot = j * 9 + i
plane = sheet.crop((slot % 8 * size, slot // 8 * size, slot % 8 * size + size, slot // 8 * size + size))
plane = plane.crop(plane.getbbox())
# Inside the circle that every phone shows.
k = 238 / max(plane.size)
plane = plane.resize((int(plane.width * k), int(plane.height * k)), Image.LANCZOS)
front = Image.new("RGBA", (N, N), (0, 0, 0, 0))
at = ((N - plane.width) // 2, (N - plane.height) // 2)
dark = Image.new("RGBA", (N, N), (0, 0, 0, 0))
dark.paste((10, 4, 24, 150), (at[0] + 10, at[1] + 16), plane.getchannel("A"))
front.alpha_composite(dark.filter(ImageFilter.GaussianBlur(7)))
front.alpha_composite(plane, at)
front.save("res/mipmap-xxxhdpi/icon_front.png", optimize=True)

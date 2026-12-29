#!/usr/bin/env python3
"""Draws the game's lettering from strokes and writes assets/fonts/gold-inside-out.ttf.
Needs: pip install fonttools shapely"""
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely.geometry import LineString, LinearRing, Point
from shapely.ops import unary_union
from shapely.affinity import scale, translate
from shapely.geometry.polygon import orient

U = 70          # font units per grid step; capitals are 10 steps tall
SMALL = 0.76    # small capitals for lower case
W = 1.28        # stroke width in grid steps

O = [(1.8, 10), (4.2, 10), (6, 8.2), (6, 1.8), (4.2, 0), (1.8, 0), (0, 1.8), (0, 8.2), (1.8, 10)]
P = [(0, 0), (0, 10), (4.2, 10), (5.8, 8.6), (5.8, 5.8), (4.2, 4.4), (0, 4.4)]
G = {
 'A': [[(0, 0), (0, 6.2), (3, 10), (6, 6.2), (6, 0)], [(0, 3.4), (6, 3.4)]],
 'B': [[(0, 5.3), (4, 5.3), (5.5, 6.6), (5.5, 8.8), (4.2, 10), (0, 10), (0, 0), (4.5, 0), (6, 1.4), (6, 3.9), (4, 5.3)]],
 'C': [[(6, 8.0), (4.2, 10), (1.8, 10), (0, 8.2), (0, 1.8), (1.8, 0), (4.2, 0), (6, 2.0)]],
 'D': [[(0, 0), (0, 10), (3.6, 10), (6, 7.6), (6, 2.4), (3.6, 0), (0, 0)]],
 'E': [[(5.4, 10), (0, 10), (0, 0), (5.4, 0)], [(0, 5.1), (4.5, 5.1)]],
 'F': [[(5.4, 10), (0, 10), (0, 0)], [(0, 5.1), (4.5, 5.1)]],
 'G': [[(6, 8.0), (4.2, 10), (1.8, 10), (0, 8.2), (0, 1.8), (1.8, 0), (4.2, 0), (6, 1.8), (6, 4.7), (3.4, 4.7)]],
 'H': [[(0, 0), (0, 10)], [(6, 0), (6, 10)], [(0, 5.1), (6, 5.1)]],
 'I': [[(0, 0), (0, 10)]],
 'J': [[(4.4, 10), (4.4, 1.8), (2.8, 0), (1.5, 0), (0, 1.6)]],
 'K': [[(0, 0), (0, 10)], [(5.6, 10), (0.4, 4.4)], [(2.0, 6.0), (5.9, 0)]],
 'L': [[(0, 10), (0, 0), (5, 0)]],
 'M': [[(0, 0), (0, 10), (3.7, 4.6), (7.4, 10), (7.4, 0)]],
 'N': [[(0, 0), (0, 10), (6, 0), (6, 10)]],
 'O': [O], 'P': [P],
 'Q': [O, [(3.5, 2.6), (6.4, -0.9)]],
 'R': [P, [(2.9, 4.4), (5.9, 0)]],
 'S': [[(5.7, 8.2), (4.0, 10), (1.6, 10), (0, 8.6), (0, 6.6), (1.4, 5.4), (4.4, 4.7), (5.8, 3.5), (5.8, 1.4), (4.2, 0), (1.6, 0), (0, 1.8)]],
 'T': [[(0, 10), (6.2, 10)], [(3.1, 10), (3.1, 0)]],
 'U': [[(0, 10), (0, 1.8), (1.8, 0), (4.2, 0), (6, 1.8), (6, 10)]],
 'V': [[(0, 10), (3.1, 0), (6.2, 10)]],
 'W': [[(0, 10), (1.9, 0), (4.1, 6.4), (6.3, 0), (8.2, 10)]],
 'X': [[(0, 10), (6, 0)], [(6, 10), (0, 0)]],
 'Y': [[(0, 10), (3.1, 5), (6.2, 10)], [(3.1, 5), (3.1, 0)]],
 'Z': [[(0, 10), (5.8, 10), (0, 0), (5.8, 0)]],
 '0': [O, [(3, 4.1), (3, 5.9)]],
 '1': [[(0, 7.8), (2.4, 10), (2.4, 0)], [(0.2, 0), (4.6, 0)]],
 '2': [[(0, 8.2), (1.7, 10), (4.2, 10), (5.8, 8.5), (5.8, 6.4), (0, 0), (6, 0)]],
 '3': [[(0, 10), (5.6, 10), (2.7, 6.0), (4.2, 6.0), (5.9, 4.4), (5.9, 1.7), (4.2, 0), (1.6, 0), (0, 1.6)]],
 '4': [[(4.5, 0), (4.5, 10), (0, 3.0), (6.3, 3.0)]],
 '5': [[(5.4, 10), (0.4, 10), (0, 5.6), (4.0, 5.9), (5.8, 4.3), (5.8, 1.7), (4.2, 0), (1.6, 0), (0, 1.5)]],
 '6': [[(5.4, 8.7), (4.1, 10), (1.8, 10), (0, 8.0), (0, 1.8), (1.8, 0), (4.1, 0), (5.8, 1.7), (5.8, 4.0), (4.1, 5.7), (0, 5.7)]],
 '7': [[(0, 10), (5.8, 10), (1.8, 0)]],
 '8': [[(1.7, 5.3), (0.3, 6.6), (0.3, 8.7), (1.7, 10), (4.3, 10), (5.7, 8.7), (5.7, 6.6), (4.3, 5.3), (1.7, 5.3), (0, 3.8), (0, 1.6), (1.7, 0), (4.3, 0), (6, 1.6), (6, 3.8), (4.3, 5.3)]],
 '9': [[(0.4, 1.3), (1.7, 0), (4.0, 0), (5.8, 2.0), (5.8, 8.2), (4.0, 10), (1.7, 10), (0, 8.3), (0, 6.0), (1.7, 4.3), (5.8, 4.3)]],
 '-': [[(0, 4.6), (3.4, 4.6)]], '+': [[(0, 4.6), (4.4, 4.6)], [(2.2, 2.4), (2.2, 6.8)]],
 '/': [[(0, -0.6), (4.0, 10.6)]], '(': [[(2, 11), (0, 8.6), (0, 1.4), (2, -1)]], ')': [[(0, 11), (2, 8.6), (2, 1.4), (0, -1)]],
 '%': [[(0, 0), (6, 10)], [(0.6, 9.8), (1.8, 8.6), (0.6, 7.4), (-0.6, 8.6), (0.6, 9.8)], [(5.4, 2.6), (6.6, 1.4), (5.4, 0.2), (4.2, 1.4), (5.4, 2.6)]],
 '?': [[(0, 8.4), (1.6, 10), (4, 10), (5.4, 8.6), (5.4, 6.6), (2.7, 4.6), (2.7, 3.0)]],
 '&': [[(6, 0), (0.8, 7.4), (0.8, 8.8), (2, 10), (3.2, 10), (4.3, 8.8), (4.3, 7.4), (0, 3.4), (0, 1.6), (1.6, 0), (3.2, 0), (6, 3.8)]],
 '>': [[(0, 8), (3.6, 4.6), (0, 1.2)]], '<': [[(3.6, 8), (0, 4.6), (3.6, 1.2)]],
 '=': [[(0, 6.0), (4.4, 6.0)], [(0, 3.2), (4.4, 3.2)]],
}
DOTS = {'.': [(0, 0)], ':': [(0, 1.6), (0, 6.8)], '!': [(0, 0)], '?': [(2.7, 0)], '\u00b7': [(0, 4.6)]}
EXTRA = {'!': [[(0, 10), (0, 3.2)]], ',': [[(0.4, 0.7), (-0.5, -2.0)]], "'": [[(0, 10.4), (0, 7.4)]], '\u2019': [[(0.3, 10.4), (-0.3, 7.4)]], '"': [[(0, 10.4), (0, 7.4)], [(2.2, 10.4), (2.2, 7.4)]]}

def dot(x, y):
    r = W * 0.66
    return LinearRing([(x - r, y + r * .1), (x, y + r * 1.1), (x + r, y + r * .1), (x, y - r * .9)])

def shape(ch, k=1.0, w=W):
    from shapely.geometry import Polygon
    parts = []
    for line in G.get(ch, []) + EXTRA.get(ch, []):
        pts = [(x * k, y * k) for x, y in line]
        if pts[0] == pts[-1] and len(pts) > 3:
            parts.append(Polygon(LinearRing(pts)).exterior.buffer(w / 2, join_style=2, mitre_limit=2.2))
        else:
            parts.append(LineString(pts).buffer(w / 2, cap_style=2 if len(pts) > 1 else 3, join_style=2, mitre_limit=2.2))
    for x, y in DOTS.get(ch, []):
        parts.append(Polygon(dot(x * k, y * k)))
    return unary_union(parts)

def glyph(geom, dx):
    pen = TTGlyphPen(None)
    polys = [] if geom.is_empty else (list(geom.geoms) if hasattr(geom, 'geoms') else [geom])
    for p in polys:
        p = orient(p.simplify(0.01), -1.0)
        for ring in [p.exterior, *p.interiors]:
            pts = [(round((x + dx) * U), round((y + W / 2) * U)) for x, y in list(ring.coords)[:-1]]
            pen.moveTo(pts[0])
            for q in pts[1:]: pen.lineTo(q)
            pen.closePath()
    return pen.glyph()

names, cmap, glyphs, metrics = ['.notdef', 'space'], {32: 'space', 160: 'space'}, {}, {}
empty = TTGlyphPen(None).glyph()
glyphs['.notdef'], metrics['.notdef'] = empty, (4 * U, 0)
glyphs['space'], metrics['space'] = empty, (round(3.6 * U), 0)
SIDE = 0.78
def put(code, geom):
    n = f'u{code:04X}'
    x0, _, x1, _ = geom.bounds
    names.append(n); cmap[code] = n
    glyphs[n] = glyph(geom, SIDE - x0)
    metrics[n] = (round((x1 - x0 + SIDE * 2) * U), round(SIDE * U))
for ch in sorted(set(G) | set(EXTRA) | set(DOTS)):
    put(ord(ch), shape(ch))
    if ch.isalpha():
        put(ord(ch.lower()), shape(ch, SMALL, W * 0.90))
# Digits all take the same room, so counters do not jump.
wide = max(metrics[f'u{ord(d):04X}'][0] for d in '0123456789')
for d in '0123456789':
    n = f'u{ord(d):04X}'
    g = shape(d); x0, _, x1, _ = g.bounds
    dx = (wide / U - (x1 - x0)) / 2 - x0
    glyphs[n] = glyph(g, dx); metrics[n] = (wide, round((dx + x0) * U))
for code, like in ((0x2212, '-'), (0x2013, '-')):
    cmap[code] = f'u{ord(like):04X}'

fb = FontBuilder(1000, isTTF=True)
fb.setupGlyphOrder(names); fb.setupCharacterMap(cmap); fb.setupGlyf(glyphs); fb.setupHorizontalMetrics(metrics)
fb.setupHorizontalHeader(ascent=900, descent=-200)
fb.setupNameTable({'familyName': 'Gold Inside Out', 'styleName': 'Regular'})
fb.setupOS2(sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200, sCapHeight=790, sxHeight=600)
fb.setupPost()
fb.save('assets/fonts/gold-inside-out.ttf')
print(len(names), 'glyphs')

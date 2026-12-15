"""Pont logo: symbol (voussoir arch, orange keystone) + outlined Inter Tight 600 wordmark."""
import math
from functools import lru_cache

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

from arch import f, stones
from fonts import inter_tight

INK, BONE, ORANGE, WHITE = "#0B0B0C", "#F3EEE7", "#FF7433", "#FFFFFF"

# Symbol grid: 24 units wide. Crown at y=0, keystone proud to y=-1, legs down to y=16.
SYM = dict(cx=12, cy=12, R=12, r=7.2, L=4, n=3, key_deg=28, joint=0.8, proud=1.0)
SYM_TOP, SYM_BOTTOM, SYM_W = -SYM["proud"], SYM["cy"] + SYM["L"], 2 * SYM["R"]

XH_RATIO = 1.25          # (R + L) / x-height
GAP_RATIO = 0.36         # symbol-to-wordmark gap / x-height
TRACK = -52              # font units, between every pair
PAIR = {"nt": -14, "po": 6}


def symbol_parts(**over):
    p = {**SYM, **over}
    st = stones(p["cx"], p["cy"], p["R"], p["r"], p["L"], p["n"], p["key_deg"], p["joint"], proud_out=p["proud"])
    body = [s["d"] for s in st if not s["key"]]
    key = [s["d"] for s in st if s["key"]][0]
    return body, key


def symbol_svg_inner(body_fill, key_fill, tx=0.0, ty=0.0, s=1.0, **over):
    body, key = symbol_parts(**over)
    tr = f' transform="translate({f(tx)} {f(ty)}) scale({s:.6g})"' if (tx or ty or s != 1) else ""
    paths = "".join(f'<path d="{d}"/>' for d in body)
    return f'<g{tr}><g fill="{body_fill}">{paths}</g><path fill="{key_fill}" d="{key}"/></g>'


@lru_cache(maxsize=1)
def word_font():
    return TTFont(inter_tight(600))


def wordmark_paths(scale, x0, baseline):
    font = word_font()
    gs, cmap, hmtx = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
    out, x, first_lsb, prev = [], 0.0, None, None
    bounds_all = [math.inf, math.inf, -math.inf, -math.inf]
    for ch in "pont":
        if prev:
            x += TRACK + PAIR.get(prev + ch, 0)
        g = cmap[ord(ch)]
        bp = BoundsPen(gs)
        gs[g].draw(bp)
        xmin, ymin, xmax, ymax = bp.bounds
        if first_lsb is None:
            first_lsb = xmin
        ox = x0 + (x - first_lsb) * scale
        pen = SVGPathPen(gs, ntos=lambda v: f(v))
        gs[g].draw(TransformPen(pen, (scale, 0, 0, -scale, ox, baseline)))
        out.append(pen.getCommands())
        bounds_all = [min(bounds_all[0], ox + xmin * scale), min(bounds_all[1], baseline - ymax * scale),
                      max(bounds_all[2], ox + xmax * scale), max(bounds_all[3], baseline - ymin * scale)]
        x += hmtx[g][0]
        prev = ch
    return out, bounds_all


def lockup(body_fill, word_fill, key_fill):
    """Horizontal lockup in symbol units. Symbol legs stand on the wordmark baseline."""
    font = word_font()
    xh_units = (SYM["R"] + SYM["L"]) / XH_RATIO
    scale = xh_units / font["OS/2"].sxHeight
    baseline = SYM_BOTTOM
    word, wb = wordmark_paths(scale, SYM_W + GAP_RATIO * xh_units, baseline)
    x0, y0, x1, y1 = 0.0, SYM_TOP, wb[2], wb[3]
    sym = symbol_svg_inner(body_fill, key_fill)
    words = f'<g fill="{word_fill}">' + "".join(f'<path d="{d}"/>' for d in word) + "</g>"
    return (x0, y0, x1 - x0, y1 - y0), sym + words


def svg_doc(box, inner, title, extra=""):
    x, y, w, h = box
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{f(x)} {f(y)} {f(w)} {f(h)}" '
            f'role="img" aria-label="{title}"><title>{title}</title>{extra}{inner}</svg>\n')


def favicon_svg():
    """16px-native: R=8, ring 3px, piers to y=14, keystone 40deg proud 1px, joints 1.4px. Bone arch in dark mode."""
    st = stones(8, 11, 8, 5, 3, 3, 40, 1.4, proud_out=1.0)
    body = "".join(f'<path class="a" d="{s["d"]}"/>' for s in st if not s["key"])
    key = [s["d"] for s in st if s["key"]][0]
    style = (f"<style>.a{{fill:{INK}}}.k{{fill:{ORANGE}}}"
             f"@media (prefers-color-scheme:dark){{.a{{fill:{BONE}}}}}</style>")
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16">'
            f"{style}{body}<path class=\"k\" d=\"{key}\"/></svg>\n")


def build():
    files = {}
    box, inner = lockup(INK, INK, ORANGE)
    files["pont-logo.svg"] = svg_doc(box, inner, "Pont")
    box, inner = lockup(BONE, BONE, ORANGE)
    files["pont-logo-reverse.svg"] = svg_doc(box, inner, "Pont")
    box, inner = lockup(INK, INK, INK)
    files["pont-logo-mono.svg"] = svg_doc(box, inner, "Pont")
    box, inner = lockup(BONE, BONE, BONE)
    files["pont-logo-mono-reverse.svg"] = svg_doc(box, inner, "Pont")
    sbox = (0, SYM_TOP, SYM_W, SYM_BOTTOM - SYM_TOP)
    files["pont-symbol.svg"] = svg_doc(sbox, symbol_svg_inner(INK, ORANGE), "Pont")
    files["pont-symbol-reverse.svg"] = svg_doc(sbox, symbol_svg_inner(BONE, ORANGE), "Pont")
    files["pont-symbol-mono.svg"] = svg_doc(sbox, symbol_svg_inner(INK, INK), "Pont")
    files["pont-favicon.svg"] = favicon_svg()
    return files


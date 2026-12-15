"""landing.html (self-contained): hero arch, step pictograms and viaduct drawn from arch.py."""
import urllib.parse
from pathlib import Path

import logo
from arch import _pt, f, joints, stones

INK, BONE, ORANGE = logo.INK, logo.BONE, logo.ORANGE
DOWNLOAD_URL = "https://pont-lan-share.vercel.app/downloads/Pont_0.1.0_x64-setup.exe"

# ---------------------------------------------------------------- hero arch
# Arch units: R=100. Crown at y=0, keystone proud to y=-P, piers down to y=100+L.
HR, Hr, HL, HP = 100.0, 60.0, 100 / 3, 100 / 12
HERO_VB = (0.0, -HP, 2 * HR, HR + HL + HP)


def hero_arch_svg():
    st = stones(HR, HR, HR, Hr, HL, 17, 11, 0.7, proud_out=HP, split_legs=True)
    vous = [s for s in st if s["kind"] == "voussoir"]
    legs = [s for s in st if s["kind"] == "leg"]
    n = len(vous)
    parts = []
    for i, s in enumerate(legs):
        parts.append(f'<path class="st" style="--i:0" d="{s["d"]}"/>')
    for i, s in enumerate(vous):
        if s["key"]:
            continue
        order = min(i, n - 1 - i) + 1
        parts.append(f'<path class="st" style="--i:{order}" d="{s["d"]}"/>')
    key = [s for s in vous if s["key"]][0]
    vb = " ".join(f(v) for v in HERO_VB)
    return (f'<svg class="hero-arch" viewBox="{vb}" aria-hidden="true" focusable="false">'
            f'<g fill="currentColor">{"".join(parts)}</g>'
            f'<g class="key"><path fill="{ORANGE}" d="{key["d"]}"/>'
            f'<text x="100" y="5.2" text-anchor="middle" class="key-code">A3F1</text></g></svg>')


def hero_mask_uri():
    """Solid silhouette (no joints) of ring + piers, same viewBox as the hero arch."""
    x0, y0, w, h = HERO_VB
    cy, bot = HR, HR + HL
    d = (f"M0 {f(bot)}V{f(cy)}A{f(HR)} {f(HR)} 0 0 1 {f(2*HR)} {f(cy)}V{f(bot)}H{f(HR+Hr)}V{f(cy)}"
         f"A{f(Hr)} {f(Hr)} 0 0 0 {f(HR-Hr)} {f(cy)}V{f(bot)}Z")
    svg = (f"<svg xmlns='http://www.w3.org/2000/svg' viewBox='{f(x0)} {f(y0)} {f(w)} {f(h)}' "
           f"preserveAspectRatio='none'><path d='{d}'/></svg>")
    return "data:image/svg+xml," + urllib.parse.quote(svg, safe="/:=' ")


# ---------------------------------------------------------- step pictograms
# Symbol grid (24 wide). Shared viewBox leaves room above for the lifted keystone.
PICT_VB = (0, -7, 24, 23)


def pict_svg(state):
    body, key = logo.symbol_parts()
    halves = "".join(f'<path d="{d}"/>' for d in body)
    if state == 1:
        k = ""
        ghost = f'<path class="slot" d="{key}"/>'
    elif state == 2:
        k = f'<path class="pict-key" fill="{ORANGE}" d="{key}" transform="translate(0 -5)"/>'
        ghost = f'<path class="slot" d="{key}"/>'
    else:
        k = f'<path fill="{ORANGE}" d="{key}"/>'
        ghost = ""
    vb = " ".join(f(v) for v in PICT_VB)
    return (f'<svg class="pict" viewBox="{vb}" aria-hidden="true" focusable="false">'
            f'{ghost}<g fill="currentColor">{halves}</g>{k}</svg>')


# ----------------------------------------------------------------- viaduct
# Four spans on the 12-column grid: span = 3 columns, gutters between spans.
V_SPAN, V_GAP = 312.0, 24.0
VR = V_SPAN / 2
V_r, V_L, V_P = VR * 0.6, VR / 3, VR / 12


def planned_span(cx, cy, R, r, L, n, key_deg, joint):
    """Two half-arch silhouettes (keystone not yet set) with single-line internal joints."""
    h = joint / 2
    js = joints(n, key_deg)
    half = (n - 1) // 2
    ak_l, ak_r = js[half - 1], js[half]
    C, D = _pt(cx, cy, ak_l, R, -h), _pt(cx, cy, ak_l, r, -h)
    left = (f"M{f(cx-r)} {f(cy+L)}H{f(cx-R)}V{f(cy)}A{f(R)} {f(R)} 0 0 1 {f(C[0])} {f(C[1])}"
            f"L{f(D[0])} {f(D[1])}A{f(r)} {f(r)} 0 0 0 {f(cx-r)} {f(cy)}Z")
    A, B = _pt(cx, cy, ak_r, r, h), _pt(cx, cy, ak_r, R, h)
    right = (f"M{f(A[0])} {f(A[1])}L{f(B[0])} {f(B[1])}A{f(R)} {f(R)} 0 0 1 {f(cx+R)} {f(cy)}"
             f"V{f(cy+L)}H{f(cx+r)}V{f(cy)}A{f(r)} {f(r)} 0 0 0 {f(A[0])} {f(A[1])}Z")
    lines = ""
    for a in js[:half - 1] + js[half + 1:]:
        p, q = _pt(cx, cy, a, r, 0), _pt(cx, cy, a, R, 0)
        lines += f"M{f(p[0])} {f(p[1])}L{f(q[0])} {f(q[1])}"
    return f'<path d="{left}{right}"/><path d="{lines}"/>'


def viaduct_svg():
    out = []
    for i in range(4):
        cx = VR + i * (V_SPAN + V_GAP)
        if i == 0:
            st = stones(cx, VR, VR, V_r, V_L, 7, 18, 2.4, proud_out=V_P)
            body = "".join(f'<path d="{s["d"]}"/>' for s in st if not s["key"])
            key = [s["d"] for s in st if s["key"]][0]
            out.append(f'<g class="span span--built"><g fill="currentColor">{body}</g>'
                       f'<path fill="{ORANGE}" d="{key}"/></g>')
        else:
            out.append(f'<g class="span span--planned">{planned_span(cx, VR, VR, V_r, V_L, 7, 18, 2.4)}</g>')
    w = 4 * V_SPAN + 3 * V_GAP
    vb = f"0 {f(-V_P - 1)} {f(w)} {f(VR + V_L + V_P + 1)}"
    return f'<svg class="viaduct" viewBox="{vb}" aria-hidden="true" focusable="false">{"".join(out)}</svg>'


# ------------------------------------------------------------------- logos
def inline_logo(cls, reverse=False):
    body = BONE if reverse else "currentColor"
    box, inner = logo.lockup(body, body, ORANGE)
    x, y, w, h = box
    return (f'<svg class="{cls}" viewBox="{f(x)} {f(y)} {f(w)} {f(h)}" role="img" aria-label="Pont">'
            f"{inner}</svg>")


def favicon_uri():
    return "data:image/svg+xml," + urllib.parse.quote(logo.favicon_svg().strip(), safe="/:=' ")


def build(out_path: Path):
    html = (Path(__file__).resolve().parent / "landing.template.html").read_text()
    hx, hy, hw, hh = HERO_VB
    rep = {
        "FAVICON": favicon_uri(),
        "LOGO_HEADER": inline_logo("logo"),
        "LOGO_FOOTER": inline_logo("logo", reverse=True),
        "HERO_ARCH": hero_arch_svg(),
        "HERO_MASK": hero_mask_uri(),
        "HERO_RATIO": f"{hh / hw:.6f}",
        "PICT_1": pict_svg(1),
        "PICT_2": pict_svg(2),
        "PICT_3": pict_svg(3),
        "VIADUCT": viaduct_svg(),
        "DOWNLOAD_URL": DOWNLOAD_URL,
    }
    for k, v in rep.items():
        html = html.replace("{{" + k + "}}", v)
    assert "{{" not in html, html[html.index("{{"):html.index("{{") + 40]
    out_path.write_text(html)

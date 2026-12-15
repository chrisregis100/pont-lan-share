"""Voussoir arch geometry shared by the logo and the page.

Angles: theta = 0 at the left springing, 90 at the crown, 180 at the right springing.
Screen coordinates (y down). Joints have constant width (parallel offsets of radial lines),
including the springing joint between the arch and split piers.
"""
import math


def f(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def _pt(cx, cy, theta, rho, off):
    th = math.radians(theta)
    u = (-math.cos(th), -math.sin(th))
    n = (math.sin(th), -math.cos(th))
    t = math.sqrt(max(rho * rho - off * off, 0.0))
    return (cx + t * u[0] + off * n[0], cy + t * u[1] + off * n[1])


def joints(n, key_deg):
    """Radial joint angles for n stones (odd); keystone spans key_deg."""
    side = (n - 1) // 2
    s = (90 - key_deg / 2) / side
    left = [i * s for i in range(1, side + 1)]
    return left + [180 - a for a in reversed(left)]


def stones(cx, cy, R, r, L, n, key_deg, joint, proud_out=0.0, proud_in=0.0, split_legs=False):
    """Return list of dicts {d, key, kind} describing every stone of the arch."""
    h = joint / 2
    split = split_legs and L > 0
    js = joints(n, key_deg)
    bounds = [0.0] + js + [180.0]
    out = []
    for i in range(len(bounds) - 1):
        a, b = bounds[i], bounds[i + 1]
        is_key = i == (len(bounds) - 2) // 2
        Ro = R + (proud_out if is_key else 0)
        ri = r - (proud_in if is_key else 0)
        first, last = i == 0, i == len(bounds) - 2
        if first and not split:
            B = (cx - Ro, cy)
            A = (cx - ri, cy)
        else:
            A = _pt(cx, cy, a, ri, h)
            B = _pt(cx, cy, a, Ro, h)
        if last and not split:
            C = (cx + Ro, cy)
            D = (cx + ri, cy)
        else:
            C = _pt(cx, cy, b, Ro, -h)
            D = _pt(cx, cy, b, ri, -h)
        if first and not split_legs and L > 0:
            d = (f"M{f(cx-ri)} {f(cy+L)}L{f(cx-Ro)} {f(cy+L)}L{f(B[0])} {f(B[1])}"
                 f"A{f(Ro)} {f(Ro)} 0 0 1 {f(C[0])} {f(C[1])}L{f(D[0])} {f(D[1])}"
                 f"A{f(ri)} {f(ri)} 0 0 0 {f(A[0])} {f(A[1])}Z")
        elif last and not split_legs and L > 0:
            d = (f"M{f(A[0])} {f(A[1])}L{f(B[0])} {f(B[1])}A{f(Ro)} {f(Ro)} 0 0 1 {f(C[0])} {f(C[1])}"
                 f"L{f(cx+Ro)} {f(cy+L)}L{f(cx+ri)} {f(cy+L)}L{f(D[0])} {f(D[1])}"
                 f"A{f(ri)} {f(ri)} 0 0 0 {f(A[0])} {f(A[1])}Z")
        else:
            d = (f"M{f(A[0])} {f(A[1])}L{f(B[0])} {f(B[1])}A{f(Ro)} {f(Ro)} 0 0 1 {f(C[0])} {f(C[1])}"
                 f"L{f(D[0])} {f(D[1])}A{f(ri)} {f(ri)} 0 0 0 {f(A[0])} {f(A[1])}Z")
        out.append({"d": d, "key": is_key, "kind": "voussoir"})
    if split:
        out.append({"d": f"M{f(cx-R)} {f(cy+h)}H{f(cx-r)}V{f(cy+L)}H{f(cx-R)}Z", "key": False, "kind": "leg"})
        out.append({"d": f"M{f(cx+r)} {f(cy+h)}H{f(cx+R)}V{f(cy+L)}H{f(cx+r)}Z", "key": False, "kind": "leg"})
    return out


def symbol_stones(proud=1.0, joint=0.7, r=7.2, key_deg=28, L=4):
    """The Pont symbol on a 24-unit grid: crown at y=0, keystone up to y=-proud."""
    return stones(12, 12, 12, r, L, 3, key_deg, joint, proud_out=proud)

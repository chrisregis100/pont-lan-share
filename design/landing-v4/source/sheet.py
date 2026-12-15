"""logo-sheet.html: lockups, construction, clear space, variants, favicon, palette, type."""
import base64
import math
from pathlib import Path

import logo
from arch import f

INK, BONE, ORANGE, WHITE = logo.INK, logo.BONE, logo.ORANGE, logo.WHITE


def lockup_svg(body, word, key, height, cls=""):
    box, inner = logo.lockup(body, word, key)
    x, y, w, h = box
    return (f'<svg class="{cls}" viewBox="{f(x)} {f(y)} {f(w)} {f(h)}" style="height:{height}px" '
            f'role="img" aria-label="Pont">{inner}</svg>')


def symbol_svg(body, key, height):
    vb = f"0 {f(logo.SYM_TOP)} {f(logo.SYM_W)} {f(logo.SYM_BOTTOM - logo.SYM_TOP)}"
    return (f'<svg viewBox="{vb}" style="height:{height}px" role="img" aria-label="Pont">'
            f"{logo.symbol_svg_inner(body, key)}</svg>")


def construction_svg():
    s = logo.SYM
    pad = 3
    x0, y0 = -pad, logo.SYM_TOP - pad
    w, h = logo.SYM_W + 2 * pad, logo.SYM_BOTTOM - logo.SYM_TOP + 2 * pad
    grid = []
    for gx in range(-pad, int(logo.SYM_W) + pad + 1):
        op = ".16" if gx % 4 == 0 else ".07"
        grid.append(f'<line x1="{gx}" y1="{f(y0)}" x2="{gx}" y2="{f(y0+h)}" stroke-opacity="{op}"/>')
    for gy in range(int(math.floor(y0)), int(math.ceil(y0 + h)) + 1):
        op = ".16" if gy % 4 == 0 else ".07"
        grid.append(f'<line x1="{f(x0)}" y1="{gy}" x2="{f(x0+w)}" y2="{gy}" stroke-opacity="{op}"/>')
    cx, cy, R, r = s["cx"], s["cy"], s["R"], s["r"]
    ka = math.radians(s["key_deg"] / 2)
    ext = R + 2.2
    rad = "".join(
        f'<line x1="{cx}" y1="{cy}" x2="{f(cx + sgn * ext * math.sin(ka))}" y2="{f(cy - ext * math.cos(ka))}"/>'
        for sgn in (-1, 1))
    guides = (f'<g fill="none" stroke="{INK}" stroke-width=".06">'
              f'<path d="M{f(cx-R-1.5)} {cy}H{f(cx+R+1.5)}" stroke-dasharray=".3 .3"/>'
              f'<path d="M{f(cx-R)} {cy}A{R} {R} 0 0 1 {f(cx+R)} {cy}" stroke-dasharray=".3 .3"/>'
              f'<path d="M{f(cx-r)} {cy}A{r} {r} 0 0 1 {f(cx+r)} {cy}" stroke-dasharray=".3 .3"/>{rad}'
              f'<line x1="{cx-.6}" y1="{cy}" x2="{cx+.6}" y2="{cy}"/><line x1="{cx}" y1="{cy-.6}" x2="{cx}" y2="{cy+.6}"/>'
              f"</g>")
    t = 'font-family="JetBrains Mono" font-size=".62" fill="#0B0B0C"'
    notes = (f'<text {t} x="{cx+.5}" y="{cy+.95}">c</text>'
             f'<text {t} x="{f(cx + 9.2)}" y="{f(cy - 9.4)}">R 12</text>'
             f'<text {t} x="{f(cx + 2.6)}" y="{f(cy - 4.0)}">r 7,2</text>'
             f'<text {t} x="{f(cx - .9)}" y="{f(-2.15)}" >28°</text>'
             f'<text {t} x="{f(-2.5)}" y="{f(14.25)}">4</text>'
             f'<text {t} x="{f(15.9)}" y="{f(-.25)}">+1</text>')
    body, key = logo.symbol_parts()
    sym = ("".join(f'<path d="{d}" fill="{INK}" fill-opacity=".09" stroke="{INK}" stroke-width=".07"/>' for d in body)
           + f'<path d="{key}" fill="{ORANGE}"/>')
    dim = (f'<g stroke="{INK}" stroke-width=".06">'
           f'<line x1="-1.2" y1="{cy}" x2="-1.2" y2="{cy + s["L"]}"/>'
           f'<line x1="-1.6" y1="{cy}" x2="-.8" y2="{cy}"/><line x1="-1.6" y1="{cy + s["L"]}" x2="-.8" y2="{cy + s["L"]}"/>'
           f'<line x1="15.2" y1="{-s["proud"]}" x2="15.2" y2="0"/>'
           f'<line x1="14.8" y1="{-s["proud"]}" x2="15.6" y2="{-s["proud"]}"/><line x1="14.8" y1="0" x2="15.6" y2="0"/></g>')
    return (f'<svg viewBox="{f(x0)} {f(y0)} {f(w)} {f(h)}" style="width:100%;height:auto;display:block">'
            f'<g stroke="{INK}" stroke-width=".04">{"".join(grid)}</g>'
            f'{sym}{guides}{dim}{notes}</svg>')


def clearspace_svg():
    box, inner = logo.lockup(INK, INK, INK)
    x, y, w, h = box
    m = logo.SYM["L"]
    X0, Y0, W, H = x - m, y - m, w + 2 * m, h + 2 * m
    p = 1.2
    rect = (f'<rect x="{f(X0)}" y="{f(Y0)}" width="{f(W)}" height="{f(H)}" fill="none" stroke="{INK}" '
            f'stroke-width=".16" stroke-dasharray=".6 .45"/>')
    t = 'font-family="JetBrains Mono" font-size="2.4" fill="#67615B" text-anchor="middle"'
    marks = (f'<text {t} x="{f(X0 + m/2)}" y="{f(y + h/2 + .8)}">x</text>'
             f'<text {t} x="{f(X0 + W - m/2)}" y="{f(y + h/2 + .8)}">x</text>'
             f'<text {t} x="{f(x + w/2)}" y="{f(Y0 + m/2 + .8)}">x</text>'
             f'<text {t} x="{f(x + w/2)}" y="{f(Y0 + H - m/2 + .8)}">x</text>')
    return (f'<svg viewBox="{f(X0-p)} {f(Y0-p)} {f(W+2*p)} {f(H+2*p)}" style="width:100%;height:auto;display:block">'
            f"{rect}{marks}{inner}</svg>")


def svg_uri(svg):
    return "data:image/svg+xml;base64," + base64.b64encode(svg.encode()).decode()


def build(out_path: Path):
    fav = svg_uri(logo.favicon_svg())
    fav16, fav16d = "logo/pont-favicon-16.png", "logo/pont-favicon-16-dark.png"
    chips = [
        ("Clé", "#FF7433", INK, "Clé de voûte, action principale"),
        ("Encre", "#0B0B0C", BONE, "Texte, structure, fonds sombres"),
        ("Os", "#F3EEE7", INK, "Fond principal"),
        ("Gris", "#67615B", BONE, "Texte secondaire sur Os · 5,3:1"),
        ("Cendre", "#A8A097", INK, "Texte secondaire sur Encre · 7,6:1"),
    ]
    chip_html = "".join(
        f'<div class="chip" style="background:{hx};color:{fg}"><span class="k">{nm}</span>'
        f'<span class="hx">{hx}</span><span class="use">{use}</span></div>'
        for nm, hx, fg, use in chips)
    tab = lambda scheme: (  # noqa: E731
        f'<div class="tabs {scheme}"><div class="tab"><img src="{fav}" width="16" height="16" alt="">'
        f'<span>Pont — d’une rive à l’autre</span><i>×</i></div><div class="tab ghost"></div></div>')
    html = f"""<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Pont — planche logo</title>
<link rel="icon" type="image/svg+xml" href="{fav}">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Instrument+Serif&family=Inter+Tight:wght@400;500;600&family=JetBrains+Mono:wght@500&display=swap">
<style>
*,*::before,*::after{{box-sizing:border-box}}
body{{margin:0;background:#E9E3DA;color:{INK};font:400 14px/1.4 "Inter Tight",sans-serif;-webkit-font-smoothing:antialiased}}
.sheet{{width:1600px;padding:56px 64px 64px}}
.top{{display:flex;justify-content:space-between;align-items:baseline;padding-bottom:22px;border-bottom:1px solid {INK}}}
.top h1{{margin:0;font:400 44px/1 "Instrument Serif",serif;letter-spacing:-.02em}}
.lbl,.top p{{margin:0;font:500 11px/1.2 "JetBrains Mono",monospace;letter-spacing:.08em;text-transform:uppercase;color:#67615B}}
.grid{{display:grid;gap:16px;margin-top:16px}}
.g2{{grid-template-columns:1fr 1fr}}
.g3{{grid-template-columns:1.25fr 1fr 1fr}}
.g4{{grid-template-columns:repeat(4,1fr)}}
.p{{position:relative;display:flex;align-items:center;justify-content:center;min-height:200px;padding:40px}}
.p .lbl{{position:absolute;left:20px;bottom:18px}}
.p .lbl.r{{left:auto;right:20px}}
.bone{{background:{BONE}}} .ink{{background:{INK}}} .ink .lbl{{color:#A8A097}}
.white{{background:#FFFFFF}} .orange{{background:{ORANGE}}} .orange .lbl{{color:{INK}}}
.tall{{min-height:440px}}
.p svg{{display:block}}
.fav{{display:grid;grid-template-columns:1.1fr 1fr;gap:16px;margin-top:16px}}
.favp{{background:{BONE};padding:36px 40px 56px;position:relative}}
.tabs{{display:flex;gap:2px;padding:10px 10px 0;border-radius:10px 10px 0 0;width:420px}}
.tabs.light{{background:#DEE1E6;color-scheme:light}} .tabs.dark{{background:#202124;color-scheme:dark;margin-top:14px}}
.tab{{display:flex;align-items:center;gap:8px;height:34px;padding:0 12px;border-radius:8px 8px 0 0;font:400 12px/1 system-ui,sans-serif;width:240px}}
.light .tab{{background:#FFFFFF;color:#1F1F1F}} .dark .tab{{background:#35363A;color:#E8EAED}}
.tab span{{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}} .tab i{{font-style:normal;opacity:.6}}
.tab.ghost{{background:transparent;width:120px}}
.sizes{{display:flex;align-items:flex-end;gap:28px;margin-top:30px}}
.sizes figure{{margin:0;display:flex;flex-direction:column;align-items:center;gap:10px}}
.sizes figcaption{{font:500 10px/1 "JetBrains Mono",monospace;color:#67615B}}
.pix{{display:flex;gap:16px;align-items:center;justify-content:center;height:100%}}
.pix img{{width:224px;height:224px;image-rendering:pixelated;display:block}}
.pix .d{{background:#202124}}
.chips{{display:grid;grid-template-columns:repeat(5,1fr);gap:16px;margin-top:16px}}
.chip{{height:180px;padding:18px 20px;display:flex;flex-direction:column}}
.chip .k{{font:400 34px/1 "Instrument Serif",serif}}
.chip .hx{{margin-top:8px;font:500 12px/1 "JetBrains Mono",monospace;letter-spacing:.04em}}
.chip .use{{margin-top:auto;font:400 13px/1.35 "Inter Tight",sans-serif;opacity:.85}}
.chip[style*="F3EEE7"]{{outline:1px solid rgba(11,11,12,.12);outline-offset:-1px}}
.type{{display:grid;grid-template-columns:1.4fr 1fr 1fr;gap:16px;margin-top:16px}}
.type > div{{background:{BONE};padding:26px 28px 24px;min-height:200px;display:flex;flex-direction:column}}
.type .s1{{font:400 76px/.9 "Instrument Serif",serif;letter-spacing:-.035em;margin-top:18px}}
.type .s2{{font:600 52px/1 "Inter Tight",sans-serif;letter-spacing:-.03em;margin-top:22px}}
.type .s3{{font:500 44px/1 "JetBrains Mono",monospace;letter-spacing:.04em;margin-top:22px}}
.type .meta{{margin-top:auto;padding-top:18px;font:400 13px/1.4 "Inter Tight",sans-serif;color:#67615B}}
.foot{{display:flex;justify-content:space-between;margin-top:22px;padding-top:16px;border-top:1px solid rgba(11,11,12,.2)}}
</style>
</head>
<body>
<main class="sheet">
  <header class="top">
    <h1>Pont — planche logo</h1>
    <p>Maquette v4 · à valider</p>
  </header>

  <section class="grid g2">
    <div class="p bone tall">{lockup_svg(INK, INK, ORANGE, 132)}<span class="lbl">Logo principal</span><span class="lbl r">pont-logo.svg</span></div>
    <div class="p ink tall">{lockup_svg(BONE, BONE, ORANGE, 132)}<span class="lbl">Inversé</span><span class="lbl r">pont-logo-reverse.svg</span></div>
  </section>

  <section class="grid g3">
    <div class="p bone tall" style="padding:36px 56px 56px">{construction_svg()}<span class="lbl">Construction · grille de 24</span><span class="lbl r">clé 28° · joints 0,8</span></div>
    <div class="p white tall" style="padding:40px 44px 56px">{clearspace_svg()}<span class="lbl">Zone de protection · x = piédroit</span></div>
    <div class="p orange tall">{lockup_svg(INK, INK, INK, 64)}<span class="lbl">Monochrome</span><span class="lbl r">pont-logo-mono.svg</span></div>
  </section>

  <section class="grid g4">
    <div class="p bone">{symbol_svg(INK, ORANGE, 96)}<span class="lbl">Symbole</span></div>
    <div class="p ink">{symbol_svg(BONE, ORANGE, 96)}<span class="lbl">Symbole inversé</span></div>
    <div class="p white">{symbol_svg(INK, INK, 96)}<span class="lbl">Symbole mono</span></div>
    <div class="p ink">{lockup_svg(BONE, BONE, BONE, 48)}<span class="lbl">Mono inversé</span></div>
  </section>

  <section class="fav">
    <div class="favp">
      <p class="lbl" style="margin-bottom:18px">Favicon · taille réelle</p>
      {tab("light")}
      {tab("dark")}
      <div class="sizes">
        <figure><img src="{fav}" width="16" height="16" alt=""><figcaption>16</figcaption></figure>
        <figure><img src="{fav}" width="32" height="32" alt=""><figcaption>32</figcaption></figure>
        <figure><img src="{fav}" width="48" height="48" alt=""><figcaption>48</figcaption></figure>
        <figure><img src="{fav}" width="64" height="64" alt=""><figcaption>64</figcaption></figure>
        <figure>{lockup_svg(INK, INK, ORANGE, 18)}<figcaption>logo 18 px</figcaption></figure>
      </div>
    </div>
    <div class="favp">
      <div class="pix"><img src="{fav16}" alt="Favicon 16 px agrandi"><img class="d" src="{fav16d}" alt="Favicon 16 px agrandi, thème sombre"></div>
      <span class="lbl" style="position:absolute;left:20px;bottom:18px">16 × 16 px · agrandi ×14 · clair / sombre</span>
    </div>
  </section>

  <section class="chips">{chip_html}</section>

  <section class="type">
    <div><span class="lbl">Titres · Instrument Serif</span><span class="s1">D’une rive à l’autre.</span><span class="meta">Regular, approche −3,5 %. Repris du portfolio regiskiki.me.</span></div>
    <div><span class="lbl">Texte &amp; logotype · Inter Tight</span><span class="s2">pont</span><span class="meta">400 / 500 pour le texte, 600 vectorisé pour le logotype.</span></div>
    <div><span class="lbl">Repères · JetBrains Mono</span><span class="s3">A3F1</span><span class="meta">500, capitales espacées : étiquettes, code de confiance.</span></div>
  </section>

  <footer class="foot"><span class="lbl">Pont · identité visuelle · maquette v4</span><span class="lbl">Fichiers : design/landing-v4/logo/</span></footer>
</main>
</body>
</html>
"""
    out_path.write_text(html)


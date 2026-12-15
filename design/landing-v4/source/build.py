"""Regenerate logo/*.svg, landing.html and logo-sheet.html.

    cd design/landing-v4/source
    pip install fonttools && npm run build
    npm install && npx playwright install chromium && npm run render

Inter Tight is fetched once from google/fonts and instanced at wght 600 to outline the wordmark.
"""
from pathlib import Path

import logo
import page
import sheet

ROOT = Path(__file__).resolve().parent.parent


def main():
    (ROOT / "logo").mkdir(exist_ok=True)
    for name, data in logo.build().items():
        (ROOT / "logo" / name).write_text(data)
    page.build(ROOT / "landing.html")
    sheet.build(ROOT / "logo-sheet.html")
    print("ok:", ", ".join(sorted(p.name for p in (ROOT / "logo").glob("*.svg"))), "+ landing.html, logo-sheet.html")


if __name__ == "__main__":
    main()

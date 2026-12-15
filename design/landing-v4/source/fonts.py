"""Static Inter Tight instance used to outline the wordmark (fetched once, cached in .fonts/)."""
import urllib.request
from pathlib import Path

FONT_DIR = Path(__file__).resolve().parent / ".fonts"
INTER_TIGHT_URL = "https://github.com/google/fonts/raw/main/ofl/intertight/InterTight%5Bwght%5D.ttf"


def inter_tight(weight: int = 600) -> Path:
    out = FONT_DIR / f"InterTight-{weight}.ttf"
    if out.exists():
        return out
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont

    FONT_DIR.mkdir(exist_ok=True)
    variable = FONT_DIR / "InterTight[wght].ttf"
    if not variable.exists():
        urllib.request.urlretrieve(INTER_TIGHT_URL, variable)
    instantiateVariableFont(TTFont(variable), {"wght": weight}).save(out)
    return out

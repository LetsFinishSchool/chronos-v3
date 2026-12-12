"""Erzeugt die Logo-Entwürfe in designs/entwurf/logo/ als SVG mit Pfaden (auch die Schrift, keine Textelemente).

Braucht fontTools und die statischen Schnitte aus den Fontsource-Paketen (OFL), weil die Wortmarke als Kontur gespeichert wird:

    python3 -m venv .venv && .venv/bin/pip install fonttools
    npm pack @fontsource/nunito@5.3.1 @fontsource/inter@5.3.2   # entpacken
    .venv/bin/python designs/entwurf/tools/logos.py <nunito-latin-800-normal.woff> <inter-latin-800-normal.woff> <inter-latin-700-normal.woff>

Logos sind Bildmaterial, keine Oberfläche: Die Farben stehen deshalb als Hex-Werte in den SVG-Dateien. Sie entsprechen
den Primitives aus richtung-*/tokens.json (Namen in COLORS).
"""

import math
import sys
from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

OUT = Path(__file__).resolve().parent.parent / "logo"

COLORS = {
    "a": {
        "violet": "#A855F7",  # primitive.purple.500
        "rose": "#F472A6",  # primitive.rose.400
        "apricot": "#FB9A4B",  # primitive.apricot.400
        "ink-light": "#2A1F17",  # primitive.sand.900 (Wortmarke auf hell)
        "ink-dark": "#FFF6EC",  # primitive.ember.50 (Wortmarke auf dunkel)
        "band": "#FDB97E",  # primitive.apricot.300 (bg.staging)
        "band-text": "#2A1F17",  # primitive.sand.900 (text.on-staging)
    },
    "b": {
        "tile": "#2A0F5C",  # primitive.ink.900 (bg.inverse)
        "tile-dark": "#3F1782",  # primitive.ink.800, hebt die Kachel auf dunklem Grund ab
        "needle": "#FBBF24",  # primitive.saffron.400 (bg.accent)
        "white": "#FFFFFF",
        "ink-light": "#1C1815",  # primitive.stone.900
        "ink-dark": "#F6F4FA",  # primitive.night.50
        "band": "#FBBF24",  # primitive.saffron.400 (bg.staging)
        "band-text": "#1E0A44",  # primitive.ink.950 (text.on-staging)
    },
}


class Font:
    def __init__(self, path):
        self.font = TTFont(path)
        self.glyphs = self.font.getGlyphSet()
        self.cmap = self.font.getBestCmap()
        self.upm = self.font["head"].unitsPerEm
        self.hmtx = self.font["hmtx"]
        self.cap = self.font["OS/2"].sCapHeight
        self.x_height = self.font["OS/2"].sxHeight

    def path(self, text, size, x, baseline, tracking_em=0.0):
        """Kontur von `text` mit Schriftgröße `size`; gibt (Pfad, Breite) zurück."""
        scale = size / self.upm
        pen = SVGPathPen(self.glyphs)
        cursor = 0.0
        for char in text:
            name = self.cmap[ord(char)]
            transform = (scale, 0, 0, -scale, x + cursor, baseline)
            self.glyphs[name].draw(TransformPen(pen, transform))
            cursor += self.hmtx[name][0] * scale + tracking_em * size
        width = cursor - tracking_em * size
        return pen.getCommands(), width


def fmt(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")


def svg(width, height, body, title):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {fmt(width)} {fmt(height)}" '
        f'width="{fmt(width)}" height="{fmt(height)}" role="img" aria-label="{title}">\n'
        f"<title>{title}</title>\n{body}\n</svg>\n"
    )


# ---------- Richtung A „Lagerfeuer“: Glutbogen ----------
# Ein offener Bogen (Zifferblatt, „C“) mit Zeiger und einem Glutpunkt in der Öffnung: Zeit, Wärme, ein Moment.

def mark_a(x, y, size, mono=None, favicon=False):
    s = size / 64
    cx, cy, r = x + 30 * s, y + 32 * s, 21 * s
    stroke = (11 if favicon else 10) * s
    start, end = math.radians(-48), math.radians(48)
    p1 = (cx + r * math.cos(start), cy + r * math.sin(start))
    p2 = (cx + r * math.cos(end), cy + r * math.sin(end))
    arc = f"M{fmt(p1[0])} {fmt(p1[1])}A{fmt(r)} {fmt(r)} 0 1 0 {fmt(p2[0])} {fmt(p2[1])}"
    # Der Zeiger steht schräg auf etwa zwei Uhr; senkrecht gelesen sähe die Marke wie ein Ein-/Aus-Symbol aus.
    hand_len, hand_angle = (11 if favicon else 10.5) * s, math.radians(-38)
    hand = f"M{fmt(cx)} {fmt(cy)}L{fmt(cx + hand_len * math.cos(hand_angle))} {fmt(cy + hand_len * math.sin(hand_angle))}"
    dot_r = (7.5 if favicon else 6.5) * s
    dot = (x + 54 * s, y + 32 * s)
    gid = f"glut{'f' if favicon else ''}{int(size)}"
    if mono:
        paint, dot_paint, defs = mono, mono, ""
    else:
        c = COLORS["a"]
        defs = (
            f'<defs><linearGradient id="{gid}" x1="{fmt(x + 6 * s)}" y1="{fmt(y + 8 * s)}" x2="{fmt(x + 58 * s)}" y2="{fmt(y + 58 * s)}" gradientUnits="userSpaceOnUse">'
            f'<stop offset="0" stop-color="{c["violet"]}"/><stop offset="0.55" stop-color="{c["rose"]}"/><stop offset="1" stop-color="{c["apricot"]}"/>'
            f"</linearGradient></defs>"
        )
        paint, dot_paint = f"url(#{gid})", c["apricot"]
    hand_w = (6.5 if favicon else 6) * s
    return (
        f"{defs}"
        f'<path d="{arc}" fill="none" stroke="{paint}" stroke-width="{fmt(stroke)}" stroke-linecap="round"/>'
        f'<path d="{hand}" fill="none" stroke="{paint}" stroke-width="{fmt(hand_w)}" stroke-linecap="round"/>'
        f'<circle cx="{fmt(dot[0])}" cy="{fmt(dot[1])}" r="{fmt(dot_r)}" fill="{dot_paint}"/>'
    )


# ---------- Richtung B „Kompass“: Kompassnadel auf Kachel ----------
# Eine Nadel, die zugleich Uhrzeiger ist, auf einer kräftigen Kachel: Orientierung und Zeit.

def mark_b(x, y, size, mono=None, dark=False, favicon=False):
    s = size / 64
    c = COLORS["b"]
    tile = mono or (c["tile-dark"] if dark else c["tile"])
    cx, cy = x + 32 * s, y + 32 * s
    ring_r, ring_w = 21 * s, (4 if favicon else 3) * s
    length, half = (17 if favicon else 16) * s, (6 if favicon else 5) * s
    d = (math.cos(math.radians(-45)), math.sin(math.radians(-45)))
    p = (-d[1], d[0])
    tip = (cx + d[0] * length, cy + d[1] * length)
    tail = (cx - d[0] * length, cy - d[1] * length)
    s1 = (cx + p[0] * half, cy + p[1] * half)
    s2 = (cx - p[0] * half, cy - p[1] * half)
    tri = lambda a, b, e: f"M{fmt(a[0])} {fmt(a[1])}L{fmt(b[0])} {fmt(b[1])}L{fmt(e[0])} {fmt(e[1])}Z"
    if mono:
        # Einfarbig: Kachel in der einen Farbe, Ring und Nadel ausgespart (evenodd), der Mittelpunkt bleibt stehen.
        diamond = f"M{fmt(tip[0])} {fmt(tip[1])}L{fmt(s1[0])} {fmt(s1[1])}L{fmt(tail[0])} {fmt(tail[1])}L{fmt(s2[0])} {fmt(s2[1])}Z"
        d_all = (
            rounded_rect(x, y, size, size, 16 * s)
            + circle_path(cx, cy, ring_r + ring_w / 2)
            + circle_path(cx, cy, ring_r - ring_w / 2)
            + diamond
            + circle_path(cx, cy, 2.2 * s)
        )
        return f'<path fill-rule="evenodd" fill="{mono}" d="{d_all}"/>'
    return (
        f'<rect x="{fmt(x)}" y="{fmt(y)}" width="{fmt(size)}" height="{fmt(size)}" rx="{fmt(16 * s)}" fill="{tile}"/>'
        f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{fmt(ring_r)}" fill="none" stroke="{c["white"]}" stroke-opacity="0.35" stroke-width="{fmt(ring_w)}"/>'
        f'<path d="{tri(tip, s1, s2)}" fill="{c["needle"]}" stroke="{c["needle"]}" stroke-width="{fmt(1.5 * s)}" stroke-linejoin="round"/>'
        f'<path d="{tri(tail, s1, s2)}" fill="{c["white"]}" stroke="{c["white"]}" stroke-width="{fmt(1.5 * s)}" stroke-linejoin="round"/>'
        f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{fmt(2.2 * s)}" fill="{tile}"/>'
    )


def rounded_rect(x, y, w, h, r):
    return (
        f"M{fmt(x + r)} {fmt(y)}H{fmt(x + w - r)}A{fmt(r)} {fmt(r)} 0 0 1 {fmt(x + w)} {fmt(y + r)}"
        f"V{fmt(y + h - r)}A{fmt(r)} {fmt(r)} 0 0 1 {fmt(x + w - r)} {fmt(y + h)}"
        f"H{fmt(x + r)}A{fmt(r)} {fmt(r)} 0 0 1 {fmt(x)} {fmt(y + h - r)}V{fmt(y + r)}A{fmt(r)} {fmt(r)} 0 0 1 {fmt(x + r)} {fmt(y)}Z"
    )


def circle_path(cx, cy, r):
    return f"M{fmt(cx - r)} {fmt(cy)}A{fmt(r)} {fmt(r)} 0 1 0 {fmt(cx + r)} {fmt(cy)}A{fmt(r)} {fmt(r)} 0 1 0 {fmt(cx - r)} {fmt(cy)}Z"


def band(font, x, y, width, color, text_color, scale=1.0):
    """„Staging“-Band: volle Breite über dem Logo, 20 px hoch, Schrift 12 px fett, gesperrt (mal `scale`)."""
    h, size = 20 * scale, 12 * scale
    _, w = font.path("STAGING", size, 0, 0, tracking_em=0.12)
    baseline = y + h / 2 + font.cap * size / font.upm / 2
    path, _ = font.path("STAGING", size, x + (width - w) / 2, baseline, tracking_em=0.12)
    return f'<rect x="{fmt(x)}" y="{fmt(y)}" width="{fmt(width)}" height="{fmt(h)}" rx="{fmt(h / 2)}" fill="{color}"/><path d="{path}" fill="{text_color}"/>', h


def lockup(direction, word_font, ink, mono=None, dark=False):
    mark_size, gap = 64, 14
    if direction == "a":
        text, size, tracking = "chronos", 40, -0.005
        mark = mark_a(0, 0, mark_size, mono=mono)
        baseline = 32 + word_font.x_height * size / word_font.upm / 2
    else:
        text, size, tracking = "Chronos", 38, -0.025
        mark = mark_b(0, 0, mark_size, mono=mono, dark=dark)
        baseline = 32 + word_font.cap * size / word_font.upm / 2
    path, width = word_font.path(text, size, mark_size + gap, baseline, tracking_em=tracking)
    total = mark_size + gap + width + 2
    return f'{mark}<path d="{path}" fill="{mono or ink}"/>', total, mark_size


def write(name, content):
    OUT.joinpath(name).parent.mkdir(parents=True, exist_ok=True)
    OUT.joinpath(name).write_text(content)


def main():
    nunito, inter_800, inter_700 = (Font(p) for p in sys.argv[1:4])
    fonts = {"a": nunito, "b": inter_800}
    for d in ("a", "b"):
        c = COLORS[d]
        name = {"a": "Lagerfeuer", "b": "Kompass"}[d]
        mark = (lambda **kw: mark_a(0, 0, 64, **kw)) if d == "a" else (lambda **kw: mark_b(0, 0, 64, **kw))
        write(f"richtung-{d}/bildmarke.svg", svg(64, 64, mark(), f"Chronos, Bildmarke Richtung {name}"))
        if d == "b":
            write(f"richtung-{d}/bildmarke-dunkel.svg", svg(64, 64, mark_b(0, 0, 64, dark=True), f"Chronos, Bildmarke Richtung {name}, dunkel"))
        favicon = mark_a(0, 0, 32, favicon=True) if d == "a" else mark_b(0, 0, 32, favicon=True)
        write(f"richtung-{d}/favicon.svg", svg(32, 32, favicon, "Chronos"))
        for variant, ink, mono, dark in (
            ("hell", c["ink-light"], None, False),
            ("dunkel", c["ink-dark"], None, True),
            ("einfarbig-hell", None, c["ink-light"], False),
            ("einfarbig-dunkel", None, c["ink-dark"], True),
        ):
            body, width, height = lockup(d, fonts[d], ink, mono=mono, dark=dark)
            label = f"Chronos, Richtung {name}, {variant.replace('-', ' ')}"
            write(f"richtung-{d}/logo-{variant}.svg", svg(width, height, body, label))
            if variant in ("hell", "dunkel"):
                b, bh = band(inter_700, 0, 0, width, c["band"], c["band-text"])
                write(
                    f"richtung-{d}/logo-{variant}-staging.svg",
                    svg(width, height + bh + 8, f'{b}<g transform="translate(0 {bh + 8})">{body}</g>', f"{label}, Staging"),
                )
    # Altes Logo: Pixelbild bleibt unverändert, das Band liegt darüber; das PNG ist verlinkt, nicht eingebettet.
    b, bh = band(inter_700, 0, 0, 512, COLORS["a"]["band"], COLORS["a"]["band-text"], scale=3)
    write(
        "alt/staging.svg",
        f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 512 {fmt(512 + bh + 12)}" width="512" height="{fmt(512 + bh + 12)}" role="img" aria-label="Altes Chronos-Logo mit Staging-Band">\n'
        f"<title>Altes Chronos-Logo mit Staging-Band (Referenz, nur Pixelbild)</title>\n"
        f'<image href="icon-512.png" xlink:href="icon-512.png" x="0" y="{fmt(bh + 12)}" width="512" height="512"/>\n{b}\n</svg>\n',
    )

if __name__ == "__main__":
    main()

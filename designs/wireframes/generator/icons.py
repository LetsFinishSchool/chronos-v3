"""Symbole des Design-Systems (Lucide) für die Wireframe-Generatoren (nur Standardbibliothek).

Die Geometrie stammt aus lucide-static 1.87.0 (icons/<name>.svg, Raster 24 × 24), die später ergänzten Symbole
(calendar, users, log-out, chevron-right, chevron-down, arrow-right, clock, map-pin, ban, calendar-plus,
chevron-left, ellipsis) aus @lucide/svelte 1.89.0, link, copy und share-2 (Task 445) aus lucide-static 1.87.0;
das Rechteck von calendar und copy steht als gleichwertiger Pfad. Das npm-Paket @lucide/svelte nutzt dieselben Symbole. Die Wireframes zeichnen sie als Linienzüge, weil Excalidraw keine
SVG-Pfade kennt. Neue Symbole nur über ein Design-System-Ticket ergänzen
(siehe K-012 Abschnitt 5).

Lizenz der Symbole:
  Lucide: ISC License, Copyright (c) 2026 Lucide Icons and Contributors.
  Die Symbole info, check, plus, x, trash-2, calendar, users, log-out, chevron-right, chevron-down, arrow-right,
  chevron-left, clock, map-pin, ban (früher slash), ellipsis (früher more-horizontal), triangle-alert
  (früher alert-triangle) und circle-x (früher x-circle) stammen aus Feather: MIT License, Copyright (c)
  2013-present Cole Bemis.
  Beide Lizenzen verlangen Urheberrechtsvermerk und Erlaubnistext in Kopien; der Wortlaut steht in
  LICENSE-lucide.txt neben diesem Modul (unverändert aus lucide-static 1.87.0).
"""
import math
import re

GRID = 24
STROKE_WIDTH = 2  # K-012: Strichstärke fest 2 px, unabhängig von der Größe
CURVE_STEPS = 10
DOT_LENGTH = 0.05  # Pfade dieser Länge (Punkt von "M12 8h.01") zeichnet Lucide über die runde Linienkappe

# Name -> Elemente: ("circle", cx, cy, r) oder ("path", d)
LUCIDE = {
    "info": [("circle", 12, 12, 10), ("path", "M12 16v-4"), ("path", "M12 8h.01")],
    "circle-check": [("circle", 12, 12, 10), ("path", "m16 9-5.5 5.5L8 12")],
    "triangle-alert": [
        ("path", "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"),
        ("path", "M12 9v4"),
        ("path", "M12 17h.01"),
    ],
    "circle-x": [("circle", 12, 12, 10), ("path", "m15 9-6 6"), ("path", "m9 9 6 6")],
    "x": [("path", "M18 6 6 18"), ("path", "m6 6 12 12")],
    "circle-user": [
        ("circle", 12, 12, 10),
        ("circle", 12, 10, 3),
        ("path", "M7 20.662V19a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v1.662"),
    ],
    "plus": [("path", "M5 12h14"), ("path", "M12 5v14")],
    "check": [("path", "M20 6 9 17l-5-5")],
    "pencil": [
        ("path", "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 "
                 ".623.622l4.353-1.32a2 2 0 0 0 .83-.497z"),
        ("path", "m15 5 4 4"),
    ],
    "refresh-cw": [
        ("path", "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"),
        ("path", "M21 3v5h-5"),
        ("path", "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"),
        ("path", "M8 16H3v5"),
    ],
    "trash-2": [
        ("path", "M10 11v6"),
        ("path", "M14 11v6"),
        ("path", "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"),
        ("path", "M3 6h18"),
        ("path", "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"),
    ],
    "calendar": [
        ("path", "M8 2v3"),
        ("path", "M16 2v3"),
        ("path", "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"),  # rect x=3 y=3 rx=2
        ("path", "M3 9h18"),
    ],
    "users": [
        ("path", "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"),
        ("path", "M16 3.128a4 4 0 0 1 0 7.744"),
        ("path", "M22 21v-2a4 4 0 0 0-3-3.87"),
        ("circle", 9, 7, 4),
    ],
    "log-out": [
        ("path", "m16 17 5-5-5-5"),
        ("path", "M21 12H9"),
        ("path", "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"),
    ],
    "chevron-right": [("path", "m9 18 6-6-6-6")],
    "chevron-down": [("path", "m6 9 6 6 6-6")],
    "arrow-right": [("path", "M5 12h14"), ("path", "m12 5 7 7-7 7")],
    "chevron-left": [("path", "m15 18-6-6 6-6")],
    "clock": [("circle", 12, 12, 10), ("path", "M12 6v6l4 2")],
    "map-pin": [
        ("path", "M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"),
        ("circle", 12, 10, 3),
    ],
    "ban": [("circle", 12, 12, 10), ("path", "M4.929 4.929 19.07 19.071")],
    "calendar-plus": [
        ("path", "M16 18h6"),
        ("path", "M16 2v3"),
        ("path", "M19 15v6"),
        ("path", "M21 11.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8.3"),
        ("path", "M3 9h18"),
        ("path", "M8 2v3"),
    ],
    "ellipsis": [("circle", 12, 12, 1), ("circle", 19, 12, 1), ("circle", 5, 12, 1)],
    "link": [
        ("path", "m11 6 1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13"),
        ("path", "m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11"),
        ("path", "m9 15 6-6"),
    ],
    "copy": [
        ("path", "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z"),  # rect x=8 y=8 rx=2
        ("path", "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"),
    ],
    "share-2": [
        ("circle", 18, 5, 3),
        ("circle", 6, 12, 3),
        ("circle", 18, 19, 3),
        ("path", "M8.59 13.51 15.42 17.49"),
        ("path", "M15.41 6.51 8.59 10.49"),
    ],
}

_TOKEN = re.compile(r"([MmLlHhVvCcSsAaZz])|(-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?)")
_ARGS = {"M": 2, "L": 2, "H": 1, "V": 1, "C": 6, "S": 4, "A": 7, "Z": 0}


def _tokens(d):
    """Zerlegt Pfaddaten in Befehle und Zahlen; Flags des Bogens ("0 0 0-3.48") stehen ohne Trenner."""
    out, pos = [], 0
    while pos < len(d):
        if d[pos] in " ,":
            pos += 1
            continue
        match = _TOKEN.match(d, pos)
        if not match:
            raise ValueError("Pfaddaten nicht lesbar bei %d: %r" % (pos, d))
        out.append(match.group(1) or float(match.group(2)))
        pos = match.end()
    return out


def _arc(p0, rx, ry, rotation, large, sweep, p1):
    """Bogen nach SVG-Implementierungshinweis F.6.5 als Punktliste (ohne Startpunkt)."""
    (x0, y0), (x1, y1) = p0, p1
    if (x0, y0) == (x1, y1):
        return []
    rx, ry = abs(rx), abs(ry)
    if rx == 0 or ry == 0:
        return [p1]
    phi = math.radians(rotation)
    cos, sin = math.cos(phi), math.sin(phi)
    dx, dy = (x0 - x1) / 2, (y0 - y1) / 2
    x1p, y1p = cos * dx + sin * dy, -sin * dx + cos * dy
    scale = x1p ** 2 / rx ** 2 + y1p ** 2 / ry ** 2
    if scale > 1:
        rx, ry = rx * math.sqrt(scale), ry * math.sqrt(scale)
    num = rx ** 2 * ry ** 2 - rx ** 2 * y1p ** 2 - ry ** 2 * x1p ** 2
    den = rx ** 2 * y1p ** 2 + ry ** 2 * x1p ** 2
    coef = math.sqrt(max(0, num / den)) * (-1 if large == sweep else 1)
    cxp, cyp = coef * rx * y1p / ry, -coef * ry * x1p / rx
    cx, cy = cos * cxp - sin * cyp + (x0 + x1) / 2, sin * cxp + cos * cyp + (y0 + y1) / 2

    def angle(ux, uy, vx, vy):
        return math.atan2(ux * vy - uy * vx, ux * vx + uy * vy)

    theta = angle(1, 0, (x1p - cxp) / rx, (y1p - cyp) / ry)
    delta = angle((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry)
    if not sweep and delta > 0:
        delta -= 2 * math.pi
    elif sweep and delta < 0:
        delta += 2 * math.pi
    points = []
    for k in range(1, CURVE_STEPS + 1):
        t = theta + delta * k / CURVE_STEPS
        ex, ey = rx * math.cos(t), ry * math.sin(t)
        points.append((cos * ex - sin * ey + cx, sin * ex + cos * ey + cy))
    points[-1] = (x1, y1)
    return points


def _cubic(p0, p1, p2, p3):
    points = []
    for k in range(1, CURVE_STEPS + 1):
        t = k / CURVE_STEPS
        u = 1 - t
        points.append(tuple(u ** 3 * a + 3 * u ** 2 * t * b + 3 * u * t ** 2 * c + t ** 3 * d
                            for a, b, c, d in zip(p0, p1, p2, p3)))
    return points


def flatten(d):
    """Pfaddaten zu Linienzügen im 24er-Raster: Liste von Punktlisten (je Teilpfad eine)."""
    tokens, i = _tokens(d), 0
    subpaths, current, pos, start = [], [], (0.0, 0.0), (0.0, 0.0)
    cmd, last_ctrl = None, None
    while i < len(tokens):
        if isinstance(tokens[i], str):
            cmd, i = tokens[i], i + 1
            if cmd in "Zz":
                if current:
                    current.append(start)
                    pos = start
                    subpaths.append(current)
                    current = []
                continue
        elif cmd is None:
            raise ValueError("Pfad beginnt ohne Befehl: %r" % d)
        elif cmd in "Mm":
            cmd = "L" if cmd == "M" else "l"
        n = _ARGS[cmd.upper()]
        if n == 0:
            raise ValueError("Zahl nach Z in Pfad: %r" % d)
        args = tokens[i:i + n]
        i += n
        rel = cmd.islower()
        ox, oy = pos if rel else (0.0, 0.0)
        kind = cmd.upper()
        if kind == "M":
            if current:
                subpaths.append(current)
            pos = start = (args[0] + ox, args[1] + oy)
            current, last_ctrl = [pos], None
        elif kind == "L":
            pos = (args[0] + ox, args[1] + oy)
            current.append(pos)
            last_ctrl = None
        elif kind == "H":
            pos = (args[0] + ox, pos[1])
            current.append(pos)
            last_ctrl = None
        elif kind == "V":
            pos = (pos[0], args[0] + oy)
            current.append(pos)
            last_ctrl = None
        elif kind in "CS":
            if kind == "C":
                c1 = (args[0] + ox, args[1] + oy)
                rest = args[2:]
            else:
                c1 = (2 * pos[0] - last_ctrl[0], 2 * pos[1] - last_ctrl[1]) if last_ctrl else pos
                rest = args
            c2, end = (rest[0] + ox, rest[1] + oy), (rest[2] + ox, rest[3] + oy)
            current += _cubic(pos, c1, c2, end)
            pos, last_ctrl = end, c2
        elif kind == "A":
            end = (args[5] + ox, args[6] + oy)
            current += _arc(pos, args[0], args[1], args[2], bool(args[3]), bool(args[4]), end)
            pos, last_ctrl = end, None
    if current:
        subpaths.append(current)
    return subpaths


def _length(points):
    return sum(math.dist(a, b) for a, b in zip(points, points[1:]))


def draw(wf, name, x, y, size, color, frame=None):
    """Zeichnet das Symbol in das Quadrat (x, y, size, size); die Strichstärke bleibt bei 2 px."""
    k = size / GRID
    for element in LUCIDE[name]:
        if element[0] == "circle":
            _, cx, cy, r = element
            wf.ellipse(x + (cx - r) * k, y + (cy - r) * k, 2 * r * k, 2 * r * k, stroke=color,
                       frame=frame, stroke_width=STROKE_WIDTH)
            continue
        for points in flatten(element[1]):
            scaled = [(x + px * k, y + py * k) for px, py in points]
            if _length(points) <= DOT_LENGTH:
                cx, cy = scaled[0]
                r = STROKE_WIDTH / 2
                wf.ellipse(cx - r, cy - r, 2 * r, 2 * r, fill=color, stroke=color, frame=frame, stroke_width=1)
            else:
                wf.polyline(scaled, color, width=STROKE_WIDTH, frame=frame)

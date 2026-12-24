"""Wireframe der Basiskomponenten des Design-Systems zu Ticket 105 (Task 119).

Dieses Skript ist die Quelle von S105-basiskomponenten.excalidraw und S105-basiskomponenten.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Aufruf: python3 -I designs/wireframes/generator/S105-basiskomponenten.py
"""
import math
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import icons  # noqa: E402
from wirelib import (ANNOTATION_TEXT, CHROME_STROKE, CHROME_TEXT, Tokens, Wireframe,  # noqa: E402
                     measure_text, wrap)

T = Tokens()

ICON_SM = T.px("size.icon-sm")
ICON_MD = T.px("size.icon-md")
ICON_LG = T.px("size.icon-lg")
CONTROL = T.px("size.control")  # Höhe von Button und Eingabefeld, K-012 Abschnitt 1

MIN_TARGET = 24  # K-012 Regel 6
FOCUS_RING_WIDTH = 2  # K-012 Regel 4
FOCUS_GAP = 2

BREAKPOINTS = [
    dict(name="Mobil", width=320, range="Mobil", side="space.4"),
    dict(name="Tablet", width=T.px("breakpoint.tablet"), range="Tablet ab {breakpoint.tablet}", side="space.8"),
    dict(name="Desktop", width=T.px("breakpoint.desktop"), range="Desktop ab {breakpoint.desktop}",
         side="space.12"),
]

CAPTION_HEIGHT = 32
SPECIMEN_LABEL_SIZE = 12
SPECIMEN_LABEL_LINE = 16
ANNOTATION_GAP = 24
ANNOTATION_WIDTH = 440
FRAME_GAP = 48
FRAME_PADDING = 16
NOTE_SIZE = 14
NOTE_LINE = 20
NOTE_PADDING = 8
SECTION_GAP = 32
CANVAS_WIDTH = sum(bp["width"] for bp in BREAKPOINTS) + 3 * (ANNOTATION_GAP + ANNOTATION_WIDTH) + 2 * FRAME_GAP


class Pen:
    """Zeichnet in einen Rahmen oder misst nur (wf ist None)."""

    def __init__(self, wf=None, frame=None):
        self.wf, self.frame = wf, frame

    def rect(self, x, y, w, h, fill="transparent", stroke=CHROME_STROKE, radius=0, stroke_width=1, dashed=False):
        if self.wf:
            self.wf.rect(x, y, w, h, fill=fill, stroke=stroke, radius=radius, frame=self.frame,
                         stroke_width=stroke_width, dashed=dashed)

    def ellipse(self, x, y, w, h, fill="transparent", stroke=CHROME_STROKE, stroke_width=1):
        if self.wf:
            self.wf.ellipse(x, y, w, h, fill=fill, stroke=stroke, frame=self.frame, stroke_width=stroke_width)

    def line(self, x1, y1, x2, y2, stroke, width=1):
        if self.wf:
            self.wf.line(x1, y1, x2, y2, stroke, width=width, frame=self.frame)

    def polyline(self, points, stroke, width=1):
        if self.wf:
            self.wf.polyline(points, stroke, width=width, frame=self.frame)

    def text(self, x, y, text, style, color, width=None):
        s = T.type_style(style)
        if self.wf:
            return self.wf.text(x, y, text, s["size"], s["line"], T.color(color), width=width, bold=s["bold"],
                                frame=self.frame)
        _, w, h = measure_text(text, s["size"], s["line"], width, s["bold"])
        return w, h

    def label(self, x, y, text, width):
        if self.wf:
            return self.wf.text(x, y, text, SPECIMEN_LABEL_SIZE, SPECIMEN_LABEL_LINE, CHROME_TEXT, width=width,
                                frame=self.frame)
        _, w, h = measure_text(text, SPECIMEN_LABEL_SIZE, SPECIMEN_LABEL_LINE, width)
        return w, h

    def centered(self, x, y, w, h, text, style, color):
        tw, th = Pen().text(0, 0, text, style, color)
        return self.text(x + (w - tw) / 2, y + (h - th) / 2, text, style, color)

    def icon(self, name, x, y, size, color):
        """Lucide-Symbol in das Quadrat (x, y, size); color ist ein semantischer Token-Name."""
        if self.wf:
            icons.draw(self.wf, name, x, y, size, T.color(color), self.frame)

    def chevron(self, cx, cy, half, color, width=2):
        self.line(cx - half, cy - half / 2, cx, cy + half / 2, color, width=width)
        self.line(cx, cy + half / 2, cx + half, cy - half / 2, color, width=width)


class Specimen:
    """Ein gezeichnetes Beispiel mit Beschriftung darunter; draw(pen, x, y) gibt (Breite, Höhe) zurück."""

    def __init__(self, label, draw):
        self.label, self.draw = label, draw
        self.w, self.h = draw(Pen(), 0, 0)
        _, self.label_h = Pen().label(0, 0, label, self.w)
        self.total_h = self.h + T.px("space.1") + self.label_h


class Section:
    def __init__(self, title, specimens, notes, full_width=False):
        self.title, self.specimens, self.notes, self.full_width = title, specimens, notes, full_width


def annotation_height(notes):
    _, _, h = measure_text("\n".join("· " + n for n in notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)
    return h


def flow(specimens, width):
    """Ordnet Beispiele zeilenweise an; gibt Positionen und Gesamthöhe zurück."""
    gap_x, gap_y = T.px("space.4"), T.px("space.6")
    positions, x, y, row_h = [], 0, 0, 0
    for sp in specimens:
        if x and x + sp.w > width:
            x, y, row_h = 0, y + row_h + gap_y, 0
        positions.append((x, y))
        x += sp.w + gap_x
        row_h = max(row_h, sp.total_h)
    return positions, y + row_h


def section_height(section, bp):
    side = T.px(bp["side"])
    inner = bp["width"] if section.full_width else bp["width"] - 2 * side
    _, h = flow(section.specimens, inner)
    pad = T.px("space.4") if section.full_width else T.px("space.6")
    return max(h + 2 * pad, annotation_height(section.notes) + 2 * NOTE_PADDING)


def draw_section(wf, frame, bp, section, x, y):
    side = T.px(bp["side"])
    inner = bp["width"] if section.full_width else bp["width"] - 2 * side
    left = x if section.full_width else x + side
    pad = T.px("space.4") if section.full_width else T.px("space.6")
    height = section_height(section, bp)
    wf.text(x + FRAME_PADDING, y, section.title, 16, CAPTION_HEIGHT, CHROME_TEXT, frame=frame)
    top = y + CAPTION_HEIGHT
    wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), frame=frame)
    positions, _ = flow(section.specimens, inner)
    pen = Pen(wf, frame)
    for sp, (px, py) in zip(section.specimens, positions):
        sx, sy = left + px, top + pad + py
        sp.draw(pen, sx, sy)
        pen.label(sx, sy + sp.h + T.px("space.1"), sp.label, sp.w)
    first = "%s: Seite {bg.page}" % bp["range"]
    if not section.full_width:
        first += "; seitlicher Rand {%s}" % bp["side"]
    notes = [first] + section.notes
    wf.text(x + bp["width"] + ANNOTATION_GAP, top, "\n".join("· " + n for n in notes), NOTE_SIZE, NOTE_LINE,
            ANNOTATION_TEXT, width=ANNOTATION_WIDTH)
    return CAPTION_HEIGHT + height + SECTION_GAP


# --- Button -----------------------------------------------------------

BUTTON_VARIANTS = [
    dict(name="primär", key="button.save", sample="Speichern", fill="brand.primary", border=None,
         text="text.on-brand"),
    dict(name="sekundär", key="button.cancel", sample="Abbrechen", fill="bg.surface", border="border.brand",
         text="text.brand"),
    dict(name="Gefahr", key="button.delete", sample="Löschen", fill="bg.danger", border=None,
         text="text.on-brand"),
]
BUTTON_STATES = ["normal", "Fokus", "deaktiviert", "laden"]
BUTTON_LOADING = ("button.loading", "Lädt …")
BUTTON_STYLE = "nav"


ICON_CELL_WIDTH = 96
LABEL_RENDER_FACTOR = 1.15


def button_lines(label, width):
    """Zeilen eines Button-Textes in einem Button fester Breite (siehe Bottom Sheet mit gestapelten Aktionen)."""
    inner = (width - 2 * T.px("space.4")) / LABEL_RENDER_FACTOR
    return wrap(label, inner, T.type_style(BUTTON_STYLE)["size"])


def button_size(label, icon=None, width=None):
    """Breite und Höhe; label None ergibt einen quadratischen Icon-Button.

    Mit width hat der Button diese Breite und der Text bricht um, die Höhe wächst mit den Zeilen (ohne Symbol).
    """
    style = T.type_style(BUTTON_STYLE)
    h = CONTROL
    assert h >= MIN_TARGET
    if label is None:
        return h, h
    if width:
        assert not icon
        return width, max(CONTROL, len(button_lines(label, width)) * style["line"] + 2 * T.px("space.2"))
    w, _ = Pen().text(0, 0, label, BUTTON_STYLE, "text.primary")
    w *= LABEL_RENDER_FACTOR
    if icon:
        w += ICON_MD + T.px("space.2")
    return w + 2 * T.px("space.4"), h


def draw_button(variant, state):
    icon_only = variant.get("icon_only")
    icon = variant.get("icon") if icon_only or state != "laden" else None
    label = None if icon_only else (BUTTON_LOADING[1] if state == "laden" else variant["sample"])

    def draw(pen, x, y):
        w, h = button_size(label, icon, variant.get("width"))
        disabled = state in ("deaktiviert", "laden") and (icon_only or state == "deaktiviert")
        fill = "bg.muted" if disabled else variant["fill"]
        border = "border.default" if disabled else variant["border"]
        text = "text.muted" if disabled else variant["text"]
        pen.rect(x, y, w, h, fill=T.color(fill), stroke=T.color(border or fill), radius=h / 2)
        if icon_only:
            if state == "laden":
                pen.centered(x, y, w, h, "…", BUTTON_STYLE, text)
            else:
                pen.icon(icon, x + (w - ICON_LG) / 2, y + (h - ICON_LG) / 2, ICON_LG, text)
        else:
            left = x + T.px("space.4")
            if icon:
                pen.icon(icon, left, y + (h - ICON_MD) / 2, ICON_MD, text)
                left += ICON_MD + T.px("space.2")
                pen.text(left, y + (h - T.type_style(BUTTON_STYLE)["line"]) / 2, label, BUTTON_STYLE, text)
            elif variant.get("width"):
                line_h = T.type_style(BUTTON_STYLE)["line"]
                lines = button_lines(label, w)
                for i, line in enumerate(lines):
                    pen.centered(x, y + (h - len(lines) * line_h) / 2 + i * line_h, w, line_h, line, BUTTON_STYLE,
                                 text)
            else:
                pen.centered(x, y, w, h, label, BUTTON_STYLE, text)
        if state == "Fokus":
            ring = FOCUS_GAP + FOCUS_RING_WIDTH / 2
            pen.rect(x - ring, y - ring, w + 2 * ring, h + 2 * ring, stroke=T.color("focus.ring"),
                     radius=h / 2 + ring, stroke_width=FOCUS_RING_WIDTH)
        return w, h
    return draw


def button_section():
    specimens = [Specimen("%s · %s" % (v["name"], s), draw_button(v, s))
                 for v in BUTTON_VARIANTS for s in BUTTON_STATES]
    notes = [
        "Höhe %d px ({size.control}), Schrift {typography.style.nav} (Nunito), innen seitlich {space.4},"
        " Pille (Ecken {radius.full}); Zielgröße mindestens 24 × 24 px (K-012 Regel 6)." % CONTROL,
        "primär button.save „Speichern“: Fläche {brand.primary}, Text {text.on-brand}.",
        "sekundär button.cancel „Abbrechen“: Fläche {bg.surface}, Rahmen {border.brand}, Text {text.brand}.",
        "Gefahr button.delete „Löschen“: Fläche {bg.danger}, Text {text.on-brand}.",
        "Fokus: 2 px Rahmen {focus.ring} im Abstand 2 px, nie verdeckt (K-012 Regel 4).",
        "deaktiviert: Fläche {bg.muted}, Text {text.muted}, Rahmen {border.default}; ohne Fokus, ohne Klick.",
        "laden button.loading „Lädt …“: Farben wie normal, Klick ohne Wirkung (aria-busy), kein Spinner.",
    ]
    return Section("Button", specimens, notes)


# --- Button mit Icon und Icon-Button ----------------------------------

def icon_button_section():
    add = dict(BUTTON_VARIANTS[0], key="button.add", sample="Hinzufügen", icon="plus")
    add_only = dict(add, icon_only=True)
    edit_only = dict(BUTTON_VARIANTS[1], key="button.edit", sample="Bearbeiten", icon="pencil", icon_only=True)
    def labelled(variant, state):
        """Zeichnet den Button in eine Zelle, die breit genug für die Beschriftung darunter ist."""
        def draw(pen, x, y):
            _, h = draw_button(variant, state)(pen, x, y)
            return max(draw_button(variant, state)(Pen(), 0, 0)[0], ICON_CELL_WIDTH), h
        return draw
    specimens = [Specimen("Icon + Text · %s" % st, labelled(add, st)) for st in BUTTON_STATES]
    specimens += [Specimen("nur Icon primär · %s" % st, labelled(add_only, st)) for st in BUTTON_STATES]
    specimens += [Specimen("nur Icon sekundär · %s" % st, labelled(edit_only, st)) for st in BUTTON_STATES]
    notes = [
        "Button mit Icon: Symbol plus ({size.icon-md}, %d px) links vom Text, Abstand {space.2}, sonst wie"
        " Button. Das Symbol ist dekorativ (aria-hidden) und steht nie allein für eine Bedeutung, die der Text"
        " nicht trägt (K-012 Regel 2)." % ICON_MD,
        "Icon-Button: quadratisch %d × %d px ({size.control}), nur das Symbol ({size.icon-lg}, %d px), Farben je Variante wie"
        " Button. Der Text steht als Schlüssel button.add „Hinzufügen“ bzw. button.edit „Bearbeiten“ im"
        " aria-label und als Tooltip; Zielgröße mindestens 24 × 24 px (K-012 Regel 6)." % (CONTROL, CONTROL, ICON_LG),
        "Nur verwenden, wenn das Symbol eindeutig ist (plus für Hinzufügen, pencil für Bearbeiten, x für"
        " Schließen). Auf Mobil darf ein Button mit eindeutigem Symbol auf das Symbol schrumpfen, statt in"
        " eine neue Zeile zu rutschen; ab Tablet steht Icon + Text.",
        "Zustände wie Button: Fokus 2 px {focus.ring}; deaktiviert {bg.muted}, {text.muted}, {border.default};"
        " laden: Icon + Text zeigt button.loading „Lädt …“ (aria-busy) ohne Symbol, ein reiner Icon-Button zeigt"
        " „…“ in den Farben von deaktiviert.",
        "Symbole: Lucide, Strichstärke 2 px, Farbe des Button-Textes (currentColor); Liste siehe Abschnitt"
        " Symbole.",
    ]
    return Section("Button mit Icon und Icon-Button", specimens, notes)


# --- Badge ------------------------------------------------------------

BADGE_VARIANTS = [
    dict(name="neutral", key="badge.neutral", sample="Entwurf", fill="bg.muted", text="text.secondary"),
    dict(name="Marke", key="badge.brand", sample="Neu", fill="bg.brand-subtle", text="text.brand"),
    dict(name="Erfolg", key="badge.success", sample="Zugesagt", fill="bg.success-subtle", text="text.success"),
    dict(name="Warnung", key="badge.warning", sample="Ausstehend", fill="bg.warning-subtle",
         text="text.warning"),
    dict(name="Gefahr", key="badge.danger", sample="Abgesagt", fill="bg.danger-subtle", text="text.danger"),
]
BADGE_STYLE = "body-s-semibold"


def draw_badge(variant):
    """variant["icon"] (optional): Lucide-Name, steht in {size.icon-sm} vor dem Text."""
    def draw(pen, x, y):
        tw, th = Pen().text(0, 0, variant["sample"], BADGE_STYLE, variant["text"])
        icon_w = ICON_SM + T.px("space.1") if variant.get("icon") else 0
        w, h = icon_w + tw + 2 * T.px("space.3"), th + 2 * T.px("space.1")
        pen.rect(x, y, w, h, fill=T.color(variant["fill"]), stroke=T.color(variant["fill"]),
                 radius=T.px("radius.full"))
        if icon_w:
            pen.icon(variant["icon"], x + T.px("space.3"), y + (h - ICON_SM) / 2, ICON_SM, variant["text"])
        pen.text(x + T.px("space.3") + icon_w, y + T.px("space.1"), variant["sample"], BADGE_STYLE, variant["text"])
        return w, h
    return draw


BADGE_CANCELLED = dict(BADGE_VARIANTS[0], name="neutral mit Symbol", key="appointment-cancelled",
                       sample="Entfällt", icon="ban")


def badge_section():
    specimens = [Specimen(v["name"], draw_badge(v)) for v in BADGE_VARIANTS + [BADGE_CANCELLED]]
    notes = [
        "Rundung {radius.full}, innen {space.1} oben und unten, {space.3} seitlich, Schrift"
        " {typography.style.body-s-semibold}. Nicht bedienbar.",
        "Immer mit Text; die Farbe trägt nie allein die Bedeutung (K-012 Regel 2).",
        "Symbol (optional, Task 269): vor dem Text in {size.icon-sm}, Farbe wie der Text, Abstand {space.1},"
        " dekorativ (aria-hidden). Beispiel appointment-cancelled „Entfällt“ (Termin, nicht Antwort) mit ban (Terminliste S239).",
        "neutral badge.neutral „Entwurf“: Fläche {bg.muted}, Text {text.secondary}.",
        "Marke badge.brand „Neu“: Fläche {bg.brand-subtle}, Text {text.brand}.",
        "Erfolg badge.success „Zugesagt“: Fläche {bg.success-subtle}, Text {text.success}.",
        "Warnung badge.warning „Ausstehend“: Fläche {bg.warning-subtle}, Text {text.warning}.",
        "Gefahr badge.danger „Abgesagt“: Fläche {bg.danger-subtle}, Text {text.danger}.",
    ]
    return Section("Badge", specimens, notes)


# --- Alert ------------------------------------------------------------

ALERT_VARIANTS = [
    dict(name="Info", key="alert.info", sample="Der Termin wurde verschoben.", symbol="info",
         fill="bg.brand-subtle", border="border.brand", text="text.info"),
    dict(name="Erfolg", key="alert.success", sample="Die Rückmeldung ist gespeichert.", symbol="circle-check",
         fill="bg.success-subtle", border="border.success", text="text.success"),
    dict(name="Warnung", key="alert.warning", sample="Es fehlen noch Rückmeldungen.", symbol="triangle-alert",
         fill="bg.warning-subtle", border="border.default", text="text.warning"),
    dict(name="Fehler", key="alert.error", sample="Die Rückmeldung konnte nicht gespeichert werden.",
         symbol="circle-x", fill="bg.danger-subtle", border="border.danger", text="text.danger"),
]
CLOSE_KEY = ("alert.close", "Schließen")


def content_width(bp):
    return min(bp["width"] - 2 * T.px(bp["side"]), T.px("size.text-max"))


def draw_close_icon(pen, bx, by, close_size, color):
    """Symbol x ({size.icon-lg}) mittig im Schließen-Button der Kantenlänge close_size."""
    pen.icon("x", bx + (close_size - ICON_LG) / 2, by + (close_size - ICON_LG) / 2, ICON_LG, color)


def draw_alert(variant, closable, width):
    def draw(pen, x, y):
        pad, gap = T.px("space.4"), T.px("space.3")
        close_size = CONTROL
        assert close_size >= MIN_TARGET
        text_w = width - 2 * pad - ICON_LG - gap - ((close_size + gap) if closable else 0)
        _, text_h = Pen().text(0, 0, variant["sample"], "body-m-regular", "text.primary", width=text_w)
        h = max(text_h + 2 * pad, close_size + 2 * T.px("space.2") if closable else 0)
        pen.rect(x, y, width, h, fill=T.color(variant["fill"]), stroke=T.color(variant["border"]),
                 radius=T.px("radius.lg"))
        pen.icon(variant["symbol"], x + pad, y + pad, ICON_LG, variant["text"])
        pen.text(x + pad + ICON_LG + gap, y + pad, variant["sample"], "body-m-regular", "text.primary",
                 width=text_w)
        if closable:
            bx, by = x + width - T.px("space.2") - close_size, y + T.px("space.2")
            pen.rect(bx, by, close_size, close_size, stroke=T.color("border.control"), radius=close_size / 2)
            draw_close_icon(pen, bx, by, close_size, "text.secondary")
        return width, h
    return draw


def alert_section(bp):
    width = content_width(bp)
    specimens = [Specimen("%s · %s" % (v["name"], "mit Schließen" if c else "ohne Schließen"),
                          draw_alert(v, c, width)) for v in ALERT_VARIANTS for c in (True, False)]
    notes = [
        "Breite höchstens {size.text-max}; Innenabstand {space.4}, Abstand Symbol–Text {space.3},"
        " Ecken {radius.lg}, Rahmen 1 px, Text {typography.style.body-m-regular} in {text.primary}.",
        "Symbol und Text tragen die Bedeutung, nie die Farbe allein (K-012 Regel 2). Symbol ({size.icon-lg},"
        " %d px, Lucide) info, circle-check, triangle-alert, circle-x; dekorativ (aria-hidden), der Text sagt"
        " dasselbe." % ICON_LG,
        "Info alert.info: Fläche {bg.brand-subtle}, Rahmen {border.brand}, Symbol {text.info}."
        " Es gibt kein bg.info-subtle und kein border.info; die Fläche ist ein Ersatz (siehe Anmerkungen oben).",
        "Erfolg alert.success: Fläche {bg.success-subtle}, Rahmen {border.success}, Symbol {text.success}.",
        "Warnung alert.warning: Fläche {bg.warning-subtle}, Rahmen {border.default}, Symbol {text.warning}."
        " Es gibt kein border.warning.",
        "Fehler alert.error: Fläche {bg.danger-subtle}, Rahmen {border.danger}, Symbol {text.danger}.",
        "Schließen-Button alert.close „Schließen“ (Beschriftung für Screenreader): %d × %d px ({size.control}),"
        " rund ({radius.full}), Rahmen {border.control}, Symbol x {text.secondary} ({size.icon-lg}). Fokus wie beim Button."
        % (CONTROL, CONTROL),
    ]
    return Section("Alert", specimens, notes)


# --- Karte ------------------------------------------------------------

CARD_TITLE = ("card.title", "Probe am Samstag")
CARD_TEXT = ("card.text", "Beginn um 10:00 Uhr im Gemeindehaus. Bitte bis Donnerstag zu- oder absagen.")


def draw_card(with_action, width):
    def draw(pen, x, y):
        pad, gap = T.px("space.4"), T.px("space.2")
        inner = width - 2 * pad
        _, title_h = Pen().text(0, 0, CARD_TITLE[1], "heading-h3", "text.primary", width=inner)
        _, text_h = Pen().text(0, 0, CARD_TEXT[1], "body-m-regular", "text.secondary", width=inner)
        action = button_size(BUTTON_VARIANTS[1]["sample"]) if with_action else None
        h = 2 * pad + title_h + gap + text_h + ((T.px("space.4") + action[1]) if action else 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.xl"))
        cy = y + pad
        pen.text(x + pad, cy, CARD_TITLE[1], "heading-h3", "text.primary", width=inner)
        cy += title_h + gap
        pen.text(x + pad, cy, CARD_TEXT[1], "body-m-regular", "text.secondary", width=inner)
        if action:
            draw_button(BUTTON_VARIANTS[1], "normal")(pen, x + pad, cy + text_h + T.px("space.4"))
        return width, h
    return draw


def card_section(bp):
    width = content_width(bp)
    specimens = [Specimen("ohne Aktion", draw_card(False, width)), Specimen("mit Aktion", draw_card(True, width))]
    notes = [
        "Breite höchstens {size.text-max}; Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl},"
        " Innenabstand {space.4}, Schatten {shadow.sm} (im Wireframe nicht gezeichnet).",
        "Titel card.title „Probe am Samstag“: {typography.style.heading-h3}, {text.primary}.",
        "Inhalt card.text: {typography.style.body-m-regular}, {text.secondary}; Abstand zum Titel {space.2}.",
        "Aktion (optional): Button sekundär, Abstand zum Inhalt {space.4}. Die Karte selbst ist nicht anklickbar.",
        "Leer, laden, Fehler: nicht zutreffend, die Karte zeigt den Inhalt, den die Seite ihr gibt.",
    ]
    return Section("Karte", specimens, notes)


# --- Liste ------------------------------------------------------------

LIST_ITEMS = [("Probe am Samstag", "Sa, 5. Dezember, 10:00"), ("Leitungsrunde", "Di, 8. Dezember, 19:30"),
              ("Aufbau Sommerfest", "Fr, 11. Dezember, 17:00")]
LIST_EMPTY = ("list.empty", "Keine Einträge.")
LIST_LOADING = ("list.loading", "Lädt …")


BODY_M_LINE = T.type_style("body-m-regular")["line"]
BODY_S_LINE = T.type_style("body-s-regular")["line"]


def draw_list(kind, width):
    def draw(pen, x, y):
        pad = T.px("space.4")
        row_h = T.px("space.2") * 2 + BODY_M_LINE + BODY_S_LINE
        if kind == "normal":
            h = row_h * len(LIST_ITEMS)
        elif kind == "leer":
            h = 2 * pad + BODY_M_LINE
        else:
            h = 2 * pad + BODY_S_LINE + T.px("space.2") + 2 * T.px("space.4") + T.px("space.3")
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.xl"))
        if kind == "normal":
            for i, (title, meta) in enumerate(LIST_ITEMS):
                top = y + i * row_h
                if i:
                    pen.line(x, top, x + width, top, T.color("border.default"))
                pen.text(x + pad, top + T.px("space.2"), title, "body-m-regular", "text.primary")
                pen.text(x + pad, top + T.px("space.2") + BODY_M_LINE, meta, "body-s-regular", "text.secondary")
        elif kind == "leer":
            pen.text(x + pad, y + pad, LIST_EMPTY[1], "body-m-regular", "text.muted")
        else:
            pen.text(x + pad, y + pad, LIST_LOADING[1], "body-s-regular", "text.muted")
            bar_y = y + pad + BODY_S_LINE + T.px("space.2")
            for w_factor in (0.7, 0.5):
                bar_h = T.px("space.4")
                pen.rect(x + pad, bar_y, (width - 2 * pad) * w_factor, bar_h, fill=T.color("bg.muted"),
                         stroke=T.color("bg.muted"), radius=T.px("radius.md"))
                bar_y += bar_h + T.px("space.3")
        return width, h
    return draw


def list_section(bp):
    width = content_width(bp)
    specimens = [Specimen("normal", draw_list("normal", width)), Specimen("leer", draw_list("leer", width)),
                 Specimen("laden", draw_list("laden", width))]
    notes = [
        "Breite höchstens {size.text-max}; Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl},"
        " Trenner {border.default}, Zeilenabstand oben und unten {space.2}, seitlich {space.4}.",
        "normal: Zeile mit Titel ({typography.style.body-m-regular}, {text.primary}) und Angabe"
        " ({typography.style.body-s-regular}, {text.secondary}).",
        "leer list.empty „Keine Einträge.“: {typography.style.body-m-regular}, {text.muted}.",
        "laden list.loading „Lädt …“ (role=status): {typography.style.body-s-regular}, {text.muted}; darunter"
        " Platzhalterbalken in {bg.muted}. Kein Spinner.",
        "Fehler, ohne Berechtigung: nicht zutreffend; die Seite zeigt dafür einen Alert statt der Liste.",
    ]
    return Section("Liste", specimens, notes)


# --- Umschalter -------------------------------------------------------

TOGGLE_OPTIONS = [("toggle.upcoming", "Kommende"), ("toggle.past", "Vergangene")]
TOGGLE_STATES = [("Kommende gewählt", 0, "normal"), ("Vergangene gewählt", 1, "normal"), ("Fokus", 0, "Fokus"),
                 ("deaktiviert", 0, "deaktiviert")]


def toggle_chip_width(label):
    return Pen().text(0, 0, label, BUTTON_STYLE, "text.primary")[0] * LABEL_RENDER_FACTOR + 2 * T.px("space.5")


def draw_toggle_group(selected, state):
    """Umschalter aus Pillen nebeneinander; die gewählte trägt Fläche, Rahmen und Schriftgewicht wie der aktive
    Navigationspunkt, nie nur Farbe."""
    def draw(pen, x, y):
        gap, disabled = T.px("space.2"), state == "deaktiviert"
        left = x
        for i, (_, label) in enumerate(TOGGLE_OPTIONS):
            w, on = toggle_chip_width(label), i == selected
            if disabled:
                fill, stroke, color, width = "bg.muted", "border.default", "text.muted", 2 if on else 1
            elif on:
                fill, stroke, color, width = "bg.brand-subtle", "border.nav-active", "text.primary", 2
            else:
                fill, stroke, color, width = "bg.surface", "border.control", "text.secondary", 1
            pen.rect(left, y, w, CONTROL, fill=T.color(fill), stroke=T.color(stroke), radius=CONTROL / 2,
                     stroke_width=width)
            pen.centered(left, y, w, CONTROL, label, BUTTON_STYLE, color)
            if state == "Fokus" and on:
                ring = FOCUS_GAP + FOCUS_RING_WIDTH / 2
                pen.rect(left - ring, y - ring, w + 2 * ring, CONTROL + 2 * ring, stroke=T.color("focus.ring"),
                         radius=CONTROL / 2 + ring, stroke_width=FOCUS_RING_WIDTH)
            left += w + gap
        return left - gap - x, CONTROL
    return draw


def toggle_section(bp):
    specimens = [Specimen(name, draw_toggle_group(selected, state)) for name, selected, state in TOGGLE_STATES]
    notes = [
        "Neue Komponente aus Task 242 (Story 239), hier festgelegt, nicht im Ticket 105; Form überarbeitet auf Wunsch"
        " des PO in Task 265. Wechselt zwischen zwei bis drei Ansichten derselben Daten, etwa kommende und"
        " vergangene Termine. Beschriftungen toggle.upcoming „Kommende“ und toggle.past „Vergangene“.",
        "Aufbau: Pillen nebeneinander (Abstand {space.2}), je so breit wie ihre Beschriftung plus {space.5} seitlich,"
        " Höhe {size.control}, Ecken halbe Höhe, Schrift {typography.style.nav}. Sie brechen nie um und sind auch"
        " bei 320 px nebeneinander schmal genug (zusammen etwa 250 px); es gibt keine Vollbreite.",
        "Gewählt: Fläche {bg.brand-subtle}, Rahmen {border.nav-active} 2 px, Text {text.primary}, extrabold"
        " ({typography.weight.extrabold}); dieselbe Markierung wie der aktive Navigationspunkt (K-012 Regel 11), sie"
        " trägt die Auswahl über Fläche, Rahmenstärke und Gewicht, nicht nur über die Farbe (Regel 2).",
        "Nicht gewählt: Fläche {bg.surface}, Rahmen {border.control} 1 px, Text {text.secondary}.",
        "Semantik: Gruppe mit role=radiogroup und aria-label (zum Beispiel toggle.label „Anzeige“), Pillen als"
        " Radiobuttons (aria-checked). Pfeiltasten wählen die Nachbarpille und wenden sie an (ein Tabstopp je"
        " Gruppe); Fokusrahmen {focus.ring} 2 px im Abstand 2 px um die fokussierte Pille.",
        "deaktiviert: Fläche {bg.muted}, Rahmen {border.default}, Text {text.muted}; die gewählte Pille"
        " behält den 2-px-Rahmen. Nicht fokussierbar.",
        "Zielgröße {size.control} hoch (K-012 Regel 6). Für höchstens drei kurze Beschriftungen gedacht; passen sie"
        " nicht nebeneinander in die Breite, ist das Auswahlfeld die Lösung.",
    ]
    return Section("Umschalter", specimens, notes)


# --- Eingabefelder ----------------------------------------------------

FIELD_STATES = ["normal", "mit Hinweistext", "Fokus", "deaktiviert", "Fehler"]
FIELD_KINDS = [
    dict(kind="text", name="Textfeld", label="Name", value="Vor- und Nachname",
         hint="Wird in der Teamliste angezeigt.", error="Bitte einen Namen eingeben."),
    dict(kind="textarea", name="Textbereich", label="Notiz", value="Notiz hinzufügen",
         hint="Höchstens 500 Zeichen.", error="Die Notiz ist zu lang."),
    dict(kind="checkbox", name="Checkbox", label="Erinnerung per E-Mail", value=None,
         hint="Einen Tag vor dem Termin.", error="Bitte bestätigen."),
    dict(kind="radio", name="Radiogruppe", label="Rückmeldung", value=("Zusagen", "Absagen"),
         hint="Gilt für diesen Termin.", error="Bitte eine Antwort wählen."),
    dict(kind="select", name="Auswahl", label="Gruppe", value="Bitte wählen",
         hint="Bestimmt, wer den Termin sieht.", error="Bitte eine Gruppe wählen."),
]
CONTROL_HEIGHT = CONTROL
TEXTAREA_HEIGHT = T.px("space.20") + T.px("space.2") * 2
CHOICE_SIZE = 24
FIELD_WIDTH = T.px("size.text-max") // 2


def field_width(bp):
    return min(bp["width"] - 2 * T.px(bp["side"]), FIELD_WIDTH)


def draw_control_box(pen, x, y, w, h, state):
    """Rahmen eines Eingabefelds nach Zustand; Fokus und Fehler nach K-012 Regeln 3 und 4."""
    disabled = state == "deaktiviert"
    error = state == "Fehler"
    pen.rect(x, y, w, h, fill=T.color("bg.muted" if disabled else "bg.surface"),
             stroke=T.color("border.default" if disabled else "border.danger" if error else "border.control"),
             radius=T.px("radius.lg"), stroke_width=2 if error else 1)
    if state == "Fokus":
        ring = FOCUS_GAP + FOCUS_RING_WIDTH / 2
        pen.rect(x - ring, y - ring, w + 2 * ring, h + 2 * ring, stroke=T.color("focus.ring"),
                 radius=T.px("radius.lg") + ring, stroke_width=FOCUS_RING_WIDTH)


def draw_choice(pen, x, y, round_, selected, state):
    color = "border.default" if state == "deaktiviert" else "border.danger" if state == "Fehler" else "border.control"
    width = 2 if state == "Fehler" else 1
    if round_:
        pen.ellipse(x, y, CHOICE_SIZE, CHOICE_SIZE, fill=T.color("bg.surface"), stroke=T.color(color),
                    stroke_width=width)
        if selected:
            dot = T.px("space.3")
            pen.ellipse(x + (CHOICE_SIZE - dot) / 2, y + (CHOICE_SIZE - dot) / 2, dot, dot,
                        fill=T.color("brand.primary"), stroke=T.color("brand.primary"))
    else:
        pen.rect(x, y, CHOICE_SIZE, CHOICE_SIZE, fill=T.color("bg.surface"), stroke=T.color(color),
                 radius=T.px("radius.md") / 2, stroke_width=width)
    if state == "Fokus":
        ring = FOCUS_GAP + FOCUS_RING_WIDTH / 2
        if round_:
            pen.ellipse(x - ring, y - ring, CHOICE_SIZE + 2 * ring, CHOICE_SIZE + 2 * ring,
                        stroke=T.color("focus.ring"), stroke_width=FOCUS_RING_WIDTH)
        else:
            pen.rect(x - ring, y - ring, CHOICE_SIZE + 2 * ring, CHOICE_SIZE + 2 * ring,
                     stroke=T.color("focus.ring"), radius=T.px("radius.md") / 2 + ring,
                     stroke_width=FOCUS_RING_WIDTH)


def draw_message(pen, x, y, width, spec, state):
    """Hinweis- oder Fehlertext unter dem Feld; gibt die Höhe zurück (0 ohne Text)."""
    if state == "mit Hinweistext":
        return pen.text(x, y, spec["hint"], "body-s-regular", "text.secondary", width=width)[1]
    if state == "Fehler":
        pen.icon("circle-x", x, y + (BODY_S_LINE - ICON_SM) / 2, ICON_SM, "text.danger")
        return pen.text(x + ICON_SM + T.px("space.2"), y, spec["error"], "body-s-regular", "text.danger",
                        width=width - ICON_SM - T.px("space.2"))[1]
    return 0


def draw_field(spec, state, width):
    gap = T.px("space.1")
    value_color = "text.muted"

    def draw(pen, x, y):
        disabled = state == "deaktiviert"
        label_color = "text.muted" if disabled else "text.primary"
        cy = y
        if spec["kind"] in ("text", "textarea", "select"):
            cy += pen.text(x, cy, spec["label"], "body-s-semibold", label_color)[1] + gap
            h = TEXTAREA_HEIGHT if spec["kind"] == "textarea" else CONTROL_HEIGHT
            draw_control_box(pen, x, cy, width, h, state)
            pen.text(x + T.px("space.3"), cy + (T.px("space.2") if spec["kind"] == "textarea" else
                                                (h - 24) / 2), spec["value"], "body-m-regular", value_color)
            if spec["kind"] == "select":
                pen.chevron(x + width - T.px("space.5"), cy + h / 2, 5, T.color("text.secondary" if not disabled
                                                                                 else "text.muted"))
            cy += h
        elif spec["kind"] == "checkbox":
            draw_choice(pen, x, cy, False, False, state)
            pen.text(x + CHOICE_SIZE + T.px("space.2"), cy, spec["label"], "body-m-regular", label_color)
            cy += CHOICE_SIZE
        else:
            cy += pen.text(x, cy, spec["label"], "body-s-semibold", label_color)[1] + gap
            for i, option in enumerate(spec["value"]):
                draw_choice(pen, x, cy, True, i == 0, state)
                pen.text(x + CHOICE_SIZE + T.px("space.2"), cy, option, "body-m-regular", label_color)
                cy += CHOICE_SIZE + T.px("space.2")
            cy -= T.px("space.2")
        message_h = draw_message(pen, x, cy + gap, width, spec, state)
        if message_h:
            cy += gap + message_h
        return width, cy - y
    return draw


def field_section(bp):
    width = field_width(bp)
    specimens = [Specimen("%s · %s" % (k["name"], s), draw_field(k, s, width))
                 for k in FIELD_KINDS for s in FIELD_STATES]
    notes = [
        "Feldbreite die Hälfte von {size.text-max} (288 px), auf Mobil die volle Spaltenbreite."
        " Kein Breitentoken vorhanden.",
        "Feld: Fläche {bg.surface}, Rahmen {border.control}, Ecken {radius.lg}, Höhe %d px ({size.control})."
        " Beschriftung oben ({typography.style.body-s-semibold}, {text.primary}), Abstand {space.1};"
        " Platzhalter {typography.style.body-m-regular} in {text.muted}." % CONTROL,
        "Textfeld field.text.label „Name“, Textbereich field.textarea.label „Notiz“ (Höhe 96 px), Auswahl"
        " field.select.label „Gruppe“ mit Pfeil {text.secondary}.",
        "Checkbox und Radio: 24 × 24 px, Fläche {bg.surface}, Rahmen {border.control}; gewählt: Punkt"
        " {brand.primary}. Die Zeile ist inklusive Beschriftung klickbar.",
        "Hinweistext field.*.hint: {typography.style.body-s-regular}, {text.secondary}, Abstand {space.1}.",
        "Fokus: 2 px Rahmen {focus.ring} im Abstand 2 px (K-012 Regel 4), Rahmen {border.control} bleibt.",
        "deaktiviert: Rahmen {border.default}, Beschriftung {text.muted}; nicht fokussierbar.",
        "Fehler: Rahmen {border.danger} 2 px, darunter Symbol circle-x ({size.icon-sm}, 16 px) und"
        " Fehlermeldung field.*.error in {text.danger}; Farbe nie allein (K-012 Regel 2).",
        "Hinweistext und Fehlermeldung hängen per aria-describedby am Feld. Schalter und Auswahlkacheln"
        " sind nicht Teil dieses Wireframes.",
    ]
    return Section("Eingabefelder", specimens, notes)


# --- Textbereich mit Zähler ---------------------------------------------

COUNTER_STYLE = "body-s-regular"
COUNTER_WARN_SHARE = 0.9  # ab diesem Anteil des Limits warnt der Zähler
COUNTER_LIMIT = 2000
COUNTER_STATES = [
    ("normal (leer)", dict(state="normal", value=None, count=0)),
    ("Fokus, mit Text", dict(state="Fokus", value="Hallo zusammen, ich bringe Kuchen mit.", count=37)),
    ("Fokus, fast voll", dict(state="Fokus", value="… und noch ein langer Absatz.", count=1874)),
    ("Fehler, zu lang", dict(state="Fehler", value="… und noch ein langer Absatz.", count=2037,
                              error="Die Nachricht darf höchstens 2000 Zeichen lang sein.")),
    ("Fehler, leer", dict(state="Fehler", value=None, count=0, error="Bitte eine Nachricht eingeben.")),
    ("deaktiviert", dict(state="deaktiviert", value=None, count=0)),
]


def counter_color(count, limit, state):
    if state == "deaktiviert":
        return "text.muted"
    if count > limit:
        return "text.danger"
    return "text.warning" if count >= limit * COUNTER_WARN_SHARE else "text.secondary"


def draw_counter_field(label, placeholder, limit, spec, width):
    """Textbereich (Höhe wie der Textbereich oben) mit Zähler „n / Limit“ rechts unter dem Feld.

    spec: state (normal, Fokus, deaktiviert, Fehler), value (Text oder None), count, error (optional).
    Der Zähler steht in der Zeile der Fehlermeldung, damit beide eine Zeile teilen.
    """
    gap = T.px("space.1")

    def draw(pen, x, y):
        state = spec["state"]
        disabled = state == "deaktiviert"
        cy = y + pen.text(x, y, label, "body-s-semibold", "text.muted" if disabled else "text.primary")[1] + gap
        draw_control_box(pen, x, cy, width, TEXTAREA_HEIGHT, state)
        shown = spec["value"] or placeholder
        pen.text(x + T.px("space.3"), cy + T.px("space.2"), shown, "body-m-regular",
                 "text.primary" if spec["value"] else "text.muted", width=width - 2 * T.px("space.3"))
        cy += TEXTAREA_HEIGHT + gap
        counter = "%d / %d" % (spec["count"], limit)
        cw, ch = Pen().text(0, 0, counter, COUNTER_STYLE, "text.primary")
        pen.text(x + width - cw, cy, counter, COUNTER_STYLE, counter_color(spec["count"], limit, state))
        room = width - cw - T.px("space.3")
        message_h = draw_message(pen, x, cy, room, dict(hint=None, error=spec.get("error")), state)
        return width, cy + max(ch, message_h) - y
    return draw


def counter_field_section(bp):
    width = field_width(bp)
    specimens = [Specimen("Textbereich mit Zähler · %s" % name,
                          draw_counter_field("Nachricht", "Nachricht schreiben …", COUNTER_LIMIT, spec, width))
                 for name, spec in COUNTER_STATES]
    notes = [
        "Neue Komponente aus Task 425 (Story 73), hier festgelegt. Textbereich wie oben mit Zähler „n / Limit“"
        " rechtsbündig unter dem Feld ({typography.style.body-s-regular}). Gebraucht, wo ein Text ein hartes"
        " Zeichenlimit hat und Eingaben lang werden: Nachricht (2000), Meldebegründung (500) und die Beschreibung"
        " des Termins in S14, die bisher nur den Hinweis „Höchstens 2000 Zeichen.“ trägt.",
        "Aufbau: Beschriftung ({typography.style.body-s-semibold}), Feld (Höhe 96 px, Rahmen {border.control},"
        " Ecken {radius.lg}), darunter in einer Zeile links Hinweis oder Fehlermeldung wie bei den Eingabefeldern und"
        " rechts der Zähler, Abstand {space.1}. Die Zeile hat auch ohne Meldung die Höhe des Zählers; eine lange"
        " Meldung bricht links um und macht sie höher.",
        "Zählerfarbe: {text.secondary}; ab 90 Prozent des Limits {text.warning}; über dem Limit {text.danger}. Der"
        " Zählerstand ist immer als Zahl lesbar, die Farbe trägt nie allein (K-012 Regel 2). Über dem Limit tritt"
        " zusätzlich die Fehlermeldung mit Symbol circle-x ({size.icon-sm}) und der Rahmen {border.danger} 2 px hinzu.",
        "Das Feld begrenzt die Eingabe nicht hart (kein maxlength): Eingefügter Text wird nicht stumm gekürzt, der"
        " Zähler zeigt das Übermaß, die Prüfung beim Absenden sperrt es. Gezählt werden Zeichen wie beim Server"
        " (Unicode-Zeichen, keine Bytes).",
        "Zugänglichkeit: Zähler und Meldung hängen per aria-describedby am Feld; der Zähler ist keine Live-Region"
        " (sonst liest die Hilfstechnik jeden Anschlag vor). Nur wenn das Limit überschritten wird oder 90 Prozent"
        " erreicht sind, kündigt eine unsichtbare Live-Region (aria-live=polite) „Noch n Zeichen“ bzw. „n Zeichen zu"
        " viel“ an.",
        "Zustände wie bei den Eingabefeldern: Fokus ({focus.ring} 2 px im Abstand 2 px), deaktiviert"
        " ({bg.muted}, {text.muted}), Fehler. Fehler „leer“ (Pflichtfeld) erscheint erst beim Absenden.",
    ]
    return Section("Textbereich mit Zähler", specimens, notes)


# --- Nachrichtenblase ---------------------------------------------------

BUBBLE_MAX = T.px("size.text-max")
BUBBLE_MENU = dict(BUTTON_VARIANTS[1], key="message.more", sample="Weitere Aktionen", icon="ellipsis",
                   icon_only=True)
BUBBLE_SYSTEM_STYLE = "body-s-regular"
BUBBLE_TIME_STYLE = "caption"
OWN_NAME = ("message.own", "Du")
UNKNOWN_NAME = ("message.unknown", "Unbekannt")
DELETED_TEXT = ("message.deleted", "Nachricht gelöscht")
REPORTED_TEXT = ("message.reported", "Von dir gemeldet")
SYSTEM_ICONS = dict(moved="clock", place="map-pin", cancelled="ban", reinstated="refresh-cw")
BUBBLE_SAMPLES = [
    ("fremd", dict(kind="other", name="Emma Brandt", time="09:15",
                   text="Ich bringe Kuchen mit.\nKann jemand die Getränke übernehmen?")),
    ("eigen", dict(kind="own", time="09:18", text="Getränke übernehme ich.")),
    ("fremd, ohne Anzeigename", dict(kind="other", name=None, time="09:21", text="Bin etwas später da.")),
    ("fremd, gemeldet", dict(kind="other", name="Jonas Keller", time="09:30", text="Das ist doch Quatsch.",
                              reported=True)),
    ("gelöscht", dict(kind="deleted")),
    ("System: Termin verschoben", dict(kind="system", icon="clock", time="Fr 11. Dez, 18:42",
                                       text="Termin verschoben: Mo, 14. Dez, 19:00 → Di, 15. Dez, 19:30 Uhr"
                                            " (Europe/Berlin)")),
    ("System: Ort geändert", dict(kind="system", icon="map-pin", time="Fr 11. Dez, 18:44",
                                  text="Ort geändert: Gemeindehaus St. Markus → Pfarrsaal")),
    ("System: Termin entfällt", dict(kind="system", icon="ban", time="Sa 12. Dez, 08:05", text="Termin entfällt")),
    ("System: findet wieder statt", dict(kind="system", icon="refresh-cw", time="Sa 12. Dez, 10:20",
                                         text="Termin findet wieder statt")),
]


def bubble_width(width):
    """Breite der Blase: Spalte ohne Platz für den Menü-Button, höchstens so breit wie Fließtext."""
    return min(width - CONTROL - T.px("space.2"), BUBBLE_MAX)


def draw_bubble_head(pen, x, y, width, name, time):
    """Name (fett) und Zeit; die Zeit steht daneben, wenn sie passt, sonst darunter."""
    nw, nh = pen.text(x, y, name, "body-s-semibold", "text.primary", width=width)
    tw, th = Pen().text(0, 0, time, "body-s-regular", "text.secondary")
    nw *= LABEL_RENDER_FACTOR  # fetter Text wird breiter gesetzt, als gemessen
    if nw + T.px("space.2") + tw <= width:
        pen.text(x + nw + T.px("space.2"), y, time, "body-s-regular", "text.secondary")
        return nh
    return nh + pen.text(x, y + nh, time, "body-s-regular", "text.secondary")[1]


def draw_bubble(pen, x, y, width, msg, menu=True):
    """Nutzernachricht: Blase mit Kopf und Text, daneben der Button „Weitere Aktionen“, bei Meldung der Hinweis.

    Eigene Nachrichten stehen rechts, Fläche {bg.brand-subtle}, Name „Du“; fremde links. Gibt Höhe und die Ecke
    unter dem Button zurück (für ein Menü).
    """
    own = msg["kind"] == "own"
    bw = bubble_width(width)
    pad, gap = T.px("space.3"), T.px("space.2")
    inner = bw - 2 * pad
    name = OWN_NAME[1] if own else (msg.get("name") or UNKNOWN_NAME[1])

    def content(pen_, left, top):
        h = draw_bubble_head(pen_, left, top, inner, name, msg["time"]) + T.px("space.1")
        return h + pen_.text(left, top + h, msg["text"], "body-m-regular", "text.primary", width=inner)[1]

    x_bubble = x + width - bw if own else x
    h = 2 * pad + content(Pen(), 0, 0)
    pen.rect(x_bubble, y, bw, h, fill=T.color("bg.brand-subtle" if own else "bg.surface"),
             stroke=T.color("border.brand" if own else "border.default"), radius=T.px("radius.xl"))
    content(pen, x_bubble + pad, y + pad)
    anchor = None
    if menu:
        mx = x_bubble - gap - CONTROL if own else x_bubble + bw + gap
        draw_button(BUBBLE_MENU, "normal")(pen, mx, y)
        anchor = (mx, y + CONTROL + T.px("space.1"), own)
    if msg.get("reported"):
        pen.icon("info", x_bubble, y + h + T.px("space.1") + (BODY_S_LINE - ICON_SM) / 2, ICON_SM, "text.secondary")
        h += T.px("space.1") + pen.text(x_bubble + ICON_SM + T.px("space.2"), y + h + T.px("space.1"),
                                          REPORTED_TEXT[1], "body-s-regular", "text.secondary")[1]
    return h, anchor


def draw_deleted(pen, x, y, width):
    """Platzhalter für eine gelöschte Nachricht: gedämpft, ohne Name, Zeit und Menü, links."""
    pad, gap = T.px("space.3"), T.px("space.2")
    tw, th = Pen().text(0, 0, DELETED_TEXT[1], "body-s-regular", "text.muted")
    h = max(th, ICON_SM) + 2 * T.px("space.2")
    pen.rect(x, y, min(width, pad * 2 + ICON_SM + gap + tw), h, fill=T.color("bg.muted"),
             stroke=T.color("border.default"), radius=T.px("radius.xl"))
    pen.icon("trash-2", x + pad, y + (h - ICON_SM) / 2, ICON_SM, "text.muted")
    pen.text(x + pad + ICON_SM + gap, y + (h - th) / 2, DELETED_TEXT[1], "body-s-regular", "text.muted")
    return h


def draw_system_message(pen, x, y, width, msg):
    """Systemnachricht: zentrierte, dezente Zeile mit Symbol, Zeit darunter; kein Name, kein Menü."""
    gap = T.px("space.2")
    text_w = width - 2 * (ICON_SM + gap)
    lines, _, _ = measure_text(msg["text"], T.type_style(BUBBLE_SYSTEM_STYLE)["size"],
                               T.type_style(BUBBLE_SYSTEM_STYLE)["line"], text_w)
    line_h = T.type_style(BUBBLE_SYSTEM_STYLE)["line"]
    widest = max(Pen().text(0, 0, l, BUBBLE_SYSTEM_STYLE, "text.secondary")[0] for l in lines)
    left = x + (width - widest - ICON_SM - gap) / 2
    pen.icon(msg["icon"], left, y + (line_h - ICON_SM) / 2, ICON_SM, "text.muted")
    for n, line in enumerate(lines):
        pen.centered(left + ICON_SM + gap, y + n * line_h, widest, line_h, line, BUBBLE_SYSTEM_STYLE, "text.secondary")
    top = y + len(lines) * line_h
    time_h = T.type_style(BUBBLE_TIME_STYLE)["line"]
    pen.centered(x, top, width, time_h, msg["time"], BUBBLE_TIME_STYLE, "text.muted")
    return top + time_h - y


def draw_chat_message(pen, x, y, width, msg, menu=True):
    """Eine Nachricht je nach Art; gibt (Höhe, Menü-Anker oder None) zurück."""
    if msg["kind"] == "system":
        return draw_system_message(pen, x, y, width, msg), None
    if msg["kind"] == "deleted":
        return draw_deleted(pen, x, y, width), None
    return draw_bubble(pen, x, y, width, msg, menu)


def bubble_section(bp):
    width = content_width(bp)
    specimens = [Specimen("Nachrichtenblase · %s" % name, lambda pen, x, y, m=msg: (
        width, draw_chat_message(pen, x, y, width, m)[0])) for name, msg in BUBBLE_SAMPLES]
    notes = [
        "Neue Komponente aus Task 425 (Story 73), hier festgelegt. Eine Nachricht im Verlauf eines Termins in vier"
        " Arten: fremd, eigen, gelöscht und System. Sie ist für Story 73 (Nutzernachrichten), 74 (Systemnachrichten),"
        " 419 (Löschen) und 420 (Melden) gemeinsam nötig und gebündelt, damit alle Arten dieselbe Zeile, dieselben"
        " Abstände und dieselbe Bedienung haben.",
        "Fremd: Blase links ({bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Innenabstand {space.3}),"
        " Kopf aus Name ({typography.style.body-s-semibold}, {text.primary}) und Zeit ({typography.style.body-s-regular},"
        " {text.secondary}) in einer Zeile, sonst die Zeit darunter; Text {typography.style.body-m-regular},"
        " Zeilenumbrüche bleiben, Abstand {space.1}. Ohne Anzeigename steht message.unknown „Unbekannt“.",
        "Eigen: Blase rechts ({bg.brand-subtle}, Rahmen {border.brand}), Name message.own „Du“. Der Unterschied"
        " liegt in Ausrichtung und Beschriftung, nicht nur in der Farbe (K-012 Regel 2).",
        "Breite der Blase: Spalte minus Button ({size.control}) minus {space.2}, höchstens {size.text-max}. Daneben,"
        " außen, der Icon-Button message.more „Weitere Aktionen“ mit ellipsis (aria-label, aria-haspopup=menu): rechts"
        " von fremden, links von eigenen Blasen, oben bündig. Der Inhalt des Menüs gehört zum Bildschirm, nicht zur"
        " Komponente.",
        "Gemeldet: unter der Blase message.reported „Von dir gemeldet“ mit info ({size.icon-sm}, {text.secondary},"
        " {typography.style.body-s-regular}). Der Hinweis ist Text und hängt als aria-describedby an der Blase.",
        "Gelöscht: Platzhalter message.deleted „Nachricht gelöscht“ mit trash-2 ({text.muted}), Fläche {bg.muted},"
        " Rahmen {border.default}, {typography.style.body-s-regular}; ohne Name, Zeit und Menü, immer links, so breit"
        " wie sein Text. Er bleibt an der Stelle der Nachricht.",
        "System: zentrierte Zeile ohne Fläche und Rahmen: Symbol ({size.icon-sm}, {text.muted}) und Text"
        " ({typography.style.body-s-regular}, {text.secondary}), darunter die Zeit ({typography.style.caption},"
        " {text.muted}); ohne Name und ohne Menü. Symbole: clock (verschoben), map-pin (Ort), ban (entfällt),"
        " refresh-cw (findet wieder statt). Sie ist als Teil der Liste lesbar; Hilfstechnik hört den Text wie bei"
        " jeder Zeile, role=status ist nicht gesetzt (der Verlauf wird nicht automatisch nachgeladen).",
        "Semantik: Die Liste ist eine Liste (ul, li je Nachricht); Zeit steht im time-Element mit datetime. Die"
        " Zeitangabe zeigt die Zeit der Person (S16), bei Systemnachrichten zu Terminzeiten die Zeitzone des Termins.",
    ]
    return Section("Nachrichtenblase", specimens, notes)


# --- Dialog -----------------------------------------------------------

DIALOG_TITLE = ("dialog.title", "Termin entfallen lassen?")
DIALOG_BUTTONS = [dict(BUTTON_VARIANTS[1], key="dialog.cancel", sample="Abbrechen"),
                  dict(BUTTON_VARIANTS[2], key="dialog.confirm", sample="Entfallen lassen")]
DIALOG_TEXT = ("dialog.text", "Alle Eingeladenen erhalten eine Nachricht. Das lässt sich nicht rückgängig machen.")


def draw_dialog(width):
    def draw(pen, x, y):
        pad = T.px("space.6")
        close_size = CONTROL
        assert close_size >= MIN_TARGET
        inner = width - 2 * pad
        title_w = inner - close_size - T.px("space.2")
        _, title_h = Pen().text(0, 0, DIALOG_TITLE[1], "heading-h2", "text.primary", width=title_w)
        _, text_h = Pen().text(0, 0, DIALOG_TEXT[1], "body-m-regular", "text.secondary", width=inner)
        button_h = button_size("X")[1]
        head_h = max(title_h, close_size)
        h = 2 * pad + head_h + T.px("space.3") + text_h + T.px("space.6") + button_h
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        pen.text(x + pad, y + pad, DIALOG_TITLE[1], "heading-h2", "text.primary", width=title_w)
        bx, by = x + width - pad - close_size, y + pad
        pen.rect(bx, by, close_size, close_size, stroke=T.color("border.control"), radius=close_size / 2)
        draw_close_icon(pen, bx, by, close_size, "text.secondary")
        ty = y + pad + head_h + T.px("space.3")
        pen.text(x + pad, ty, DIALOG_TEXT[1], "body-m-regular", "text.secondary", width=inner)
        right = x + width - pad
        for variant in reversed(DIALOG_BUTTONS):
            bw, _ = button_size(variant["sample"])
            right -= bw
            draw_button(variant, "normal")(pen, right, ty + text_h + T.px("space.6"))
            right -= T.px("space.2")
        return width, h
    return draw


def dialog_section(bp):
    full = bp["name"] == "Mobil"
    width = bp["width"] if full else content_width(bp)
    specimens = [Specimen("offen" + (" · volle Breite" if full else ""), draw_dialog(width))]
    notes = [
        ("Mobil: volle Breite des Rahmens, ohne seitlichen Rand." if full else
         "Breite höchstens {size.text-max}, in der Mitte der Seite (hier links gezeichnet)."),
        "Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.6},"
        " Schatten {shadow.lg} (im Wireframe nicht gezeichnet).",
        "Titel dialog.title „Termin entfallen lassen?“: {typography.style.heading-h2}, {text.primary}; Inhalt dialog.text:"
        " {typography.style.body-m-regular}, {text.secondary}, Abstand {space.3}.",
        "Schließen-Button dialog.close „Schließen“: %d × %d px ({size.control}), rund, Rahmen {border.control}, Symbol"
        " x {text.secondary} ({size.icon-lg}); Escape schließt ebenfalls." % (CONTROL, CONTROL),
        "Aktionen rechtsbündig, Abstand {space.2}: Button sekundär dialog.cancel „Abbrechen“ und Button Gefahr"
        " dialog.confirm „Entfallen lassen“.",
        "Fokus beim Öffnen auf das erste Bedienelement, innerhalb des Dialogs gefangen, danach zurück zum"
        " Auslöser; Fokusrahmen {focus.ring}. Die Seite dahinter ist inaktiv (inert).",
        "Die Seite dahinter ist mit {overlay.scrim} abgedunkelt (nicht gezeichnet).",
    ]
    return Section("Dialog", specimens, notes, full_width=full)


def draw_overlay(pen, x, y, width, title, body, buttons, sheet=False, busy=False, stacked=False):
    """Dialog oder (sheet) Bottom Sheet mit Titel, Schließen-Knopf, Inhalt und rechtsbündigen Aktionen.

    body(pen, x, y, breite) zeichnet den Inhalt und gibt die Höhe zurück; buttons sind (Variante, Zustand).
    busy: Speichern läuft, der Schließen-Knopf ist deaktiviert.
    stacked: die Aktionen stehen untereinander in voller Breite, die Haupt-Aktion oben (die letzte in buttons).
    Gibt (Breite, Höhe) zurück.
    """
    pad = T.px("space.6")
    close_size = CONTROL
    handle_h = T.px("space.1") if sheet else 0
    inner = width - 2 * pad
    title_w = inner - close_size - T.px("space.2")
    _, title_h = Pen().text(0, 0, title, "heading-h2", "text.primary", width=title_w)
    head_h = max(title_h, close_size)
    body_dy = pad + head_h + T.px("space.3")
    body_h = body(Pen(), 0, 0, inner)
    if stacked:
        actions = [(dict(variant, width=inner), state) for variant, state in reversed(buttons)]
        button_h = sum(draw_button(v, st)(Pen(), 0, 0)[1] for v, st in actions) + (len(actions) - 1) * T.px("space.2")
    else:
        button_h = button_size("X")[1]
    h = body_dy + body_h + T.px("space.6") + button_h + pad
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.2xl"))
    if sheet:
        grip_w = T.px("space.10")
        pen.rect(x + (width - grip_w) / 2, y + T.px("space.2"), grip_w, handle_h, fill=T.color("border.control"),
                 stroke=T.color("border.control"), radius=T.px("radius.full"))
    pen.text(x + pad, y + pad, title, "heading-h2", "text.primary", width=title_w)
    bx, by = x + width - pad - close_size, y + pad
    pen.rect(bx, by, close_size, close_size, fill=T.color("bg.muted") if busy else "transparent",
             stroke=T.color("border.default" if busy else "border.control"), radius=close_size / 2)
    draw_close_icon(pen, bx, by, close_size, "text.muted" if busy else "text.secondary")
    body(pen, x + pad, y + body_dy, inner)
    actions_top = y + body_dy + body_h + T.px("space.6")
    if stacked:
        for variant, state in actions:
            _, bh = draw_button(variant, state)(pen, x + pad, actions_top)
            actions_top += bh + T.px("space.2")
        return width, h
    right = x + width - pad
    for variant, state in reversed(buttons):
        bw = draw_button(variant, state)(Pen(), 0, 0)[0]
        right -= bw
        draw_button(variant, state)(pen, right, actions_top)
        right -= T.px("space.2")
    return width, h


def sheet_section(bp):
    full = bp["name"] == "Mobil"
    width = bp["width"] if full else content_width(bp)
    sheet_buttons = [(dict(BUTTON_VARIANTS[1], key="sheet.cancel", sample="Abbrechen"), "normal"),
                     (dict(BUTTON_VARIANTS[0], key="sheet.confirm", sample="Speichern", icon="check"), "normal")]

    def body(pen, x, y, w):
        return pen.text(x, y, "Das Sheet fasst eine kurze Aufgabe zusammen, etwa ein Formular.", "body-m-regular",
                        "text.secondary", width=w)[1]

    def draw(pen, x, y):
        return draw_overlay(pen, x, y, width, "Titel des Sheets", body, sheet_buttons, sheet=True)
    specimens = [Specimen("Bottom Sheet" + (" · Mobil, volle Breite" if full else " · nur Mobil, hier zur Ansicht"),
                          draw)]
    notes = [
        "Nur auf Mobil. Ab Tablet ({breakpoint.tablet}) steht stattdessen der Dialog. Das Sheet sitzt am unteren"
        " Rand der Seite, volle Breite, Innenabstand {space.6}, Fläche {bg.surface}, Rahmen {border.default},"
        " Ecken {radius.2xl}; unten bündig mit dem Seitenrand (im Wireframe sind alle Ecken gerundet).",
        "Griff oben: 40 × 4 px ({space.10} breit), Fläche {border.control}, Rundung {radius.full}. Wischen nach"
        " unten schließt; der Griff ist nicht bedienbar, das Schließen bleibt über den Schließen-Knopf"
        " dialog.close und Escape erreichbar.",
        "Titel {typography.style.heading-h2}, Inhalt {typography.style.body-m-regular}, Aktionen rechtsbündig,"
        " Abstand {space.2}. Sonst Verhalten wie Dialog: Fokus gefangen, Seite dahinter inaktiv, Fokus beim"
        " Öffnen auf das erste Bedienelement (bei Formularen das Feld).",
        "Während eine Aktion läuft (Zustand busy): Haupt-Button laden, übrige Bedienelemente und der"
        " Schließen-Knopf deaktiviert; Escape und Wischen wirken nicht.",
        "Die Seite dahinter ist mit {overlay.scrim} abgedunkelt (nicht gezeichnet).",
    ]
    return Section("Bottom Sheet", specimens, notes, full_width=full)


def sheet_stacked_section(bp):
    full = bp["name"] == "Mobil"
    width = bp["width"] if full else content_width(bp)
    confirm = dict(BUTTON_VARIANTS[2], key="sheet.confirm-delete", sample="Team und 3 Unter-Teams löschen")
    cancel = dict(BUTTON_VARIANTS[1], key="sheet.cancel", sample="Abbrechen")

    def sheet(buttons):
        def body(pen, x, y, w):
            return pen.text(x, y, "Die Beschriftung der Haupt-Aktion nennt das Ergebnis und wird dadurch lang.",
                            "body-m-regular", "text.secondary", width=w)[1]

        def draw(pen, x, y):
            return draw_overlay(pen, x, y, width, "Titel des Sheets", body, buttons, sheet=True, stacked=True)
        return draw
    where = " · Mobil, volle Breite" if full else " · nur Mobil, hier zur Ansicht"
    specimens = [Specimen("Gestapelte Aktionen, Text bricht um" + where,
                          sheet([(cancel, "normal"), (confirm, "normal")])),
                 Specimen("Gestapelte Aktionen · laden" + where,
                          sheet([(cancel, "deaktiviert"), (confirm, "laden")]))]
    notes = [
        "Variante des Bottom Sheets für Aktionen, deren Beschriftung das Ergebnis nennt (zum Beispiel „Team und"
        " 3 Unter-Teams löschen“, 325 px) und deshalb nicht neben „Abbrechen“ in die Sheet-Breite (Mobil:"
        " 272 px) passt. Nur auf Mobil; ab Tablet bleibt es beim Dialog mit Aktionen nebeneinander.",
        "Aktionen untereinander in voller Breite, Abstand {space.2}; die Haupt-Aktion steht oben, „Abbrechen“"
        " darunter. Die Reihenfolge im Fokus folgt der Anordnung: erst Haupt-Aktion, dann Abbrechen.",
        "Button mit fester Breite: Text zentriert und umbrochen, Höhe = Zeilen × {typography.style.body-m-semibold}"
        " + 2 × {space.2}, sonst Farben und Zustände wie Button; kein Symbol (der Text trägt die Bedeutung).",
        "laden: Haupt-Aktion zeigt button.loading „Lädt …“ (aria-busy), „Abbrechen“ und der Schließen-Knopf sind"
        " deaktiviert ({bg.muted}, {text.muted}, {border.default}).",
        "Verwendung: Bestätigungen mit Zählung oder Ergebnis im Text (Team löschen, Story 12). Alles andere am"
        " Sheet wie oben.",
    ]
    return Section("Bottom Sheet mit gestapelten Aktionen", specimens, notes, full_width=full)


# --- Logo, App-Rahmen und Konto-Menü ----------------------------------

LOGO_MARK = 32
LOGO_WORD = "Chronos"
LOGO_WORD_STYLE = "heading-h3"
STAGING_LABEL = "STAGING"
STAGING_BAND_HEIGHT = T.px("space.5")
BAR_HEIGHT = T.px("size.bar")
RAIL_WIDTH = T.px("size.nav-rail")
SIDEBAR_WIDTH = T.px("size.nav-sidebar")
FLOAT_GAP = T.px("space.2")
PILL_WIDTH, PILL_HEIGHT = 56, 30
ACCOUNT_MENU_WIDTH = 240
NAV_ITEMS = [dict(key="termine", label="Termine", icon="calendar", group="Planen"),
             dict(key="teams", label="Teams", icon="users", group="Gemeinsam")]
ACCOUNT = dict(label="Konto", icon="circle-user")
ACCOUNT_ITEMS = [dict(label="Abmelden", icon="log-out")]
SIGN_IN = dict(BUTTON_VARIANTS[1], sample="Anmelden")


def frame_kind(width):
    """Navigation je Breite: Leiste unten (Mobil), Rail (Tablet), Seitenleiste (Desktop)."""
    if width < T.px("breakpoint.tablet"):
        return "bar"
    return "rail" if width < T.px("breakpoint.desktop") else "sidebar"


def draw_logo_mark(pen, x, y, size=LOGO_MARK):
    """Platzhalter der Bildmarke „Glutbogen“: offener Bogen, Zeiger und Glutpunkt (Vorlage: designs/entwurf/logo)."""
    cx, cy, r = x + size / 2, y + size / 2, size / 2 - 2
    arc = [(cx + r * math.cos(math.radians(a)), cy - r * math.sin(math.radians(a))) for a in range(50, 311, 20)]
    pen.polyline(arc, T.color("brand.primary"), 3)
    pen.line(cx, cy, cx + r * 0.45, cy - r * 0.45, T.color("brand.primary"), width=3)
    dot = size / 6
    pen.ellipse(cx + r * 0.75 - dot / 2, cy - r * 0.75 - dot / 2, dot, dot, fill=T.color("bg.accent"),
                stroke=T.color("brand.primary"))
    return size, size


def draw_logo(staging=False, mark_only=False):
    """Bild- und Wortmarke, bei staging mit dem Band darüber (mindestens so breit wie das Logo und der Text)."""
    def draw(pen, x, y):
        gap = T.px("space.2")
        word_w, word_h = Pen().text(0, 0, LOGO_WORD, LOGO_WORD_STYLE, "text.primary")
        w = LOGO_MARK if mark_only else LOGO_MARK + gap + word_w
        top = y
        if staging:
            label_w, _ = Pen().text(0, 0, STAGING_LABEL, "caption", "text.on-staging")
            band_w = max(w, label_w + 2 * T.px("space.2"))
            bx = x + (w - band_w) / 2
            pen.rect(bx, y, band_w, STAGING_BAND_HEIGHT, fill=T.color("bg.staging"), stroke=T.color("bg.staging"),
                     radius=STAGING_BAND_HEIGHT / 2)
            pen.centered(bx, y, band_w, STAGING_BAND_HEIGHT, STAGING_LABEL, "caption", "text.on-staging")
            y += STAGING_BAND_HEIGHT + T.px("space.1")
        draw_logo_mark(pen, x, y)
        if not mark_only:
            pen.text(x + LOGO_MARK + gap, y + (LOGO_MARK - word_h) / 2, LOGO_WORD, LOGO_WORD_STYLE, "text.primary")
        return w, y + LOGO_MARK - top
    return draw


def draw_nav_item_bar(pen, x, y, w, item, active):
    """Ziel der Leiste unten und der Rail: Symbol in einer Pille, darunter die Beschriftung."""
    px = x + (w - PILL_WIDTH) / 2
    color = "text.brand" if active else "text.secondary"
    label_color = "text.primary" if active else "text.secondary"
    pen.rect(px, y, PILL_WIDTH, PILL_HEIGHT, fill=T.color("bg.brand-subtle") if active else "transparent",
             stroke=T.color("border.nav-active") if active else "transparent", radius=PILL_HEIGHT / 2,
             stroke_width=2 if active else 1)
    pen.icon(item["icon"], px + (PILL_WIDTH - ICON_LG) / 2, y + (PILL_HEIGHT - ICON_LG) / 2, ICON_LG, color)
    pen.centered(x, y + PILL_HEIGHT, w, T.type_style("nav-compact")["line"], item["label"], "nav-compact", label_color)
    return PILL_HEIGHT + T.type_style("nav-compact")["line"]


def draw_nav_bar(pen, x, y, width, active):
    """Schwebende Leiste unten: Abstand FLOAT_GAP zum Rand, Ecken radius.2xl."""
    bx, bw = x + FLOAT_GAP, width - 2 * FLOAT_GAP
    pen.rect(bx, y, bw, BAR_HEIGHT, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.2xl"))
    cell = bw / len(NAV_ITEMS)
    item_h = PILL_HEIGHT + T.type_style("nav-compact")["line"]
    for i, item in enumerate(NAV_ITEMS):
        draw_nav_item_bar(pen, bx + i * cell, y + (BAR_HEIGHT - item_h) / 2, cell, item, item["key"] == active)


def draw_rail(pen, x, y, height, staging, active, menu_open):
    pen.rect(x, y, RAIL_WIDTH, height, fill=T.color("bg.page"), stroke=T.color("border.default"))
    pad = T.px("space.4")
    draw_logo(staging, mark_only=True)(pen, x + (RAIL_WIDTH - LOGO_MARK) / 2, y + pad)
    top = y + pad + LOGO_MARK + (STAGING_BAND_HEIGHT + T.px("space.1") if staging else 0) + T.px("space.6")
    step = PILL_HEIGHT + T.type_style("nav-compact")["line"] + T.px("space.4")
    for i, item in enumerate(NAV_ITEMS):
        draw_nav_item_bar(pen, x, top + i * step, RAIL_WIDTH, item, item["key"] == active)
    account_h = PILL_HEIGHT + T.type_style("nav-compact")["line"]
    account_y = y + height - pad - account_h
    draw_nav_item_bar(pen, x, account_y, RAIL_WIDTH, ACCOUNT, menu_open)
    return account_y


def draw_sidebar(pen, x, y, height, staging, active, menu_open):
    pad = T.px("space.4")
    sx, sw, sh = x + FLOAT_GAP, SIDEBAR_WIDTH - 2 * FLOAT_GAP, height - 2 * FLOAT_GAP
    pen.rect(sx, y + FLOAT_GAP, sw, sh, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.2xl"))
    _, logo_h = draw_logo(staging)(pen, sx + pad, y + FLOAT_GAP + pad)
    cy = y + FLOAT_GAP + pad + logo_h + T.px("space.6")
    label_h = T.type_style("body-s-semibold")["line"]
    for group in dict.fromkeys(item["group"] for item in NAV_ITEMS):
        pen.text(sx + pad, cy, group, "body-s-semibold", "text.muted")
        cy += label_h + T.px("space.1")
        for item in (i for i in NAV_ITEMS if i["group"] == group):
            draw_nav_row(pen, sx + T.px("space.2"), cy, sw - 2 * T.px("space.2"), item, item["key"] == active)
            cy += CONTROL
        cy += T.px("space.3")
    account_y = y + FLOAT_GAP + sh - T.px("space.2") - CONTROL
    draw_nav_row(pen, sx + T.px("space.2"), account_y, sw - 2 * T.px("space.2"), ACCOUNT, menu_open,
                 chevron=True)
    return account_y


def draw_nav_row(pen, x, y, w, item, active, chevron=False):
    """Zeile der Seitenleiste: der aktive Punkt ist eine Pille mit Fläche und Rahmen, Symbol, Beschriftung."""
    color = "text.brand" if active else "text.secondary"
    if active:
        pen.rect(x, y, w, CONTROL, fill=T.color("bg.brand-subtle"), stroke=T.color("border.nav-active"),
                 radius=CONTROL / 2, stroke_width=2)
    pen.icon(item["icon"], x + T.px("space.3"), y + (CONTROL - ICON_LG) / 2, ICON_LG, color)
    pen.text(x + T.px("space.3") + ICON_LG + T.px("space.3"), y + (CONTROL - T.type_style("nav")["line"]) / 2,
             item["label"], "nav", "text.primary" if active else "text.secondary")
    if chevron:
        pen.icon("chevron-right", x + w - T.px("space.3") - ICON_SM, y + (CONTROL - ICON_SM) / 2, ICON_SM, color)


def account_menu_height(account=None):
    name_h = T.type_style("body-m-semibold")["line"] + T.px("space.1") if account else 0
    items = account["items"] if account else ACCOUNT_ITEMS
    return 2 * T.px("space.3") + T.type_style("body-s-semibold")["line"] + T.px("space.1") + name_h \
        + len(items) * CONTROL


def draw_account_menu(pen, x, y, account=None):
    """Konto-Menü; Fokus beim Öffnen auf dem ersten Eintrag. Gibt (Breite, Höhe) zurück.

    account (dict mit name und items) zeigt unter „Konto“ den Anzeigenamen und eigene Einträge; ohne ihn gilt ACCOUNT_ITEMS.
    """
    pad = T.px("space.3")
    h = account_menu_height(account)
    items = account["items"] if account else ACCOUNT_ITEMS
    pen.rect(x, y, ACCOUNT_MENU_WIDTH, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    title_h = pen.text(x + pad, y + pad, ACCOUNT["label"], "body-s-semibold", "text.secondary")[1]
    iy = y + pad + title_h + T.px("space.1")
    if account:
        iy += pen.text(x + pad, iy, account["name"], "body-m-semibold", "text.primary",
                       width=ACCOUNT_MENU_WIDTH - 2 * pad)[1] + T.px("space.1")
    for i, item in enumerate(items):
        row_y = iy + i * CONTROL
        if i == 0:
            pen.rect(x + pad / 2, row_y, ACCOUNT_MENU_WIDTH - pad, CONTROL, stroke=T.color("focus.ring"),
                     radius=T.px("radius.lg"), stroke_width=FOCUS_RING_WIDTH)
        pen.icon(item["icon"], x + pad + T.px("space.2"), row_y + (CONTROL - ICON_LG) / 2, ICON_LG, "text.brand")
        pen.text(x + pad + T.px("space.2") + ICON_LG + pad, row_y + (CONTROL - T.type_style("nav")["line"]) / 2,
                 item["label"], "nav", "text.primary")
    return ACCOUNT_MENU_WIDTH, h


def draw_header(pen, x, y, width, side, auth, staging):
    """Kopfzeile: Logo links; abgemeldet „Anmelden“ rechts, angemeldet auf Mobil das Konto als Icon-Button."""
    _, logo_h = draw_logo(staging)(Pen(), 0, 0)
    draw_logo(staging)(pen, x + side, y + (BAR_HEIGHT - logo_h) / 2)
    if auth == "out":
        bw, bh = button_size(SIGN_IN["sample"])
        draw_button(SIGN_IN, "normal")(pen, x + width - side - bw, y + (BAR_HEIGHT - bh) / 2)
        return
    icon = dict(BUTTON_VARIANTS[1], sample="Konto", icon="circle-user", icon_only=True)
    bw, bh = button_size(None)
    draw_button(icon, "normal")(pen, x + width - side - bw, y + (BAR_HEIGHT - bh) / 2)


def draw_app_frame(width, height, auth="in", active="termine", menu_open=False, staging=False, account=None):
    """App-Rahmen der Seite im Fenster width × height; gibt (Breite, Höhe, Inhaltsfläche) zurück.

    Die Inhaltsfläche (x, y, Breite, Höhe) relativ zum Rahmen ist der Platz für den Seiteninhalt.
    account: Name und Einträge des geöffneten Konto-Menüs, siehe draw_account_menu.
    """
    kind = frame_kind(width)
    side = T.px("space.4")
    if auth == "out":
        area = (0, BAR_HEIGHT, width, height - BAR_HEIGHT)
    elif kind == "bar":
        area = (0, BAR_HEIGHT, width, height - BAR_HEIGHT - BAR_HEIGHT - 2 * FLOAT_GAP)
    elif kind == "rail":
        area = (RAIL_WIDTH, 0, width - RAIL_WIDTH, height)
    else:
        area = (SIDEBAR_WIDTH, 0, width - SIDEBAR_WIDTH, height)

    def draw(pen, x, y, part="all"):
        """part: \"frame\" ohne Konto-Menü, \"menu\" nur das Menü (zum Zeichnen über dem Seiteninhalt)."""
        shell = pen
        if part == "menu":
            pen = Pen()
        pen.rect(x, y, width, height, fill=T.color("bg.page"), stroke=CHROME_STROKE)
        menu_at = None
        if auth == "out" or kind == "bar":
            draw_header(pen, x, y, width, side, auth, staging)
            menu_at = (x + width - side - ACCOUNT_MENU_WIDTH, y + BAR_HEIGHT)
        if auth == "in" and kind == "bar":
            draw_nav_bar(pen, x, y + height - BAR_HEIGHT - FLOAT_GAP, width, active)
        elif auth == "in" and kind == "rail":
            ay = draw_rail(pen, x, y, height, staging, active, menu_open)
            menu_at = (x + RAIL_WIDTH + FLOAT_GAP, ay + PILL_HEIGHT + T.type_style("nav-compact")["line"]
                       - account_menu_height(account))
        elif auth == "in" and kind == "sidebar":
            ay = draw_sidebar(pen, x, y, height, staging, active, menu_open)
            menu_at = (x + FLOAT_GAP + T.px("space.2"), ay - FLOAT_GAP - account_menu_height(account))
        if auth == "in" and menu_open and part != "frame":
            draw_account_menu(shell, *menu_at, account=account)
        return width, height
    return draw, area


def draw_content_placeholder(pen, x, y, area, side, label="Inhalt"):
    """Gestrichelter Platzhalter der mittigen Inhaltsspalte (höchstens size.content-max)."""
    ax, ay, aw, ah = area
    col = min(aw - 2 * side, T.px("size.content-max"))
    cx = x + ax + (aw - col) / 2
    pen.rect(cx, y + ay + T.px("space.4"), col, ah - 2 * T.px("space.4"), stroke=CHROME_STROKE, dashed=True)
    pen.centered(cx, y + ay + T.px("space.4"), col, ah - 2 * T.px("space.4"), label, "body-s-regular", "text.muted")


def logo_specimen(staging=False, mark_only=False):
    """Logo in einer Zelle, die das Band einschließt, falls es über die Bildmarke hinausragt."""
    def draw(pen, x, y):
        w, h = draw_logo(staging, mark_only)(Pen(), 0, 0)
        label_w, _ = Pen().text(0, 0, STAGING_LABEL, "caption", "text.on-staging")
        extra = max(0, (label_w + 2 * T.px("space.2") - w) / 2) if staging else 0
        draw_logo(staging, mark_only)(pen, x + extra, y)
        return w + 2 * extra, h
    return draw


def logo_section():
    specimens = [Specimen("Bild- und Wortmarke · Produktion", logo_specimen()),
                 Specimen("mit Staging-Band", logo_specimen(staging=True)),
                 Specimen("Bildmarke (Rail)", logo_specimen(mark_only=True)),
                 Specimen("Bildmarke mit Staging-Band", logo_specimen(staging=True, mark_only=True))]
    notes = [
        "Neue Komponente aus Task 229 (Lagerfeuer). Bildmarke „Glutbogen“ (offener Bogen als Zifferblatt, Zeiger,"
        " Glutpunkt) und Wortmarke „Chronos“ in {typography.style.heading-h3} ({text.primary}). Die Zeichnung ist"
        " ein Platzhalter; die Marke liegt als SVG in designs/entwurf/logo/richtung-a (Umsetzung Task 225).",
        "Staging-Band über dem Logo, mindestens so breit wie das Logo und der Text: Fläche {bg.staging}, Text STAGING in"
        " {text.on-staging} ({typography.style.caption}, gesperrt, {typography.tracking.band}), Pille. In Produktion"
        " fehlt das Band, das Logo rückt nach oben. Die Umgebung liefert Task 224 (Instanzkennzeichnung).",
        "Das Logo ist ein Link zur Startseite (Termine, abgemeldet die Startseite für Abgemeldete) und trägt"
        " alt „Chronos“; die Bildmarke allein steht in der Rail.",
    ]
    return Section("Logo mit Staging-Band", specimens, notes)


def frame_height(bp):
    return 420 if frame_kind(bp["width"]) != "bar" else 480


def app_frame_section(bp):
    width, height = bp["width"], frame_height(bp)
    kind = frame_kind(width)
    specimens = []
    for label, auth, active, menu, staging in [
            ("Angemeldet · Termine aktiv", "in", "termine", False, False),
            ("Angemeldet · Teams aktiv", "in", "teams", False, False),
            ("Angemeldet · Konto-Menü geöffnet", "in", "termine", True, False),
            ("Angemeldet · Staging", "in", "termine", False, True),
            ("Abgemeldet", "out", None, False, False)]:
        frame_draw, area = draw_app_frame(width, height, auth, active, menu, staging)

        def draw(pen, x, y, frame_draw=frame_draw, area=area):
            frame_draw(pen, x, y)
            draw_content_placeholder(pen, x, y, area, T.px(bp["side"]))
            return width, height
        specimens.append(Specimen(label, draw))
    nav = {"bar": "Leiste unten (schwebend, Abstand {space.2} zum Rand, Höhe {size.bar}, Ecken {radius.2xl})"
                  " mit den Zielen Termine und Teams; Konto als Icon-Button oben rechts in der Kopfzeile.",
           "rail": "Rail links, Breite {size.nav-rail}: Bildmarke oben, die Ziele Termine und Teams darunter,"
                   " Konto unten; keine Kopfzeile.",
           "sidebar": "Seitenleiste links als Karte, Breite {size.nav-sidebar}: Logo oben, Gruppen Planen (Termine)"
                      " und Gemeinsam (Teams), Konto unten mit Pfeil."}[kind]
    notes = [
        "Neue Komponente aus Task 229 (Lagerfeuer), löst die Menüleiste aus Task 155 ab. Story-Wireframes zeichnen"
        " den Rahmen nur als Platzhalter mit seinem Namen und rufen diesen Zeichner auf. Die gestrichelte Fläche"
        " ist der Platz für den Inhalt.",
        "Navigation: " + nav,
        "Aktiver Punkt (K-012 Regel 11): Pille mit Fläche {bg.brand-subtle} und Rahmen {border.nav-active} 2 px"
        " (Leiste und Rail um das Symbol, Seitenleiste um die ganze Zeile), Symbol in {text.brand}, Beschriftung"
        " in {text.primary} und extrabold ({typography.weight.extrabold}, im Wireframe nicht sichtbar), aria-current=\"page\"; inaktiv {text.secondary}."
        " Beschriftung in {typography.style.nav-compact} bzw. {typography.style.nav}, Symbole {size.icon-lg}.",
        "Nur vorhandene Bereiche: Termine, Teams, Konto. Weitere Bereiche kommen mit ihrem Feature dazu; „Mehr“"
        " (ellipsis) erst ab mehr als vier Bereichen (K-012 Abschnitt 5). Keine Platzhalter „Kommt bald“.",
        "Abgemeldet: nur die Kopfzeile (Höhe {size.bar}) mit Logo und Button „Anmelden“, keine Navigation, auf allen"
        " Breiten.",
        "Inhalt: Fläche {bg.page}; ab {breakpoint.tablet} steht der Inhalt mittig in einer Spalte von höchstens"
        " {size.content-max} im Raum neben der Navigation, darunter in voller Breite mit seitlichem Rand {%s}."
        % bp["side"],
        "Konto-Menü (geöffnet): Breite %d px (kein Token), Fläche {bg.surface}, Rahmen {border.default}, Ecken"
        " {radius.xl}, Eintrag „Abmelden“ mit log-out in {text.brand}, Fokus beim Öffnen auf dem Eintrag"
        " ({focus.ring}); Escape oder Klick daneben schließt, der Fokus kehrt zum Konto-Knopf zurück. Der Knopf trägt"
        " aria-haspopup und aria-expanded, das Menü role=menu. Das Menü hat nur „Abmelden“, solange es keine"
        " Einstellungen gibt." % ACCOUNT_MENU_WIDTH,
        "Staging: Band über dem Logo (siehe Logo), in Kopfzeile, Rail und Seitenleiste.",
        "Navigation als nav mit aria-label „Hauptnavigation“; „Zum Inhalt“ springt zum Hauptinhalt. Texte als"
        " Fluent-Schlüssel nav-appointments, nav-teams, nav-group-plan, nav-group-together, auth-menu, auth-logout, auth-login.",
    ]
    return Section("App-Rahmen mit Navigation", specimens, notes, full_width=True)


# --- Team-Kachel und „Als Nächstes“-Karte -----------------------------

AVATAR_SIZE = T.px("space.10")
TILE_MIN_HEIGHT = 72
TEAM_TILES = ["Leitungsteam", "Jugendkreis", "Technik", "Küche"]
NEXT_ICON_SIZE = T.px("space.12")
NEXT_TITLE = ("home.next.empty.title", "Noch keine Termine")
NEXT_TEXT = ("home.next.empty.text", "Sobald dein Team Termine plant, siehst du hier, was als Nächstes ansteht.")
NEXT_LABEL = ("home.next", "Als Nächstes")


def draw_avatar(pen, x, y, name):
    """Initiale des Teams in einer weichen Fläche (Teamliste und Team-Kachel)."""
    pen.rect(x, y, AVATAR_SIZE, AVATAR_SIZE, fill=T.color("bg.brand-subtle"), stroke=T.color("bg.brand-subtle"),
             radius=T.px("radius.lg"))
    pen.centered(x, y, AVATAR_SIZE, AVATAR_SIZE, name[0].upper(), "heading-h3", "text.brand")
    return AVATAR_SIZE, AVATAR_SIZE


def draw_team_tile(name, width, state="normal"):
    def draw(pen, x, y):
        pad = T.px("space.4")
        pen.rect(x, y, width, TILE_MIN_HEIGHT, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.xl"))
        draw_avatar(pen, x + pad, y + (TILE_MIN_HEIGHT - AVATAR_SIZE) / 2, name)
        line = T.type_style("body-m-semibold")["line"]
        pen.text(x + pad + AVATAR_SIZE + T.px("space.3"), y + (TILE_MIN_HEIGHT - line) / 2, name,
                 "body-m-semibold", "text.primary", width=width - 2 * pad - AVATAR_SIZE - T.px("space.3"))
        if state == "Fokus":
            ring = FOCUS_GAP + FOCUS_RING_WIDTH / 2
            pen.rect(x - ring, y - ring, width + 2 * ring, TILE_MIN_HEIGHT + 2 * ring, stroke=T.color("focus.ring"),
                     radius=T.px("radius.xl") + ring, stroke_width=FOCUS_RING_WIDTH)
        return width, TILE_MIN_HEIGHT
    return draw


def team_tile_section(bp):
    inner = bp["width"] - 2 * T.px(bp["side"])
    columns = 1 if frame_kind(bp["width"]) == "bar" else 2
    gap = T.px("space.3")
    width = (min(inner, T.px("size.content-max")) - (columns - 1) * gap) / columns
    specimens = [Specimen("Team-Kachel · normal", draw_team_tile(TEAM_TILES[0], width)),
                 Specimen("Team-Kachel · Fokus", draw_team_tile(TEAM_TILES[1], width, "Fokus")),
                 Specimen("Initiale (Teamliste)", lambda pen, x, y: draw_avatar(pen, x, y, TEAM_TILES[2]))]
    notes = [
        "Neue Komponente aus Task 229 (Lagerfeuer). Kachel für „Meine Teams“ auf der Startseite: Fläche"
        " {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Höhe mindestens %d px (kein Token), Innenabstand"
        " {space.4}, Abstand Initiale–Name {space.3}." % TILE_MIN_HEIGHT,
        "Initiale: %d × %d px ({space.10}), Fläche {bg.brand-subtle}, Ecken {radius.lg}, erster Buchstabe des Namens"
        " in {typography.style.heading-h3}, {text.brand}; dekorativ (aria-hidden). Dieselbe Initiale steht in den"
        " Zeilen der Teamliste (S9)." % (AVATAR_SIZE, AVATAR_SIZE),
        "Name team.name in {typography.style.body-m-semibold}, {text.primary}, umbrechend. Die ganze Kachel ist ein"
        " Link zur Teamliste (kein Bedienelement darin), Fokus 2 px {focus.ring}.",
        "Raster: unter {breakpoint.tablet} eine Spalte, ab {breakpoint.tablet} zwei Spalten, Abstand {space.3}.",
        "Laden, leer, Fehler: nicht zutreffend, die Startseite zeigt Kacheln nur für vorhandene Teams; ohne Team"
        " entfällt der Abschnitt.",
    ]
    return Section("Team-Kachel", specimens, notes)


# --- Datumskachel und Terminangaben -------------------------------------

DATE_TILE = T.px("size.date-tile")
DATE_TILE_LARGE = T.px("size.date-tile-large")
META_STYLE = "body-s-regular"


def draw_date_tile(pen, x, y, when, large=False):
    """Datumskachel: Wochentag, Tag, Monat; die große trägt die Akzentfläche."""
    size = DATE_TILE_LARGE if large else DATE_TILE
    fill, text = ("bg.accent", "text.on-accent") if large else ("bg.muted", "text.primary")
    secondary = text if large else "text.secondary"
    pen.rect(x, y, size, size, fill=T.color(fill), stroke=T.color(fill),
             radius=T.px("radius.xl" if large else "radius.lg"))
    day_style = "heading-h2" if large else "heading-h3"
    day_h = T.type_style(day_style)["line"]
    caption_h = T.type_style("nav-compact")["line"]
    top = y + (3 if large else 2)
    pen.centered(x, top, size, caption_h, when[0], "nav-compact", secondary)
    pen.centered(x, top + caption_h - 2, size, day_h, when[1], day_style, text)
    pen.centered(x, top + caption_h + day_h - 4, size, caption_h, when[2], "nav-compact", secondary)


DATE_TILE_SPECIMEN_WIDTH = 200  # Platz für die Beschriftung unter der Kachel


def date_tile_specimen(when, large=False):
    def draw(pen, x, y):
        draw_date_tile(pen, x, y, when, large)
        size = DATE_TILE_LARGE if large else DATE_TILE
        return DATE_TILE_SPECIMEN_WIDTH, size
    return draw


def date_tile_section():
    specimens = [Specimen("klein (Terminzeile)", date_tile_specimen(("Mo", "14", "Dez"))),
                 Specimen("groß („Als Nächstes“, Detail)", date_tile_specimen(("Mo", "14", "Dez"), True))]
    notes = [
        "Neue Komponente aus Task 269 (Terminliste S239), wie im Entwurf Richtung A: Wochentag, Tag und Monat"
        " untereinander, mittig. Sie steht in jeder Terminzeile, in „Als Nächstes“ und im Termin-Detail und kehrt"
        " absehbar bei Veranstaltungen wieder.",
        "klein: {size.date-tile} (%d px), Fläche {bg.muted}, Ecken {radius.lg}; Wochentag und Monat"
        " ({typography.style.nav-compact}, {text.secondary}), Tag ({typography.style.heading-h3}, {text.primary})."
        % DATE_TILE,
        "groß: {size.date-tile-large} (%d px), Fläche {bg.accent}, Ecken {radius.xl}, alle Texte {text.on-accent}, Tag"
        " {typography.style.heading-h2}. Auf {bg.accent} steht nur der Partnertext (K-012 Regel 12)."
        % DATE_TILE_LARGE,
        "Barrierefreiheit: Die Kachel ist aria-hidden, das volle Datum steht als Text für Hilfstechnik"
        " („Montag, 14. Dezember“) bei der Zeit des Termins.",
    ]
    return Section("Datumskachel", specimens, notes)


def time_place_groups(time, place):
    return [("clock", time)] + ([("map-pin", place)] if place else [])


def draw_time_place(pen, x, y, width, time, place):
    """Zeit (clock) und Ort (map-pin), {size.icon-sm} vor dem Text; passt beides nicht in eine Zeile, bricht der
    Ort um. Gibt die Höhe zurück."""
    icon_gap, group_gap = T.px("space.1"), T.px("space.3")
    line = T.type_style(META_STYLE)["line"]
    text_w = width - ICON_SM - icon_gap
    sizes = [Pen().text(0, 0, text, META_STYLE, "text.secondary", width=text_w) for _, text in
             time_place_groups(time, place)]
    one_line = all(h == line for _, h in sizes) and \
        sum(w + ICON_SM + icon_gap for w, _ in sizes) + group_gap * (len(sizes) - 1) <= width
    cx, cy, row_h = x, y, 0
    for (icon, text), (w, h) in zip(time_place_groups(time, place), sizes):
        if cx > x and not one_line:
            cx, cy = x, cy + row_h
        pen.icon(icon, cx, cy + (line - ICON_SM) / 2, ICON_SM, "text.secondary")
        pen.text(cx + ICON_SM + icon_gap, cy, text, META_STYLE, "text.secondary", width=text_w)
        cx, row_h = cx + ICON_SM + icon_gap + w + group_gap, max(row_h, h) if one_line else h
    return cy + row_h - y


def draw_next_card(width, state="leer", appointment=None, footer=None):
    """state: leer, laden oder termin (appointment: when, title, time, place, team). footer(pen, x, y, width) zeichnet
    unter den Angaben einen Bereich der Seite (etwa Antworten) und gibt seine Höhe zurück."""
    if state == "termin":
        return draw_next_card_appointment(width, appointment, footer)

    def draw(pen, x, y):
        pad = T.px("space.6")
        gap = T.px("space.4")
        inner = width - 2 * pad - NEXT_ICON_SIZE - gap
        label_h = pen.text(x, y, NEXT_LABEL[1], "body-s-semibold", "text.secondary")[1] + T.px("space.3")
        y += label_h
        if state == "laden":
            h = 2 * pad + NEXT_ICON_SIZE
        else:
            _, th = Pen().text(0, 0, NEXT_TITLE[1], "heading-h3", "text.primary", width=inner)
            _, bh = Pen().text(0, 0, NEXT_TEXT[1], "body-m-regular", "text.secondary", width=inner)
            h = 2 * pad + max(NEXT_ICON_SIZE, th + T.px("space.1") + bh)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        ix, iy = x + pad, y + pad
        if state == "laden":
            pen.rect(ix, iy, NEXT_ICON_SIZE, NEXT_ICON_SIZE, fill=T.color("bg.muted"), stroke=T.color("bg.muted"),
                     radius=T.px("radius.xl"))
            bar_x = ix + NEXT_ICON_SIZE + gap
            for k, frac in enumerate((1, 0.6)):
                pen.rect(bar_x, iy + T.px("space.2") + k * T.px("space.6"), inner * frac, T.px("space.4"),
                         fill=T.color("bg.muted"), stroke=T.color("bg.muted"), radius=T.px("radius.md"))
            pen.text(bar_x, iy + NEXT_ICON_SIZE + T.px("space.2"), "Lädt …", "body-s-regular", "text.muted")
            return width, label_h + h + T.type_style("body-s-regular")["line"]
        pen.rect(ix, iy, NEXT_ICON_SIZE, NEXT_ICON_SIZE, fill=T.color("bg.accent"), stroke=T.color("bg.accent"),
                 radius=T.px("radius.xl"))
        pen.icon("calendar", ix + (NEXT_ICON_SIZE - ICON_LG) / 2, iy + (NEXT_ICON_SIZE - ICON_LG) / 2, ICON_LG,
                 "text.on-accent")
        tx = ix + NEXT_ICON_SIZE + gap
        _, th = pen.text(tx, iy, NEXT_TITLE[1], "heading-h3", "text.primary", width=inner)
        pen.text(tx, iy + th + T.px("space.1"), NEXT_TEXT[1], "body-m-regular", "text.secondary", width=inner)
        return width, label_h + h
    return draw


def draw_next_card_appointment(width, appointment, footer):
    def draw(pen, x, y):
        pad, gap = (T.px("space.4"), T.px("space.3")) if width < 400 else (T.px("space.6"), T.px("space.4"))
        label_h = pen.text(x, y, NEXT_LABEL[1], "body-s-semibold", "text.secondary")[1] + T.px("space.3")
        y += label_h
        text_x = x + pad + DATE_TILE_LARGE + gap
        text_w = x + width - pad - text_x

        def body(pen_, top):
            cy = top
            cy += pen_.text(text_x, cy, appointment["title"], "heading-h3", "text.primary", width=text_w)[1]
            cy += T.px("space.1")
            cy += draw_time_place(pen_, text_x, cy, text_w, appointment["time"], appointment["place"])
            line = T.type_style(META_STYLE)["line"]
            pen_.icon("users", text_x, cy + (line - ICON_SM) / 2, ICON_SM, "text.secondary")
            cy += pen_.text(text_x + ICON_SM + T.px("space.1"), cy, appointment["team"], META_STYLE, "text.secondary",
                            width=text_w - ICON_SM - T.px("space.1"))[1]
            cy = max(cy, top + DATE_TILE_LARGE)
            if footer:
                cy += T.px("space.4")
                cy += footer(pen_, x + pad, cy, width - 2 * pad)
            return cy - top

        h = 2 * pad + body(Pen(), 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        draw_date_tile(pen, x + pad, y + pad, appointment["when"], large=True)
        body(pen, y + pad)
        return width, label_h + h
    return draw


NEXT_SAMPLE = dict(when=("Mo", "14", "Dez"), title="Leiterrunde Dezember", time="19:00 – 21:00 Uhr",
                   place="Gemeindehaus St. Markus", team="Leitungsteam")
NEXT_SAMPLE_POINT = dict(when=("Do", "17", "Dez"), title="Anmeldeschluss Winterfahrt", time="23:59 Uhr", place="",
                         team="Jugendkreis")


def next_card_section(bp):
    width = min(bp["width"] - 2 * T.px(bp["side"]), T.px("size.content-max"))
    specimens = [Specimen("mit Termin", draw_next_card(width, "termin", NEXT_SAMPLE)),
                 Specimen("mit Termin, Zeitpunkt ohne Ort", draw_next_card(width, "termin", NEXT_SAMPLE_POINT)),
                 Specimen("leer", draw_next_card(width)),
                 Specimen("laden", draw_next_card(width, "laden"))]
    notes = [
        "Neue Komponente aus Task 229 (Lagerfeuer): die Hervorhebung „Als Nächstes“ auf der Startseite für"
        " Angemeldete. Über der Karte steht home.next „Als Nächstes“ ({typography.style.body-s-semibold},"
        " {text.secondary}, Abstand {space.3}).",
        "Karte: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.6}, Schatten"
        " {shadow.glow} (nicht gezeichnet). Links Symbolfläche %d × %d px ({space.12}) in {bg.accent}, Ecken"
        " {radius.xl}, Symbol calendar ({size.icon-lg}) in {text.on-accent}; rechts Titel home.next.empty.title"
        " ({typography.style.heading-h3}) und Text home.next.empty.text ({text.secondary}), Abstand {space.1}."
        % (NEXT_ICON_SIZE, NEXT_ICON_SIZE),
        "mit Termin (Task 269, Terminliste S239): links die große Datumskachel (S105), rechts Titel"
        " ({typography.style.heading-h3}, {text.primary}), darunter Zeit mit clock und Ort mit map-pin"
        " ({typography.style.body-s-regular}, {text.secondary}, Symbole {size.icon-sm}, Abstand {space.1}, zwischen"
        " Zeit und Ort {space.3}; passt beides nicht in eine Zeile, bricht der Ort um), dann das Team mit users."
        " Ohne Ort entfällt dessen Angabe. Innenabstand {space.6}, unter {breakpoint.tablet} {space.4}; Abstand"
        " Kachel–Text {space.4} bzw. {space.3}. Die ganze Karte ist ein Link zum Termin-Detail.",
        "Unter den Angaben kann die Seite einen eigenen Bereich anfügen (Abstand {space.4}), etwa die Antworten aus"
        " F-005; die Terminliste zeichnet dort einen Platzhalter.",
        "leer: keine kommenden Termine.",
        "Laden: Platzhalterbalken in {bg.muted}, Text „Lädt …“ (role=status, {text.muted}), kein Spinner."
        " Fehler und Ohne Berechtigung: nicht zutreffend, die Karte zeigt Daten, die die Seite ihr gibt.",
    ]
    return Section("„Als Nächstes“-Karte", specimens, notes)


# --- Symbole ----------------------------------------------------------

SYMBOL_CELL_WIDTH = 96
# Lucide-Name, Verwendung, Farbtoken der Beispielzeichnung (Symbole in Buttons erben deren Textfarbe)
SYMBOLS = [
    ("info", "Alert Info", "text.info"),
    ("circle-check", "Alert Erfolg", "text.success"),
    ("triangle-alert", "Alert Warnung", "text.warning"),
    ("circle-x", "Alert Fehler, Feldfehler", "text.danger"),
    ("x", "Schließen", "text.secondary"),
    ("circle-user", "Konto (App-Rahmen)", "text.primary"),
    ("calendar", "Navigation Termine", "text.secondary"),
    ("users", "Navigation Teams", "text.secondary"),
    ("log-out", "Abmelden (Konto-Menü)", "text.brand"),
    ("chevron-right", "Weiter, Konto-Knopf", "text.secondary"),
    ("chevron-down", "Unter-Teams einklappen", "text.secondary"),
    ("arrow-right", "Weiter (Button)", "text.primary"),
    ("plus", "Hinzufügen", "text.primary"),
    ("check", "Bestätigen, Speichern", "text.primary"),
    ("pencil", "Bearbeiten", "text.primary"),
    ("refresh-cw", "Neu laden", "text.primary"),
    ("trash-2", "Löschen (Task 185, Story 12)", "text.primary"),
    ("calendar-plus", "Termin anlegen (Task 269)", "text.primary"),
    ("chevron-left", "Zurück (Rücklink)", "text.brand"),
    ("clock", "Zeit eines Termins", "text.secondary"),
    ("map-pin", "Ort eines Termins", "text.secondary"),
    ("ban", "Termin entfällt (Badge)", "text.secondary"),
    ("ellipsis", "Weitere Aktionen (Menü, Task 270)", "text.primary"),
    ("link", "Link teilen (Menüeintrag, Task 445)", "text.brand"),
    ("copy", "Link kopieren (Button, Task 445)", "text.primary"),
    ("share-2", "Link teilen per Gerät (Button, Task 445)", "text.brand"),
]
ICON_STEPS = [("size.icon-sm", ICON_SM), ("size.icon-md", ICON_MD), ("size.icon-lg", ICON_LG)]


def draw_symbol_cell(name, size, color):
    def draw(pen, x, y):
        pen.icon(name, x, y, size, color)
        return SYMBOL_CELL_WIDTH, ICON_LG
    return draw


def symbol_section():
    specimens = [Specimen("%s · %s" % (name, use), draw_symbol_cell(name, ICON_LG, color))
                 for name, use, color in SYMBOLS]
    specimens += [Specimen("info · %s %d px" % (token, size), draw_symbol_cell("info", size, "text.info"))
                  for token, size in ICON_STEPS]
    notes = [
        "Symbolsatz Lucide (lucide.dev, Lizenz ISC, Linienstil), im Frontend über das npm-Paket"
        " @lucide/svelte; nur einzeln importierte Symbole. Vorschlag für K-012 in wiki/proposals.",
        "Größen: {size.icon-sm} 16 px (Fließtext, Badge, Feldfehler), {size.icon-md} 20 px (Button),"
        " {size.icon-lg} 24 px (Alert, Icon-Button, Schließen). Strichstärke fest 2 px, auch bei 16 px.",
        "Farbe: currentColor, also die Textfarbe des Bauteils; eingefärbt nur mit {text.primary},"
        " {text.secondary}, {text.brand}, {text.info}, {text.success}, {text.warning}, {text.danger}"
        " ({text.on-brand} auf {brand.primary}). Der Tokentest prüft sie (ohne {text.on-brand}) mit 3 : 1 auf jedem"
        " Hintergrund, {text.on-brand} mit 4,5 : 1 gegen {brand.primary}.",
        "Ein Symbol trägt nie allein die Bedeutung (K-012 Regel 2). Neben Text ist es dekorativ"
        " (aria-hidden). Ein reines Symbol-Bedienelement hat eine Textbeschriftung (aria-label, Fluent-Schlüssel)"
        " und mindestens 24 × 24 px Zielgröße (K-012 Regel 6).",
        "Liste: die Beschriftung unter dem Symbol nennt den Lucide-Namen und die Verwendung. Das Konto-Symbol"
        " circle-user steht im Konto-Knopf des App-Rahmens.",
        "Die Beispielzeichnung nutzt für circle-user, plus, check, pencil, refresh-cw, arrow-right, trash-2,"
        " calendar-plus, ellipsis und copy {text.primary};"
        " im (Icon-)Button gilt dessen Textfarbe, bei den übrigen Symbolen die in der Beschriftung genannte.",
    ]
    return Section("Symbole", specimens, notes)


# --- Gesamtbild -------------------------------------------------------

def sections(bp):
    return [button_section(), icon_button_section(), badge_section(), alert_section(bp), card_section(bp), list_section(bp),
            toggle_section(bp), field_section(bp), counter_field_section(bp), bubble_section(bp), dialog_section(bp), sheet_section(bp),
            sheet_stacked_section(bp), logo_section(), app_frame_section(bp), team_tile_section(bp), date_tile_section(), next_card_section(bp),
            symbol_section()]


STORY_STATES = [
    "Normal: bei jeder Komponente gezeichnet.",
    "Laden: Button (laden) und Liste (laden).",
    "Fehler: Alert (Fehler) und Eingabefelder (Fehler mit Fehlermeldung).",
    "Leer: Liste (leer mit Leertext); sonst nicht zutreffend, die Komponenten zeigen selbst keine Daten.",
    "Ohne Berechtigung: nicht zutreffend. Basiskomponenten kennen keine Berechtigung; die Seite entscheidet,"
    " ob sie eine Komponente zeigt.",
]

MISSING_TOKENS = "\n".join([
    "Fehlende Tokens und Varianten (nicht erfunden, Meldung in Ticket 105):",
    "· Info-Alert: bg.info-subtle, border.info und status.info gibt es nicht. Ersatz: {bg.brand-subtle},"
    " {border.brand}, Symbol {text.info}; der Kontrast von {text.info} auf {bg.brand-subtle}"
    " ist nicht geprüft.",
    "· Warnung-Alert: border.warning gibt es nicht. Ersatz: {border.default}.",
    "· Deaktiviert: kein eigenes Token. Ersatz: {bg.muted}, {text.muted}, {border.default}.",
    "· Dialog: die Abdunklung der Seite dahinter ({overlay.scrim}) ist nicht gezeichnet.",
    "· Icon-Button und Bottom Sheet: neue Komponenten aus Task 128 (Story 9), hier festgelegt, nicht im Ticket 105;"
    " Griffmaße 40 × 4 px haben kein Token.",
    "· Bottom Sheet mit gestapelten Aktionen: neue Komponente aus Task 185 (Story 12), hier festgelegt.",
    "· Umschalter: neue Komponente aus Task 242 (Story 239), hier festgelegt, überarbeitet in Task 265; Pillen {size.control} hoch.",
    "· Logo mit Staging-Band, App-Rahmen mit Navigation (Leiste unten, Rail, Seitenleiste), Konto-Menü,"
    " Team-Kachel und „Als Nächstes“-Karte: neue Komponenten aus Task 229 (Lagerfeuer), hier festgelegt; sie lösen"
    " die Menüleiste aus Task 155 ab. Ohne Token: Breite des Konto-Menüs 240 px, Höhe der Team-Kachel 72 px,"
    " Pille der Navigation 56 × 30 px, Bildmarke 32 px (gezeichnet als Platzhalter).",
    "· Datumskachel, Badge mit Symbol und „Als Nächstes“ mit Termin: aus Task 269 (Terminliste, Story 239), hier"
    " festgelegt. Datumskachel {size.date-tile} (%d px) und {size.date-tile-large} (%d px)."
    % (DATE_TILE, DATE_TILE_LARGE),
    "· Maße ohne Token: Feldbreite 288 px (Hälfte von {size.text-max}), Höhe des Textbereichs 96 px.",
    "· Textbereich mit Zähler und Nachrichtenblase: neue Komponenten aus Task 425 (Story 73), hier festgelegt."
    " Ohne Token: Warnschwelle des Zählers bei 90 Prozent des Limits. Im Symbolsatz fehlt flag für „Melden“.",
    "· Laden: es gibt keinen Spinner; Platzhalterbalken in {bg.muted}, Button zeigt nur Text.",
])

CANVAS_NOTES = [
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus;"
    " der dunkle nutzt dieselben Namen.",
    "Alle Komponenten erscheinen in jedem Rahmen. Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet},"
    " Desktop ab {breakpoint.desktop}.",
    MISSING_TOKENS,
]


def draw_breakpoint(wf, bp, x, y, section_list):
    states_text = "\n".join(STORY_STATES)
    states_h = measure_text(states_text, NOTE_SIZE, NOTE_LINE, bp["width"] - 2 * FRAME_PADDING)[2] \
        + 2 * NOTE_PADDING
    heights = [CAPTION_HEIGHT + section_height(s, bp) + SECTION_GAP for s in section_list]
    frame_h = FRAME_PADDING + sum(heights) + states_h + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], bp["width"]), x, y, bp["width"], frame_h)
    row_y = y + FRAME_PADDING
    for section in section_list:
        row_y += draw_section(wf, frame, bp, section, x, row_y)
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, states_h, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, states_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S105-basiskomponenten", "chronos-v3/designs/wireframes/generator/S105-basiskomponenten.py")
    wf.text(0, 0, "S105 Basiskomponenten: Wireframe zu Ticket 105 (Task 119)", 28, 36, CHROME_TEXT)
    y = 44
    for note in CANVAS_NOTES:
        _, h = wf.text(0, y, note, 15, 22, ANNOTATION_TEXT, width=CANVAS_WIDTH)
        y += h + 6
    x, y = 0, y + 56
    for bp in BREAKPOINTS:
        draw_breakpoint(wf, bp, x, y, sections(bp))
        x += bp["width"] + ANNOTATION_GAP + ANNOTATION_WIDTH + FRAME_GAP
    wf.write()


if __name__ == "__main__":
    main()

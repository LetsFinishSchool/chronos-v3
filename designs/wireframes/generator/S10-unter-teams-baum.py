"""Wireframe zu Story 10 „Unter-Teams anlegen und Team-Baum anzeigen“ (Task 129).

Dieses Skript ist die Quelle von S10-unter-teams-baum.excalidraw und S10-unter-teams-baum.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Bausteine kommen aus S105-basiskomponenten.py, Seitenkopf, Leer-, Lade-, Fehlerzustand und Dialoge aus
S9-team-anlegen-umbenennen.py.

Aufruf: python3 -I designs/wireframes/generator/S10-unter-teams-baum.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import ANNOTATION_TEXT, CHROME_STROKE, CHROME_TEXT, Wireframe, measure_text, wrap  # noqa: E402


def load(filename):
    """Lädt ein Nachbarskript; die Dateinamen haben einen Bindestrich und sind nicht importierbar."""
    spec = importlib.util.spec_from_file_location(filename, os.path.join(GENERATOR_DIR, filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


s105 = load("S105-basiskomponenten.py")
s9 = load("S9-team-anlegen-umbenennen.py")

T = s105.T
Pen = s105.Pen
BREAKPOINTS = s9.BREAKPOINTS

SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
BADGE_NEUTRAL = s105.BADGE_VARIANTS[0]

BTN_RENAME = s9.BTN_RENAME
BTN_CHILD = dict(SECONDARY, key="team.child.create", sample="Unter-Team anlegen", icon="plus", icon_only=True)
ACTIONS = [BTN_RENAME, BTN_CHILD]
RESERVED_ACTIONS = 1
NOT_MEMBER = dict(BADGE_NEUTRAL, key="team.tree.not-member", sample="Nicht Mitglied")

# (Ebene, Name, Mitglied): Vorordnung, Geschwister nach Name. Die Person ist in „Gruppe Wölfe“ Mitglied; die
# Oberteams sind durch Vererbung nach oben dabei, alles andere sind Unter-Teams ohne Mitgliedschaft.
TREE = [
    (1, "Verband Mitte", True),
    (2, "Bezirk Nord", True),
    (3, "Gemeinde Sankt Johannes", True),
    (4, "Jugendkreis", True),
    (5, "Gruppe Füchse", False),
    (5, "Gruppe Wölfe", True),
    (6, "Zeltlager-Team", True),
    (7, "Küchenteam", True),
    (8, "Einkauf", False),
    (4, "Technik", False),
    (3, "Gemeinde Sankt Maria", False),
    (2, "Bezirk Süd", False),
]

INDENT = T.px("space.4")
INDENT_LEVELS_NARROW = 2
INDENT_LEVELS_WIDE = 6
PATH_SEPARATOR = " › "
PATH_ELLIPSIS = "… › "

CAPTION_HEIGHT = s105.CAPTION_HEIGHT
ROW_GAP = s9.ROW_GAP
SCREEN_BOTTOM = s9.SCREEN_BOTTOM
ANNOTATION_GAP = s105.ANNOTATION_GAP
ANNOTATION_WIDTH = s105.ANNOTATION_WIDTH
FRAME_GAP = s105.FRAME_GAP
FRAME_PADDING = s105.FRAME_PADDING
NOTE_SIZE = s105.NOTE_SIZE
NOTE_LINE = s105.NOTE_LINE
NOTE_PADDING = s105.NOTE_PADDING
CANVAS_WIDTH = s105.CANVAS_WIDTH


def indent_levels(bp):
    return INDENT_LEVELS_NARROW if s9.is_mobile(bp) else INDENT_LEVELS_WIDE


def ancestors(index):
    """Namen aller Oberteams des Teams an Position index."""
    level = TREE[index][0]
    names = []
    for lvl, name, _ in reversed(TREE[:index]):
        if lvl < level:
            names.append(name)
            level = lvl
    return list(reversed(names))


def fit_path(names, width):
    """Pfad der Oberteams; wird er zu lang, fallen die obersten Teams vorn weg (mit „… › “)."""
    shown, prefix = list(names), ""
    while len(shown) > 1 and Pen().text(0, 0, prefix + PATH_SEPARATOR.join(shown), "body-s-regular",
                                        "text.secondary")[0] > width:
        shown, prefix = shown[1:], PATH_ELLIPSIS
    return prefix + PATH_SEPARATOR.join(shown)


def action_width():
    bw = s9.button_width(BTN_RENAME)
    return (len(ACTIONS) + RESERVED_ACTIONS) * bw + (len(ACTIONS) + RESERVED_ACTIONS - 1) * T.px("space.2")


def draw_actions(pen, x, y, right):
    """Aktionen rechtsbündig bis right; ganz rechts bleibt der Platz für „Löschen“ (Story 12) leer, hier gestrichelt."""
    bw, bh = s9.button(Pen(), BTN_RENAME, "normal", 0, 0)
    gap = T.px("space.2")
    left = right - action_width()
    for i, variant in enumerate(ACTIONS):
        s9.button(pen, variant, "normal", left + i * (bw + gap), y)
    reserved = left + len(ACTIONS) * (bw + gap)
    pen.rect(reserved, y, bw, bh, stroke=T.color("border.default"), radius=T.px("radius.md"), dashed=True)


def draw_row(pen, x, y, width, index, bp):
    """Eine Baumzeile; gibt ihre Höhe zurück."""
    level, name, member = TREE[index]
    pad, pad_y = T.px("space.4"), T.px("space.2")
    mobile = s9.is_mobile(bp)
    indent = min(level - 1, indent_levels(bp)) * INDENT
    left = x + pad + indent
    right = x + width - pad
    bw, bh = s9.button(Pen(), BTN_RENAME, "normal", 0, 0)
    badge_w, badge_h = s105.draw_badge(NOT_MEMBER)(Pen(), 0, 0)
    color = "text.primary" if member else "text.secondary"

    cy = y + pad_y
    if level - 1 > indent_levels(bp):
        path = fit_path(ancestors(index), right - left)
        cy += pen.text(left, cy, path, "body-s-regular", "text.secondary")[1]
    name_w = right - left if mobile else right - left - (action_width() if member else badge_w) - T.px("space.4")
    _, name_h = Pen().text(0, 0, name, "body-m-regular", color, width=name_w)
    if mobile:
        pen.text(left, cy, name, "body-m-regular", color, width=name_w)
        cy += name_h + T.px("space.1")
        if member:
            draw_actions(pen, x, cy, right)
            cy += bh
        else:
            s105.draw_badge(NOT_MEMBER)(pen, left, cy)
            cy += badge_h
    else:
        pen.text(left, cy + (bh - name_h) / 2, name, "body-m-regular", color, width=name_w)
        if member:
            draw_actions(pen, x, cy, right)
        else:
            s105.draw_badge(NOT_MEMBER)(pen, right - badge_w, cy + (bh - badge_h) / 2)
        cy += bh
    return cy + pad_y - y


def draw_tree(pen, x, y, width, bp):
    heights = [draw_row(Pen(), x, 0, width, i, bp) for i in range(len(TREE))]
    pen.rect(x, y, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.lg"))
    top = y
    for i, h in enumerate(heights):
        if i:
            pen.line(x, top, x + width, top, T.color("border.default"))
        draw_row(pen, x, top, width, i, bp)
        top += h
    return width, sum(heights)


# --- Seiten -----------------------------------------------------------

def page_tree(width, bp):
    return [lambda pen, x, y: s9.draw_header(pen, x, y, width, bp),
            lambda pen, x, y: draw_tree(pen, x, y, width, bp)[1]]


def page_created(width, bp):
    return [lambda pen, x, y: s9.draw_header(pen, x, y, width, bp),
            lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, "Unter-Team angelegt", True)[1],
            lambda pen, x, y: draw_tree(pen, x, y, width, bp)[1]]


# --- Zustände (Zeilen im Rahmen) --------------------------------------

HEADER_NOTE = ("Seitenkopf wie in S9: h1 teams.title „Meine Teams“ mit Button primär teams.create „Team anlegen“"
               " (Mobil nur Plus). Er legt ein Team auf oberster Ebene an und steht in allen Zuständen des Baums.")

TREE_NOTES = [
    "Baum: Liste aus S105 mit Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Trenner"
    " {border.default}. Eine Zeile je Team, Unter-Teams unter ihrem Oberteam, Geschwister nach Name. Das"
    " Beispiel hat acht Ebenen; die Tiefe ist nicht begrenzt.",
    "Einrückung {space.4} je Ebene, auf Mobil höchstens zwei Ebenen (32 px), ab Tablet höchstens sechs"
    " (96 px). Liegt ein Team tiefer, steht über dem Namen eine Pfadzeile mit den Oberteams"
    " ({typography.style.body-s-regular}, {text.secondary}), zum Beispiel „Gemeinde Sankt Johannes › Jugendkreis"
    " › Gruppe Wölfe“; passt sie nicht, fallen die obersten Teams vorn weg („… › “). Vorschlag für den PO.",
    "Zeile mit Mitgliedschaft: Name ({typography.style.body-m-regular}, {text.primary}) und zwei Icon-Buttons"
    " sekundär (S105, 40 × 40 px): team.rename „Umbenennen“ (Stift, wie S9) und team.child.create"
    " „Unter-Team anlegen“ (Plus, aria-label nennt das Team). Auf Mobil stehen die Buttons unter dem Namen"
    " rechtsbündig, ab Tablet rechts neben dem Namen.",
    "Platz für die dritte Aktion „Löschen“ (Story 12): ganz rechts bleibt ein Feld in Buttongröße frei"
    " (hier gestrichelt gezeichnet, in der Oberfläche leer). Kommt die Aktion hinzu, ändert sich die Zeile nicht.",
    "Zeile ohne Mitgliedschaft: Name in {text.secondary} und Badge neutral team.tree.not-member „Nicht"
    " Mitglied“ ({bg.muted}, {text.secondary}), keine Aktion. Die Kennzeichnung ist Text, nicht nur Farbe."
    " Auf Mobil steht das Badge unter dem Namen, ab Tablet rechts.",
    "Die Person ist hier nur in „Gruppe Wölfe“ Mitglied: Die Oberteams sind durch Vererbung nach oben dabei,"
    " Unter-Teams der Mitgliedsteams (Küchenteam: Einkauf), Geschwister (Gruppe Füchse, Technik) und weitere Teams"
    " derselben Oberteams erscheinen als „Nicht Mitglied“.",
    "Zeile nicht anklickbar; nur die Buttons sind bedienbar. Struktur als verschachtelte Liste, die Ebene"
    " erfährt ein Screenreader über aria-level (Vorschlag).",
]

SCREENS = [
    dict(caption="Team-Baum · Zustand Normal (Mitgliedschaft und Teams ohne Mitgliedschaft, acht Ebenen)",
         draw=s9.page_screen(page_tree), notes=[HEADER_NOTE] + TREE_NOTES),
    dict(caption="Team-Baum · Zustand Normal (nach Anlegen: Statusmeldung)", draw=s9.page_screen(page_created),
         notes=[
             HEADER_NOTE,
             "Statusmeldung team.child.created „Unter-Team angelegt“: Alert Erfolg mit Schließen (S105), role=status,"
             " Abstand {space.6}, wie „Team umbenannt“ in S9.",
             "Der Dialog ist geschlossen, der Baum zeigt das neue Team an seinem Platz nach Name; die Person ist"
             " Mitglied des neuen Teams. Der Fokus geht zurück auf den Plus-Button des Oberteams.",
         ]),
    dict(caption="Team-Baum · Zustand Leer", draw=s9.page_screen(s9.page_empty), notes=[
        HEADER_NOTE,
        "Wie in S9: Text teams.empty.text „Du bist noch in keinem Team.“ und Button primär teams.empty.create"
        " „Erstes Team anlegen“. Ohne Team gibt es keinen Baum und kein Oberteam für „Unter-Team anlegen“.",
    ]),
    dict(caption="Team-Baum · Zustand Laden", draw=s9.page_screen(s9.page_loading), notes=[
        "Wie in S9: Liste laden (S105) mit teams.loading „Lädt …“ und Platzhalterbalken; Button „Team anlegen“"
        " deaktiviert. Der Baum wird als Ganzes geladen, nicht nach Ebenen nachgeladen.",
    ]),
    dict(caption="Team-Baum · Zustand Fehler (Laden fehlgeschlagen)", draw=s9.page_screen(s9.page_error), notes=[
        HEADER_NOTE,
        "Wie in S9: Alert Fehler ohne Schließen teams.error „Die Teams konnten nicht geladen werden.“ und Button"
        " sekundär teams.retry „Erneut versuchen“.",
    ]),
]

NOT_APPLICABLE = [
    "Zyklusfehler: nicht zutreffend. Teams werden in F-001 nicht verschoben, deshalb entsteht beim Anlegen nie ein"
    " Zyklus; die Datenbank schließt Zyklen nur als Absicherung aus.",
    "Ohne Berechtigung im Baum: nicht zutreffend. Jede angemeldete Person sieht den Baum ihrer Teams; ein Gast"
    " sieht nur sein konkretes Team ohne Unter-Teams. Die Berechtigungsmeldung gehört zum Dialog (unten).",
]

CANVAS_NOTES = [
    "Story 10 „Unter-Teams anlegen und Team-Baum anzeigen“ (Ticket 10). Zu sehen: Team-Baum (Normal, Leer, Laden,"
    " Fehler) mit Zeilen mit und ohne Mitgliedschaft.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}.",
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


def notes_text(screen, bp):
    first = "%s: Seite {bg.page}; Rand oben {%s}, seitlich {%s}" % (bp["range"], bp["top"], bp["side"])
    return "\n".join("· " + n for n in [first] + screen["notes"])


def notes_height(screen, bp):
    return measure_text(notes_text(screen, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


def draw_breakpoint(wf, bp, x, y):
    na_text = "\n".join(NOT_APPLICABLE)
    na_height = len(wrap(na_text, bp["width"] - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE + 2 * NOTE_PADDING
    heights = [screen_height(s, bp) for s in SCREENS]
    rows = [max(h, notes_height(sc, bp)) for sc, h in zip(SCREENS, heights)]
    frame_height = FRAME_PADDING + sum(caption_height(sc, bp) + r + ROW_GAP for sc, r in zip(SCREENS, rows)) \
        + na_height + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], bp["width"]), x, y, bp["width"], frame_height)
    pen = Pen(wf, frame)
    row_y = y + FRAME_PADDING
    for screen, height in zip(SCREENS, heights):
        wf.text(x + FRAME_PADDING, row_y, screen["caption"], 16, 20, CHROME_TEXT, width=bp["width"] - 2 * FRAME_PADDING,
                frame=frame)
        top = row_y + caption_height(screen, bp)
        wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
        screen["draw"](pen, x, top, bp)
        text = notes_text(screen, bp)
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, text, NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = top + max(height, notes_height(screen, bp)) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S10-unter-teams-baum", "chronos-v3/designs/wireframes/generator/S10-unter-teams-baum.py")
    wf.text(0, 0, "S10 Unter-Teams anlegen und Team-Baum anzeigen: Wireframe zu Ticket 10 (Task 129)", 28, 36,
            CHROME_TEXT)
    y = 44
    for note in CANVAS_NOTES:
        _, h = wf.text(0, y, note, 15, 22, ANNOTATION_TEXT, width=CANVAS_WIDTH)
        y += h + 6
    x, y = 0, y + 56
    for bp in BREAKPOINTS:
        draw_breakpoint(wf, bp, x, y)
        x += bp["width"] + ANNOTATION_GAP + ANNOTATION_WIDTH + FRAME_GAP
    wf.write()


if __name__ == "__main__":
    main()

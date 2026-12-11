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
BTN_SUBMIT = s9.BTN_SUBMIT_CREATE
BTN_CLOSE = dict(SECONDARY, key="dialog.close", sample="Schließen")
BTN_CHILD = dict(SECONDARY, key="team.child.create", sample="Unter-Team anlegen", icon="plus", icon_only=True)
ACTIONS = [BTN_RENAME, BTN_CHILD]
RESERVED_ACTIONS = 1
NOT_MEMBER = dict(BADGE_NEUTRAL, key="team.tree.not-member", sample="Nicht Mitglied")

# (Ebene, Name, Mitglied): Tiefensuche-Reihenfolge, Geschwister nach Name. Die Person ist in „Küchenteam“ Mitglied;
# die Oberteams sind durch Vererbung nach oben dabei, alle übrigen Teams im Baum sind Teams ohne Mitgliedschaft.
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
    (3, "Gemeinde Sankt Paul", False),
    (3, "Gemeinde Sankt Peter", False),
]
PARENT = "Jugendkreis"
NEW_TEAM = "Lagerleitung"
AFTER_NEW_TEAM = TREE.index((8, "Einkauf", False)) + 1
TREE_CREATED = TREE[:AFTER_NEW_TEAM] + [(5, NEW_TEAM, True)] + TREE[AFTER_NEW_TEAM:]
COLLAPSED_NAMES = ["Zeltlager-Team", "Bezirk Süd"]

TOGGLE = s105.MIN_TARGET
INDENT = T.px("space.6")
assert INDENT == TOGGLE
INDENT_LEVELS_NARROW = 2
INDENT_LEVELS_WIDE = 6
PATH_SEPARATOR = " › "
PATH_ELLIPSIS = "… › "
PATH_FIT = 0.9  # Die Textbreite ist geschätzt; der Puffer hält die Pfadzeile im Rahmen.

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


def ancestors(rows, index):
    """Namen aller Oberteams des Teams an Position index."""
    level = rows[index][0]
    names = []
    for lvl, name, _ in reversed(rows[:index]):
        if lvl < level:
            names.append(name)
            level = lvl
    return list(reversed(names))


def descendants(rows, index):
    """Anzahl aller Unter-Teams (nicht nur der direkten)."""
    count = 0
    for lvl, _, _ in rows[index + 1:]:
        if lvl <= rows[index][0]:
            break
        count += 1
    return count


def visible(rows, collapsed):
    """Positionen der sichtbaren Zeilen; die Unter-Teams eingeklappter Teams entfallen."""
    shown, hide_below = [], None
    for i, (level, _, _) in enumerate(rows):
        if hide_below is not None and level > hide_below:
            continue
        hide_below = level if i in collapsed else None
        shown.append(i)
    return shown


def fit_path(names, width):
    """Pfad der Oberteams; wird er zu lang, fallen die obersten Teams vorn weg (mit „… › “)."""
    shown, prefix = list(names), ""
    while len(shown) > 1 and Pen().text(0, 0, prefix + PATH_SEPARATOR.join(shown), "body-s-regular",
                                        "text.secondary")[0] > width:
        shown, prefix = shown[1:], PATH_ELLIPSIS
    text = prefix + PATH_SEPARATOR.join(shown)
    while len(text) > 1 and Pen().text(0, 0, text, "body-s-regular", "text.secondary")[0] > width:
        text = text[:-2].rstrip() + "…"
    return text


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


def draw_toggle(pen, cx, cy, expanded):
    """Winkel zum Ein- und Ausklappen: nach unten (aufgeklappt) oder nach rechts (eingeklappt)."""
    half, color = 5, T.color("text.secondary")
    if expanded:
        pen.chevron(cx, cy + half / 4, half, color)
    else:
        pen.line(cx - half / 2, cy - half, cx + half / 2, cy, color, width=2)
        pen.line(cx + half / 2, cy, cx - half / 2, cy + half, color, width=2)


def draw_row(pen, x, y, width, rows, index, bp, collapsed=(), separator=False):
    """Eine Baumzeile mit Führungslinien; gibt ihre Höhe zurück. Der Trenner oben beginnt an der eigenen Ebene."""
    level, name, member = rows[index]
    pad, pad_y = T.px("space.4"), T.px("space.2")
    mobile = s9.is_mobile(bp)
    columns = min(level - 1, indent_levels(bp))
    slot = x + pad + columns * INDENT
    left = slot + TOGGLE + T.px("space.2")
    right = x + width - pad
    bw, bh = s9.button(Pen(), BTN_RENAME, "normal", 0, 0)
    badge_w, badge_h = s105.draw_badge(NOT_MEMBER)(Pen(), 0, 0)
    color = "text.primary" if member else "text.secondary"
    children = descendants(rows, index)
    folded = index in collapsed
    hidden = "%d Unter-Team%s" % (children, "" if children == 1 else "s") if folded else None

    path = None
    path_h = 0
    if level - 1 > indent_levels(bp):
        path = fit_path(ancestors(rows, index), (right - left) * PATH_FIT)
        path_h = Pen().text(0, 0, path, "body-s-regular", "text.secondary")[1]
    name_w = right - left if mobile else right - left - (action_width() if member else badge_w) - T.px("space.4")
    _, name_h = Pen().text(0, 0, name, "body-m-regular", color, width=name_w)
    hidden_h = Pen().text(0, 0, hidden, "body-s-regular", "text.secondary", width=name_w)[1] if hidden else 0
    block_h = name_h + hidden_h
    below = (T.px("space.1") + (bh if member else badge_h)) if mobile else 0
    inner = block_h + below if mobile else max(bh, block_h)
    height = pad_y + path_h + inner + pad_y

    for column in range(1, columns + 1):
        gx = x + pad + (column - 1) * INDENT + TOGGLE / 2
        pen.line(gx, y, gx, y + height, T.color("border.default"))

    if separator:
        pen.line(slot, y, x + width, y, T.color("border.default"))
    cy = y + pad_y
    if path:
        pen.text(left, cy, path, "body-s-regular", "text.secondary")
        cy += path_h
    block_top = cy if mobile else cy + (inner - block_h) / 2
    if children:
        draw_toggle(pen, slot + TOGGLE / 2, block_top + 12, not folded)
    pen.text(left, block_top, name, "body-m-regular", color, width=name_w)
    if hidden:
        pen.text(left, block_top + name_h, hidden, "body-s-regular", "text.secondary", width=name_w)
    if mobile:
        cy += block_h + T.px("space.1")
        if member:
            draw_actions(pen, x, cy, right)
        else:
            s105.draw_badge(NOT_MEMBER)(pen, left, cy)
    else:
        if member:
            draw_actions(pen, x, cy + (inner - bh) / 2, right)
        else:
            s105.draw_badge(NOT_MEMBER)(pen, right - badge_w, cy + (inner - badge_h) / 2)
    return height


def draw_tree(pen, x, y, width, bp, rows=TREE, collapsed_names=()):
    collapsed = {i for i, row in enumerate(rows) if row[1] in collapsed_names}
    shown = visible(rows, collapsed)
    heights = [draw_row(Pen(), x, 0, width, rows, i, bp, collapsed) for i in shown]
    pen.rect(x, y, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.lg"))
    top = y
    for n, (i, h) in enumerate(zip(shown, heights)):
        draw_row(pen, x, top, width, rows, i, bp, collapsed, separator=n > 0)
        top += h
    return width, sum(heights)


# --- Seiten -----------------------------------------------------------

def centered_screen(parts_factory):
    """Seite mit Inhalt fester Höchstbreite, mittig auf der Seite (auf Mobil füllt er die Breite bis zum Rand)."""
    def draw(pen, x, y, bp):
        width = s9.content_width(bp)
        top = T.px(bp["top"])
        left = x + (bp["width"] - width) / 2
        return top + s9.stack(pen, left, y + top, parts_factory(width, bp)) + SCREEN_BOTTOM
    return draw


def page_tree(collapsed_names=()):
    return lambda width, bp: [lambda pen, x, y: s9.draw_header(pen, x, y, width, bp),
                              lambda pen, x, y: draw_tree(pen, x, y, width, bp, TREE, collapsed_names)[1]]


def page_created(width, bp):
    text = "Unter-Team „%s“ von „%s“ angelegt." % (NEW_TEAM, PARENT)
    return [lambda pen, x, y: s9.draw_header(pen, x, y, width, bp),
            lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, text, True)[1],
            lambda pen, x, y: draw_tree(pen, x, y, width, bp, TREE_CREATED)[1]]


# --- Dialog „Unter-Team anlegen“ ---------------------------------------

DIALOG_TITLE = "Unter-Team von „%s“ anlegen" % PARENT
DENIED_TEXT = "Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Teams werden neu geladen."
FOCUS_FIELD = s9.FOCUS_CREATE
ERROR_FIELD = s9.ERROR_CREATE


def denied_dialog(pen, x, y, bp):
    """Dialog ohne Feld, nur mit Warnung und „Schließen“; Aufbau wie s9.dialog_screen."""
    mobile = s9.is_mobile(bp)
    width = bp["width"] if mobile else s9.content_width(bp)
    left = x if mobile else x + (bp["width"] - width) / 2

    def body(p, bx, by, bw):
        return s9.draw_alert(p, bx, by, bw, ALERT_WARNING, DENIED_TEXT, False)[1]
    top = T.px("space.12") if mobile else T.px(bp["top"])
    _, h = s105.draw_overlay(pen, left, y + top, width, DIALOG_TITLE, body, [(BTN_CLOSE, "normal")], sheet=mobile)
    return top + h + (0 if mobile else top)


# --- Zustände (Zeilen im Rahmen) --------------------------------------

HEADER_NOTE = ("Seitenkopf wie in S9: h1 teams.title „Meine Teams“ mit Button primär teams.create „Team anlegen“"
               " (Mobil nur Plus). Er legt ein Team auf oberster Ebene an und steht in allen Zuständen des Baums.")

TREE_NOTES = [
    "Baum: Liste aus S105 mit Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Trenner"
    " {border.default}. Eine Zeile je Team, Unter-Teams unter ihrem Oberteam, Geschwister nach Name. Das"
    " Beispiel hat acht Ebenen; die Tiefe ist nicht begrenzt.",
    "Beziehung der Ebenen: Einrückung {space.6} je Ebene (Breite des Knopfs zum Ein- und Ausklappen) und dünne"
    " senkrechte Führungslinien ({border.default}, 1 px) mittig unter dem Knopf jedes Oberteams, die durch alle"
    " seine Unter-Teams laufen. Keine Verbindungsstriche zu den Zeilen und keine Farbe, damit der Baum ruhig"
    " bleibt. Auf Mobil höchstens zwei Ebenen eingerückt (48 px), ab Tablet höchstens sechs (144 px).",
    "Zu tief für die Einrückung: Dann steht über dem Namen eine Pfadzeile mit den Oberteams"
    " ({typography.style.body-s-regular}, {text.secondary}), zum Beispiel „… › Gruppe Wölfe › Zeltlager-Team"
    " › Küchenteam“ über „Einkauf“ (Tablet und Desktop; auf Mobil bleibt wegen der Breite meist nur das"
    " direkte Oberteam). Passt sie nicht, fallen die obersten Teams vorn weg („… › “), und ein einzelner zu langer Name wird mit „…“ gekürzt. Vorschlag für den PO.",
    "Ein- und Ausklappen: Teams mit Unter-Teams haben links vor dem Namen einen Knopf (Winkel nach unten ="
    " aufgeklappt, nach rechts = eingeklappt, {text.secondary}), 24 × 24 px = Mindestzielgröße (K-012 Regel 6),"
    " mit aria-expanded und aria-label team.tree.collapse „Jugendkreis einklappen“ bzw. team.tree.expand"
    " „Jugendkreis ausklappen“. Teams ohne Unter-Teams haben keinen Knopf, der Platz bleibt frei, damit die"
    " Namen fluchten. Das gilt auch für Zeilen ohne Mitgliedschaft: Es ändert nur die Ansicht, keine Team-Aktion.",
    "Standard beim Laden: alles aufgeklappt; der Zustand wird nicht gespeichert (Vorschlag für den PO, der"
    " nächste Bildschirm zeigt eingeklappte Teams).",
    "Zeile mit Mitgliedschaft: Name ({typography.style.body-m-regular}, {text.primary}) und zwei Icon-Buttons"
    " sekundär (S105, 40 × 40 px): team.rename „Umbenennen“ (Stift, wie S9) und team.child.create"
    " „Unter-Team anlegen“ (Plus, aria-label nennt das Team). Auf Mobil stehen die Buttons unter dem Namen"
    " rechtsbündig, ab Tablet rechts neben dem Namen.",
    "Platz für die dritte Aktion „Löschen“ (Story 12): ganz rechts bleibt ein Feld in Buttongröße frei"
    " (hier gestrichelt gezeichnet, in der Oberfläche leer). Kommt die Aktion hinzu, ändert sich die Zeile nicht.",
    "Zeile ohne Mitgliedschaft: Name in {text.secondary} und Badge neutral team.tree.not-member „Nicht"
    " Mitglied“ ({bg.muted}, {text.secondary}), keine Team-Aktion. Die Kennzeichnung ist Text, nicht nur Farbe."
    " Auf Mobil steht das Badge unter dem Namen, ab Tablet rechts.",
    "Die Person ist hier nur in „Küchenteam“ Mitglied: Die Oberteams bis „Verband Mitte“ sind durch Vererbung nach"
    " oben dabei. Als „Nicht Mitglied“ erscheinen die Unter-Teams von „Küchenteam“ (Einkauf), die Geschwister der"
    " Oberteams (Gruppe Füchse, Technik, Gemeinde Sankt Maria, Bezirk Süd) und deren Unter-Teams.",
    "Zeile nicht anklickbar; nur Knopf und Buttons sind bedienbar. Struktur als verschachtelte Liste, der Knopf"
    " verweist per aria-controls auf die Unterliste, die Ebene erfährt ein Screenreader über aria-level"
    " (Vorschlag).",
]

COLLAPSED_NOTES = [
    "Eingeklappt sind „Zeltlager-Team“ (Mitglied, mit Aktionen) und „Bezirk Süd“ (ohne Mitgliedschaft): Winkel"
    " nach rechts, die Unter-Teams und ihre Führungslinien entfallen.",
    "Unter dem Namen eines eingeklappten Teams steht team.tree.hidden „2 Unter-Teams“"
    " ({typography.style.body-s-regular}, {text.secondary}); Fluent-Mehrzahl (eines: „1 Unter-Team“)."
    " Gezählt werden alle Unter-Teams, nicht nur die direkten.",
    "Die Aktionen eines eingeklappten Teams bleiben bedienbar. „Unter-Team anlegen“ klappt das Team danach auf,"
    " damit das neue Team zu sehen ist (Vorschlag).",
]

SCREENS = [
    dict(caption="Team-Baum · Zustand Normal (Mitgliedschaft und Teams ohne Mitgliedschaft, acht Ebenen)",
         draw=centered_screen(page_tree()), page=True, notes=[HEADER_NOTE] + TREE_NOTES),
    dict(caption="Team-Baum · Zustand Normal (Unter-Teams eingeklappt)",
         draw=centered_screen(page_tree(COLLAPSED_NAMES)), page=True, notes=[HEADER_NOTE] + COLLAPSED_NOTES),
    dict(caption="Team-Baum · Zustand Normal (nach Anlegen: Statusmeldung)", draw=centered_screen(page_created),
         page=True, notes=[
             HEADER_NOTE,
             "Statusmeldung team.child.created „Unter-Team „Lagerleitung“ von „Jugendkreis“ angelegt.“"
             " (Parameter $name und $parent): Alert Erfolg mit Schließen (S105), role=status, Abstand {space.6}."
             " Sie nennt das neue Team und sein Oberteam, damit klar ist, wo es im Baum steht.",
             "Der Dialog ist geschlossen, der Baum lädt neu und zeigt das neue Team an seinem Platz nach Name,"
             " die Person ist Mitglied des neuen Teams. War das Oberteam eingeklappt, ist es aufgeklappt."
             " Der Fokus geht zurück auf den Plus-Button des Oberteams.",
         ]),
    dict(caption="Team-Baum · Zustand Leer", draw=centered_screen(s9.page_empty), page=True, notes=[
        HEADER_NOTE,
        "Wie in S9: Text teams.empty.text „Du bist noch in keinem Team.“ und Button primär teams.empty.create"
        " „Erstes Team anlegen“. Ohne Team gibt es keinen Baum und kein Oberteam für „Unter-Team anlegen“.",
    ]),
    dict(caption="Team-Baum · Zustand Laden", draw=centered_screen(s9.page_loading), page=True, notes=[
        "Wie in S9: Liste laden (S105) mit teams.loading „Lädt …“ und Platzhalterbalken; Button „Team anlegen“"
        " deaktiviert. Der Baum wird als Ganzes geladen, nicht nach Ebenen nachgeladen.",
    ]),
    dict(caption="Team-Baum · Zustand Fehler (Laden fehlgeschlagen)", draw=centered_screen(s9.page_error), page=True, notes=[
        HEADER_NOTE,
        "Wie in S9: Alert Fehler ohne Schließen teams.error „Die Teams konnten nicht geladen werden.“ und Button"
        " sekundär teams.retry „Erneut versuchen“.",
    ]),
]

DIALOG_NOTE = ("Wie „Team anlegen“ in S9, ausgelöst vom Plus-Button einer Zeile. Mobil: Bottom Sheet am unteren Rand,"
               " ab Tablet Dialog höchstens {size.text-max} breit in der Mitte (beide aus S105, Overlay).")
TITLE_NOTE = ("Titel team.child.create.title „Unter-Team von „Jugendkreis“ anlegen“ ({typography.style.heading-h2})"
              " nennt das übergeordnete Team (Parameter $parent); bei langem Namen bricht er um.")

SCREENS += [
    dict(caption="Dialog Unter-Team anlegen · Zustand Normal", draw=s9.dialog_screen(
        DIALOG_TITLE, FOCUS_FIELD, s9.actions(BTN_SUBMIT)), notes=[
        DIALOG_NOTE,
        TITLE_NOTE,
        "Textfeld team.name.label „Name“ mit Hinweistext team.name.hint „Höchstens 32 Zeichen.“; Fokus beim Öffnen"
        " auf dem Feld ({focus.ring}). Aktionen: Button sekundär button.cancel „Abbrechen“ und Button primär"
        " team.create.submit „Anlegen“ mit Plus.",
    ]),
    dict(caption="Dialog Unter-Team anlegen · Zustand Fehler (Feld)", draw=s9.dialog_screen(
        DIALOG_TITLE, ERROR_FIELD, s9.actions(BTN_SUBMIT)), notes=[
        DIALOG_NOTE,
        "Feldfehler wie in S9: Rahmen {border.danger} 2 px, Meldung team.name.error.too-long in {text.danger};"
        " ebenso team.name.error.required für einen leeren Namen. Der Dialog bleibt offen, das Feld behält den Wert.",
    ]),
    dict(caption="Dialog Unter-Team anlegen · Zustand Laden (Speichern läuft)", draw=s9.dialog_screen(
        DIALOG_TITLE, ("deaktiviert", "Lagerleitung", "text.primary"), s9.actions(BTN_SUBMIT, "laden")), notes=[
        DIALOG_NOTE,
        "Wie in S9: Haupt-Button zeigt button.loading „Lädt …“ (aria-busy), Abbrechen, Feld und Schließen-Knopf"
        " sind deaktiviert ({bg.muted}, {text.muted}, {border.default}); Escape und Wischen wirken nicht.",
    ]),
    dict(caption="Dialog Unter-Team anlegen · Zustand Fehler (Speichern fehlgeschlagen)", draw=s9.dialog_screen(
        DIALOG_TITLE, ("Normal", "Lagerleitung", "text.primary"), s9.actions(BTN_SUBMIT),
        alert="Das Team konnte nicht gespeichert werden. Bitte erneut versuchen."), notes=[
        DIALOG_NOTE,
        "Wie in S9: Alert Fehler ohne Schließen team.save.error über den Aktionen, Abstand {space.4}. Der Dialog"
        " bleibt offen, der Name bleibt stehen, „Anlegen“ versucht es erneut.",
    ]),
    dict(caption="Dialog Unter-Team anlegen · Zustand Ohne Berechtigung", draw=denied_dialog, notes=[
        DIALOG_NOTE,
        "Das Oberteam existiert nicht mehr oder die Mitgliedschaft ist weg; der Server antwortet in beiden Fällen"
        " gleich, die Meldung unterscheidet sie deshalb nicht. Alert Warnung ohne Schließen (S105)"
        " team.child.create.denied „Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Teams"
        " werden neu geladen.“ ({bg.warning-subtle}, {text.warning}).",
        "Der Dialog zeigt kein Feld mehr, nur Button sekundär dialog.close „Schließen“ (ohne Symbol). Im"
        " Hintergrund lädt der Baum neu (Zustand Laden); nach „Schließen“ steht der aktuelle Baum da.",
    ]),
]

NOT_APPLICABLE = [
    "Zyklusfehler: nicht zutreffend. Teams werden in F-001 nicht verschoben, deshalb entsteht beim Anlegen nie ein"
    " Zyklus; die Datenbank schließt Zyklen nur als Absicherung aus.",
    "Ohne Berechtigung im Baum selbst: nicht zutreffend. Jede angemeldete Person sieht den Baum ihrer Teams; ein"
    " Gast sieht nur sein konkretes Team ohne Unter-Teams. Die Berechtigungsmeldung steht im Dialog.",
]

MISSING = "\n".join([
    "Aus S105 und S9 wiederverwendet: Liste, Badge neutral, Icon-Button, Button, Alert, Dialog und Bottom Sheet,"
    " Feld mit Hinweis und Fehler, Seitenkopf, Leer-, Lade- und Fehlerzustand. Fehlt im Design-System (Meldung"
    " für einen eigenen Design-System-Task, nichts erfunden):",
    "· Baumzeile: Listenzeile mit Einrückung je Ebene, Führungslinien, Knopf zum Ein- und Ausklappen, Pfadzeile"
    " der Oberteams, Kennzeichen und mehreren Aktionen. Hier aus Liste, Badge und Icon-Buttons zusammengesetzt;"
    " die Einrückung nutzt {space.6}, ein eigenes Maß gibt es nicht. S9 meldet bereits die Listenzeile mit Aktion.",
    "· Symbole: Der Symbolsatz kennt kein Symbol für „Unter-Team anlegen“ (hier „plus“ wie bei „Team anlegen“,"
    " nur der aria-label unterscheidet sie; Vorschlag: Lucide „folder-plus“ oder „git-branch-plus“) und keines für"
    " „Löschen“ (Story 12; Vorschlag „trash-2“). Gebraucht werden sie in Ticket 191 (Unter-Team anlegen) und Ticket 196"
    " (Löschen). Auch für das Ein- und Ausklappen fehlen Symbole (Vorschlag Lucide „chevron-down“ und"
    " „chevron-right“; hier der Winkel aus dem Auswahlfeld in S105 und ein gespiegelter Nachbau, Ticket 190).",
    "· Baum-Semantik: Die Basiskomponenten kennen keine verschachtelte Liste mit Ebenenangabe (aria-level).",
    "· Warnung-Alert: weiter ohne Token border.warning, Rahmen ersatzweise {border.default} (wie S105 und S29).",
])

CANVAS_NOTES = [
    "Story 10 „Unter-Teams anlegen und Team-Baum anzeigen“ (Ticket 10). Zu sehen: Team-Baum (Normal, Leer, Laden,"
    " Fehler) mit Zeilen mit und ohne Mitgliedschaft, einklappbaren Unter-Teams und der Dialog „Unter-Team anlegen“ (Normal, Feldfehler, Laden,"
    " Speichern fehlgeschlagen, Ohne Berechtigung). Nicht Teil: Löschen (Story 12), Verschieben von Teams.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}.",
    MISSING,
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


def layout_line(screen, bp):
    first = "%s: Seite {bg.page}; Rand oben {%s}" % (bp["range"], bp["top"])
    if not screen.get("page"):
        return first
    if s9.is_mobile(bp):
        return first + "; Inhalt füllt die Breite, seitlich {%s}" % bp["side"]
    return first + "; Inhalt fest {size.text-max} breit und mittig"


def notes_text(screen, bp):
    return "\n".join("· " + n for n in [layout_line(screen, bp)] + screen["notes"])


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

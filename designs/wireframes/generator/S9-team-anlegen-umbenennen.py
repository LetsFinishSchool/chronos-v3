"""Wireframe zu Story 9 „Team anlegen und umbenennen“ (Task 128).

Dieses Skript ist die Quelle von S9-team-anlegen-umbenennen.excalidraw und S9-team-anlegen-umbenennen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Bausteine (App-Rahmen, Button, Feldrahmen, Alert, Ladeliste, Initiale) kommen aus dem Skript
S105-basiskomponenten.py; der Rahmen steht hier als Platzhalter mit seinem Namen, der Inhalt mittig in
size.content-max (Angleichung an die Richtung „Lagerfeuer“, Task 229).

Aufruf: python3 -I designs/wireframes/generator/S9-team-anlegen-umbenennen.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import ANNOTATION_TEXT, CHROME_TEXT, Wireframe, measure_text, wrap  # noqa: E402

_spec = importlib.util.spec_from_file_location("s105", os.path.join(GENERATOR_DIR, "S105-basiskomponenten.py"))
s105 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(s105)

T = s105.T
Pen = s105.Pen
BREAKPOINTS = [dict(bp, top="space.8" if bp["name"] == "Mobil" else "space.16") for bp in s105.BREAKPOINTS]
FRAME_TOP = "space.8"  # Abstand zwischen Kopfzeile oder Seitenrand und Inhalt im App-Rahmen

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_ERROR = s105.ALERT_VARIANTS[3]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]

BTN_CREATE = dict(PRIMARY, key="teams.create", sample="Team anlegen", icon="plus")
BTN_CREATE_FIRST = dict(PRIMARY, key="teams.empty.create", sample="Erstes Team anlegen", icon="plus")
BTN_RENAME = dict(SECONDARY, key="team.rename", sample="Umbenennen", icon="pencil", icon_only=True)
BTN_RETRY = dict(SECONDARY, key="teams.retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_CANCEL = SECONDARY
BTN_SUBMIT_CREATE = dict(PRIMARY, key="team.create.submit", sample="Anlegen", icon="plus")
BTN_SUBMIT_RENAME = dict(PRIMARY, key="team.rename.submit", sample="Speichern", icon="check")

TEAMS = ["Leitungsteam", "Jugendkreis", "Technik"]
NAME_FIELD = dict(hint="Höchstens 32 Zeichen.", error="Der Name darf höchstens 32 Zeichen lang sein.")
TOO_LONG_NAME = "Leitungsteam der Gemeinde Sankt Johannes"
RENAME_NAME = "Jugendkreis"

CAPTION_HEIGHT = s105.CAPTION_HEIGHT
ROW_GAP = 40
SCREEN_BOTTOM = T.px("space.8")
ANNOTATION_GAP = s105.ANNOTATION_GAP
ANNOTATION_WIDTH = s105.ANNOTATION_WIDTH
FRAME_GAP = s105.FRAME_GAP
FRAME_PADDING = s105.FRAME_PADDING
NOTE_SIZE = s105.NOTE_SIZE
NOTE_LINE = s105.NOTE_LINE
NOTE_PADDING = s105.NOTE_PADDING
CANVAS_WIDTH = s105.CANVAS_WIDTH


def button(pen, variant, state, x, y):
    return s105.draw_button(variant, state)(pen, x, y)


def button_width(variant, state="normal"):
    return button(Pen(), variant, state, 0, 0)[0]


def content_width(bp):
    return min(bp["width"] - 2 * T.px(bp["side"]), T.px("size.text-max"))


def is_mobile(bp):
    return bp["name"] == "Mobil"


# --- Seite Teamliste --------------------------------------------------

def draw_header(pen, x, y, width, bp, create_state="normal"):
    """Überschrift mit „Team anlegen“ rechts daneben; auf Mobil nur das Symbol, damit nichts umbricht."""
    create = dict(BTN_CREATE, icon_only=True) if is_mobile(bp) else BTN_CREATE
    w, h = pen.text(x, y, "Meine Teams", "heading-h1", "text.primary", width=width)
    bw, bh = button(Pen(), create, "normal", 0, 0)
    button(pen, create, create_state, x + width - bw, y + (h - bh) / 2)
    return h


def draw_team_list(pen, x, y, width):
    pad = T.px("space.4")
    button_h = button(Pen(), BTN_RENAME, "normal", 0, 0)[1]
    row_h = button_h + 2 * T.px("space.3")
    pen.rect(x, y, width, row_h * len(TEAMS), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    bw = button_width(BTN_RENAME)
    name_left = pad + s105.AVATAR_SIZE + T.px("space.3")
    for i, name in enumerate(TEAMS):
        top = y + i * row_h
        if i:
            pen.line(x, top, x + width, top, T.color("border.default"))
        s105.draw_avatar(pen, x + pad, top + (row_h - s105.AVATAR_SIZE) / 2, name)
        _, th = Pen().text(0, 0, name, "body-m-semibold", "text.primary")
        pen.text(x + name_left, top + (row_h - th) / 2, name, "body-m-semibold", "text.primary",
                 width=width - name_left - 2 * pad - bw)
        button(pen, BTN_RENAME, "normal", x + width - T.px("space.2") - bw, top + T.px("space.3"))
    return width, row_h * len(TEAMS)


def draw_empty(pen, x, y, width):
    pad = T.px("space.4")
    text = "Du bist noch in keinem Team."
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    bh = button(Pen(), BTN_CREATE_FIRST, "normal", 0, 0)[1]
    h = 2 * pad + th + T.px("space.4") + bh
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.2xl"))
    pen.text(x + pad, y + pad, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    button(pen, BTN_CREATE_FIRST, "normal", x + pad, y + pad + th + T.px("space.4"))
    return width, h


def draw_alert(pen, x, y, width, variant, sample, closable):
    return s105.draw_alert(dict(variant, sample=sample), closable, width)(pen, x, y)


def stack(pen, x, y, parts):
    """Zeichnet Teile untereinander (Abstand space.6) und gibt die Gesamthöhe zurück."""
    top = y
    for i, part in enumerate(parts):
        if i:
            y += T.px("space.6")
        y += part(pen, x, y)
    return y - top


def page_list(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp),
            lambda pen, x, y: draw_team_list(pen, x, y, width)[1]]


def page_renamed(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp),
            lambda pen, x, y: draw_alert(pen, x, y, width, ALERT_SUCCESS, "Team umbenannt", True)[1],
            lambda pen, x, y: draw_team_list(pen, x, y, width)[1]]


def page_empty(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp),
            lambda pen, x, y: draw_empty(pen, x, y, width)[1]]


def page_loading(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp, "deaktiviert"),
            lambda pen, x, y: s105.draw_list("laden", width)(pen, x, y)[1]]


def page_error(width, bp):
    def error(pen, x, y):
        _, ah = draw_alert(pen, x, y, width, ALERT_ERROR, "Die Teams konnten nicht geladen werden.", False)
        _, bh = button(pen, BTN_RETRY, "normal", x, y + ah + T.px("space.4"))
        return ah + T.px("space.4") + bh
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp), error]


MIN_FRAME_HEIGHT = 440


def frame_height(bp, content_bottom):
    """Höhe des Bildschirms: Inhalt plus Platz unter der Leiste bzw. am Seitenende, mindestens MIN_FRAME_HEIGHT."""
    inset = SCREEN_BOTTOM
    if s105.frame_kind(bp["width"]) == "bar":
        inset += s105.BAR_HEIGHT + 2 * s105.FLOAT_GAP
    return max(MIN_FRAME_HEIGHT, content_bottom + inset)


def framed_screen(parts_factory, active="teams", max_width=None):
    """Seite im App-Rahmen (Platzhalter, S105), Inhalt mittig in size.content-max oder max_width (px); active:
    Navigationspunkt."""
    def draw(pen, x, y, bp):
        _, (ax, ay, aw, _) = s105.draw_app_frame(bp["width"], 1000, "in", active)
        column = min(aw - 2 * T.px(bp["side"]), max_width or T.px("size.content-max"))
        parts = parts_factory(column, bp)
        top = ay + T.px(FRAME_TOP)
        height = frame_height(bp, top + stack(Pen(), 0, 0, parts))
        draw_frame, _ = s105.draw_app_frame(bp["width"], height, "in", active)
        draw_frame(pen, x, y)
        stack(pen, x + ax + (aw - column) / 2, y + top, parts)
        return height
    return draw


def framed_dialog(inner, active="teams"):
    """Dialog über der Seite im App-Rahmen: Sheet unten, Dialog mittig; die Abdunklung ist nicht gezeichnet."""
    def draw(pen, x, y, bp):
        content = inner(Pen(), 0, 0, bp)
        height = max(MIN_FRAME_HEIGHT, content)
        s105.draw_app_frame(bp["width"], height, "in", active)[0](pen, x, y)
        shift = height - content if is_mobile(bp) else (height - content) / 2
        inner(pen, x, y + shift, bp)
        return height
    return draw


# --- Dialoge ----------------------------------------------------------

def draw_name_field(pen, x, y, width, state, value, value_color):
    """Textfeld „Name“; state: Normal, Fokus, deaktiviert oder Fehler; darunter Hinweistext oder Fehlermeldung."""
    gap = T.px("space.1")
    disabled = state == "deaktiviert"
    cy = y + pen.text(x, y, "Name", "body-s-semibold", "text.muted" if disabled else "text.primary")[1] + gap
    s105.draw_control_box(pen, x, cy, width, s105.CONTROL_HEIGHT, state)
    pen.text(x + T.px("space.3"), cy + (s105.CONTROL_HEIGHT - 24) / 2,
             fit_one_line(value, width - 2 * T.px("space.3")), "body-m-regular",
             "text.muted" if disabled else value_color)
    cy += s105.CONTROL_HEIGHT
    message_state = "Fehler" if state == "Fehler" else "mit Hinweistext"
    cy += gap + s105.draw_message(pen, x, cy + gap, width, NAME_FIELD, message_state)
    return width, cy - y


def fit_one_line(text, width):
    """Kürzt den Text mit „…“, bis er einzeilig in die Breite passt (ein Eingabefeld scrollt, statt umzubrechen)."""
    while len(text) > 1 and Pen().text(0, 0, text, "body-m-regular", "text.primary")[0] > width:
        text = text[:-2].rstrip() + "…"
    return text


def dialog_screen(title, field, buttons, alert=None):
    """field: (Feldzustand, Wert, Wertfarbe); alert: Text eines Alerts über den Aktionen.

    Auf Mobil ein Bottom Sheet am unteren Rand, sonst ein Dialog in der Mitte.
    """
    busy = any(state == "laden" for _, state in buttons)

    def draw(pen, x, y, bp):
        mobile = is_mobile(bp)
        width = bp["width"] if mobile else content_width(bp)
        left = x if mobile else x + (bp["width"] - width) / 2

        def body(p, bx, by, bw):
            _, fh = draw_name_field(p, bx, by, bw, *field)
            if alert:
                _, ah = draw_alert(p, bx, by + fh + T.px("space.4"), bw, ALERT_ERROR, alert, False)
                fh += T.px("space.4") + ah
            return fh
        top = T.px("space.12") if mobile else T.px(bp["top"])
        _, h = s105.draw_overlay(pen, left, y + top, width, title, body, buttons, sheet=mobile, busy=busy)
        return top + h + (0 if mobile else top)
    return draw


def framed_dialog_screen(*args, active="teams", **kwargs):
    return framed_dialog(dialog_screen(*args, **kwargs), active)


FOCUS_CREATE = ("Fokus", "Name des Teams", "text.muted")
ERROR_CREATE = ("Fehler", TOO_LONG_NAME, "text.primary")
FILLED_RENAME = ("Fokus", RENAME_NAME, "text.primary")
ERROR_RENAME = ("Fehler", TOO_LONG_NAME, "text.primary")

def actions(submit, state="normal"):
    """Abbrechen und Haupt-Button; während des Speicherns ist Abbrechen deaktiviert."""
    return [(BTN_CANCEL, "deaktiviert" if state == "laden" else "normal"), (submit, state)]


# --- Zustände (Zeilen im Rahmen) --------------------------------------

HEADER_NOTE = ("Seitenkopf: h1 teams.title „Meine Teams“ ({typography.style.heading-h1}, {text.primary}); rechts"
               " daneben Button primär teams.create „Team anlegen“ mit Plus-Symbol. Auf Mobil nur das Symbol"
               " (Icon-Button, {size.control} im Quadrat, aria-label aus teams.create), ab Tablet Symbol und Text. Der Button"
               " steht in allen Zuständen der Liste.")
DIALOG_NOTE = ("Mobil: Bottom Sheet am unteren Rand (Griff, volle Breite, Innenabstand {space.6}). Ab Tablet:"
               " Dialog höchstens {size.text-max} breit in der Mitte. Beide aus S105 (Overlay).")

SCREENS = [
    dict(caption="Teamliste · Zustand Normal (gefüllt)", draw=framed_screen(page_list), notes=[
        HEADER_NOTE,
        "Liste: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trenner {border.default};"
        " Zeilenhöhe 68 px (Button 44 px + 2 × {space.3}), seitlich {space.4}.",
        "Zeile: Initiale des Teams (aus S105, {space.10} groß) und Teamname ({typography.style.body-m-semibold},"
        " {text.primary}) links, rechts Icon-Button sekundär team.rename mit Stift (aria-label „Umbenennen“) auf"
        " allen Breiten. Die Zeile ist nicht anklickbar; nur der Icon-Button öffnet den Dialog.",
        "Die Liste zeigt nur Teams, deren Mitglied die Person ist. Zeilen mit Aktion kennt die Basiskomponente"
        " Liste (S105) nicht (siehe Anmerkungen oben).",
    ]),
    dict(caption="Teamliste · Zustand Normal (nach Umbenennen: Statusmeldung)", draw=framed_screen(page_renamed),
         notes=[
             HEADER_NOTE,
             "Statusmeldung team.renamed „Team umbenannt“: Alert Erfolg mit Schließen (S105), Fläche"
             " {bg.success-subtle}, Rahmen {border.success}, Symbol {text.success}; role=status, Abstand"
             " {space.6}.",
             "Der Dialog ist geschlossen, die Liste zeigt den neuen Namen. Fokus zurück auf den Stift der Zeile."
             " Ob die Meldung von selbst verschwindet, legt das Wireframe nicht fest.",
         ]),
    dict(caption="Teamliste · Zustand Leer", draw=framed_screen(page_empty), notes=[
        HEADER_NOTE,
        "Leerzustand: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.4};"
        " Text teams.empty.text „Du bist noch in keinem Team.“ ({typography.style.body-m-regular},"
        " {text.muted}), darunter Button primär teams.empty.create „Erstes Team anlegen“ mit Plus-Symbol.",
        "Beide Buttons öffnen denselben Dialog; der im Kopf bleibt, damit die Kopfzeile in allen Zuständen gleich ist.",
        "Die Basiskomponente Liste kennt nur einen Leertext ohne Aktion (siehe Anmerkungen oben).",
    ]),
    dict(caption="Teamliste · Zustand Laden", draw=framed_screen(page_loading), notes=[
        "Liste laden (S105): teams.loading „Lädt …“ (role=status, {typography.style.body-s-regular},"
        " {text.muted}) und Platzhalterbalken in {bg.muted}. Kein Spinner.",
        "Der Button „Team anlegen“ im Kopf ist deaktiviert ({bg.muted}, {text.muted}, {border.default}), bis die"
        " Liste da ist: erst dann steht fest, ob „Erstes Team anlegen“ erscheint.",
    ]),
    dict(caption="Teamliste · Zustand Fehler (Laden fehlgeschlagen)", draw=framed_screen(page_error), notes=[
        HEADER_NOTE,
        "Alert Fehler ohne Schließen (S105): teams.error „Die Teams konnten nicht geladen werden.“,"
        " Fläche {bg.danger-subtle}, Rahmen {border.danger}, Text {text.danger}.",
        "Button sekundär teams.retry „Erneut versuchen“ mit Symbol (Pfeil im Kreis) im Abstand {space.4} unter"
        " dem Alert lädt die Liste neu; dabei erscheint wieder der Zustand Laden.",
    ]),
    dict(caption="Dialog Team anlegen · Zustand Normal", draw=framed_dialog_screen(
        "Team anlegen", FOCUS_CREATE, actions(BTN_SUBMIT_CREATE)), notes=[
        DIALOG_NOTE,
        "Titel team.create.title „Team anlegen“ ({typography.style.heading-h2}), Schließen dialog.close."
        " Textfeld team.name.label „Name“ mit Hinweistext team.name.hint „Höchstens 32 Zeichen.“"
        " ({text.secondary}); Fokus beim Öffnen auf dem Feld ({focus.ring}), nicht auf einem Button.",
        "Aktionen rechtsbündig, Abstand {space.2}: Button sekundär button.cancel „Abbrechen“ (ohne Symbol, das Symbol x gehört dem Schließen-Knopf) und"
        " Button primär team.create.submit „Anlegen“ mit Plus. Danach ist die Person Mitglied des neuen Teams.",
        "Fokus bleibt im Dialog gefangen, Escape schließt; die Seite dahinter ist inaktiv (inert).",
    ]),
    dict(caption="Dialog Team anlegen · Zustand Fehler (Feld)", draw=framed_dialog_screen(
        "Team anlegen", ERROR_CREATE, actions(BTN_SUBMIT_CREATE)), notes=[
        DIALOG_NOTE,
        "Feldfehler: Rahmen {border.danger} 2 px, darunter Symbol und Meldung team.name.error.too-long"
        " „Der Name darf höchstens 32 Zeichen lang sein.“ in {text.danger}; per aria-describedby am Feld.",
        "Dasselbe Muster für einen leeren Namen: team.name.error.required „Bitte einen Namen eingeben.“",
        "Der Dialog bleibt offen und das Feld behält den Wert (hier 40 Zeichen; das Feld zeigt nur den Anfang)."
        " Geprüft wird beim Absenden.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Normal", draw=framed_dialog_screen(
        "Team umbenennen", FILLED_RENAME, actions(BTN_SUBMIT_RENAME)), notes=[
        DIALOG_NOTE,
        "Wie „Team anlegen“, aber Titel team.rename.title „Team umbenennen“ und Aktion Button primär"
        " team.rename.submit „Speichern“ mit Haken.",
        "Das Feld ist mit dem aktuellen Namen vorbelegt ({text.primary}, Fokus auf dem Feld).",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Fehler (Feld)", draw=framed_dialog_screen(
        "Team umbenennen", ERROR_RENAME, actions(BTN_SUBMIT_RENAME)), notes=[
        DIALOG_NOTE,
        "Feldfehler wie beim Anlegen: team.name.error.too-long, Rahmen {border.danger} 2 px, Text"
        " {text.danger}.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Laden (Speichern läuft)", draw=framed_dialog_screen(
        "Team umbenennen", ("deaktiviert", RENAME_NAME, "text.primary"),
        actions(BTN_SUBMIT_RENAME, "laden")), notes=[
        DIALOG_NOTE,
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy) ohne Symbol; Abbrechen, Feld und Schließen-Knopf"
        " sind deaktiviert ({bg.muted}, {text.muted}, {border.default}); Escape und Wischen wirken nicht."
        " Gilt ebenso beim Anlegen.",
        "Die Seite dahinter ist inaktiv, die Buttons der Liste sind damit ebenfalls nicht bedienbar.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Fehler (Speichern fehlgeschlagen)", draw=framed_dialog_screen(
        "Team umbenennen", ("Normal", RENAME_NAME, "text.primary"), actions(BTN_SUBMIT_RENAME),
        alert="Das Team konnte nicht gespeichert werden. Bitte erneut versuchen."), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen (S105) team.save.error im Dialog über den Aktionen, Abstand {space.4}; alle"
        " Bedienelemente sind wieder aktiv.",
        "Der Dialog bleibt offen, der Name bleibt stehen; „Speichern“ versucht es erneut. Gilt ebenso beim"
        " Anlegen.",
    ]),
]

NOT_APPLICABLE = [
    "Ohne Berechtigung: nicht zutreffend. Alle Mitglieder eines Teams sind gleichberechtigt (M-002), und die"
    " Liste zeigt nur eigene Teams; jede Person darf ein Team anlegen. Bis zur Anmeldung (Ticket 29) gilt ein"
    " fester Test-Principal.",
]

MISSING = "\n".join([
    "Für Story 9 im Design-System (Wireframe S105) ergänzt: Button mit Icon, Icon-Button, Bottom Sheet und"
    " gemeinsamer Overlay-Zeichner (Dialog und Sheet); Buttonbreite berücksichtigt die Schriftmessung.",
    "Weiter fehlend (Meldung für einen eigenen Design-System-Task):",
    "· Listenzeile mit Aktion: die Liste aus S105 kennt nur Titel und Angabe. Hier: Initiale und Name links,"
    " Icon-Button rechts, Zeilenhöhe 68 px.",
    "· Seitenkopf mit Hauptaktion: h1 plus Button, kein eigener Baustein. Hier: nebeneinander, auf Mobil nur Symbol.",
    "· Leerzustand mit Aktion: die Liste zeigt nur einen Leertext. Hier: Rahmen {bg.surface} mit Text und Button.",
    "· Dialog mit Formular: der Dialog aus S105 zeigt Text und zwei Aktionen. Hier: Textfeld statt Text,"
    " Fokus beim Öffnen auf dem Feld statt auf dem ersten Button.",
    "· Abdunklung hinter Dialog und Sheet ({overlay.scrim}, nicht gezeichnet), Spinner, Zeichenzähler am Feld,"
    " Meldung, die von selbst verschwindet.",
])

CANVAS_NOTES = [
    "Story 9 „Team anlegen und umbenennen“ (Ticket 9). Zu sehen: Teamliste (Normal, Leer, Laden, Fehler),"
    " Dialoge „Team anlegen“ und „Team umbenennen“ mit Feldfehler (höchstens 32 Zeichen), Statusmeldung"
    " „Team umbenannt“. Nicht Teil: Unter-Teams, Löschen.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Komponenten aus dem Wireframe S105 (Icons, Icon-Button und Bottom Sheet dort ergänzt); der App-Rahmen mit"
    " Navigation ist ein Platzhalter aus S105 (Angleichung an die Richtung „Lagerfeuer“, Task 229).",
    MISSING,
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


NAV_LABELS = {"teams": "Teams", "termine": "Termine"}


def frame_line(bp, dialog, active="teams", column="{size.content-max}"):
    """Erste Anmerkung je Rahmen: Seite im App-Rahmen mit aktivem Navigationspunkt, Inhaltsbreite und Rändern."""
    return ("%s: Seite {bg.page} mit App-Rahmen (Platzhalter, Komponente aus S105; Navigationspunkt %s aktiv),"
            " Inhalt mittig in höchstens %s; Rand oben {%s}, seitlich {%s}"
            % (bp["range"], NAV_LABELS[active], column, bp["top"] if dialog else FRAME_TOP, bp["side"]))


def notes_text(screen, bp):
    first = frame_line(bp, "Dialog" in screen["caption"])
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
        screen["draw"](pen, x, top, bp)
        text = notes_text(screen, bp)
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, text, NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = top + max(height, notes_height(screen, bp)) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S9-team-anlegen-umbenennen", "chronos-v3/designs/wireframes/generator/S9-team-anlegen-umbenennen.py")
    wf.text(0, 0, "S9 Team anlegen und umbenennen: Wireframe zu Ticket 9 (Task 128, angepasst in Task 229)", 28, 36, CHROME_TEXT)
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

"""Wireframe zu Story 9 „Team anlegen und umbenennen“ (Task 128).

Dieses Skript ist die Quelle von S9-team-anlegen-umbenennen.excalidraw und S9-team-anlegen-umbenennen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Bausteine (Button, Feldrahmen, Alert, Ladeliste) kommen aus dem Skript S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S9-team-anlegen-umbenennen.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import ANNOTATION_TEXT, CHROME_STROKE, CHROME_TEXT, Wireframe, measure_text, wrap  # noqa: E402

_spec = importlib.util.spec_from_file_location("s105", os.path.join(GENERATOR_DIR, "S105-basiskomponenten.py"))
s105 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(s105)

T = s105.T

_button_size = s105.button_size
LABEL_RENDER_FACTOR = 1.15


def button_size(label):
    """Die geschätzte Textbreite ist für „Umbenennen“ in der SVG zu knapp; der Button wächst um den Messfehler."""
    w, h = _button_size(label)
    padding = 2 * T.px("space.4")
    return (w - padding) * LABEL_RENDER_FACTOR + padding, h


s105.button_size = button_size
Pen = s105.Pen
BREAKPOINTS = [dict(bp, top="space.8" if bp["name"] == "Mobil" else "space.16") for bp in s105.BREAKPOINTS]

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_ERROR = s105.ALERT_VARIANTS[3]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]

BTN_CREATE = dict(PRIMARY, key="teams.create", sample="Team anlegen")
BTN_CREATE_FIRST = dict(PRIMARY, key="teams.empty.create", sample="Erstes Team anlegen")
BTN_RENAME = dict(SECONDARY, key="team.rename", sample="Umbenennen")
BTN_RETRY = dict(SECONDARY, key="teams.retry", sample="Erneut versuchen")
BTN_CANCEL = SECONDARY
BTN_SUBMIT_CREATE = dict(PRIMARY, key="team.create.submit", sample="Anlegen")
BTN_SUBMIT_RENAME = dict(PRIMARY, key="team.rename.submit", sample="Speichern")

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


# --- Seite Teamliste --------------------------------------------------

def draw_header(pen, x, y, width, create=True):
    """Überschrift; der Button steht rechts daneben, wenn er passt, sonst darunter."""
    w, h = pen.text(x, y, "Meine Teams", "heading-h1", "text.primary", width=width)
    if not create:
        return h
    bw, bh = button(Pen(), BTN_CREATE, "normal", 0, 0)
    if w + T.px("space.4") + bw <= width:
        button(pen, BTN_CREATE, "normal", x + width - bw, y + (h - bh) / 2)
        return h
    gap = T.px("space.2")
    button(pen, BTN_CREATE, "normal", x, y + h + gap)
    return h + gap + bh


def draw_team_list(pen, x, y, width):
    pad = T.px("space.4")
    button_h = button(Pen(), BTN_RENAME, "normal", 0, 0)[1]
    row_h = button_h + 2 * T.px("space.2")
    pen.rect(x, y, width, row_h * len(TEAMS), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.lg"))
    bw = button_width(BTN_RENAME)
    for i, name in enumerate(TEAMS):
        top = y + i * row_h
        if i:
            pen.line(x, top, x + width, top, T.color("border.default"))
        _, th = Pen().text(0, 0, name, "body-m-regular", "text.primary")
        pen.text(x + pad, top + (row_h - th) / 2, name, "body-m-regular", "text.primary", width=width - 3 * pad - bw)
        button(pen, BTN_RENAME, "normal", x + width - pad - bw, top + T.px("space.2"))
    return width, row_h * len(TEAMS)


def draw_empty(pen, x, y, width):
    pad = T.px("space.4")
    text = "Du bist noch in keinem Team."
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    bh = button(Pen(), BTN_CREATE_FIRST, "normal", 0, 0)[1]
    h = 2 * pad + th + T.px("space.4") + bh
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.lg"))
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


def page_list(width):
    return [lambda pen, x, y: draw_header(pen, x, y, width),
            lambda pen, x, y: draw_team_list(pen, x, y, width)[1]]


def page_renamed(width):
    return [lambda pen, x, y: draw_header(pen, x, y, width),
            lambda pen, x, y: draw_alert(pen, x, y, width, ALERT_SUCCESS, "Team umbenannt", True)[1],
            lambda pen, x, y: draw_team_list(pen, x, y, width)[1]]


def page_empty(width):
    return [lambda pen, x, y: draw_header(pen, x, y, width, create=False),
            lambda pen, x, y: draw_empty(pen, x, y, width)[1]]


def page_loading(width):
    return [lambda pen, x, y: draw_header(pen, x, y, width, create=False),
            lambda pen, x, y: s105.draw_list("laden", width)(pen, x, y)[1]]


def page_error(width):
    def error(pen, x, y):
        _, ah = draw_alert(pen, x, y, width, ALERT_ERROR, "Die Teams konnten nicht geladen werden.", False)
        _, bh = button(pen, BTN_RETRY, "normal", x, y + ah + T.px("space.4"))
        return ah + T.px("space.4") + bh
    return [lambda pen, x, y: draw_header(pen, x, y, width, create=False), error]


def page_screen(parts_factory):
    def draw(pen, x, y, bp):
        width = content_width(bp)
        return T.px(bp["top"]) + stack(pen, x + T.px(bp["side"]), y + T.px(bp["top"]), parts_factory(width))
    return draw


# --- Dialoge ----------------------------------------------------------

def fit_one_line(text, width):
    """Kürzt den Text mit „…“, bis er einzeilig in die Breite passt (ein Eingabefeld scrollt, statt umzubrechen)."""
    while len(text) > 1 and Pen().text(0, 0, text, "body-m-regular", "text.primary")[0] > width:
        text = text[:-2].rstrip() + "…"
    return text


def draw_name_field(pen, x, y, width, state, value, value_color):
    """Textfeld „Name“; state: Normal, Fokus oder Fehler; darunter Hinweistext oder Fehlermeldung."""
    gap = T.px("space.1")
    cy = y + pen.text(x, y, "Name", "body-s-semibold", "text.primary")[1] + gap
    s105.draw_control_box(pen, x, cy, width, s105.CONTROL_HEIGHT, state)
    pen.text(x + T.px("space.3"), cy + (s105.CONTROL_HEIGHT - 24) / 2,
             fit_one_line(value, width - 2 * T.px("space.3")), "body-m-regular", value_color)
    cy += s105.CONTROL_HEIGHT
    message_state = "Fehler" if state == "Fehler" else "mit Hinweistext"
    cy += gap + s105.draw_message(pen, x, cy + gap, width, NAME_FIELD, message_state)
    return width, cy - y


def draw_dialog(pen, x, y, width, title, body, buttons):
    """Dialog mit Titel, Schließen-Knopf, Inhalt und rechtsbündigen Aktionen; gibt (Breite, Höhe) zurück."""
    pad = T.px("space.6")
    close_size = T.px("space.10")
    inner = width - 2 * pad
    title_w = inner - close_size - T.px("space.2")
    _, title_h = Pen().text(0, 0, title, "heading-h2", "text.primary", width=title_w)
    head_h = max(title_h, close_size)
    body_y = y + pad + head_h + T.px("space.3")
    body_h = body(Pen(), 0, 0, inner)
    button_h = button(Pen(), PRIMARY, "normal", 0, 0)[1]
    h = (body_y - y) + body_h + T.px("space.6") + button_h + pad
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.lg"))
    pen.text(x + pad, y + pad, title, "heading-h2", "text.primary", width=title_w)
    bx, by = x + width - pad - close_size, y + pad
    pen.rect(bx, by, close_size, close_size, stroke=T.color("border.control"), radius=T.px("radius.md"))
    pen.cross(bx + close_size / 2, by + close_size / 2, 5, T.color("text.secondary"))
    body(pen, x + pad, body_y, inner)
    right = x + width - pad
    for variant, state in reversed(buttons):
        bw = button_width(variant, state)
        right -= bw
        button(pen, variant, state, right, body_y + body_h + T.px("space.6"))
        right -= T.px("space.2")
    return width, h


def dialog_screen(title, field, buttons, alert=None):
    """field: (Feldzustand, Wert, Wertfarbe); alert: Text eines Alerts über den Aktionen."""
    def draw(pen, x, y, bp):
        full = bp["name"] == "Mobil"
        width = bp["width"] if full else content_width(bp)
        left = x if full else x + (bp["width"] - width) / 2

        def body(p, bx, by, bw):
            _, fh = draw_name_field(p, bx, by, bw, *field)
            if alert:
                _, ah = draw_alert(p, bx, by + fh + T.px("space.4"), bw, ALERT_ERROR, alert, False)
                fh += T.px("space.4") + ah
            return fh
        top = T.px(bp["top"])
        _, h = draw_dialog(pen, left, y + top, width, title, body, buttons)
        return top + h
    return draw


FOCUS_CREATE = ("Fokus", "Name des Teams", "text.muted")
ERROR_CREATE = ("Fehler", TOO_LONG_NAME, "text.primary")
FILLED_RENAME = ("Fokus", RENAME_NAME, "text.primary")
ERROR_RENAME = ("Fehler", TOO_LONG_NAME, "text.primary")
CANCEL_AND = lambda submit, state="normal": [(BTN_CANCEL, "normal"), (submit, state)]  # noqa: E731

# --- Zustände (Zeilen im Rahmen) --------------------------------------

LIST_NOTES = [
    "Seitenkopf: h1 teams.title „Meine Teams“ ({typography.style.heading-h1}, {text.primary}); Button primär"
    " teams.create „Team anlegen“ rechts daneben, wenn er passt, sonst darunter im Abstand {space.2}.",
]

SCREENS = [
    dict(caption="Teamliste · Zustand Normal (gefüllt)", draw=page_screen(page_list), notes=LIST_NOTES + [
        "Liste: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Trenner {border.default};"
        " Zeilenhöhe 56 px (Button 40 px + 2 × {space.2}), seitlich {space.4}.",
        "Zeile: Teamname ({typography.style.body-m-regular}, {text.primary}) links, Button sekundär team.rename"
        " „Umbenennen“ rechts. Die Zeile ist nicht anklickbar; nur der Button löst den Dialog aus.",
        "Die Liste zeigt nur Teams, deren Mitglied die Person ist. Zeilen mit Aktion kennt die Basiskomponente"
        " Liste (Wireframe S105) nicht (siehe Anmerkungen oben).",
    ]),
    dict(caption="Teamliste · Zustand Normal (nach Umbenennen: Statusmeldung)", draw=page_screen(page_renamed),
         notes=LIST_NOTES + [
             "Statusmeldung team.renamed „Team umbenannt“: Alert Erfolg mit Schließen (S105), Fläche"
             " {bg.success-subtle}, Rahmen {border.success}, Text Symbol {text.success}; role=status, Abstand"
             " zur Umgebung {space.6}.",
             "Der Dialog ist geschlossen, die Liste zeigt den neuen Namen. Fokus zurück auf den Button"
             " „Umbenennen“ der Zeile. Ob die Meldung von selbst verschwindet, legt das Wireframe nicht fest.",
         ]),
    dict(caption="Teamliste · Zustand Leer", draw=page_screen(page_empty), notes=[
        "Leerzustand: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Innenabstand {space.4};"
        " Text teams.empty.text „Du bist noch in keinem Team.“ ({typography.style.body-m-regular},"
        " {text.muted}), darunter Button primär teams.empty.create „Erstes Team anlegen“.",
        "Der Button „Team anlegen“ im Seitenkopf entfällt, damit es nur eine Hauptaktion gibt.",
        "Die Basiskomponente Liste kennt nur einen Leertext ohne Aktion (siehe Anmerkungen oben).",
    ]),
    dict(caption="Teamliste · Zustand Laden", draw=page_screen(page_loading), notes=[
        "Liste laden (S105): teams.loading „Lädt …“ (role=status, {typography.style.body-s-regular},"
        " {text.muted}) und Platzhalterbalken in {bg.muted}. Kein Spinner.",
        "Der Button „Team anlegen“ fehlt, bis die Liste da ist: erst danach steht fest, ob die leere Ansicht"
        " mit „Erstes Team anlegen“ erscheint.",
    ]),
    dict(caption="Teamliste · Zustand Fehler (Laden fehlgeschlagen)", draw=page_screen(page_error), notes=[
        "Alert Fehler ohne Schließen (S105): teams.error „Die Teams konnten nicht geladen werden.“,"
        " Fläche {bg.danger-subtle}, Rahmen {border.danger}, Text {text.danger}.",
        "Button sekundär teams.retry „Erneut versuchen“ im Abstand {space.4} unter dem Alert lädt die Liste neu;"
        " dabei erscheint wieder der Zustand Laden.",
        "Der Button „Team anlegen“ fehlt wie beim Laden.",
    ]),
    dict(caption="Dialog Team anlegen · Zustand Normal", draw=dialog_screen(
        "Team anlegen", FOCUS_CREATE, CANCEL_AND(BTN_SUBMIT_CREATE)), notes=[
        "Dialog (S105): Titel team.create.title „Team anlegen“ ({typography.style.heading-h2}), Schließen"
        " dialog.close, Innenabstand {space.6}, Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}."
        " Mobil volle Breite, sonst höchstens {size.text-max} in der Mitte.",
        "Textfeld team.name.label „Name“ mit Hinweistext team.name.hint „Höchstens 32 Zeichen.“"
        " ({text.secondary}); Fokus beim Öffnen auf dem Feld ({focus.ring}), nicht auf einem Button.",
        "Aktionen rechtsbündig, Abstand {space.2}: Button sekundär button.cancel „Abbrechen“ und Button primär"
        " team.create.submit „Anlegen“. Danach ist die Person Mitglied des neuen Teams.",
        "Fokus bleibt im Dialog gefangen, Escape schließt; die Seite dahinter ist inaktiv (inert).",
    ]),
    dict(caption="Dialog Team anlegen · Zustand Fehler (Feld)", draw=dialog_screen(
        "Team anlegen", ERROR_CREATE, CANCEL_AND(BTN_SUBMIT_CREATE)), notes=[
        "Feldfehler: Rahmen {border.danger} 2 px, darunter Symbol und Meldung team.name.error.too-long"
        " „Der Name darf höchstens 32 Zeichen lang sein.“ in {text.danger}; per aria-describedby am Feld.",
        "Dasselbe Muster für einen leeren Namen: team.name.error.required „Bitte einen Namen eingeben.“",
        "Der Dialog bleibt offen und das Feld behält den Wert (hier 40 Zeichen; das Feld zeigt nur den Anfang)."
        " Geprüft wird beim Absenden.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Normal", draw=dialog_screen(
        "Team umbenennen", FILLED_RENAME, CANCEL_AND(BTN_SUBMIT_RENAME)), notes=[
        "Wie „Team anlegen“, aber Titel team.rename.title „Team umbenennen“ und Aktion Button primär"
        " team.rename.submit „Speichern“.",
        "Das Feld ist mit dem aktuellen Namen vorbelegt ({text.primary}, Fokus auf dem Feld).",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Fehler (Feld)", draw=dialog_screen(
        "Team umbenennen", ERROR_RENAME, CANCEL_AND(BTN_SUBMIT_RENAME)), notes=[
        "Feldfehler wie beim Anlegen: team.name.error.too-long, Rahmen {border.danger} 2 px, Text"
        " {text.danger}.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Laden (Speichern läuft)", draw=dialog_screen(
        "Team umbenennen", ("Normal", RENAME_NAME, "text.primary"),
        CANCEL_AND(BTN_SUBMIT_RENAME, "laden")), notes=[
        "Button primär zeigt button.loading „Lädt …“ (aria-busy), Klick ohne Wirkung; Farben wie normal, kein"
        " Spinner (S105). Gilt ebenso beim Anlegen.",
    ]),
    dict(caption="Dialog Team umbenennen · Zustand Fehler (Speichern fehlgeschlagen)", draw=dialog_screen(
        "Team umbenennen", ("Normal", RENAME_NAME, "text.primary"), CANCEL_AND(BTN_SUBMIT_RENAME),
        alert="Das Team konnte nicht gespeichert werden. Bitte erneut versuchen."), notes=[
        "Alert Fehler ohne Schließen (S105) team.save.error im Dialog über den Aktionen, Abstand {space.4}.",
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
    "Fehlt im Design-System (nicht erfunden, Meldung für einen eigenen Design-System-Task):",
    "· Listenzeile mit Aktion: die Liste aus S105 kennt nur Titel und Angabe. Hier: Name links, Button sekundär"
    " rechts, Zeilenhöhe 56 px.",
    "· Seitenkopf mit Hauptaktion: h1 plus Button, kein eigener Baustein. Hier: nebeneinander, wenn es passt.",
    "· Leerzustand mit Aktion: die Liste zeigt nur einen Leertext. Hier: Rahmen {bg.surface} mit Text und Button.",
    "· Dialog mit Formular: der Dialog aus S105 zeigt Text und zwei Aktionen. Hier: Textfeld statt Text,"
    " Fokus beim Öffnen auf dem Feld statt auf dem ersten Button.",
    "· Weiter ohne Token oder Komponente: Abdunklung hinter dem Dialog, Symbolsatz, Spinner, Zeichenzähler am"
    " Feld, Meldung, die von selbst verschwindet (alle wie in S105 vermerkt).",
])

CANVAS_NOTES = [
    "Story 9 „Team anlegen und umbenennen“ (Ticket 9). Zu sehen: Teamliste (Normal, Leer, Laden, Fehler),"
    " Dialoge „Team anlegen“ und „Team umbenennen“ mit Feldfehler (höchstens 32 Zeichen), Statusmeldung"
    " „Team umbenannt“. Nicht Teil: Unter-Teams, Löschen.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Komponenten aus dem Wireframe S105.",
    MISSING,
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp) + SCREEN_BOTTOM


def draw_breakpoint(wf, bp, x, y):
    na_text = "\n".join(NOT_APPLICABLE)
    na_height = len(wrap(na_text, bp["width"] - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE + 2 * NOTE_PADDING
    heights = [screen_height(s, bp) for s in SCREENS]
    frame_height = FRAME_PADDING + sum(caption_height(sc, bp) + h + ROW_GAP for sc, h in zip(SCREENS, heights)) + na_height + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], bp["width"]), x, y, bp["width"], frame_height)
    pen = Pen(wf, frame)
    row_y = y + FRAME_PADDING
    for screen, height in zip(SCREENS, heights):
        wf.text(x + FRAME_PADDING, row_y, screen["caption"], 16, 20, CHROME_TEXT, width=bp["width"] - 2 * FRAME_PADDING,
                frame=frame)
        top = row_y + caption_height(screen, bp)
        wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
        screen["draw"](pen, x, top, bp)
        notes = ["%s: Seite {bg.page}; Rand oben {%s}, seitlich {%s}" % (bp["range"], bp["top"], bp["side"])]
        text = "\n".join("· " + n for n in notes + screen["notes"])
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, text, NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = top + max(height, measure_text(text, NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S9-team-anlegen-umbenennen", "chronos-v3/designs/wireframes/generator/S9-team-anlegen-umbenennen.py")
    wf.text(0, 0, "S9 Team anlegen und umbenennen: Wireframe zu Ticket 9 (Task 128)", 28, 36, CHROME_TEXT)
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

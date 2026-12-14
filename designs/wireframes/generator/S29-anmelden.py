"""Wireframe Anmelden und Abmelden zur Story 29 (Task 155).

Dieses Skript ist die Quelle von S29-anmelden.excalidraw und S29-anmelden.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Button, Alert und der App-Rahmen (Kopfzeile, Navigation, Konto-Menü) stammen aus dem Wireframe S105
(S105-basiskomponenten.py); hier steht der Rahmen nur als Platzhalter mit seinem Namen.

Aufruf: python3 -I designs/wireframes/generator/S29-anmelden.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import (ANNOTATION_TEXT, CHROME_TEXT, Tokens, Wireframe,  # noqa: E402
                     measure_text, wrap)

# Der Dateiname von S105 enthält einen Bindestrich und ist deshalb nicht per import ladbar.
_spec = importlib.util.spec_from_file_location("s105", os.path.join(GENERATOR_DIR, "S105-basiskomponenten.py"))
S105 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S105)

T = Tokens()

CONTENT_MAX = "size.content-max"
BREAKPOINTS = [
    dict(name="Mobil", width=320, range="Mobil bis unter {breakpoint.tablet}", top="space.8", side="space.4"),
    dict(name="Tablet", width=T.px("breakpoint.tablet"), range="Tablet ab {breakpoint.tablet}", top="space.12",
         side="space.8"),
    dict(name="Desktop", width=T.px("breakpoint.desktop"), range="Desktop ab {breakpoint.desktop}",
         top="space.12", side="space.12"),
]
PLACEHOLDER_HEIGHT = 200
SCREEN_HEIGHTS = {"Mobil": 600, "Tablet": 460, "Desktop": 460}

PRIMARY = S105.BUTTON_VARIANTS[0]
ALERT_INFO, ALERT_WARNING, ALERT_ERROR = (S105.ALERT_VARIANTS[i] for i in (0, 2, 3))

LOGIN = dict(PRIMARY, key="auth-login", sample="Anmelden", icon="arrow-right")
RELOGIN = dict(PRIMARY, key="auth-relogin", sample="Erneut anmelden", icon="arrow-right")
FAILED = dict(ALERT_ERROR, sample="Die Anmeldung ist fehlgeschlagen. Bitte versuche es erneut.")
DENIED = dict(ALERT_WARNING, sample="Die Anmeldung wurde abgelehnt. Du hast keinen Zugang zu Chronos.")
SIGNED_OUT = dict(ALERT_INFO, sample="Du wurdest abgemeldet.")


def title():
    return dict(kind="text", key="start-title", sample="Chronos", style="display", color="text.primary")


def intro():
    return dict(kind="text", key="start-intro", sample="Termine im Leitungsteam planen und Rückmeldungen einholen.",
                style="body-m-regular", color="text.secondary")


def gap(space):
    return dict(kind="gap", space=space)


def placeholder(text):
    return dict(kind="placeholder", sample=text)


def button(variant, extra):
    return dict(kind="button", variant=variant, extra=extra)


def alert(variant, key, extra):
    return dict(kind="alert", variant=variant, key=key, extra=extra)


STATES = [
    dict(caption="Zustand: Normal, abgemeldet", auth="out", content=[
        title(), gap("space.2"), intro(), gap("space.6"),
        button(LOGIN, "Klick leitet zu Keycloak weiter"),
    ], notes=[
        "Startseite ohne Sitzung. Der Button ist das Einzige, was die Seite anbietet; die Anmeldemaske liefert"
        " Keycloak (Entscheidung Product Owner 2026-12-04). Der Claim steht nur hier.",
        "Der App-Rahmen zeigt abgemeldet nur die Kopfzeile mit Logo und Button „Anmelden“, keine Navigation."
        " Dekor: schwebende Karten (Animation, nur unter prefers-reduced-motion: no-preference), im Wireframe"
        " nicht gezeichnet.",
    ]),
    dict(caption="Zustand: Normal, angemeldet", auth="in", menu=False, content=[
        placeholder("Startseite für Angemeldete (S103)"),
    ], notes=[
        "Seite mit Sitzung: der App-Rahmen mit Navigation (S105). Was auf der Startseite steht, zeigt S103."
        " Der Anzeigename gehört zu Ticket 30 und fehlt hier, der Konto-Knopf trägt nur die feste Beschriftung"
        " auth-menu „Konto“.",
    ]),
    dict(caption="Zustand: Normal, angemeldet, Konto-Menü geöffnet", auth="in", menu=True, content=[
        placeholder("Startseite für Angemeldete (S103)"),
    ], notes=[
        "Konto-Menü des App-Rahmens (S105), überlagert den Inhalt. Einziger Eintrag auth-logout „Abmelden“"
        " beendet die Sitzung in Chronos und in Keycloak und führt zur Ansicht „Sitzung beendet“.",
    ]),
    dict(caption="Zustand: Laden, Weiterleitung zur Anmeldung", auth="out", content=[
        dict(kind="text", key="app-name", sample="Chronos", style="display", color="text.primary"),
        gap("space.2"),
        dict(kind="text", key="auth-redirecting", sample="Weiterleitung zur Anmeldung …", style="body-s-regular",
             color="text.muted", extra="role=status"),
    ], notes=[
        "Wird nur kurz gesehen: nach Klick auf „Anmelden“. Weitere Auslöser (Seite ohne Sitzung) legt Ticket 161 fest."
        " Kein Spinner, kein Button (der Symbolsatz hat kein Ladesymbol, eine Ladekomponente gibt es nicht, siehe S105).",
    ]),
    dict(caption="Zustand: Fehler, Anmeldung fehlgeschlagen", auth="out", address="/?login=failed", content=[
        title(), gap("space.4"),
        alert(FAILED, "auth-failed", "Fehler-Alert ohne Schließen"), gap("space.4"),
        button(RELOGIN, "Klick startet die Anmeldung neu"),
    ], notes=[
        "Technischer Fehler beim Anmelden (Keycloak nicht erreichbar, Rückgabe ungültig). Adresse /?login=failed.",
        "Alert ohne Schließen aus S105; Fehlertext nennt keine Einzelheiten.",
    ]),
    dict(caption="Zustand: Ohne Berechtigung, Anmeldung abgelehnt", auth="out", address="/?login=denied",
         content=[
             title(), gap("space.4"),
             alert(DENIED, "auth-denied", "Warnung-Alert ohne Schließen"), gap("space.4"),
             button(RELOGIN, "Klick startet die Anmeldung neu"),
         ], notes=[
        "Keycloak hat die Person abgelehnt (z. B. Konto gesperrt). Adresse /?login=denied.",
        "Warnung statt Fehler: die Person kann nichts falsch gemacht haben und kann es erneut versuchen,"
        " etwa mit anderem Konto. Alert ohne Schließen aus S105 (Ersatz-Token siehe Anmerkungen dort).",
    ]),
    dict(caption="Zustand: Normal, Sitzung beendet", auth="out", content=[
        title(), gap("space.4"),
        alert(SIGNED_OUT, "auth-signed-out", "Info-Alert ohne Schließen"), gap("space.4"),
        button(RELOGIN, "Klick startet die Anmeldung neu"),
    ], notes=[
        "Nach „Abmelden“ und wenn Keycloak die Sitzung beendet hat."
        " Die Adresse legt die Umsetzung fest.",
        "Info-Alert aus S105 (Ersatz-Token siehe Anmerkungen dort).",
    ]),
]

NOT_APPLICABLE = [
    "Leer: nicht zutreffend. Die Oberfläche zeigt keine Daten, nur Anmeldezustände.",
    "Gäste und Profil (Anzeigename) gehören nicht dazu (Ticket 30, Story 29 „Nicht Teil“).",
]

CANVAS_NOTES = [
    "Farben, Abstände und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften Klammern."
    " Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus;"
    " der dunkle nutzt dieselben Namen. Button, Alert und App-Rahmen sind die Komponenten aus S105.",
    "Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Der Inhalt steht mittig in einer Spalte von höchstens {size.content-max}.",
    "Minimale Oberfläche: die Anmeldemaske selbst liefert Keycloak. Der App-Rahmen mit Konto-Menü löst die"
    " Menüleiste aus Task 155 ab (Angleichung an die Richtung „Lagerfeuer“, Task 229).",
]

CAPTION_HEIGHT = 44
ROW_GAP = 40
ANNOTATION_GAP = 24
ANNOTATION_WIDTH = 440
FRAME_GAP = 48
FRAME_PADDING = 16
NOTE_SIZE = 14
NOTE_LINE = 20
NOTE_PADDING = 8
CANVAS_WIDTH = sum(bp["width"] for bp in BREAKPOINTS) + 3 * (ANNOTATION_GAP + ANNOTATION_WIDTH) + 2 * FRAME_GAP


def text_style(item, mobile):
    """Die Anzeigeschrift ist unter breakpoint.tablet kleiner (display-compact)."""
    return "display-compact" if item["style"] == "display" and mobile else item["style"]


def describe_text(item, mobile):
    role = "h1 " if item["style"] in ("display", "heading-h1") else ""
    style = text_style(item, mobile)
    text = "%s%s „%s“: {typography.style.%s}%s, {%s}" % (
        role, item["key"], item["sample"], style,
        " (ab {breakpoint.tablet} {typography.style.display})" if style == "display-compact" else "",
        item["color"])
    return text + ("; " + item["extra"] if item.get("extra") else "")


def draw_content(wf, frame, x, y, width, content, mobile):
    """Zeichnet den Inhalt eines Zustands; gibt die Anmerkungen und die untere Kante zurück."""
    pen = S105.Pen(wf, frame)
    notes = []
    for item in content:
        kind = item["kind"]
        if kind == "gap":
            y += T.px(item["space"])
            notes.append("Abstand {%s}" % item["space"])
        elif kind == "text":
            style = T.type_style(text_style(item, mobile))
            _, h = wf.text(x, y, item["sample"], style["size"], style["line"], T.color(item["color"]),
                           width=width, bold=style["bold"], frame=frame)
            notes.append(describe_text(item, mobile))
            y += h
        elif kind == "button":
            variant = item["variant"]
            _, h = S105.draw_button(variant, "normal")(pen, x, y)
            notes.append("Button %s „%s“ mit Symbol arrow-right, primär: Fläche {brand.primary}, Text"
                         " {text.on-brand}, Höhe %d px ({size.control}), Pille; %s"
                         % (variant["key"], variant["sample"], h, item["extra"]))
            y += h
        elif kind == "alert":
            _, h = S105.draw_alert(item["variant"], False, width)(pen, x, y)
            notes.append("Alert %s „%s“: %s" % (item["key"], item["variant"]["sample"], item["extra"]))
            y += h
        else:
            pen.rect(x, y, width, PLACEHOLDER_HEIGHT, stroke=S105.CHROME_STROKE, dashed=True)
            pen.centered(x, y, width, PLACEHOLDER_HEIGHT, item["sample"], "body-s-regular", "text.muted")
            y += PLACEHOLDER_HEIGHT
    return notes, y


def draw_screen(wf, frame, bp, state, x, screen_y):
    """Zeichnet einen Zustand und gibt seine Anmerkungen und die untere Kante des Inhalts zurück."""
    side, top, width = T.px(bp["side"]), T.px(bp["top"]), bp["width"]
    height = SCREEN_HEIGHTS[bp["name"]]
    mobile = width < T.px("breakpoint.tablet")
    draw_frame, (ax, ay, aw, ah) = S105.draw_app_frame(width, height, state["auth"], "termine",
                                                       state.get("menu", False))
    draw_frame(S105.Pen(wf, frame), x, screen_y)
    kind = S105.frame_kind(width)
    notes = ["%s: Seite {bg.page}; App-Rahmen (Platzhalter, Komponente aus S105), Rand oben {%s}, seitlich {%s}"
             % (bp["range"], bp["top"], bp["side"])]
    notes.append("App-Rahmen %s: %s" % (
        "abgemeldet" if state["auth"] == "out" else "angemeldet",
        "Kopfzeile mit Logo und Button „Anmelden“" if state["auth"] == "out" else
        {"bar": "Kopfzeile mit Logo und Konto-Knopf, Leiste unten", "rail": "Rail links",
         "sidebar": "Seitenleiste links"}[kind]))
    if state.get("address"):
        notes.append("Adresse %s" % state["address"])
    column = min(aw - 2 * side, T.px(CONTENT_MAX))
    content_x = x + ax + (aw - column) / 2
    content_notes, bottom = draw_content(wf, frame, content_x, screen_y + ay + top, column, state["content"], mobile)
    assert bottom <= screen_y + ay + ah, "Inhalt passt nicht in den Bildschirm: %s %s" % (bp["name"], state["caption"])
    notes += content_notes
    if aw - 2 * side > T.px(CONTENT_MAX):
        notes.append("Der Inhalt steht mittig in einer Spalte von höchstens {%s}, im Raum neben der Navigation."
                     % CONTENT_MAX)
    return notes + state["notes"], bottom


def annotation_text(notes):
    return "\n".join("· " + n for n in notes)


def row_heights(bp):
    """Höhe je Zustand: die Anmerkungen daneben dürfen länger sein als die Bildschirmfläche."""
    probe = Wireframe("probe", "probe")
    heights = []
    for state in STATES:
        notes, _ = draw_screen(probe, None, bp, state, 0, 0)
        _, _, h = measure_text(annotation_text(notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)
        heights.append(max(SCREEN_HEIGHTS[bp["name"]], h))
    return heights


def draw_breakpoint(wf, bp, x, y):
    width = bp["width"]
    na_text = "\n".join(NOT_APPLICABLE)
    na_height = len(wrap(na_text, width - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE + 2 * NOTE_PADDING
    heights = row_heights(bp)
    frame_height = sum(CAPTION_HEIGHT + h + ROW_GAP for h in heights) + na_height + 2 * FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], width), x, y, width, frame_height)
    annotation_x = x + width + ANNOTATION_GAP

    row_y = y + FRAME_PADDING
    for state, height in zip(STATES, heights):
        caption = wrap(state["caption"], width - 2 * FRAME_PADDING, 16)
        wf.text(x + FRAME_PADDING, row_y, "\n".join(caption), 16, 20, CHROME_TEXT, frame=frame)
        screen_y = row_y + CAPTION_HEIGHT
        notes, _ = draw_screen(wf, frame, bp, state, x, screen_y)
        wf.text(annotation_x, screen_y, annotation_text(notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = screen_y + height + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, width - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=width - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S29-anmelden", "chronos-v3/designs/wireframes/generator/S29-anmelden.py")
    wf.text(0, 0, "S29 Anmelden und Abmelden: Wireframe zu Story 29 (Task 155, angepasst in Task 229)", 28, 36, CHROME_TEXT)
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

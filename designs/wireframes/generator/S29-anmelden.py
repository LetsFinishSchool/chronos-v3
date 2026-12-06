"""Wireframe Anmelden und Abmelden zur Story 29 (Task 155).

Dieses Skript ist die Quelle von S29-anmelden.excalidraw und S29-anmelden.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Button und Alert stammen aus dem Wireframe S105 (S105-basiskomponenten.py).

Aufruf: python3 -I designs/wireframes/generator/S29-anmelden.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import (ANNOTATION_TEXT, CHROME_STROKE, CHROME_TEXT, Tokens, Wireframe,  # noqa: E402
                     measure_text, wrap)

# Der Dateiname von S105 enthält einen Bindestrich und ist deshalb nicht per import ladbar.
_spec = importlib.util.spec_from_file_location("s105", os.path.join(GENERATOR_DIR, "S105-basiskomponenten.py"))
S105 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S105)

T = Tokens()

TEXT_MAX = "size.text-max"
BREAKPOINTS = [
    dict(name="Mobil", width=320, range="Mobil bis unter {breakpoint.tablet}", top="space.8", side="space.4"),
    dict(name="Tablet", width=T.px("breakpoint.tablet"), range="Tablet ab {breakpoint.tablet}", top="space.12",
         side="space.8"),
    dict(name="Desktop", width=T.px("breakpoint.desktop"), range="Desktop ab {breakpoint.desktop}",
         top="space.12", side="space.12"),
]

PRIMARY = S105.BUTTON_VARIANTS[0]
SECONDARY = S105.BUTTON_VARIANTS[1]
ALERT_INFO, ALERT_WARNING, ALERT_ERROR = (S105.ALERT_VARIANTS[i] for i in (0, 2, 3))

HEADER_HEIGHT = T.px("space.12")
MENU_WIDTH = 160
MENU_ITEM_HEIGHT = T.px("space.10")

LOGIN = dict(PRIMARY, key="auth-login", sample="Anmelden")
RELOGIN = dict(PRIMARY, key="auth-relogin", sample="Erneut anmelden")
MENU_TRIGGER = dict(SECONDARY, key="auth-menu", sample="Konto")
MENU_TRIGGER_ICON = dict(MENU_TRIGGER, icon="circle-user", icon_only=True)
APP_ICON_SIZE = T.px("size.icon-lg")
FAILED = dict(ALERT_ERROR, sample="Die Anmeldung ist fehlgeschlagen. Bitte versuche es erneut.")
DENIED = dict(ALERT_WARNING, sample="Die Anmeldung wurde abgelehnt. Du hast keinen Zugang zu Chronos.")
SIGNED_OUT = dict(ALERT_INFO, sample="Du wurdest abgemeldet.")


def title():
    return dict(kind="text", key="start-title", sample="Chronos", style="heading-h1", color="text.primary")


def intro():
    return dict(kind="text", key="start-intro", sample="Termine im Leitungsteam planen und Rückmeldungen einholen.",
                style="body-m-regular", color="text.secondary")


def gap(space):
    return dict(kind="gap", space=space)


def button(variant, extra):
    return dict(kind="button", variant=variant, extra=extra)


def alert(variant, key, extra):
    return dict(kind="alert", variant=variant, key=key, extra=extra)


STATES = [
    dict(caption="Zustand: Normal, abgemeldet", header=None, content=[
        title(), gap("space.2"), intro(), gap("space.6"),
        button(LOGIN, "Klick leitet zu Keycloak weiter"),
    ], notes=[
        "Startseite ohne Sitzung. Der Button ist das Einzige, was die Seite anbietet; die Anmeldemaske liefert"
        " Keycloak (Entscheidung Product Owner 2026-12-04).",
        "Keine Kopfzeile: ohne Sitzung gibt es kein Menü.",
    ]),
    dict(caption="Zustand: Normal, angemeldet", header="closed", content=[
        title(), gap("space.2"), intro(),
    ], notes=[
        "Startseite mit Sitzung. Kopfzeile mit Menü-Button; der Anzeigename gehört zu Ticket 30 und fehlt hier,"
        " der Menü-Button trägt daher nur die feste Beschriftung auth-menu.",
        "Kopfzeile und Menü sind keine Komponenten des Design-Systems (Wireframe S105). Gezeichnet ist ein"
        " Platzhalter aus Rechtecken, Text und Symbol; ein eigener Design-System-Task muss sie liefern (Meldung im"
        " Ticket 155).",
    ]),
    dict(caption="Zustand: Normal, angemeldet, Menü geöffnet", header="open", content=[
        title(), gap("space.2"), intro(),
    ], notes=[
        "Menü unter dem Button, rechtsbündig, Breite %d px ohne Token. Einziger Eintrag auth-logout „Abmelden“"
        " beendet die Sitzung in Chronos und in Keycloak und führt zur Ansicht „Sitzung beendet“." % MENU_WIDTH,
        "Das Menü überlagert den Inhalt. Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.md}. Ein Schatten ({shadow.md}) wäre"
        " denkbar, ist nicht gezeichnet. Fokus auf dem ersten Eintrag mit {focus.ring}.",
    ]),
    dict(caption="Zustand: Laden, Weiterleitung zur Anmeldung", header=None, content=[
        dict(kind="text", key="app-name", sample="Chronos", style="heading-h1", color="text.primary"),
        gap("space.2"),
        dict(kind="text", key="auth-redirecting", sample="Weiterleitung zur Anmeldung …", style="body-s-regular",
             color="text.muted", extra="role=status"),
    ], notes=[
        "Wird nur kurz gesehen: nach Klick auf „Anmelden“. Weitere Auslöser (Seite ohne Sitzung) legt Ticket 161 fest."
        " Kein Spinner, kein Button (der Symbolsatz hat kein Ladesymbol, eine Ladekomponente gibt es nicht, siehe S105).",
    ]),
    dict(caption="Zustand: Fehler, Anmeldung fehlgeschlagen", header=None, address="/?login=failed", content=[
        title(), gap("space.4"),
        alert(FAILED, "auth-failed", "Fehler-Alert ohne Schließen"), gap("space.4"),
        button(RELOGIN, "Klick startet die Anmeldung neu"),
    ], notes=[
        "Technischer Fehler beim Anmelden (Keycloak nicht erreichbar, Rückgabe ungültig). Adresse /?login=failed.",
        "Alert ohne Schließen aus S105; Fehlertext nennt keine Einzelheiten.",
    ]),
    dict(caption="Zustand: Ohne Berechtigung, Anmeldung abgelehnt", header=None, address="/?login=denied",
         content=[
             title(), gap("space.4"),
             alert(DENIED, "auth-denied", "Warnung-Alert ohne Schließen"), gap("space.4"),
             button(RELOGIN, "Klick startet die Anmeldung neu"),
         ], notes=[
        "Keycloak hat die Person abgelehnt (z. B. Konto gesperrt). Adresse /?login=denied.",
        "Warnung statt Fehler: die Person kann nichts falsch gemacht haben und kann es erneut versuchen,"
        " etwa mit anderem Konto. Alert ohne Schließen aus S105 (Ersatz-Token siehe Anmerkungen dort).",
    ]),
    dict(caption="Zustand: Normal, Sitzung beendet", header=None, content=[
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
    " der dunkle nutzt dieselben Namen. Button und Alert sind die Komponenten aus S105.",
    "Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Die Textspalte ist höchstens {size.text-max} breit (gestrichelte Linie).",
    "Minimale Oberfläche: die Anmeldemaske selbst liefert Keycloak. Fehlende Komponenten (Kopfzeile, Menü)"
    " sind nicht erfunden, sondern als Platzhalter markiert und im Ticket 155 gemeldet.",
]

SCREEN_HEIGHT = 400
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


def describe_text(item):
    role = "h1 " if item["style"] == "heading-h1" else ""
    text = "%s%s „%s“: {typography.style.%s}, {%s}" % (role, item["key"], item["sample"], item["style"],
                                                       item["color"])
    return text + ("; " + item["extra"] if item.get("extra") else "")


def draw_content(wf, frame, x, y, width, content):
    """Zeichnet den Inhalt eines Zustands und gibt die Anmerkungen dazu zurück."""
    pen = S105.Pen(wf, frame)
    notes = []
    for item in content:
        kind = item["kind"]
        if kind == "gap":
            y += T.px(item["space"])
            notes.append("Abstand {%s}" % item["space"])
        elif kind == "text":
            style = T.type_style(item["style"])
            _, h = wf.text(x, y, item["sample"], style["size"], style["line"], T.color(item["color"]),
                           width=width, bold=style["bold"], frame=frame)
            notes.append(describe_text(item))
            y += h
        elif kind == "button":
            variant = item["variant"]
            _, h = S105.draw_button(variant, "normal")(pen, x, y)
            notes.append("Button %s „%s“, primär: Fläche {brand.primary}, Text {text.on-brand}, Höhe %d px; %s"
                         % (variant["key"], variant["sample"], h, item["extra"]))
            y += h
        else:
            _, h = S105.draw_alert(item["variant"], False, width)(pen, x, y)
            notes.append("Alert %s „%s“: %s" % (item["key"], item["variant"]["sample"], item["extra"]))
            y += h
    return notes


def is_compact(width):
    return width < T.px("breakpoint.tablet")


def draw_header(wf, frame, x, y, width, side, menu_open):
    """Platzhalter für Kopfzeile und Menü; es gibt dafür keine Komponente."""
    pen = S105.Pen(wf, frame)
    wf.rect(x, y, width, HEADER_HEIGHT, fill=T.color("bg.surface"), stroke=T.color("border.default"), frame=frame)
    icon_y = y + (HEADER_HEIGHT - APP_ICON_SIZE) / 2
    wf.rect(x + side, icon_y, APP_ICON_SIZE, APP_ICON_SIZE, stroke=T.color("text.secondary"),
            radius=T.px("radius.md"), dashed=True, frame=frame)
    style = T.type_style("heading-h3")
    wf.text(x + side + APP_ICON_SIZE + T.px("space.2"), y + (HEADER_HEIGHT - style["line"]) / 2, "Chronos",
            style["size"], style["line"], T.color("text.primary"), bold=style["bold"], frame=frame)
    trigger = MENU_TRIGGER_ICON if is_compact(width) else MENU_TRIGGER
    bw, bh = S105.button_size(None if trigger.get("icon_only") else trigger["sample"])
    bx, by = x + width - side - bw, y + (HEADER_HEIGHT - bh) / 2
    S105.draw_button(trigger, "normal")(pen, bx, by)
    if menu_open:
        mx, my = bx + bw - MENU_WIDTH, y + HEADER_HEIGHT + T.px("space.1")
        wf.rect(mx, my, MENU_WIDTH, MENU_ITEM_HEIGHT + 2 * T.px("space.1"), fill=T.color("bg.surface"),
                stroke=T.color("border.default"), radius=T.px("radius.md"), frame=frame)
        ring = T.px("space.1")
        wf.rect(mx + ring, my + ring, MENU_WIDTH - 2 * ring, MENU_ITEM_HEIGHT, stroke=T.color("focus.ring"),
                radius=T.px("radius.md"), frame=frame, stroke_width=S105.FOCUS_RING_WIDTH)
        pen.text(mx + T.px("space.4"), my + ring + (MENU_ITEM_HEIGHT - T.type_style("body-m-regular")["line"]) / 2,
                 "Abmelden", "body-m-regular", "text.primary")
    return HEADER_HEIGHT


def header_notes(width):
    trigger_note = (
        "Menü-Button auth-menu auf kleinen Bildschirmen (unter {breakpoint.tablet}) als Icon-Button aus S105,"
        " sekundär: Symbol circle-user ({size.icon-lg}), quadratisch 40 × 40 px, ohne Text. Der Name „Konto“"
        " steht als aria-label." if is_compact(width) else
        "Menü-Button auth-menu „Konto“, sekundär: Fläche {bg.surface}, Rahmen {border.brand},"
        " Text {text.brand}, rechtsbündig. Unter {breakpoint.tablet} wird daraus ein Icon-Button mit circle-user.")
    return ["Kopfzeile Höhe %d px ({space.12}), Fläche {bg.surface}, unten Rand {border.default};"
            " links App-Icon, daneben der Name „Chronos“ in {typography.style.heading-h3}, {text.primary},"
            " seitlich eingerückt." % HEADER_HEIGHT,
            "App-Icon: Platzhalter (gestrichelt, %d px = {size.icon-lg}). Der Symbolsatz enthält kein App-Symbol"
            " und es gibt kein Logo; welches Symbol oder Logo hier steht, muss ein Design-System-Task klären."
            % APP_ICON_SIZE,
            trigger_note]


def draw_screen(wf, frame, bp, state, x, screen_y):
    """Zeichnet einen Zustand und gibt seine Anmerkungen zurück."""
    side, top, width = T.px(bp["side"]), T.px(bp["top"]), bp["width"]
    text_max = T.px(TEXT_MAX)
    wf.rect(x, screen_y, width, SCREEN_HEIGHT, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
    notes = ["%s: Seite {bg.page}; Rand oben {%s}, seitlich {%s}" % (bp["range"], bp["top"], bp["side"])]
    if state.get("address"):
        notes.append("Adresse %s" % state["address"])
    content_y = screen_y + top
    if state["header"]:
        content_y = screen_y + draw_header(wf, frame, x, screen_y, width, side, state["header"] == "open") + top
        notes += header_notes(width)
    notes += draw_content(wf, frame, x + side, content_y, min(width - 2 * side, text_max), state["content"])
    if width - 2 * side > text_max:
        guide_x = x + side + text_max
        wf.line(guide_x, screen_y + 8, guide_x, screen_y + SCREEN_HEIGHT - 8, CHROME_STROKE, dashed=True,
                frame=frame)
        notes.append("Gestrichelt: maximale Textbreite {%s}" % TEXT_MAX)
    return notes + state["notes"]


def annotation_text(notes):
    return "\n".join("· " + n for n in notes)


def row_heights(bp):
    """Höhe je Zustand: die Anmerkungen daneben dürfen länger sein als die Bildschirmfläche."""
    probe = Wireframe("probe", "probe")
    heights = []
    for state in STATES:
        notes = draw_screen(probe, None, bp, state, 0, 0)
        _, _, h = measure_text(annotation_text(notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)
        heights.append(max(SCREEN_HEIGHT, h))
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
        notes = draw_screen(wf, frame, bp, state, x, screen_y)
        wf.text(annotation_x, screen_y, annotation_text(notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = screen_y + height + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, width - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=width - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S29-anmelden", "chronos-v3/designs/wireframes/generator/S29-anmelden.py")
    wf.text(0, 0, "S29 Anmelden und Abmelden: Wireframe zu Story 29 (Task 155)", 28, 36, CHROME_TEXT)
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

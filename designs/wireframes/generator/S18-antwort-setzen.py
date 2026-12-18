"""Wireframe zu Story 18 „Antwort setzen und ändern“ (Task 131).

Dieses Skript ist die Quelle von S18-antwort-setzen.excalidraw und S18-antwort-setzen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Antwort ersetzt die gestrichelten Plätze aus S239: „Deine Antwort“ im Termin-Detail (S239-termin-detail.py),
die Antwort in der Terminzeile und in der Karte „Als Nächstes“ (S239-terminliste.py). Die Seiten, Bausteine
(Button, Badge, Alert, Datumskachel, „Als Nächstes“-Karte, App-Rahmen) und das Rahmenlayout kommen von dort.

Aufruf: python3 -I designs/wireframes/generator/S18-antwort-setzen.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)


def load(filename):
    """Lädt ein Nachbarskript; die Dateinamen haben einen Bindestrich und sind nicht importierbar."""
    spec = importlib.util.spec_from_file_location(filename, os.path.join(GENERATOR_DIR, filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


sd = load("S239-termin-detail.py")
tl = sd.tl
s9 = sd.s9
s105 = sd.s105
T = s105.T
Pen = s105.Pen

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

YES, NO = "yes", "no"
TITLE = "Deine Antwort"
SAVING_TEXT = "Antwort wird gespeichert …"
ERROR_TEXT = "Die Antwort konnte nicht gespeichert werden. Bitte erneut versuchen."
GONE_TEXT = "Dieser Termin ist nicht mehr verfügbar."
CLOSED_TEXT = {"started": "Der Termin hat begonnen.", "cancelled": "Der Termin ist abgesagt."}

BUTTONS = {
    YES: dict(key="response-yes", sample="Zusage", icon="check"),
    NO: dict(key="response-no", sample="Absage", icon="x"),
}
SELECTED_BASE = {YES: PRIMARY, NO: DANGER}

BADGE_OPEN = dict(s105.BADGE_VARIANTS[3], key="response-status-open", sample="Noch nicht geantwortet")
BADGE_BY_ANSWER = {
    YES: dict(s105.BADGE_VARIANTS[2], key="response-status-yes", sample="Zugesagt"),
    NO: dict(s105.BADGE_VARIANTS[4], key="response-status-no", sample="Abgesagt"),
    None: dict(s105.BADGE_VARIANTS[0], key="response-status-none", sample="Nicht geantwortet"),
}


def state(sel=None, busy=None, msg=None, closed=None):
    """Zustand des Antwortblocks: sel gespeicherte Antwort, busy Antwort im Speichern, msg error oder gone,
    closed started oder cancelled (nur lesbar)."""
    return dict(sel=sel, busy=busy, msg=msg, closed=closed)


# --- Antwortblock -------------------------------------------------------------

def answer_button(answer, st):
    """Gewählt: Zusage primär, Absage Gefahr (Rot bleibt der eigenen Absage); sonst sekundär."""
    base = SELECTED_BASE[answer] if st["sel"] == answer or st["busy"] == answer else SECONDARY
    variant = dict(base, **BUTTONS[answer])
    if st["busy"]:
        return variant, "laden" if st["busy"] == answer else "deaktiviert"
    return variant, "deaktiviert" if st["msg"] == "gone" else "normal"


def header_badge(st):
    if st["closed"]:
        return BADGE_BY_ANSWER[st["sel"]]
    return BADGE_OPEN if st["sel"] is None else None


def draw_buttons(pen, x, y, width, st):
    gap = T.px("space.2")
    cx = x
    for answer in (YES, NO):
        variant, button_state = answer_button(answer, st)
        w, h = s9.button(pen, variant, button_state, cx, y)
        cx += w + gap
    assert cx - gap - x <= width, "Zusage und Absage passen nicht nebeneinander in %d px" % width
    return s105.CONTROL


def draw_answer_block(pen, x, y, width, st, style="body-m-semibold", color="text.primary"):
    """Überschrift mit Status, darunter Zusage und Absage, dann Speicherhinweis, Meldung oder Endzustand."""
    gap = T.px("space.2")
    tw, th = Pen().text(0, 0, TITLE, style, color)
    badge = header_badge(st)
    cy = y
    if badge:
        bw, bh = s105.draw_badge(badge)(Pen(), 0, 0)
        if tw + gap + bw <= width:
            pen.text(x, y + (max(th, bh) - th) / 2, TITLE, style, color)
            s105.draw_badge(badge)(pen, x + width - bw, y + (max(th, bh) - bh) / 2)
            cy += max(th, bh)
        else:
            pen.text(x, y, TITLE, style, color)
            s105.draw_badge(badge)(pen, x, y + th + T.px("space.1"))
            cy += th + T.px("space.1") + bh
    else:
        cy += pen.text(x, y, TITLE, style, color)[1]
    if st["closed"]:
        return cy + gap + pen.text(x, cy + gap, CLOSED_TEXT[st["closed"]], "body-s-regular", "text.muted",
                                   width=width)[1] - y
    cy += T.px("space.3")
    cy += draw_buttons(pen, x, cy, width, st)
    if st["busy"]:
        cy += gap
        cy += pen.text(x, cy, SAVING_TEXT, "body-s-regular", "text.muted", width=width)[1]
    elif st["msg"]:
        cy += T.px("space.3")
        variant, text = (ALERT_ERROR, ERROR_TEXT) if st["msg"] == "error" else (ALERT_WARNING, GONE_TEXT)
        cy += s9.draw_alert(pen, x, cy, width, variant, text, False)[1]
    return cy - y


def draw_answer_card(pen, x, y, width, st):
    """Karte im Termin-Detail; „noch nicht geantwortet“ ist hervorgehoben ({bg.brand-subtle}, {border.brand})."""
    pad = T.px("space.4")
    h = 2 * pad + draw_answer_block(Pen(), 0, 0, width - 2 * pad, st)
    highlight = st["sel"] is None and not st["closed"]
    pen.rect(x, y, width, h, fill=T.color("bg.brand-subtle" if highlight else "bg.surface"),
             stroke=T.color("border.brand" if highlight else "border.default"), radius=T.px("radius.2xl"))
    draw_answer_block(pen, x + pad, y + pad, width - 2 * pad, st)
    return h


# --- Termin-Detail ------------------------------------------------------------

DETAIL = sd.DETAIL_MEETING
DETAIL_CANCELLED = sd.DETAIL_CANCELLED


def answer_block_part(st):
    def draw(pen, x, y, width):
        return draw_answer_card(pen, x, y, width, st)
    return draw


def facts_part(item):
    def draw(pen, x, y, width):
        return sd.draw_facts_card(pen, x, y, width, item)
    return draw


def detail_body(width, bp, item, st):
    """Wie S239-termin-detail, nur dass „Deine Antwort“ die Karte statt des Platzes zeigt; Termine ohne Rückmeldung
    (Nur Zeitpunkt) haben keinen Antwortbereich."""
    feedback = item["kind"] == sd.MEETING

    def draw(pen, x, y):
        main = [facts_part(item)]
        side = []
        if feedback:
            main += [answer_block_part(st), sd.feedback_slot(sd.SLOT_MESSAGES)]
            side = [sd.feedback_slot(sd.SLOT_OVERVIEW)]
        if not sd.is_desktop(bp):
            return sd.draw_column(pen, x, y, width, main + side)
        gap = T.px("space.4")
        main_w = sd.main_width(width, bp)
        return max(sd.draw_column(pen, x, y, main_w, main),
                   sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, side))
    return draw


def detail_factory(item, st):
    def factory(width, bp):
        parts = [sd.head_part(width, bp, item)]
        if item["cancelled"]:
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, sd.ALERT_WARNING,
                                                         "Dieser Termin wurde abgesagt.", False)[1])
        return parts + [detail_body(width, bp, item, st)]
    return sd.detail_screen(factory)




# --- Anmerkungen zum Antwortblock ---------------------------------------------

BLOCK_NOTE = (
    "Antwortblock (gleich im Detail, in der Terminzeile als Status und in „Als Nächstes“): Überschrift"
    " response-title „Deine Antwort“, darunter zwei Buttons in Reihe (Abstand {space.2}, Höhe {size.control}):"
    " response-yes „Zusage“ mit check und response-no „Absage“ mit x. Ein Tippen speichert sofort, kein"
    " Bestätigen, kein Formular: auf 320 px eine Interaktion bis zur gespeicherten Antwort (QA-005). Die Antwort ist"
    " die einzige Wahl: „Zeitweise“ und ein Hinweistext gibt es nicht (PO 2026-12-18).")
CHOICE_NOTE = (
    "Gewählte Antwort: Zusage als Button primär ({brand.primary}, {text.on-brand}), Absage als Button Gefahr"
    " ({bg.danger}, {text.on-brand}); die andere bleibt sekundär ({border.brand}, {text.brand}). Rot gehört der"
    " eigenen Absage (wie in S239). Die Wahl ist nicht nur Farbe: Das Symbol steht bei beiden, der Zustand ist"
    " aria-pressed. Beide Buttons sind eine Gruppe (role=group, beschriftet mit der Überschrift).")


DETAIL_SCREENS = [
    ("Zustand Normal: noch nicht geantwortet (hervorgehoben)", DETAIL, state(), [
        "Ersetzt den gestrichelten Platz „Deine Antwort (Story 18)“ aus S239-termin-detail an derselben Stelle (unter"
        " der Karte „Wann und wo“, Abstand {space.4}); Nachrichten und Antwortübersicht bleiben gestrichelte Plätze"
        " (Story 73, Story 19). Auf Desktop links unter der Karte.",
        BLOCK_NOTE,
        "Noch nicht geantwortet ist hervorgehoben: Karte in {bg.brand-subtle} mit Rahmen {border.brand} und Badge"
        " Warnung response-status-open „Noch nicht geantwortet“ (S105). Beide Buttons sind sekundär. Kein Fokus beim"
        " Laden der Seite: Die Seite entscheidet nichts für die Person.",
        "Auf 320 px stehen die Buttons nebeneinander (rund 250 px von 256 px Innenbreite), das Badge steht unter der"
        " Überschrift; ab Tablet steht es rechts auf Höhe der Überschrift.",
    ]),
    ("Zustand Normal: zugesagt", DETAIL, state(YES), [
        CHOICE_NOTE,
        "Nach dem Speichern wird die Karte neutral ({bg.surface}, {border.default}), das Badge entfällt: Die Wahl"
        " zeigt der gefüllte Button. Die Antwort lässt sich bis Terminbeginn beliebig oft ändern, ein Tippen auf die"
        " andere Antwort ersetzt sie (M-003). Ein erneutes Tippen auf die gewählte Antwort ändert nichts.",
        "Statusmeldung: Nach dem Speichern liest eine Live-Region (role=status, unsichtbar) „Zugesagt“ bzw."
        " „Abgesagt“ vor.",
    ]),
    ("Zustand Normal: abgesagt", DETAIL, state(NO), [
        "Eigene Absage: Button Gefahr ({bg.danger}), Zusage sekundär. Mit „Absage“ meint die Antwort die Person, nicht"
        " den Termin; der Termin hat die Kennzeichnung „Termin abgesagt“ (S15).",
        "Wechsel ist jederzeit bis Terminbeginn möglich, in beide Richtungen, ohne Rückfrage.",
    ]),
    ("Zustand Laden: Antwort wird gespeichert", DETAIL, state(busy=YES), [
        "Während des Speicherns: Der angetippte Button zeigt button.loading „Lädt …“ (aria-busy), der andere ist"
        " deaktiviert ({bg.muted}, {text.muted}, {border.default}); darunter response-saving „Antwort wird gespeichert"
        " …“ ({typography.style.body-s-regular}, {text.muted}, role=status). Kein Spinner. Doppeltes Tippen"
        " ist so ausgeschlossen.",
        "Das Badge der Hervorhebung bleibt, bis das Speichern gelingt.",
    ]),
    ("Zustand Fehler: Speichern fehlgeschlagen", DETAIL, state(YES, msg="error"), [
        "Gespeichert war Zusage; ein Wechsel auf Absage ist fehlgeschlagen (Netz- oder Serverfehler). Die Karte zeigt"
        " wieder die bisher gespeicherte Antwort (Zusage gewählt) und den Alert Fehler ohne Schließen"
        " response-error „Die Antwort konnte nicht gespeichert werden. Bitte erneut versuchen.“ (S105, role=alert)"
        " unter den Buttons, Abstand {space.3}. Beide Buttons sind wieder aktiv; erneut Tippen versucht es noch"
        " einmal.",
        "Zeigt die Seite etwas anderes, als der Server hat, weiß sie es nicht: Sie zeigt nie eine nicht gespeicherte"
        " Antwort als gewählt.",
    ]),
    ("Zustand Ohne Berechtigung: Termin beim Speichern nicht mehr verfügbar", DETAIL, state(YES, msg="gone"), [
        "Ist der Termin inzwischen gelöscht oder die Mitgliedschaft entfallen, antwortet der Server beim Speichern"
        " mit not_found (M-002). Die Karte zeigt Alert Warnung response-gone „Dieser Termin ist nicht mehr"
        " verfügbar.“ (S105, wie appointment-gone in S15), beide Buttons deaktiviert. Weiter geht es über den"
        " Rücklink „Termine“.",
    ]),
]

CANCELLED_NOTE = (
    "Termin abgesagt: Alert Warnung „Dieser Termin wurde abgesagt.“ wie in S239. Die Antwort ist nur noch lesbar:"
    " Überschrift, Badge mit der gegebenen Antwort (response-status-yes bzw. -no) und response-closed-cancelled"
    " „Der Termin ist abgesagt.“ ({typography.style.body-s-regular}, {text.muted}); keine Buttons.")


def detail_extra_screens():
    return [
        dict(caption="Termin-Detail · Zustand Normal: Termin hat begonnen, zugesagt (nur lesbar)",
             draw=detail_factory(DETAIL, state(YES, closed="started")), page=True, column=sd.COLUMN, notes=[
            "Ab Terminbeginn ist die Antwort nur lesbar (M-003). Statt der Buttons steht das Badge der gegebenen"
            " Antwort (Erfolg „Zugesagt“) rechts der Überschrift, darunter response-closed-started „Der Termin hat"
            " begonnen.“ ({typography.style.body-s-regular}, {text.muted}). Karte neutral, kein Rot, kein Fokus.",
            "Beginn ist der gespeicherte Beginn des Termins; ein laufendes Treffen bleibt in der Liste (S239). Wer die"
            " Seite offen hält, sieht die Buttons verschwinden, sobald der Server den Beginn gemeldet hat: Ein"
            " Speichern danach scheitert mit einem Fehler und die Seite lädt neu.",
        ]),
        dict(caption="Termin-Detail · Zustand Normal: Termin hat begonnen, nicht geantwortet (nur lesbar)",
             draw=detail_factory(DETAIL, state(closed="started")), page=True, column=sd.COLUMN, notes=[
            "Wer nicht geantwortet hat, sieht das neutrale Badge response-status-none „Nicht geantwortet“ ({bg.muted},"
            " {text.secondary}) statt der Hervorhebung: Nach Beginn gibt es nichts mehr zu tun.",
        ]),
        dict(caption="Termin-Detail · Zustand Normal: Termin abgesagt, Antwort nur lesbar",
             draw=detail_factory(DETAIL_CANCELLED, state(YES, closed="cancelled")), page=True, column=sd.COLUMN,
             notes=[CANCELLED_NOTE]),
        dict(caption="Termin-Detail · Zustand Normal: Nur Zeitpunkt (keine Antwort)",
             draw=detail_factory(sd.DETAIL_DEADLINE, state()), page=True, column=sd.COLUMN, notes=[
            "Termine „Nur Zeitpunkt“ haben keine Antwort: Es wird nichts angezeigt, auch kein Platz (wie in S239). Das"
            " Detail bleibt wie dort.",
        ]),
        dict(caption="Termin-Detail · Zustand Ohne Berechtigung: Termin nicht gefunden", draw=sd.detail_screen(
            sd.page_not_found), page=True, column=sd.COLUMN, notes=[
            "Ohne Mitgliedschaft (auch nicht als Externer mit Link, das folgt mit #51) sieht die Person die Seite aus"
            " S239 „Termin nicht gefunden“; es gibt keine Antwort und keinen Hinweis auf den Termin.",
        ]),
    ]


SCREENS = [dict(caption="Termin-Detail · %s" % label, draw=detail_factory(item, st), page=True, column=sd.COLUMN,
                notes=notes) for label, item, st, notes in DETAIL_SCREENS] + detail_extra_screens()

NOT_APPLICABLE = [
    "Leer: nicht zutreffend. Die Antwort hat keinen leeren Zustand: Ohne gespeicherte Antwort ist sie „noch nicht"
    " geantwortet“ (hervorgehoben, siehe Normal).",
    "Ohne Berechtigung: gezeichnet als Termin beim Speichern nicht mehr verfügbar und als Termin nicht gefunden;"
    " sonst gibt es keine Berechtigungsstufen (M-002).",
]

CANVAS_NOTES = []


def main():
    tl.write_wireframe("S18-antwort-setzen", "S18 Antwort setzen und ändern: Wireframe zu Ticket 18 (Task 131)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

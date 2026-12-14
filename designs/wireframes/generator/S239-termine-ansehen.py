"""Wireframe zu Story 239 „Termine ansehen“ (Task 242).

Dieses Skript ist die Quelle von S239-termine-ansehen.excalidraw und S239-termine-ansehen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Bausteine (Button, Badge, Alert, Umschalter, Ladeliste) kommen aus S105-basiskomponenten.py, Seitenkopf-Muster
und Layout aus S9-team-anlegen-umbenennen.py.

Aufruf: python3 -I designs/wireframes/generator/S239-termine-ansehen.py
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

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]
BADGE_NEUTRAL = s105.BADGE_VARIANTS[0]
BADGE_DANGER = s105.BADGE_VARIANTS[4]

BTN_CREATE = dict(PRIMARY, key="appointments.create", sample="Termin anlegen", icon="plus")
BTN_TEAMS = dict(SECONDARY, key="appointments.empty.teams", sample="Zu den Teams")
BTN_RETRY = dict(SECONDARY, key="appointments.retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_BACK = dict(SECONDARY, key="appointment.back", sample="Alle Termine")
BADGE_MEETING = dict(BADGE_NEUTRAL, key="appointment.kind.meeting", sample="Treffen")
BADGE_DEADLINE = dict(BADGE_NEUTRAL, key="appointment.kind.deadline", sample="Frist/Marke")
BADGE_CANCELLED = dict(BADGE_DANGER, key="appointment.status.cancelled", sample="Abgesagt")

TIME_ZONE = "Europe/Berlin"
MEETING, DEADLINE = "meeting", "deadline"

# Beispieldaten, erfunden. „Heute“ ist Montag, der 14. Dezember 2026. Die Zeitangaben stehen fertig formatiert da;
# die Oberfläche formatiert mit Intl.DateTimeFormat in der Zeitzone des Termins und der Sprache der Oberfläche.
def appt(title, team, kind, time, place="", cancelled=False, **detail):
    return dict(title=title, team=team, kind=kind, time=time, place=place, cancelled=cancelled, **detail)


UPCOMING = [
    ("Montag, 14. Dezember", [
        appt("Leiterrunde Dezember", "Leitungsteam", MEETING, "19:00 – 21:00 Uhr", "Gemeindehaus St. Markus"),
    ]),
    ("Mittwoch, 16. Dezember", [
        appt("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", MEETING, "17:00 – 19:00 Uhr", "Waldparkplatz"),
    ]),
    ("Donnerstag, 17. Dezember", [
        appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, "23:59 Uhr"),
    ]),
    ("Freitag, 18. Dezember", [
        appt("Winterfahrt", "Jugendkreis", MEETING, "18:00 Uhr – So, 20.12., 14:00 Uhr", "Jugendherberge Hohenfels"),
    ]),
    ("Mittwoch, 23. Dezember", [
        appt("Kassenprüfung", "Vorstand", MEETING, "18:00 – 19:00 Uhr", "Büro", cancelled=True),
    ]),
    ("Donnerstag, 7. Januar 2027", [
        appt("Planungstreffen Zeltlager", "Zeltlager 2027", MEETING, "19:00 – 21:30 Uhr", "Online"),
    ]),
]

PAST = [
    ("Freitag, 11. Dezember", [
        appt("Gruppenstunde: Basteln", "Gruppe Wölfe", MEETING, "17:00 – 18:30 Uhr", "Gemeindehaus St. Markus"),
    ]),
    ("Mittwoch, 9. Dezember", [
        appt("Vorstandssitzung", "Vorstand", MEETING, "19:30 – 21:00 Uhr", "Büro"),
        appt("Elternabend Winterfahrt", "Jugendkreis", MEETING, "18:00 – 19:00 Uhr", "Pfarrsaal", cancelled=True),
    ]),
    ("Samstag, 5. Dezember", [
        appt("Anmeldestart Winterfahrt", "Jugendkreis", DEADLINE, "10:00 Uhr"),
    ]),
]

DESCRIPTION = ("Rückblick auf die Waldweihnacht, Planung der Winterfahrt und Verteilung der Gruppenstunden im Januar."
               "\nBitte Kalender mitbringen.")
DETAIL_MEETING = appt("Leiterrunde Dezember", "Leitungsteam", MEETING, "", "Gemeindehaus St. Markus",
                      begin="Montag, 14. Dezember 2026, 19:00 Uhr", end="Montag, 14. Dezember 2026, 21:00 Uhr",
                      description=DESCRIPTION)
DETAIL_CANCELLED = appt("Kassenprüfung", "Vorstand", MEETING, "", "Büro", cancelled=True,
                        begin="Mittwoch, 23. Dezember 2026, 18:00 Uhr", end="Mittwoch, 23. Dezember 2026, 19:00 Uhr",
                        description="Verschoben auf Januar, neuer Termin folgt.")
DETAIL_DEADLINE = appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, "",
                       begin="Donnerstag, 17. Dezember 2026, 23:59 Uhr")
DETAIL_LABEL_WIDTH = 128
DETAIL_ACTIONS = ["Ändern", "Absagen", "Löschen"]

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

ROW_ARROW = s105.MIN_TARGET


# --- Bausteine ----------------------------------------------------------

def draw_header(pen, x, y, width, bp, create_state="normal", create=True):
    """Überschrift „Termine“ mit „Termin anlegen“ rechts; auf Mobil nur das Symbol. Ohne Team entfällt der Button."""
    w, h = pen.text(x, y, "Termine", "heading-h1", "text.primary", width=width)
    if create:
        button = dict(BTN_CREATE, icon_only=True) if s9.is_mobile(bp) else BTN_CREATE
        bw, bh = s9.button(Pen(), button, "normal", 0, 0)
        s9.button(pen, button, create_state, x + width - bw, y + (h - bh) / 2)
    return h


def draw_toggle(pen, x, y, width, bp, selected):
    """Umschalter „Kommend“ / „Vergangene“; auf Mobil füllt er die Spaltenbreite."""
    return s105.draw_toggle_group(selected, "normal", width if s9.is_mobile(bp) else None)(pen, x, y)[1]


def draw_arrow(pen, cx, cy):
    """Winkel nach rechts: die ganze Zeile führt zum Detail (Link), der Winkel ist dekorativ."""
    half, color = 5, T.color("text.secondary")
    pen.line(cx - half / 2, cy - half, cx + half / 2, cy, color, width=2)
    pen.line(cx + half / 2, cy, cx - half / 2, cy + half, color, width=2)


def draw_row(pen, x, y, width, item, separator=False):
    """Eine Terminzeile: Zeit, Titel, Abzeichen (Art, abgesagt), Team und Ort; gibt die Höhe zurück."""
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.1")
    left = x + pad
    text_w = width - 2 * pad - ROW_ARROW - T.px("space.3")
    title_color = "text.secondary" if item["cancelled"] else "text.primary"
    badges = [BADGE_MEETING if item["kind"] == MEETING else BADGE_DEADLINE]
    if item["cancelled"]:
        badges.append(BADGE_CANCELLED)
    meta = " · ".join(part for part in (item["team"], item["place"]) if part)

    cy = y + pad_y
    cy += pen.text(left, cy, item["time"], "body-s-semibold", "text.secondary", width=text_w)[1] + gap
    cy += pen.text(left, cy, item["title"], "body-m-semibold", title_color, width=text_w)[1] + gap
    bx = left
    badge_h = 0
    for badge in badges:
        bw, badge_h = s105.draw_badge(badge)(pen, bx, cy)
        bx += bw + T.px("space.2")
    cy += badge_h + gap
    cy += pen.text(left, cy, meta, "body-s-regular", "text.secondary", width=text_w)[1]
    height = cy + pad_y - y
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    draw_arrow(pen, x + width - pad - ROW_ARROW / 2, y + height / 2)
    return height


def draw_group(pen, x, y, width, heading, items):
    """Tagesgruppe: Überschrift (h2) und eine Liste mit den Terminen des Tages."""
    head_h = pen.text(x, y, heading, "heading-h3", "text.primary", width=width)[1]
    top = y + head_h + T.px("space.2")
    heights = [draw_row(Pen(), x, 0, width, item) for item in items]
    pen.rect(x, top, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.lg"))
    for n, (item, h) in enumerate(zip(items, heights)):
        draw_row(pen, x, top, width, item, separator=n > 0)
        top += h
    return head_h + T.px("space.2") + sum(heights)


def groups(data, width):
    return [lambda pen, x, y, heading=heading, items=items: draw_group(pen, x, y, width, heading, items)
            for heading, items in data]


# --- Seiten Terminliste ---------------------------------------------------

def centered_screen(parts_factory):
    """Seite mit Inhalt fester Höchstbreite, mittig auf der Seite (auf Mobil füllt er die Breite bis zum Rand)."""
    def draw(pen, x, y, bp):
        width = s9.content_width(bp)
        top = T.px(bp["top"])
        left = x + (bp["width"] - width) / 2
        return top + s9.stack(pen, left, y + top, parts_factory(width, bp)) + SCREEN_BOTTOM
    return draw


def head_parts(width, bp, selected=0, create_state="normal"):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp, create_state),
            lambda pen, x, y: draw_toggle(pen, x, y, width, bp, selected)]


def page_upcoming(width, bp):
    return head_parts(width, bp) + groups(UPCOMING, width)


TRUNCATED_PAST = "Es werden nur die 200 jüngsten vergangenen Termine angezeigt."


def page_past(width, bp):
    def truncated(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_INFO, TRUNCATED_PAST, False)[1]
    return head_parts(width, bp, 1) + groups(PAST, width) + [truncated]


def draw_empty(pen, x, y, width, text, button=None):
    """Leerzustand als Karte mit Text und optionaler Handlungsaufforderung."""
    pad = T.px("space.4")
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    bh = s9.button(Pen(), button, "normal", 0, 0)[1] if button else 0
    h = 2 * pad + th + ((T.px("space.4") + bh) if button else 0)
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.lg"))
    pen.text(x + pad, y + pad, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    if button:
        s9.button(pen, button, "normal", x + pad, y + pad + th + T.px("space.4"))
    return h


def page_empty_member(width, bp):
    button = dict(BTN_CREATE, key="appointments.empty.create")
    return head_parts(width, bp) + [lambda pen, x, y: draw_empty(
        pen, x, y, width, "Für deine Teams stehen keine Termine an.", button)]


def page_empty_past(width, bp):
    return head_parts(width, bp, 1) + [lambda pen, x, y: draw_empty(
        pen, x, y, width, "Es gibt keine vergangenen Termine.")]


def page_empty_no_team(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp, create=False),
            lambda pen, x, y: draw_empty(pen, x, y, width, "Termine gehören zu Teams. Du bist noch in keinem Team.",
                                         BTN_TEAMS)]


def page_loading(width, bp):
    return head_parts(width, bp, 0, "deaktiviert") + [lambda pen, x, y: s105.draw_list("laden", width)(pen, x, y)[1]]


def error_block(width, text):
    def draw(pen, x, y):
        _, ah = s9.draw_alert(pen, x, y, width, ALERT_ERROR, text, False)
        _, bh = s9.button(pen, BTN_RETRY, "normal", x, y + ah + T.px("space.4"))
        return ah + T.px("space.4") + bh
    return draw


def page_error(width, bp):
    return head_parts(width, bp) + [error_block(width, "Die Termine konnten nicht geladen werden.")]


# --- Seiten Detailansicht -------------------------------------------------

def back_part(pen, x, y):
    return s9.button(pen, BTN_BACK, "normal", x, y)[1]


def title_part(width, item):
    """Titel (h1) mit den Abzeichen für Art und Absage direkt darunter."""
    def draw(pen, x, y):
        color = "text.secondary" if item["cancelled"] else "text.primary"
        top = y
        y += pen.text(x, y, item["title"], "heading-h1", color, width=width)[1] + T.px("space.3")
        badges = [BADGE_MEETING if item["kind"] == MEETING else BADGE_DEADLINE]
        if item["cancelled"]:
            badges.append(BADGE_CANCELLED)
        h = 0
        for badge in badges:
            bw, h = s105.draw_badge(badge)(pen, x, y)
            x += bw + T.px("space.2")
        return y + h - top
    return draw


def detail_rows(item):
    """Beschriftung/Wert-Paare der Detailkarte; leere Angaben entfallen."""
    rows = []
    if item["kind"] == MEETING:
        rows += [("Beginn", item["begin"]), ("Ende", item["end"])]
    else:
        rows.append(("Zeitpunkt", item["begin"]))
    rows.append(("Zeitzone", TIME_ZONE))
    if item["place"]:
        rows.append(("Ort", item["place"]))
    rows.append(("Team", item["team"]))
    if item.get("description"):
        rows.append(("Beschreibung", item["description"]))
    return rows


def draw_detail_card(pen, x, y, width, bp, item):
    pad, pad_y = T.px("space.4"), T.px("space.3")
    mobile = s9.is_mobile(bp)
    label_w = DETAIL_LABEL_WIDTH if not mobile else 0
    value_x = x + pad + (label_w + T.px("space.4") if not mobile else 0)
    value_w = x + width - pad - value_x

    def row(pen_, top, label, value):
        lh = pen_.text(x + pad, top + pad_y, label, "body-s-semibold", "text.secondary", width=None)[1]
        vy = top + pad_y + (lh + T.px("space.1") if mobile else 0)
        vh = pen_.text(value_x if not mobile else x + pad, vy, value, "body-m-regular", "text.primary",
                       width=value_w if not mobile else width - 2 * pad)[1]
        return (lh + T.px("space.1") + vh if mobile else max(lh, vh)) + 2 * pad_y

    rows = detail_rows(item)
    heights = [row(Pen(), 0, label, value) for label, value in rows]
    pen.rect(x, y, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.lg"))
    top = y
    for n, ((label, value), h) in enumerate(zip(rows, heights)):
        if n:
            pen.line(x, top, x + width, top, T.color("border.default"))
        row(pen, top, label, value)
        top += h
    return sum(heights)


def draw_action_slots(pen, x, y, width):
    """Platz für Ändern, Absagen und Löschen: gestrichelte Felder in Buttongröße, in der Oberfläche leer."""
    gap = T.px("space.2")
    cx, cy, row_h = x, y, 0
    for label in DETAIL_ACTIONS:
        bw, bh = s9.button(Pen(), dict(SECONDARY, sample=label), "normal", 0, 0)
        if cx > x and cx + bw > x + width:
            cx, cy = x, cy + row_h + gap
        pen.rect(cx, cy, bw, bh, stroke=T.color("border.default"), radius=T.px("radius.md"), dashed=True)
        pen.centered(cx, cy, bw, bh, label, "body-m-semibold", "text.muted")
        cx, row_h = cx + bw + gap, bh
    return cy + row_h - y


def page_detail(item, cancelled_notice=False):
    def factory(width, bp):
        parts = [back_part, title_part(width, item)]
        if cancelled_notice:
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_WARNING,
                                                         "Dieser Termin wurde abgesagt.", False)[1])
        parts += [lambda pen, x, y: draw_detail_card(pen, x, y, width, bp, item),
                  lambda pen, x, y: draw_action_slots(pen, x, y, width)]
        return parts
    return factory


def page_detail_loading(width, bp):
    return [back_part, lambda pen, x, y: s105.draw_list("laden", width)(pen, x, y)[1]]


def page_detail_error(width, bp):
    return [back_part, error_block(width, "Der Termin konnte nicht geladen werden.")]


def page_not_found(width, bp):
    def message(pen, x, y):
        h = pen.text(x, y, "Termin nicht gefunden", "heading-h1", "text.primary", width=width)[1]
        h += T.px("space.3")
        return h + pen.text(x, y + h, "Prüfe den Link oder wähle einen Termin aus der Liste.", "body-m-regular",
                            "text.secondary", width=width)[1]
    return [back_part, message]


# --- Zustände (Zeilen im Rahmen) ----------------------------------------

LIST_NOTES = [
    "Der App-Rahmen mit Navigation (Ticket 226, Eintrag „Termine“) steht nicht in diesem Wireframe; hier ist nur"
    " der Inhalt rechts bzw. unter ihm gezeichnet.",
    "Seitenkopf: h1 appointments.title „Termine“ ({typography.style.heading-h1}, {text.primary}); rechts"
    " Button primär appointments.create „Termin anlegen“ mit Plus-Symbol (S105), auf Mobil nur das Symbol"
    " (aria-label aus appointments.create). Er öffnet den Dialog aus S14 und erscheint, sobald die Person Mitglied"
    " eines Teams ist; die Umsetzung zeigt ihn erst mit dem Dialog (Ticket 246).",
]

TOGGLE_NOTE = (
    "Umschalter (S105, neu): Gruppe mit aria-label appointments.view „Anzeige“, Segmente"
    " appointments.view.upcoming „Kommend“ (Standard) und appointments.view.past „Vergangene“. Er steht unter dem"
    " Seitenkopf, auf Mobil in voller Spaltenbreite. Beim Wechsel lädt die Liste neu (Zustand Laden), der Fokus"
    " bleibt auf dem Segment.")

ROW_NOTES = [
    "Kommend heißt: Das Ende (bei Frist/Marke der Beginn) liegt nicht in der Vergangenheit; ein laufendes Treffen"
    " bleibt also in der Liste. Sortiert nach Beginn, älteste zuerst.",
    "Gruppiert nach Tag: Überschrift (semantisch h2) appointments.day mit Wochentag, Tag und Monat, das Jahr nur,"
    " wenn es nicht das laufende ist ({typography.style.heading-h3}, {text.primary}); je Tag eine Liste (S105:"
    " Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Trenner {border.default}). Ein Termin steht"
    " unter dem Tag seines Beginns in seiner Zeitzone.",
    "Zeile = Link zum Detail, die ganze Fläche ist bedienbar: Zeit ({typography.style.body-s-semibold},"
    " {text.secondary}), Titel ({typography.style.body-m-semibold}, {text.primary}, Text des Links), Abzeichen,"
    " darunter Team und Ort ({typography.style.body-s-regular}, {text.secondary}), rechts ein dekorativer Winkel."
    " Innenabstand {space.4} seitlich, {space.3} oben und unten. Der Aufbau ist auf allen Breiten gleich: eine"
    " mehrtägige Zeit trägt keine feste Zeitspalte.",
    "Art in jedem Eintrag als Abzeichen neutral (S105, Text): appointment.kind.meeting „Treffen“ oder"
    " appointment.kind.deadline „Frist/Marke“. Ort fehlt, entfällt er samt Trennpunkt (Anmeldeschluss).",
    "Abgesagt: zusätzlich Abzeichen Gefahr appointment.status.cancelled „Abgesagt“ ({bg.danger-subtle},"
    " {text.danger}) und Titel in {text.secondary}. Die Kennzeichnung ist Text, nicht nur Farbe. Zeit und Ort"
    " bleiben lesbar, der Termin bleibt in der Liste (Kassenprüfung).",
    "Zeitangaben (Intl.DateTimeFormat, Zeitzone des Termins, Sprache der Oberfläche): Treffen am selben Tag als"
    " Bereich „19:00 – 21:00 Uhr“; endet es an einem anderen Tag, trägt das Ende Wochentag und Datum"
    " („18:00 Uhr – So, 20.12., 14:00 Uhr“, Winterfahrt); Frist/Marke nur die Uhrzeit „23:59 Uhr“, ohne „bis“"
    " oder „ab“, weil die Art Frist und Marke nicht unterscheidet.",
]

SCREENS = [
    dict(caption="Terminliste · Zustand Normal (kommend)", draw=centered_screen(page_upcoming), page=True,
         notes=LIST_NOTES + [TOGGLE_NOTE] + ROW_NOTES),
    dict(caption="Terminliste · Zustand Normal (Vergangene)", draw=centered_screen(page_past), page=True, notes=[
        "Umschalter auf „Vergangene“: umgekehrte Reihenfolge, jüngster Termin zuerst, Tage absteigend und auch"
        " innerhalb eines Tages. Aufbau der Zeile, Zeitangaben und Abzeichen bleiben wie bei „Kommend“; abgesagte"
        " Termine (Elternabend) bleiben sichtbar, die Frist/Marke zeigt wieder nur die Uhrzeit.",
        "Gekürzt: Die Liste zeigt höchstens 200 Einträge (Annahme aus Ticket 243). Gibt es mehr, steht am Ende ein"
        " Alert Info ohne Schließen (S105, Ersatzfarben wie dort vermerkt) appointments.truncated.past „Es werden"
        " nur die 200 jüngsten vergangenen Termine angezeigt.“, bei „Kommend“ appointments.truncated.upcoming"
        " „Es werden nur die 200 nächsten Termine angezeigt.“. Blättern und Filtern sind nicht Teil dieser Story.",
    ]),
    dict(caption="Terminliste · Zustand Leer (Mitglied eines Teams)", draw=centered_screen(page_empty_member),
         page=True, notes=[
        "Leer, Mitglied mindestens eines Teams (Ansicht „Kommend“): Karte (Fläche {bg.surface}, Rahmen"
        " {border.default}) mit Text appointments.empty.text „Für deine Teams stehen keine Termine an.“"
        " ({typography.style.body-m-regular}, {text.muted}) und Button primär appointments.empty.create"
        " „Termin anlegen“ mit Plus-Symbol: Handlungsaufforderung, führt in den Dialog aus S14. Der Button im Kopf"
        " bleibt wie in S9 stehen.",
    ]),
    dict(caption="Terminliste · Zustand Leer (Vergangene)", draw=centered_screen(page_empty_past), page=True, notes=[
        "Leer in der Ansicht „Vergangene“: nur der Text appointments.empty.past „Es gibt keine vergangenen"
        " Termine.“, ohne Button: Ein neuer Termin läge in der Zukunft und stünde hier nicht.",
    ]),
    dict(caption="Terminliste · Zustand Leer (ohne Team)", draw=centered_screen(page_empty_no_team), page=True,
         notes=[
        "Leer ohne Team: Text appointments.empty.no-team „Termine gehören zu Teams. Du bist noch in keinem Team.“"
        " und Button sekundär appointments.empty.teams „Zu den Teams“ (Link zur Teamliste aus S9, dort wird ein"
        " Team angelegt). Im Kopf fehlen „Termin anlegen“ (ohne Team gibt es keinen Ort für den Termin) und der"
        " Umschalter (nichts zu wechseln).",
        "Welche Leervariante gilt, entscheidet die Seite über team.list: leere Teamliste → ohne Team, sonst"
        " Mitglied (Hinweis für die Umsetzung).",
    ]),
    dict(caption="Terminliste · Zustand Laden", draw=centered_screen(page_loading), page=True, notes=[
        "Laden: Liste laden aus S105 (list.loading „Lädt …“, role=status) mit Platzhalterbalken; „Termin anlegen“"
        " ist deaktiviert ({bg.muted}, {text.muted}, {border.default}), solange die Mitgliedschaft nicht bekannt"
        " ist. Der Umschalter bleibt bedienbar. Beim Wechsel Kommend/Vergangene zeigt nur der Listenbereich"
        " diesen Zustand, der Fokus bleibt auf dem Umschalter.",
    ]),
    dict(caption="Terminliste · Zustand Fehler (Laden fehlgeschlagen)", draw=centered_screen(page_error), page=True,
         notes=[
        "Alert Fehler appointments.error „Die Termine konnten nicht geladen werden.“ ohne Schließen (S105,"
        " role=alert) und Button sekundär appointments.retry „Erneut versuchen“ mit Symbol refresh-cw; er lädt"
        " dieselbe Ansicht (Kommend oder Vergangene) neu. Kopf und Umschalter bleiben stehen.",
    ]),
]

DETAIL_COMMON = [
    "Kopf: Button sekundär appointment.back „Alle Termine“ (S105) führt zur Liste und ist auf Mobil der schnelle Weg"
    " zurück. Darunter der Titel als h1 ({typography.style.heading-h1}, {text.primary}; lange Titel brechen um)"
    " und die Abzeichen für Art und, falls abgesagt, „Abgesagt“.",
]

SCREENS += [
    dict(caption="Termin-Detail · Zustand Normal (Treffen)", draw=centered_screen(page_detail(DETAIL_MEETING)),
         page=True, notes=DETAIL_COMMON + [
        "Angaben in einer Karte (Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.lg}, Trenner"
        " {border.default}) als Liste von Beschriftung/Wert-Paaren (dl): Beschriftung"
        " ({typography.style.body-s-semibold}, {text.secondary}), Wert ({typography.style.body-m-regular},"
        " {text.primary}). Mobil steht die Beschriftung über dem Wert, ab Tablet links in einer Spalte von 128 px.",
        "Beginn und Ende mit vollem Datum („Montag, 14. Dezember 2026, 19:00 Uhr“), in der Zeitzone des Termins."
        " Die Zeitzone steht als eigene Zeile (appointment.time-zone), solange nicht auf die Person umgerechnet"
        " wird (Ticket 16); danach kann sie entfallen oder die Zeitzone der Person nennen.",
        "Ort und Beschreibung stehen nur, wenn sie vorhanden sind. Die Beschreibung behält Zeilenumbrüche und bricht"
        " lange Zeilen um; kein Markdown, keine Links (nicht Teil der Story).",
        "Platz für Aktionen unter der Karte: gestrichelte Felder in Buttongröße für Ändern und Absagen (Story 15) und"
        " Löschen (Ticket 143); in der Oberfläche leer. Kommen die Aktionen hinzu, ändert sich das Layout nicht."
        " Welche Aktion bei einem abgesagten Termin steht (etwa Wiederherstellen), legt Story 15 fest.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal (abgesagt)",
         draw=centered_screen(page_detail(DETAIL_CANCELLED, True)), page=True, notes=[
        "Abgesagter Termin: Abzeichen „Abgesagt“ neben der Art, Titel in {text.secondary} und darüber der Hinweis"
        " als Alert Warnung (S105, ohne Schließen) appointment.cancelled.notice „Dieser Termin wurde abgesagt.“"
        " Alle Angaben bleiben lesbar; die Kennzeichnung ist Text, nicht nur Farbe.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal (Frist/Marke)", draw=centered_screen(page_detail(DETAIL_DEADLINE)),
         page=True, notes=[
        "Frist/Marke: eine Zeile „Zeitpunkt“ (appointment.at) statt Beginn und Ende. Ohne Ort und ohne Beschreibung"
        " entfallen die Zeilen, es steht kein Platzhalter „–“ da.",
    ]),
    dict(caption="Termin-Detail · Zustand Laden", draw=centered_screen(page_detail_loading), page=True, notes=[
        "Laden: Liste laden aus S105 (list.loading „Lädt …“, role=status); Titel und Karte erscheinen erst mit den"
        " Daten. „Alle Termine“ ist sofort bedienbar.",
    ]),
    dict(caption="Termin-Detail · Zustand Fehler (Laden fehlgeschlagen)", draw=centered_screen(page_detail_error),
         page=True, notes=[
        "Alert Fehler appointment.error „Der Termin konnte nicht geladen werden.“ ohne Schließen (role=alert) und"
        " Button sekundär appointment.retry „Erneut versuchen“. Fehler beim Laden sind Netz- oder Serverfehler;"
        " ein unbekannter oder verborgener Termin ist der nächste Zustand.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung (nicht gefunden)", draw=centered_screen(page_not_found),
         page=True, notes=[
        "„Nicht gefunden“ ist hier zugleich der Zustand Ohne Berechtigung: Der Server antwortet für einen unbekannten"
        " Termin, einen Termin ohne Mitgliedschaft und den Termin eines gelöschten Teams gleich (not_found), und die"
        " Seite zeigt in allen Fällen dieselbe Meldung, ohne Hinweis auf seine Existenz.",
        "h1 appointment.not-found.title „Termin nicht gefunden“ und Text appointment.not-found.text „Prüfe den Link"
        " oder wähle einen Termin aus der Liste.“ ({typography.style.body-m-regular}, {text.secondary}); der Weg"
        " zurück ist „Alle Termine“. Auch hier steht die Meldung ohne Alert, es ist kein Fehler des Systems.",
    ]),
]

NOT_APPLICABLE = [
    "Terminliste, Ohne Berechtigung: nicht zutreffend. Die Liste enthält nur Termine, die die Person sehen darf; die"
    " übrigen fehlen ohne Hinweis. Die Seite selbst steht jeder angemeldeten Person offen (ohne Team: Leerzustand).",
    "Termin-Detail, Leer: nicht zutreffend. Ein Termin hat immer Titel, Art, Team und Beginn; leere Angaben (Ort,"
    " Beschreibung) lassen ihre Zeile weg. Der Fall „es gibt keinen Termin“ ist Nicht gefunden.",
]

MISSING = "\n".join([
    "Aus S105 und S9 wiederverwendet: Button, Icon-Button, Badge, Alert, Liste (laden), Umschalter (neu aus"
    " diesem Task), Seitenkopf-Muster aus S9. Fehlt im Design-System (Meldung für spätere Design-System-Tasks,"
    " nichts erfunden):",
    "· Terminzeile (Zeit, Titel, Abzeichen, Team und Ort, Winkel) und Tagesgruppe: hier aus Liste und Abzeichen"
    " zusammengesetzt und im Story-Wireframe gezeichnet, keine Komponente. Absehbar kehrt sie auf der Startseite"
    " „Als Nächstes“ und bei Veranstaltungen wieder; wer sie dort braucht, hebt sie dann nach S105.",
    "· Beschriftung/Wert-Liste (Detailkarte): ebenfalls hier gezeichnet; kehrt bei Veranstaltung und Terminfindung"
    " wieder.",
    "· Symbole: Der Symbolsatz kennt keine für Zeit („clock“), Ort („map-pin“), Frist („flag“) und abgesagt"
    " („ban“); die Angaben tragen Text, nicht Symbole. Der Winkel nach rechts in der Zeile ist wie in S10 aus zwei"
    " Linien gebaut (Vorschlag Lucide „chevron-right“, siehe wiki/proposals/2026-12-13-symbole-chevron.md).",
    "· Warnung-Alert: weiter ohne Token border.warning, Rahmen ersatzweise {border.default}; Info-Alert mit"
    " Ersatzfarben (wie S105).",
])

CANVAS_NOTES = [
    "Story 239 „Termine ansehen“ (Ticket 239). Zu sehen: Terminliste (Normal kommend und Vergangene, Leer in drei"
    " Varianten, Laden, Fehler) und Termin-Detail (Normal als Treffen, abgesagt und als Frist/Marke, Laden, Fehler,"
    " Nicht gefunden). Nicht Teil: Anlegen (Ticket 14), Ändern und Absagen (Ticket 15), Löschen (Ticket 143),"
    " Rückmeldungen, Kalender-Feed, Suche und Filter, Umrechnung auf die Zeitzone der Person (Ticket 16).",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    "Zeit und Datum (Entscheidung dieses Wireframes, der PO prüft im PR): Die Liste gruppiert nach Tag, die Zeile"
    " trägt deshalb nur die Uhrzeit; das spart Breite auf 320 px und wiederholt das Datum nicht. Treffen zeigen"
    " einen Zeitbereich, Frist/Marke nur die Uhrzeit (kein „bis“ oder „ab“, die Art unterscheidet Frist und Marke"
    " nicht). Das Detail nennt das volle Datum je Angabe. Alle Zeiten stehen in der Zeitzone des Termins"
    " (Europe/Berlin), bis Ticket 16 sie auf die Person umrechnet; das Detail zeigt die Zeitzone deshalb als Zeile.",
    MISSING,
]


# --- Layout der Rahmen ----------------------------------------------------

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
        wf.text(x + FRAME_PADDING, row_y, screen["caption"], 16, 20, CHROME_TEXT,
                width=bp["width"] - 2 * FRAME_PADDING, frame=frame)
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
    wf = Wireframe("S239-termine-ansehen", "chronos-v3/designs/wireframes/generator/S239-termine-ansehen.py")
    wf.text(0, 0, "S239 Termine ansehen: Wireframe zu Ticket 239 (Task 242)", 28, 36, CHROME_TEXT)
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

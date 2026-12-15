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
BADGE_BRAND = s105.BADGE_VARIANTS[1]
BADGE_DANGER = s105.BADGE_VARIANTS[4]

BTN_CREATE = dict(PRIMARY, key="appointments.create", sample="Termin anlegen", icon="plus")
BTN_TEAMS = dict(SECONDARY, key="appointments.empty.teams", sample="Zu den Teams")
BTN_RETRY = dict(SECONDARY, key="appointments.retry", sample="Erneut versuchen", icon="refresh-cw")
BADGE_DEADLINE = dict(BADGE_BRAND, key="appointment.kind.deadline", sample="Frist/Marke")
BADGE_CANCELLED = dict(BADGE_DANGER, key="appointment.status.cancelled", sample="Abgesagt")

TIME_ZONE = "Europe/Berlin"
MEETING, DEADLINE = "meeting", "deadline"

# Beispieldaten, erfunden. „Heute“ ist Montag, der 14. Dezember 2026. Die Zeitangaben stehen fertig formatiert da;
# die Oberfläche formatiert mit Intl.DateTimeFormat in der Zeitzone des Termins und der Sprache der Oberfläche.
def appt(title, team, kind, when, time, place="", cancelled=False, **detail):
    """when: (Wochentag, Tag, Monat) für die Datumskachel; time: Zeitangabe der Zeile."""
    return dict(title=title, team=team, kind=kind, when=when, time=time, place=place, cancelled=cancelled, **detail)


UPCOMING = [
    ("Diese Woche", [
        appt("Leiterrunde Dezember", "Leitungsteam", MEETING, ("Mo", "14", "Dez"), "19:00 – 21:00 Uhr",
             "Gemeindehaus St. Markus"),
        appt("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", MEETING, ("Mi", "16", "Dez"), "17:00 – 19:00 Uhr",
             "Waldparkplatz"),
        appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, ("Do", "17", "Dez"), "23:59 Uhr"),
        appt("Winterfahrt", "Jugendkreis", MEETING, ("Fr", "18", "Dez"), "18:00 Uhr – So, 20.12., 14:00 Uhr",
             "Jugendherberge Hohenfels"),
    ]),
    ("Nächste Woche", [
        appt("Kassenprüfung", "Vorstand", MEETING, ("Mi", "23", "Dez"), "18:00 – 19:00 Uhr", "Büro",
             cancelled=True),
    ]),
    ("Januar 2027", [
        appt("Planungstreffen Zeltlager", "Zeltlager 2027", MEETING, ("Do", "7", "Jan"), "19:00 – 21:30 Uhr",
             "Online"),
    ]),
]

PAST = [
    ("Letzte Woche", [
        appt("Gruppenstunde: Basteln", "Gruppe Wölfe", MEETING, ("Fr", "11", "Dez"), "17:00 – 18:30 Uhr",
             "Gemeindehaus St. Markus"),
        appt("Vorstandssitzung", "Vorstand", MEETING, ("Mi", "9", "Dez"), "19:30 – 21:00 Uhr", "Büro"),
        appt("Elternabend Winterfahrt", "Jugendkreis", MEETING, ("Mi", "9", "Dez"), "18:00 – 19:00 Uhr", "Pfarrsaal",
             cancelled=True),
    ]),
    ("Vorletzte Woche", [
        appt("Anmeldestart Winterfahrt", "Jugendkreis", DEADLINE, ("Sa", "5", "Dez"), "10:00 Uhr"),
    ]),
]

DESCRIPTION = ("Rückblick auf die Waldweihnacht, Planung der Winterfahrt und Verteilung der Gruppenstunden im Januar."
               "\nBitte Kalender mitbringen.")
DETAIL_MEETING = appt("Leiterrunde Dezember", "Leitungsteam", MEETING, ("Mo", "14", "Dez"), "",
                      "Gemeindehaus St. Markus",
                      begin="Montag, 14. Dezember 2026, 19:00 Uhr", end="Montag, 14. Dezember 2026, 21:00 Uhr",
                      description=DESCRIPTION)
DETAIL_CANCELLED = appt("Kassenprüfung", "Vorstand", MEETING, ("Mi", "23", "Dez"), "", "Büro", cancelled=True,
                        begin="Mittwoch, 23. Dezember 2026, 18:00 Uhr", end="Mittwoch, 23. Dezember 2026, 19:00 Uhr",
                        description="Verschoben auf Januar, neuer Termin folgt.")
DETAIL_DEADLINE = appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, ("Do", "17", "Dez"), "",
                       begin="Donnerstag, 17. Dezember 2026, 23:59 Uhr")
DETAIL_LABEL_WIDTH = 128
DETAIL_ACTIONS = ["Ändern", "Absagen", "Löschen"]

CAPTION_HEIGHT = s105.CAPTION_HEIGHT
ROW_GAP = s9.ROW_GAP
ANNOTATION_GAP = s105.ANNOTATION_GAP
ANNOTATION_WIDTH = s105.ANNOTATION_WIDTH
FRAME_GAP = s105.FRAME_GAP
FRAME_PADDING = s105.FRAME_PADDING
NOTE_SIZE = s105.NOTE_SIZE
NOTE_LINE = s105.NOTE_LINE
NOTE_PADDING = s105.NOTE_PADDING
CANVAS_WIDTH = s105.CANVAS_WIDTH

DATE_TILE = 52  # Maß ohne Token (Entwurf: size.date-tile)
DATE_TILE_LARGE = 68  # Maß ohne Token (Entwurf: size.date-tile-large)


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
    """Umschalter „Kommende“ / „Vergangene“, linksbündig unter dem Seitenkopf."""
    return s105.draw_toggle_group(selected, "normal")(pen, x, y)[1]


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


def row_badges(item):
    badges = [BADGE_DEADLINE] if item["kind"] == DEADLINE else []
    return badges + ([BADGE_CANCELLED] if item["cancelled"] else [])


def draw_row(pen, x, y, width, item, bp, separator=False):
    """Eine Terminzeile: Datumskachel, Titel, Zeit und Ort, Team, Abzeichen; gibt die Höhe zurück."""
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.2")
    left = x + pad + DATE_TILE + T.px("space.3")
    badges = row_badges(item)
    badge_w = sum(s105.draw_badge(b)(Pen(), 0, 0)[0] for b in badges) + gap * max(len(badges) - 1, 0)
    mobile = s9.is_mobile(bp)
    side = 0 if mobile or not badges else badge_w + T.px("space.3")
    text_w = x + width - pad - side - left
    title_color = "text.secondary" if item["cancelled"] else "text.primary"
    meta = " · ".join(part for part in (item["time"], item["place"]) if part)

    cy = y + pad_y
    cy += pen.text(left, cy, item["title"], "body-m-semibold", title_color, width=text_w)[1]
    cy += pen.text(left, cy, meta, "body-s-regular", "text.secondary", width=text_w)[1]
    cy += pen.text(left, cy, item["team"], "caption", "text.secondary", width=text_w)[1]
    if mobile and badges:
        bx, cy = left, cy + gap
        for badge in badges:
            bw, bh = s105.draw_badge(badge)(pen, bx, cy)
            bx += bw + gap
        cy += bh
    height = max(cy, y + pad_y + DATE_TILE) + pad_y - y
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    draw_date_tile(pen, x + pad, y + pad_y, item["when"])
    if badges and not mobile:
        bx = x + width - pad - badge_w
        badge_h = s105.draw_badge(badges[0])(Pen(), 0, 0)[1]
        for badge in badges:
            bw, _ = s105.draw_badge(badge)(pen, bx, y + (height - badge_h) / 2)
            bx += bw + gap
    return height


def draw_group(pen, x, y, width, heading, items, bp):
    """Wochengruppe: Überschrift (h2, Großbuchstaben) und eine Liste mit den Terminen der Woche."""
    head_h = pen.text(x, y, heading.upper(), "nav-compact", "text.secondary", width=width)[1]
    top = y + head_h + T.px("space.2")
    heights = [draw_row(Pen(), x, 0, width, item, bp) for item in items]
    pen.rect(x, top, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    for n, (item, h) in enumerate(zip(items, heights)):
        draw_row(pen, x, top, width, item, bp, separator=n > 0)
        top += h
    return head_h + T.px("space.2") + sum(heights)


def groups(data, width, bp):
    return [lambda pen, x, y, heading=heading, items=items: draw_group(pen, x, y, width, heading, items, bp)
            for heading, items in data]


# --- Seiten Terminliste ---------------------------------------------------

def centered_screen(parts_factory):
    """Seite im App-Rahmen (S9), Navigationspunkt Termine."""
    return s9.framed_screen(parts_factory, "termine")


def head_parts(width, bp, selected=0, create_state="normal"):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp, create_state),
            lambda pen, x, y: draw_toggle(pen, x, y, width, bp, selected)]


def page_upcoming(width, bp):
    return head_parts(width, bp) + groups(UPCOMING, width, bp)


TRUNCATED_PAST = "Es werden nur die 200 jüngsten vergangenen Termine angezeigt."


def page_past(width, bp):
    def truncated(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_INFO, TRUNCATED_PAST, False)[1]
    return head_parts(width, bp, 1) + groups(PAST, width, bp) + [truncated]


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
    """Rücklink „Termine“ mit Winkel nach links, {text.brand}."""
    h = T.type_style("body-m-semibold")["line"]
    cx, half = x + 6, 5
    pen.line(cx + half / 2, y + h / 2 - half, cx - half / 2, y + h / 2, T.color("text.brand"), width=2)
    pen.line(cx - half / 2, y + h / 2, cx + half / 2, y + h / 2 + half, T.color("text.brand"), width=2)
    pen.text(x + 20, y, "Termine", "body-m-semibold", "text.brand")
    return h


def title_part(width, item, bp):
    """Kopf: große Datumskachel, Art und Team, Titel (h1); bei Absage darunter das Abzeichen."""
    def draw(pen, x, y):
        gap = T.px("space.4")
        text_x, text_w = x + DATE_TILE_LARGE + gap, width - DATE_TILE_LARGE - gap
        draw_date_tile(pen, x, y, item["when"], large=True)
        kind = "Treffen" if item["kind"] == MEETING else "Frist/Marke"
        cy = y + pen.text(text_x, y, "%s · %s" % (kind, item["team"]), "body-s-semibold", "text.secondary",
                          width=text_w)[1]
        color = "text.secondary" if item["cancelled"] else "text.primary"
        style = "heading-h2" if s9.is_mobile(bp) else "heading-h1"
        cy += pen.text(text_x, cy, item["title"], style, color, width=text_w)[1]
        if item["cancelled"]:
            cy += T.px("space.2") + s105.draw_badge(BADGE_CANCELLED)(pen, text_x, cy + T.px("space.2"))[1]
        return max(cy - y, DATE_TILE_LARGE)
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
             radius=T.px("radius.xl"))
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
        parts = [back_part, title_part(width, item, bp)]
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
    "Seitenkopf: h1 appointments.title „Termine“ ({typography.style.heading-h1}, {text.primary}); rechts"
    " Button primär appointments.create „Termin anlegen“ mit Plus-Symbol (S105), auf Mobil nur das Symbol"
    " (aria-label aus appointments.create). Er öffnet den Dialog aus S14 und erscheint, sobald die Person Mitglied"
    " eines Teams ist; die Umsetzung zeigt ihn erst mit dem Dialog (Ticket 246).",
]

TOGGLE_NOTE = (
    "Umschalter (S105, überarbeitet in Task 265): Pillen mit aria-label appointments.view „Anzeige“,"
    " appointments.view.upcoming „Kommende“ (Standard) und appointments.view.past „Vergangene“, linksbündig unter dem"
    " Seitenkopf, auf allen Breiten nebeneinander. Beim Wechsel lädt die Liste neu (Zustand Laden), der Fokus"
    " bleibt auf der Pille.")

ROW_NOTES = [
    "Kommende heißt: Das Ende (bei Frist/Marke der Beginn) liegt nicht in der Vergangenheit; ein laufendes Treffen"
    " bleibt also in der Liste. Sortiert nach Beginn, älteste zuerst.",
    "Gruppiert nach Woche wie im Entwurf (designs/entwurf/richtung-a): Überschrift (semantisch h2) in Großbuchstaben"
    " ({typography.style.nav-compact}, {text.secondary}) appointments.group.this-week „Diese Woche“,"
    " appointments.group.next-week „Nächste Woche“, danach je Monat („Januar 2027“, Jahr nur, wenn es nicht das"
    " laufende ist); bei Vergangene „Letzte Woche“, „Vorletzte Woche“, danach je Monat. Je Gruppe eine Liste"
    " (Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trenner {border.default}). Ein Termin steht"
    " in der Woche seines Beginns in seiner Zeitzone; die Woche beginnt am Montag.",
    "Zeile = Link zum Detail, die ganze Fläche ist bedienbar. Links die Datumskachel (52 px, Maß ohne Token, im"
    " Entwurf size.date-tile): Fläche {bg.muted}, Ecken {radius.lg}, Wochentag und Monat"
    " ({typography.style.nav-compact}, {text.secondary}), Tag ({typography.style.heading-h3}, {text.primary}),"
    " als Text mit der Zeit für Hilfstechnik („Montag, 14. Dezember“), die Kachel selbst aria-hidden. Rechts davon"
    " Titel ({typography.style.body-m-semibold}, {text.primary}, Text des Links), Zeit und Ort in einer Zeile"
    " ({typography.style.body-s-regular}, {text.secondary}), darunter das Team ({typography.style.caption},"
    " {text.secondary}). Innenabstand {space.4} seitlich, {space.3} oben und unten, Abstand Kachel–Text {space.3}.",
    "Abzeichen: nur Frist/Marke (appointment.kind.deadline, Art Marke {bg.brand-subtle}, {text.brand}) und"
    " Abgesagt; Treffen ist der Normalfall und trägt keines. Ab Tablet stehen sie rechts in der Zeile, auf Mobil"
    " unter dem Team. Ort fehlt, entfällt er samt Trennpunkt (Anmeldeschluss). Symbole für Zeit und Ort kennt der"
    " Symbolsatz nicht, der Trennpunkt ersetzt sie.",
    "Abgesagt: Abzeichen Gefahr appointment.status.cancelled „Abgesagt“ ({bg.danger-subtle}, {text.danger}) und"
    " Titel in {text.secondary}; in der Umsetzung zusätzlich durchgestrichen (im Wireframe nicht gezeichnet). Die"
    " Kennzeichnung ist Text, nicht nur Farbe. Zeit und Ort bleiben lesbar, der Termin bleibt in der Liste"
    " (Kassenprüfung).",
    "Zeitangaben (Intl.DateTimeFormat, Zeitzone des Termins, Sprache der Oberfläche): Treffen am selben Tag als"
    " Bereich „19:00 – 21:00 Uhr“; endet es an einem anderen Tag, trägt das Ende Wochentag und Datum"
    " („18:00 Uhr – So, 20.12., 14:00 Uhr“, Winterfahrt); Frist/Marke nur die Uhrzeit „23:59 Uhr“, ohne „bis“"
    " oder „ab“, weil die Art Frist und Marke nicht unterscheidet.",
]

SCREENS = [
    dict(caption="Terminliste · Zustand Normal (Kommende)", draw=centered_screen(page_upcoming), page=True,
         notes=LIST_NOTES + [TOGGLE_NOTE] + ROW_NOTES),
    dict(caption="Terminliste · Zustand Normal (Vergangene)", draw=centered_screen(page_past), page=True, notes=[
        "Umschalter auf „Vergangene“: umgekehrte Reihenfolge, jüngster Termin zuerst, Wochen absteigend und auch"
        " innerhalb eines Tages. Aufbau der Zeile, Zeitangaben und Abzeichen bleiben wie bei „Kommende“; abgesagte"
        " Termine (Elternabend) bleiben sichtbar, die Frist/Marke zeigt wieder nur die Uhrzeit.",
        "Gekürzt: Die Liste zeigt höchstens 200 Einträge (Annahme aus Ticket 243). Gibt es mehr, steht am Ende ein"
        " Alert Info ohne Schließen (S105, Ersatzfarben wie dort vermerkt) appointments.truncated.past „Es werden"
        " nur die 200 jüngsten vergangenen Termine angezeigt.“, bei „Kommende“ appointments.truncated.upcoming"
        " „Es werden nur die 200 nächsten Termine angezeigt.“. Blättern und Filtern sind nicht Teil dieser Story.",
    ]),
    dict(caption="Terminliste · Zustand Leer (Mitglied eines Teams)", draw=centered_screen(page_empty_member),
         page=True, notes=[
        "Leer, Mitglied mindestens eines Teams (Ansicht „Kommende“): Karte (Fläche {bg.surface}, Rahmen"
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
        " ist. Der Umschalter bleibt bedienbar. Beim Wechsel Kommende/Vergangene zeigt nur der Listenbereich"
        " diesen Zustand, der Fokus bleibt auf dem Umschalter.",
    ]),
    dict(caption="Terminliste · Zustand Fehler (Laden fehlgeschlagen)", draw=centered_screen(page_error), page=True,
         notes=[
        "Alert Fehler appointments.error „Die Termine konnten nicht geladen werden.“ ohne Schließen (S105,"
        " role=alert) und Button sekundär appointments.retry „Erneut versuchen“ mit Symbol refresh-cw; er lädt"
        " dieselbe Ansicht (Kommende oder Vergangene) neu. Kopf und Umschalter bleiben stehen.",
    ]),
]

DETAIL_COMMON = [
    "Kopf wie im Entwurf: Rücklink appointment.back „Termine“ mit Winkel nach links ({text.brand},"
    " {typography.style.body-m-semibold}) führt zur Liste. Darunter die große Datumskachel (68 px, Maß ohne Token,"
    " im Entwurf size.date-tile-large; Fläche {bg.accent}, Text {text.on-accent}, Ecken {radius.xl}), rechts davon"
    " Art und Team ({typography.style.body-s-semibold}, {text.secondary}) und der Titel als h1"
    " ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2}, {text.primary}; lange Titel brechen um). Bei Absage darunter das Abzeichen.",
]

SCREENS += [
    dict(caption="Termin-Detail · Zustand Normal (Treffen)", draw=centered_screen(page_detail(DETAIL_MEETING)),
         page=True, notes=DETAIL_COMMON + [
        "Angaben in einer Karte (Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trenner"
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
        "Abgesagter Termin: Abzeichen „Abgesagt“ unter dem Titel, Titel in {text.secondary} und darunter der Hinweis"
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
        " Daten. „Termine“ ist sofort bedienbar.",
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
        " zurück ist „Termine“. Auch hier steht die Meldung ohne Alert, es ist kein Fehler des Systems.",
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
    "· Terminzeile (Datumskachel, Titel, Zeit und Ort, Team, Abzeichen) und Wochengruppe: hier aus Liste und"
    " Abzeichen zusammengesetzt und im Story-Wireframe gezeichnet, keine Komponente; die Datumskachel (52 und 68 px)"
    " hat kein Token. Absehbar kehrt sie auf der Startseite"
    " „Als Nächstes“ und bei Veranstaltungen wieder; wer sie dort braucht, hebt sie dann nach S105.",
    "· Beschriftung/Wert-Liste (Detailkarte): ebenfalls hier gezeichnet; kehrt bei Veranstaltung und Terminfindung"
    " wieder.",
    "· Symbole: Der Symbolsatz kennt keine für Zeit („clock“), Ort („map-pin“), Frist („flag“) und abgesagt"
    " („ban“); die Angaben tragen Text, nicht Symbole (der Entwurf nutzt sie). Der Winkel nach links im Rücklink ist aus zwei"
    " Linien gebaut (Vorschlag Lucide „chevron-left“).",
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
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026. Der App-Rahmen mit Navigation ist ein Platzhalter"
    " aus S105 (Angleichung an die Richtung „Lagerfeuer“, Task 265).",
    "Zeit und Datum (nach dem Entwurf, Task 265): Die Liste gruppiert nach Woche, die Datumskachel zeigt Wochentag,"
    " Tag und Monat, die Zeile nur die Uhrzeit. Treffen zeigen einen Zeitbereich, Frist/Marke nur die Uhrzeit (kein"
    " „bis“ oder „ab“, die Art unterscheidet Frist und Marke nicht). Das Detail nennt das volle Datum je Angabe. Alle Zeiten stehen in der Zeitzone des Termins"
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
    return s9.frame_line(bp, not screen.get("page"), "termine")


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

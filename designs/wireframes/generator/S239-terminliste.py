"""Wireframe zu Story 239 „Termine ansehen“, Teil Terminliste (Task 269).

Dieses Skript ist die Quelle von S239-terminliste.excalidraw und S239-terminliste.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Bausteine (Button, Badge, Alert, Datumskachel, „Als Nächstes“-Karte, App-Rahmen) kommen aus
S105-basiskomponenten.py, Seitenkopf-Muster und Stapel aus S9-team-anlegen-umbenennen.py. Das Skript des
Termin-Details (S239-termin-detail.py) lädt die Hilfen für Beispieldaten (appt, MEETING, DEADLINE), Rücklink,
Titel, Fehlerblock und das Rahmenlayout von hier.

Aufruf: python3 -I designs/wireframes/generator/S239-terminliste.py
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
ICON_SM = s105.ICON_SM

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_CREATE = dict(PRIMARY, key="appointments-create", sample="Termin anlegen", icon="calendar-plus")
BTN_TEAMS = dict(SECONDARY, key="appointments-empty-teams", sample="Zu den Teams")
BTN_RETRY = dict(SECONDARY, key="appointments-retry", sample="Erneut versuchen", icon="refresh-cw")
BADGE_CANCELLED = s105.BADGE_CANCELLED

MEETING, DEADLINE = "meeting", "deadline"


# Beispieldaten, erfunden. „Heute“ ist Montag, der 14. Dezember 2026. Die Zeitangaben stehen fertig formatiert da;
# die Oberfläche formatiert mit Intl.DateTimeFormat in der Zeitzone des Termins und der Sprache der Oberfläche.
def appt(title, team, kind, when, time, place="", cancelled=False, **detail):
    """when: (Wochentag, Tag, Monat) für die Datumskachel; time: Zeitangabe der Zeile."""
    return dict(title=title, team=team, kind=kind, when=when, time=time, place=place, cancelled=cancelled, **detail)


NEXT = appt("Leiterrunde Dezember", "Leitungsteam", MEETING, ("Mo", "14", "Dez"), "19:00 – 21:00 Uhr",
            "Gemeindehaus St. Markus")

UPCOMING = [
    ("Diese Woche", [
        appt("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", MEETING, ("Mi", "16", "Dez"), "17:00 – 19:00 Uhr",
             "Waldparkplatz"),
        appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, ("Do", "17", "Dez"), "23:59 Uhr"),
        appt("Winterfahrt", "Jugendkreis", MEETING, ("Fr", "18", "Dez"), "18:00 Uhr – So, 20.12., 14:00 Uhr",
             "Jugendherberge Hohenfels"),
    ]),
    ("Nächste Woche", [
        appt("Weihnachtsfeier Bezirk", "Bezirksleitung", MEETING, ("Di", "22", "Dez"), "19:30 – 22:00 Uhr",
             "Jugendhaus Mitte"),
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
    ("November 2026", [
        appt("Leiterrunde November", "Leitungsteam", MEETING, ("Mo", "16", "Nov"), "19:00 – 21:00 Uhr",
             "Gemeindehaus St. Markus"),
    ]),
]

ANSWERS = ["Zusagen", "Zeitweise", "Absagen"]
ANSWER_SLOT = "Antwort (F-005)"
TRUNCATED_PAST = "Es werden nur die 200 jüngsten vergangenen Termine angezeigt."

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

DATE_TILE = s105.DATE_TILE
TITLE_STYLE = "body-m-semibold"
SKELETON_ROWS = 3


# --- Bausteine ----------------------------------------------------------

def draw_header(pen, x, y, width, bp, title="Termine", create_state="normal", create=True):
    """Überschrift mit „Termin anlegen“ rechts; auf Mobil nur das Symbol. Ohne Team entfällt der Button."""
    w, h = pen.text(x, y, title, "heading-h1", "text.primary", width=width)
    if create:
        button = dict(BTN_CREATE, icon_only=True) if s9.is_mobile(bp) else BTN_CREATE
        bw, bh = s9.button(Pen(), button, "normal", 0, 0)
        s9.button(pen, button, create_state, x + width - bw, y + (h - bh) / 2)
    return h


def draw_link(pen, x, y, label, icon, icon_first=False):
    """Textlink in {text.brand} mit Winkel; gibt (Breite, Höhe) zurück."""
    lw, lh = Pen().text(0, 0, label, "nav", "text.brand")
    gap = T.px("space.1")
    icon_x, text_x = (x, x + ICON_SM + gap) if icon_first else (x + lw + gap, x)
    pen.icon(icon, icon_x, y + (lh - ICON_SM) / 2, ICON_SM, "text.brand")
    pen.text(text_x, y, label, "nav", "text.brand")
    return lw + gap + ICON_SM, lh


def draw_section_head(pen, x, y, width):
    """Abschnitt „Demnächst“ mit dem Link „Vergangene“ rechts (Muster „Alle Teams“ aus S103)."""
    th = pen.text(x, y, "Demnächst", "heading-h2", "text.primary")[1]
    lw, lh = draw_link(Pen(), 0, 0, "Vergangene", "chevron-right")
    draw_link(pen, x + width - lw, y + (th - lh) / 2, "Vergangene", "chevron-right")
    return th


def draw_back(pen, x, y):
    return draw_link(pen, x, y, "Termine", "chevron-left", icon_first=True)[1]


def draw_slot(pen, x, y, w, h, label, style="body-s-regular"):
    """Platzhalter für später (F-005): gestrichelte Pille, Text {text.muted}."""
    pen.rect(x, y, w, h, stroke=T.color("border.default"), radius=h / 2, dashed=True)
    pen.centered(x, y, w, h, label, style, "text.muted")


def slot_size(label):
    tw, th = Pen().text(0, 0, label, "body-s-regular", "text.muted")
    return tw + 2 * T.px("space.3"), th + 2 * T.px("space.1")


def trailing(item):
    """Was rechts in der Zeile steht: Absage-Abzeichen, sonst bei Treffen der Platz für die Antwort."""
    if item["cancelled"]:
        return "badge"
    return "slot" if item["kind"] == MEETING else None


def trailing_size(item):
    kind = trailing(item)
    if kind == "badge":
        return s105.draw_badge(BADGE_CANCELLED)(Pen(), 0, 0)
    return slot_size(ANSWER_SLOT) if kind == "slot" else (0, 0)


def draw_trailing(pen, x, y, item):
    kind = trailing(item)
    if kind == "badge":
        s105.draw_badge(BADGE_CANCELLED)(pen, x, y)
    elif kind == "slot":
        w, h = slot_size(ANSWER_SLOT)
        draw_slot(pen, x, y, w, h, ANSWER_SLOT)


def draw_title(pen, x, y, width, item, text_style=TITLE_STYLE):
    """Titel; ein abgesagter Termin ist durchgestrichen und in {text.secondary}."""
    color = "text.secondary" if item["cancelled"] else "text.primary"
    h = pen.text(x, y, item["title"], text_style, color, width=width)[1]
    if item["cancelled"]:
        style = T.type_style(text_style)
        for n, line in enumerate(wrap(item["title"], width, style["size"])):
            lw = Pen().text(0, 0, line, text_style, color)[0]
            mid = y + n * style["line"] + style["line"] / 2 + 1
            pen.line(x, mid, x + lw, mid, T.color(color), width=1)
    return h


def draw_row(pen, x, y, width, item, bp, separator=False):
    """Terminzeile: Datumskachel, Titel, Zeit und Ort, Team, rechts Abzeichen oder Platz für die Antwort."""
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.2")
    left = x + pad + DATE_TILE + T.px("space.3")
    mobile = s9.is_mobile(bp)
    tw, th = trailing_size(item)
    side = tw + T.px("space.3") if tw and not mobile else 0
    text_w = x + width - pad - side - left

    cy = y + pad_y
    cy += draw_title(pen, left, cy, text_w, item)
    cy += s105.draw_time_place(pen, left, cy, text_w, item["time"], item["place"])
    cy += pen.text(left, cy, item["team"], "caption", "text.secondary", width=text_w)[1]
    if mobile and tw:
        draw_trailing(pen, left, cy + gap, item)
        cy += gap + th
    height = max(cy, y + pad_y + DATE_TILE) + pad_y - y
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    s105.draw_date_tile(pen, x + pad, y + pad_y, item["when"])
    if tw and not mobile:
        draw_trailing(pen, x + width - pad - tw, y + (height - th) / 2, item)
    return height


def draw_group_head(pen, x, y, width, heading):
    return pen.text(x, y, heading.upper(), "nav-compact", "text.secondary", width=width)[1]


def draw_group(pen, x, y, width, heading, items, bp):
    """Wochen- oder Monatsgruppe: Überschrift in Großbuchstaben und eine Liste mit ihren Terminen."""
    head_h = draw_group_head(pen, x, y, width, heading)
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


def draw_answers(pen, x, y, width):
    """Bereich unter „Als Nächstes“: Platz für die drei Antwort-Buttons aus F-005."""
    label_h = pen.text(x, y, "Deine Antwort (F-005)", "body-s-semibold", "text.secondary")[1]
    gap = T.px("space.2")
    slot_w = min(140, (width - 2 * gap) / 3)
    top = y + label_h + gap
    for n, label in enumerate(ANSWERS):
        draw_slot(pen, x + n * (slot_w + gap), top, slot_w, s105.CONTROL, label, "body-s-semibold")
    return label_h + gap + s105.CONTROL


def draw_next(pen, x, y, width):
    return s105.draw_next_card(width, "termin", NEXT, draw_answers)(pen, x, y)[1]


def draw_empty(pen, x, y, width, text, button=None):
    """Leerzustand als Karte mit Text und optionaler Handlungsaufforderung."""
    pad = T.px("space.4")
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    bh = s9.button(Pen(), button, "normal", 0, 0)[1] if button else 0
    h = 2 * pad + th + ((T.px("space.4") + bh) if button else 0)
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.xl"))
    pen.text(x + pad, y + pad, text, "body-m-regular", "text.muted", width=width - 2 * pad)
    if button:
        s9.button(pen, button, "normal", x + pad, y + pad + th + T.px("space.4"))
    return h


def draw_skeleton_group(pen, x, y, width):
    """Skelett einer Gruppe: Überschrift als Balken, Zeilen mit Kachel und zwei Balken in {bg.muted}."""
    muted = T.color("bg.muted")
    head_h = T.type_style("nav-compact")["line"]
    pen.rect(x, y, 96, head_h, fill=muted, stroke=muted, radius=T.px("radius.md"))
    top = y + head_h + T.px("space.2")
    pad, pad_y = T.px("space.4"), T.px("space.3")
    row_h = DATE_TILE + 2 * pad_y
    pen.rect(x, top, width, row_h * SKELETON_ROWS, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    left = x + pad + DATE_TILE + T.px("space.3")
    bar_w = x + width - pad - left
    for n in range(SKELETON_ROWS):
        row_y = top + n * row_h
        if n:
            pen.line(x, row_y, x + width, row_y, T.color("border.default"))
        pen.rect(x + pad, row_y + pad_y, DATE_TILE, DATE_TILE, fill=muted, stroke=muted, radius=T.px("radius.lg"))
        pen.rect(left, row_y + pad_y + 6, bar_w * 0.7, T.px("space.4"), fill=muted, stroke=muted,
                 radius=T.px("radius.md"))
        pen.rect(left, row_y + pad_y + 32, bar_w * 0.45, T.px("space.3"), fill=muted, stroke=muted,
                 radius=T.px("radius.md"))
    return head_h + T.px("space.2") + row_h * SKELETON_ROWS


def error_block(width, text, button=BTN_RETRY):
    def draw(pen, x, y):
        _, ah = s9.draw_alert(pen, x, y, width, ALERT_ERROR, text, False)
        _, bh = s9.button(pen, button, "normal", x, y + ah + T.px("space.4"))
        return ah + T.px("space.4") + bh
    return draw


# --- Seiten ---------------------------------------------------------------

def centered_screen(parts_factory):
    """Seite im App-Rahmen (S9), Navigationspunkt Termine."""
    return s9.framed_screen(parts_factory, "termine")


def head(width, bp, create_state="normal"):
    return lambda pen, x, y: draw_header(pen, x, y, width, bp, create_state=create_state)


def section_head(width):
    return lambda pen, x, y: draw_section_head(pen, x, y, width)


def past_head(width, bp):
    return [draw_back, lambda pen, x, y: draw_header(pen, x, y, width, bp, "Vergangene Termine", create=False)]


def page_upcoming(width, bp):
    return [head(width, bp), lambda pen, x, y: draw_next(pen, x, y, width), section_head(width)] \
        + groups(UPCOMING, width, bp)


def page_past(width, bp):
    def truncated(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_INFO, TRUNCATED_PAST, False)[1]
    return past_head(width, bp) + groups(PAST, width, bp) + [truncated]


def page_empty_member(width, bp):
    return [head(width, bp), lambda pen, x, y: s105.draw_next_card(width)(pen, x, y)[1],
            lambda pen, x, y: draw_link(pen, x, y, "Vergangene Termine", "chevron-right")[1]]


def page_empty_past(width, bp):
    return past_head(width, bp) + [lambda pen, x, y: draw_empty(pen, x, y, width, "Es gibt keine vergangenen Termine.")]


def page_empty_no_team(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp, create=False),
            lambda pen, x, y: draw_empty(pen, x, y, width, "Termine gehören zu Teams. Du bist noch in keinem Team.",
                                         BTN_TEAMS)]


def page_loading(width, bp):
    return [head(width, bp, "deaktiviert"), lambda pen, x, y: s105.draw_next_card(width, "laden")(pen, x, y)[1],
            section_head(width), lambda pen, x, y: draw_skeleton_group(pen, x, y, width)]


def page_error(width, bp):
    return [head(width, bp), error_block(width, "Die Termine konnten nicht geladen werden.")]


# --- Zustände (Zeilen im Rahmen) ----------------------------------------

UPCOMING_NOTES = [
    "Startseite für Angemeldete ist die Terminliste (Product Owner 2026-12-15): Adresse /, Navigationspunkt"
    " Termine. „Meine Teams“ aus S103 entfällt hier, Teams erreicht man über die Navigation (S103 und die"
    " Startseite im Code gleicht ein Folge-Task an).",
    "Seitenkopf: h1 appointments-title „Termine“ ({typography.style.heading-h1}, {text.primary}); rechts Button"
    " primär appointments-create „Termin anlegen“ mit calendar-plus, auf Mobil nur das Symbol als Icon-Button"
    " (aria-label aus appointments-create). Er öffnet den Dialog aus S14 und steht, sobald die Person Mitglied"
    " eines Teams ist.",
    "„Als Nächstes“ (S105, Zustand mit Termin): der erste kommende Termin, der nicht abgesagt ist, mit großer"
    " Datumskachel, Titel, Zeit, Ort und Team; die Karte ist ein Link zum Detail. Er steht nicht noch einmal"
    " in der Liste darunter (keine Dopplung, PO). Ist er eine Frist oder Marke, entfällt der Antwortbereich.",
    "Antworten (F-005, Platzhalter, in der Oberfläche leer): in der Karte „Deine Antwort“ mit drei gestrichelten"
    " Feldern in Buttonhöhe {size.control} für Zusagen, Zeitweise, Absagen; in jeder Zeile eines Treffens rechts"
    " eine gestrichelte Pille für den eigenen Antwortstatus und die Zählung („8 zu · 2 ab“). Kommt F-005, ändert"
    " sich das Layout nicht. Fristen und Marken sammeln keine Antworten, abgesagte Termine auch nicht.",
    "Abschnitt h2 appointments-upcoming „Demnächst“ ({typography.style.heading-h2}, {text.primary}); rechts"
    " der Link appointments-past-link „Vergangene“ mit chevron-right ({typography.style.nav}, {text.brand}),"
    " Ziel ist die Unterseite „Vergangene Termine“. Er ersetzt den Umschalter aus Task 265 (PO 2026-12-15).",
    "Kommende heißt: Das Ende (bei Frist/Marke der Beginn) liegt nicht in der Vergangenheit; ein laufendes Treffen"
    " bleibt also in der Liste (Leiterrunde läuft heute). Sortiert nach Beginn, älteste zuerst. Mehr als 200"
    " Einträge: Alert Info appointments-truncated-upcoming wie bei Vergangene.",
    "Gruppen wie im Entwurf: Überschrift (semantisch h3) in Großbuchstaben ({typography.style.nav-compact},"
    " {text.secondary}) appointments-group-this-week „Diese Woche“, appointments-group-next-week „Nächste Woche“,"
    " danach je Monat („Januar 2027“, Jahr nur, wenn es nicht das laufende ist). Je Gruppe eine Liste (Fläche"
    " {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trenner {border.default}), Abstand zur"
    " Überschrift {space.2}, zwischen Gruppen {space.6}. Die Woche beginnt am Montag; ein Termin steht in der"
    " Woche seines Beginns in seiner Zeitzone.",
    "Terminzeile = Link zum Detail, die ganze Fläche ist bedienbar. Links die Datumskachel klein (S105), rechts"
    " Titel ({typography.style.body-m-semibold}, {text.primary}, Text des Links), darunter Zeit mit clock und Ort"
    " mit map-pin ({typography.style.body-s-regular}, {text.secondary}, Symbole {size.icon-sm}, wie in"
    " „Als Nächstes“), darunter das Team ({typography.style.caption}, {text.secondary}). Innenabstand {space.4}"
    " seitlich, {space.3} oben und unten, Abstand Kachel–Text {space.3}. Ohne Ort entfällt dessen Angabe.",
    "Rechts (ab Tablet senkrecht mittig, auf Mobil unter dem Team): bei Treffen der Platz für die Antwort, bei"
    " einem abgesagten Termin das Badge neutral mit Symbol appointment-cancelled „Termin abgesagt“ (ban, S105);"
    " der Titel ist dann durchgestrichen und {text.secondary} (Kassenprüfung; im Wireframe nach geschätzter"
    " Textbreite, die Linie steht deshalb etwas über). Rot bleibt frei für die eigene"
    " Antwort „Abgesagt“ aus F-005. Die Kennzeichnung ist Text, nicht nur Farbe.",
    "Zeit (Intl.DateTimeFormat, Zeitzone des Termins, Sprache der Oberfläche): Treffen als Bereich"
    " „19:00 – 21:00 Uhr“; endet es an einem anderen Tag, trägt das Ende Wochentag und Datum (Winterfahrt);"
    " Frist oder Marke nur „23:59 Uhr“, ohne Abzeichen (Anmeldeschluss). Frist/Marke ist ein internes Konzept"
    " und erscheint nicht in der Oberfläche (PO 2026-12-15); die Art zeigt sich an Zeitpunkt oder Zeitbereich.",
    "Für Hilfstechnik trägt die Zeit das volle Datum („Mittwoch, 16. Dezember, 17:00 bis 19:00 Uhr“), die"
    " Kachel und die Symbole sind aria-hidden.",
]

SCREENS = [
    dict(caption="Terminliste · Zustand Normal (Kommende)", draw=centered_screen(page_upcoming), page=True,
         notes=UPCOMING_NOTES),
    dict(caption="Terminliste · Zustand Normal (Vergangene)", draw=centered_screen(page_past), page=True, notes=[
        "Unterseite mit eigener Adresse (Vorschlag /vergangen), die Zurück-Taste des Browsers führt zur Liste;"
        " der Navigationspunkt Termine bleibt aktiv. Oben der Rücklink appointments-back „Termine“ mit chevron-left"
        " ({typography.style.nav}, {text.brand}), darunter h1 appointments-past-title „Vergangene Termine“. Kein"
        " „Termin anlegen“ (ein neuer Termin stünde nicht hier), keine Karte „Als Nächstes“.",
        "Neueste zuerst, auch innerhalb eines Tages. Gruppenüberschriften hier semantisch h2 (die Unterseite hat kein"
        " „Demnächst“), sonst wie bei Kommende: appointments-group-last-week „Letzte Woche“,"
        " appointments-group-week-before „Vorletzte Woche“, danach je Monat („November 2026“). Zeile, Zeit,"
        " Absage und Platz für die Antwort wie bei Kommende; abgesagte Termine bleiben sichtbar (Elternabend).",
        "Gekürzt: höchstens 200 Einträge (Annahme aus Ticket 243). Gibt es mehr, steht am Ende ein Alert Info"
        " ohne Schließen (S105, Ersatzfarben wie dort vermerkt) appointments-truncated-past. Blättern und Filtern"
        " sind nicht Teil dieser Story.",
        "Laden und Fehler der Unterseite wie bei Kommende (Skelett bzw. Alert mit „Erneut versuchen“), jeweils"
        " unter Rücklink und Überschrift; ohne eigenes Bild.",
    ]),
    dict(caption="Terminliste · Zustand Leer (Mitglied eines Teams)", draw=centered_screen(page_empty_member),
         page=True, notes=[
        "Keine kommenden Termine, Mitglied mindestens eines Teams: „Als Nächstes“ im Zustand leer (S105,"
        " home-next-empty-title „Noch keine Termine“). Der Weg zum Anlegen ist der Button „Termin anlegen“ im"
        " Seitenkopf (Dialog aus S14).",
        "Der Abschnitt „Demnächst“ entfällt; darunter bleibt der Link appointments-past-link-long „Vergangene"
        " Termine“ mit chevron-right, denn vergangene Termine kann es trotzdem geben.",
        "Sind alle kommenden Termine abgesagt, zeigt „Als Nächstes“ den Zustand leer und „Demnächst“ die"
        " abgesagten Termine wie im Zustand Normal.",
        "Gibt es genau einen kommenden Termin, steht er in der Karte, und „Demnächst“ zeigt statt Gruppen den Text"
        " appointments-upcoming-none „Danach steht nichts an.“ ({typography.style.body-m-regular}, {text.muted}).",
    ]),
    dict(caption="Terminliste · Zustand Leer (Vergangene)", draw=centered_screen(page_empty_past), page=True, notes=[
        "Leer auf der Unterseite: Karte mit dem Text appointments-past-empty „Es gibt keine vergangenen Termine.“"
        " ({typography.style.body-m-regular}, {text.muted}), ohne Button.",
    ]),
    dict(caption="Terminliste · Zustand Leer (ohne Team)", draw=centered_screen(page_empty_no_team), page=True,
         notes=[
        "Leer ohne Team: Text appointments-empty-no-team „Termine gehören zu Teams. Du bist noch in keinem Team.“"
        " und Button sekundär appointments-empty-teams „Zu den Teams“ (Teamliste aus S9, dort wird ein Team"
        " angelegt). Es entfallen „Termin anlegen“ (ohne Team kein Ort für den Termin), die Karte „Als Nächstes“"
        " und der Link zu den vergangenen Terminen (ohne Mitgliedschaft ist keiner sichtbar).",
        "Welche Leervariante gilt, entscheidet die Seite über team.list: leere Teamliste → ohne Team, sonst"
        " Mitglied (Hinweis für die Umsetzung).",
    ]),
    dict(caption="Terminliste · Zustand Laden", draw=centered_screen(page_loading), page=True, notes=[
        "Laden als Skelett (PO 2026-12-15, wie die Teamliste im Code): „Als Nächstes“ im Zustand laden (S105, mit"
        " list-loading „Lädt …“, role=status, einmal je Seite), darunter „Demnächst“ mit einer Gruppe aus drei"
        " Zeilen: Kachel und Balken in {bg.muted}, Ecken {radius.lg} bzw. {radius.md}. Kein Spinner.",
        "„Termin anlegen“ ist deaktiviert ({bg.muted}, {text.muted}, {border.default}), bis die Mitgliedschaft"
        " bekannt ist; der Link „Vergangene“ ist sofort bedienbar.",
    ]),
    dict(caption="Terminliste · Zustand Fehler (Laden fehlgeschlagen)", draw=centered_screen(page_error), page=True,
         notes=[
        "Alert Fehler appointments-error „Die Termine konnten nicht geladen werden.“ ohne Schließen (S105,"
        " role=alert) und Button sekundär appointments-retry „Erneut versuchen“ mit refresh-cw; er lädt die Seite"
        " neu. Der Seitenkopf bleibt stehen, Karte und Liste entfallen.",
    ]),
]

NOT_APPLICABLE = [
    "Terminliste, Ohne Berechtigung: nicht zutreffend. Die Liste enthält nur Termine, die die Person sehen darf; die"
    " übrigen fehlen ohne Hinweis. Die Seite selbst steht jeder angemeldeten Person offen (ohne Team: Leerzustand).",
]

REUSE = "\n".join([
    "Aus S105 und S9: App-Rahmen, Button, Icon-Button, Badge (neutral mit Symbol), Alert, Datumskachel und"
    " „Als Nächstes“-Karte mit Termin (beide neu aus diesem Task in S105), Seitenkopf-Muster aus S9, Link-Muster"
    " aus S103. Im Story-Wireframe gezeichnet, keine Komponenten:",
    "· Terminzeile und Wochengruppe (Kachel, Titel, Zeit und Ort, Team, rechts Abzeichen oder Antwort); sie"
    " kehrt absehbar bei Veranstaltungen wieder, wer sie dort braucht, hebt sie nach S105.",
    "· Skelett der Liste und Platzhalter für F-005 (gestrichelt).",
    "· Fehlende Tokens (Vorschlag in wiki/proposals, nichts erfunden): Datumskachel 52 und 68 px"
    " (size.date-tile, size.date-tile-large). Info-Alert mit Ersatzfarben wie in S105.",
])

CANVAS_NOTES = [
    "Story 239 „Termine ansehen“ (Ticket 239), Teil Terminliste (Task 269; das Termin-Detail steht in"
    " S239-termin-detail, Task 270). Zu sehen: Kommende als Startseite, Vergangene als Unterseite,"
    " Leer in drei Varianten, Laden, Fehler. Nicht Teil: Anlegen (Ticket 14), Ändern und Absagen (Ticket 15),"
    " Löschen (Ticket 143), Antworten (F-005, nur Platzhalter), Kalender-Feed, Suche und Filter, Umrechnung auf"
    " die Zeitzone der Person (Ticket 16).",
    "Vorlage: Entwurf Richtung A, Ausblick Termine (designs/entwurf/richtung-a). Entscheidungen des Product Owners"
    " vom 2026-12-15: Liste auf der Startseite ohne „Meine Teams“, „Als Nächstes“ ohne Dopplung, Link"
    " „Vergangene“ statt Umschalter, Vergangene als Unterseite in Wochen- und Monatsgruppen, Absage wie im"
    " Entwurf, Frist/Marke nicht sichtbar, Zeiten mit „Uhr“, Symbole clock, map-pin, ban, calendar-plus und"
    " chevron-left freigegeben, Laden als Skelett, Antworten als Platzhalter.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026. Alle Zeiten stehen in der Zeitzone des Termins"
    " (Europe/Berlin), bis Ticket 16 sie auf die Person umrechnet.",
    REUSE,
]


# --- Layout der Rahmen (auch vom Detail-Skript genutzt) ----------------------

def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


def layout_line(screen, bp):
    return s9.frame_line(bp, not screen.get("page"), "termine", screen.get("column", "{size.content-max}"))


def notes_text(screen, bp):
    return "\n".join("· " + n for n in [layout_line(screen, bp)] + screen["notes"])


def notes_height(screen, bp):
    return measure_text(notes_text(screen, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


def draw_breakpoint(wf, bp, x, y, screens, not_applicable):
    na_text = "\n".join(not_applicable)
    na_height = len(wrap(na_text, bp["width"] - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE + 2 * NOTE_PADDING
    heights = [screen_height(s, bp) for s in screens]
    rows = [max(h, notes_height(sc, bp)) for sc, h in zip(screens, heights)]
    frame_height = FRAME_PADDING + sum(caption_height(sc, bp) + r + ROW_GAP for sc, r in zip(screens, rows)) \
        + na_height + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], bp["width"]), x, y, bp["width"], frame_height)
    pen = Pen(wf, frame)
    row_y = y + FRAME_PADDING
    for screen, height in zip(screens, heights):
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


def write_wireframe(name, title, canvas_notes, screens, not_applicable):
    wf = Wireframe(name, "chronos-v3/designs/wireframes/generator/%s.py" % name)
    wf.text(0, 0, title, 28, 36, CHROME_TEXT)
    y = 44
    for note in canvas_notes:
        _, h = wf.text(0, y, note, 15, 22, ANNOTATION_TEXT, width=CANVAS_WIDTH)
        y += h + 6
    x, y = 0, y + 56
    for bp in BREAKPOINTS:
        draw_breakpoint(wf, bp, x, y, screens, not_applicable)
        x += bp["width"] + ANNOTATION_GAP + ANNOTATION_WIDTH + FRAME_GAP
    wf.write()


def main():
    write_wireframe("S239-terminliste", "S239 Terminliste: Wireframe zu Ticket 239 (Task 269)", CANVAS_NOTES, SCREENS,
                    NOT_APPLICABLE)


if __name__ == "__main__":
    main()

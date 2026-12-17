"""Wireframe zu Story 239 „Termine ansehen“, Teil Termin-Detail (Task 270, zuvor Task 242).

Dieses Skript ist die Quelle von S239-termin-detail.excalidraw und S239-termin-detail.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Terminliste steht in S239-terminliste.py; von dort kommen Beispieldaten-Hilfe, Rücklink, Titel mit
Durchstreichen, Fehlerblock und Rahmenlayout, die Bausteine (Button, Alert, Datumskachel, App-Rahmen) aus
S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S239-termin-detail.py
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


tl = load("S239-terminliste.py")
s105 = tl.s105
s9 = tl.s9

T = s105.T
Pen = s105.Pen
ICON_MD = s105.ICON_MD
ICON_LG = s105.ICON_LG
CONTROL = s105.CONTROL
DATE_TILE_LARGE = s105.DATE_TILE_LARGE

SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]

appt, MEETING, DEADLINE = tl.appt, tl.MEETING, tl.DEADLINE

WIDE_MAX = 1040  # Maß ohne Token (Entwurf: size.wide-max), Vorschlag in wiki/proposals
MAIN_SHARE = 3 / 5  # Desktop: Spalten 3fr und 2fr wie im Entwurf
FACT_STYLE = "body-m-semibold"
SKELETON_TEXT = "Lädt …"
SKELETON_TEAM_WIDTH = 120
SKELETON_TITLE_SHARE = 0.8
SKELETON_ROW_SHARES = (0.55, 0.4, 0.65)
SKELETON_BAR_INSET = 4

BTN_EDIT = dict(SECONDARY, key="appointment-edit", sample="Bearbeiten", icon="pencil")
BTN_MORE = dict(SECONDARY, key="appointment-more", sample="Weitere Aktionen", icon="ellipsis", icon_only=True)

# Plätze für F-005 (Antworten und Nachrichten); die Höhen sind nur Platzhalter.
SLOT_ANSWER = ("Deine Antwort (Story 18)", 96)
SLOT_MESSAGES = ("Nachrichten (Story 73)", 160)
SLOT_OVERVIEW = ("Antwortübersicht (Story 19)", 208)

DESCRIPTION = ("Rückblick auf die Waldweihnacht, Planung der Winterfahrt und Verteilung der Gruppenstunden im Januar."
               "\nBitte Kalender mitbringen.")
DETAIL_MEETING = appt("Leiterrunde Dezember", "Leitungsteam", MEETING, ("Mo", "14", "Dez"), "19:00 – 21:00 Uhr",
                      "Gemeindehaus St. Markus", date="Montag, 14. Dezember", description=DESCRIPTION)
DETAIL_MULTI_DAY = appt("Winterfahrt", "Jugendkreis", MEETING, ("Fr", "18", "Dez"), "Fr 18:00 – So 14:00 Uhr",
                        "Jugendherberge Hohenfels", date="Freitag, 18. – Sonntag, 20. Dezember")
DETAIL_CANCELLED = appt("Kassenprüfung", "Vorstand", MEETING, ("Mi", "23", "Dez"), "18:00 – 19:00 Uhr", "Büro",
                        cancelled=True, date="Mittwoch, 23. Dezember",
                        description="Verschoben auf Januar, neuer Termin folgt.")
DETAIL_DEADLINE = appt("Anmeldeschluss Winterfahrt", "Jugendkreis", DEADLINE, ("Do", "17", "Dez"), "23:59 Uhr",
                       date="Donnerstag, 17. Dezember")


def is_desktop(bp):
    return bp["name"] == "Desktop"


def title_style(bp):
    return "heading-h2" if s9.is_mobile(bp) else "heading-h1"


# --- Kopfzeile: Rücklink und Aktionen -------------------------------------

def action_variants(bp):
    edit = dict(BTN_EDIT, icon_only=True) if s9.is_mobile(bp) else BTN_EDIT
    return [edit, BTN_MORE]


def action_slot_size(variant):
    return s105.button_size(None if variant.get("icon_only") else variant["sample"], variant["icon"])


def draw_action_slot(pen, x, y, variant):
    """Platz für eine Aktion: gestrichelte Pille in Buttongröße, Symbol und Text {text.muted}."""
    w, h = action_slot_size(variant)
    pen.rect(x, y, w, h, stroke=T.color("border.default"), radius=h / 2, dashed=True)
    if variant.get("icon_only"):
        pen.icon(variant["icon"], x + (w - ICON_LG) / 2, y + (h - ICON_LG) / 2, ICON_LG, "text.muted")
        return w
    left = x + T.px("space.4")
    pen.icon(variant["icon"], left, y + (h - ICON_MD) / 2, ICON_MD, "text.muted")
    line = T.type_style(s105.BUTTON_STYLE)["line"]
    pen.text(left + ICON_MD + T.px("space.2"), y + (h - line) / 2, variant["sample"], s105.BUTTON_STYLE,
             "text.muted")
    return w


def top_row(width, bp, actions=True):
    """Rücklink „Termine“ links, rechts die Plätze für Bearbeiten und das Menü „Weitere Aktionen“."""
    def draw(pen, x, y):
        link_h = tl.draw_back(Pen(), 0, 0)
        tl.draw_back(pen, x, y + (CONTROL - link_h) / 2)
        if actions:
            right = x + width
            for variant in reversed(action_variants(bp)):
                right -= action_slot_size(variant)[0]
                draw_action_slot(pen, right, y, variant)
                right -= T.px("space.2")
        return CONTROL
    return draw


# --- Kopf und Angaben -----------------------------------------------------

def draw_head(pen, x, y, width, bp, item):
    """Große Datumskachel, rechts Team und Titel, senkrecht mittig zueinander."""
    gap = T.px("space.4")
    text_x, text_w = x + DATE_TILE_LARGE + gap, width - DATE_TILE_LARGE - gap

    def text(pen_, top):
        cy = top + pen_.text(text_x, top, item["team"], "body-s-semibold", "text.secondary", width=text_w)[1]
        cy += tl.draw_title(pen_, text_x, cy, text_w, item, title_style(bp))
        return cy - top

    text_h = text(Pen(), 0)
    h = max(text_h, DATE_TILE_LARGE)
    s105.draw_date_tile(pen, x, y + (h - DATE_TILE_LARGE) / 2, item["when"], large=True)
    text(pen, y + (h - text_h) / 2)
    return h


def head_part(width, bp, item):
    def draw(pen, x, y):
        h = top_row(width, bp)(pen, x, y) + T.px("space.2")
        return h + draw_head(pen, x, y + h, width, bp, item)
    return draw


def facts(item):
    rows = [("calendar", item["date"]), ("clock", item["time"])]
    return rows + ([("map-pin", item["place"])] if item["place"] else [])


def draw_facts_card(pen, x, y, width, item):
    """Karte „Wann und wo“: Symbol und Angabe je Zeile, darunter getrennt die Beschreibung."""
    pad, gap = T.px("space.5"), T.px("space.3")
    inner = width - 2 * pad
    text_x, text_w = x + pad + ICON_MD + gap, inner - ICON_MD - gap
    line = T.type_style(FACT_STYLE)["line"]

    def body(pen_, top):
        cy = top
        for n, (icon, value) in enumerate(facts(item)):
            if n:
                cy += gap
            pen_.icon(icon, x + pad, cy + (line - ICON_MD) / 2, ICON_MD, "text.brand")
            cy += pen_.text(text_x, cy, value, FACT_STYLE, "text.primary", width=text_w)[1]
        if item.get("description"):
            cy += gap
            pen_.line(x + pad, cy, x + width - pad, cy, T.color("border.default"))
            cy += gap
            cy += pen_.text(x + pad, cy, item["description"], "body-m-regular", "text.secondary", width=inner)[1]
        return cy - top

    h = 2 * pad + body(Pen(), 0)
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.2xl"))
    body(pen, y + pad)
    return h


def feedback_slot(slot):
    label, height = slot

    def draw(pen, x, y, width):
        pen.rect(x, y, width, height, stroke=T.color("border.default"), radius=T.px("radius.2xl"), dashed=True)
        pen.centered(x, y, width, height, label, "body-s-regular", "text.muted")
        return height
    return draw


def draw_column(pen, x, y, width, blocks):
    top = y
    for n, block in enumerate(blocks):
        if n:
            y += T.px("space.4")
        y += block(pen, x, y, width)
    return y - top


def body_part(width, bp, item):
    """Angaben und Platz für Rückmeldungen; Desktop zweispaltig (3 : 2), sonst untereinander."""
    def facts_block(pen, x, y, w):
        return draw_facts_card(pen, x, y, w, item)

    feedback = item["kind"] == MEETING

    def draw(pen, x, y):
        if not is_desktop(bp):
            slots = [SLOT_ANSWER, SLOT_MESSAGES, SLOT_OVERVIEW] if feedback else []
            return draw_column(pen, x, y, width, [facts_block] + [feedback_slot(s) for s in slots])
        gap = T.px("space.4")
        main_w = main_width(width, bp)
        main = [facts_block] + ([feedback_slot(SLOT_ANSWER), feedback_slot(SLOT_MESSAGES)] if feedback else [])
        side = [feedback_slot(SLOT_OVERVIEW)] if feedback else []
        return max(draw_column(pen, x, y, main_w, main),
                   draw_column(pen, x + main_w + gap, y, width - gap - main_w, side))
    return draw


# --- Seiten ---------------------------------------------------------------

def detail_screen(parts_factory):
    """Seite im App-Rahmen, Navigationspunkt Termine, Spalte bis WIDE_MAX statt size.content-max."""
    return s9.framed_screen(parts_factory, "termine", max_width=WIDE_MAX)


def page_detail(item):
    def factory(width, bp):
        parts = [head_part(width, bp, item)]
        if item["cancelled"]:
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_WARNING,
                                                         "Dieser Termin wurde abgesagt.", False)[1])
        return parts + [body_part(width, bp, item)]
    return factory


def skeleton_bar(pen, x, y, w, h):
    pen.rect(x, y, w, h, fill=T.color("bg.muted"), stroke=T.color("bg.muted"), radius=T.px("radius.md"))


def main_width(width, bp):
    """Breite der Spalte mit der Angabenkarte: auf Desktop der linke Teil (3 : 2), sonst die ganze Spalte."""
    return (width - T.px("space.4")) * MAIN_SHARE if is_desktop(bp) else width


def draw_skeleton(pen, x, y, width, card_w):
    """Skelett von Kopf und Angabenkarte in {bg.muted}, darunter „Lädt …“ (role=status)."""
    muted = T.color("bg.muted")
    gap = T.px("space.4")
    text_x, text_w = x + DATE_TILE_LARGE + gap, width - DATE_TILE_LARGE - gap
    pen.rect(x, y, DATE_TILE_LARGE, DATE_TILE_LARGE, fill=muted, stroke=muted, radius=T.px("radius.xl"))
    skeleton_bar(pen, text_x, y + T.px("space.3"), min(SKELETON_TEAM_WIDTH, text_w / 2), T.px("space.3"))
    skeleton_bar(pen, text_x, y + T.px("space.8"), text_w * SKELETON_TITLE_SHARE, T.px("space.6"))
    top = y + DATE_TILE_LARGE + T.px("space.6")
    pad, line = T.px("space.5"), T.type_style(FACT_STYLE)["line"]
    rows = len(SKELETON_ROW_SHARES)
    card_h = 2 * pad + rows * line + (rows - 1) * T.px("space.3")
    pen.rect(x, top, card_w, card_h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.2xl"))
    for n, share in enumerate(SKELETON_ROW_SHARES):
        row_y = top + pad + n * (line + T.px("space.3"))
        pen.rect(x + pad, row_y + (line - ICON_MD) / 2, ICON_MD, ICON_MD, fill=muted, stroke=muted,
                 radius=T.px("radius.md"))
        skeleton_bar(pen, x + pad + ICON_MD + T.px("space.3"), row_y + SKELETON_BAR_INSET, (card_w - 2 * pad) * share,
                     line - 2 * SKELETON_BAR_INSET)
    status_y = top + card_h + T.px("space.2")
    status_h = pen.text(x, status_y, SKELETON_TEXT, "body-s-regular", "text.muted")[1]
    return status_y + status_h - y


def page_loading(width, bp):
    def draw(pen, x, y):
        h = top_row(width, bp, actions=False)(pen, x, y) + T.px("space.2")
        return h + draw_skeleton(pen, x, y + h, width, main_width(width, bp))
    return [draw]


def page_error(width, bp):
    return [top_row(width, bp, actions=False), tl.error_block(width, "Der Termin konnte nicht geladen werden.")]


def page_not_found(width, bp):
    def message(pen, x, y):
        h = pen.text(x, y, "Termin nicht gefunden", "heading-h1", "text.primary", width=width)[1]
        h += T.px("space.3")
        return h + pen.text(x, y + h, "Prüfe den Link oder wähle einen Termin aus der Liste.", "body-m-regular",
                            "text.secondary", width=width)[1]
    return [top_row(width, bp, actions=False), message]


# --- Zustände (Zeilen im Rahmen) ----------------------------------------

COLUMN = "%d px (Maß ohne Token, im Entwurf size.wide-max; Vorschlag in wiki/proposals)" % WIDE_MAX

DETAIL_NOTES = [
    "Seite mit eigener Adresse (Vorschlag /termine/<id>), Navigationspunkt Termine bleibt aktiv. Die Spalte ist"
    " breiter als {size.content-max}, damit auf Desktop zwei Spalten Platz haben.",
    "Kopfzeile (Höhe {size.control}): links der Rücklink appointments-back „Termine“ mit chevron-left"
    " ({typography.style.nav}, {text.brand}, wie in der Terminliste) zur Liste. Rechts daneben (PO 2026-12-17)"
    " der Platz für Button sekundär appointment-edit „Bearbeiten“ mit pencil (Story 15; auf Mobil nur das"
    " Symbol als Icon-Button mit aria-label) und für den Icon-Button appointment-more „Weitere Aktionen“ mit"
    " ellipsis (aria-label, aria-haspopup=menu). Er öffnet ein Menü wie das Konto-Menü (S105) mit „Absagen“"
    " (Story 15) und „Löschen“ (Story 143); Einträge und Bestätigungen legen Story 15 und Story 143 fest.",
    "Die Aktionsplätze sind gestrichelt und in der Oberfläche leer, bis Story 15 und Story 143 kommen; das"
    " Layout ändert sich dann nicht. Abstand zwischen den Plätzen {space.2}, zum Kopf {space.2}.",
    "Kopf wie im Entwurf: große Datumskachel (S105, %d px ohne Token), rechts davon das Team"
    " ({typography.style.body-s-semibold}, {text.secondary}) und der Titel als h1 ({typography.style.heading-h1},"
    " {text.primary}); Kachel und Text senkrecht mittig, Abstand {space.4}. Auf Mobil ist der Titel"
    " {typography.style.heading-h2}: Neben der Kachel bleiben rund 200 px, zusammengesetzte Wörter wie"
    " „Anmeldeschluss“ passen in h1 nicht in eine Zeile (zusätzlich hyphens: auto mit lang=de). Die Art"
    " (Treffen, Frist/Marke) steht nicht da (PO 2026-12-15)." % DATE_TILE_LARGE,
    "Karte „Wann und wo“ (wie card-soft im Entwurf: {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl},"
    " Innenabstand {space.5}): je Angabe ein Symbol ({size.icon-md}, {text.brand}) und der Wert"
    " ({typography.style.body-m-semibold}, {text.primary}), Abstand {space.3}. calendar Datum („Montag,"
    " 14. Dezember“, Jahr nur, wenn es nicht das laufende ist), clock Zeit („19:00 – 21:00 Uhr“), map-pin Ort."
    " Kompakt mit Symbolen statt Beschriftungen (PO 2026-12-17).",
    "Für Hilfstechnik ist die Karte eine Beschreibungsliste (dl) mit unsichtbaren Beschriftungen"
    " appointment-date „Datum“, appointment-time „Zeit“, appointment-place „Ort“; die Symbole sind aria-hidden.",
    "Zeitzone (PO 2026-12-17): Sie wird nicht angezeigt, auch nicht als eigene Zeile. Datum und Zeit stehen in"
    " der Zeitzone der Person (K-007, Intl.DateTimeFormat, Sprache der Oberfläche); bis Story 16 ist das wie in"
    " Story 239 die Zeitzone des Termins, Europe/Berlin.",
    "Beschreibung unter einer Trennlinie ({border.default}, Abstand {space.3}), {typography.style.body-m-regular},"
    " {text.secondary}; Zeilenumbrüche bleiben, lange Zeilen brechen um, kein Markdown, keine Links. Ohne Ort oder"
    " Beschreibung entfällt die Zeile bzw. der Abschnitt, kein Platzhalter „–“.",
    "Unten der Platz für Rückmeldungen (F-005, gestrichelt, in der Oberfläche leer): Deine Antwort (Story 18),"
    " Nachrichten (Story 73), Antwortübersicht (Story 19), Abstand {space.4}. Reihenfolge wie im Entwurf; Mobil und"
    " Tablet untereinander. Die Höhen der Plätze sind beliebig.",
    "Abstände: zwischen Kopf, Alert (bei Absage) und Karte {space.6}, zwischen Karte und Plätzen {space.4}.",
    "Desktop: zwei Spalten im Verhältnis 3 : 2 (Abstand {space.4}) wie im Entwurf; links Karte, Antwort und"
    " Nachrichten, rechts die Antwortübersicht (PO 2026-12-17).",
]

SCREENS = [
    dict(caption="Termin-Detail · Zustand Normal (Treffen)", draw=detail_screen(page_detail(DETAIL_MEETING)),
         page=True, column=COLUMN, notes=DETAIL_NOTES),
    dict(caption="Termin-Detail · Zustand Normal (mehrtägig)", draw=detail_screen(page_detail(DETAIL_MULTI_DAY)),
         page=True, column=COLUMN, notes=[
        "Treffen über mehrere Tage: Datum als Bereich („Freitag, 18. – Sonntag, 20. Dezember“, über einen"
        " Monatswechsel mit beiden Monaten), Zeit mit Wochentag an beiden Enden („Fr 18:00 – So 14:00 Uhr“). Die"
        " Kachel zeigt den ersten Tag. Ohne Beschreibung entfällt die Trennlinie.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal (abgesagt)", draw=detail_screen(page_detail(DETAIL_CANCELLED)),
         page=True, column=COLUMN, notes=[
        "Abgesagt wie im Entwurf: Titel durchgestrichen und {text.secondary}, darunter über der Karte der Alert"
        " Warnung (S105, ohne Schließen, role=status) appointment-cancelled-notice „Dieser Termin wurde"
        " abgesagt.“ Die Kennzeichnung ist Text, nicht nur Farbe; alle Angaben bleiben lesbar.",
        "Was die Aktionsplätze bei einer Absage zeigen (etwa „Wiederherstellen“ im Alert wie im Entwurf) und wie die"
        " Rückmeldungen aussehen (Entwurf: deaktiviert, „Rückmeldungen sind geschlossen“), legen Story 15 und F-005"
        " fest; die Plätze bleiben hier stehen.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal (Frist/Marke)", draw=detail_screen(page_detail(DETAIL_DEADLINE)),
         page=True, column=COLUMN, notes=[
        "Frist/Marke: Zeit ist ein Zeitpunkt „23:59 Uhr“ ohne Bereich; die Art steht nicht da. Ohne Ort und"
        " Beschreibung entfallen ihre Zeilen.",
        "Fristen und Marken sammeln keine Antworten (F-005): kein Platz für Rückmeldungen. Auf Desktop bleibt die"
        " Karte in der linken Spalte, damit sie nicht breiter ist als bei einem Treffen.",
    ]),
    dict(caption="Termin-Detail · Zustand Laden", draw=detail_screen(page_loading), page=True, column=COLUMN, notes=[
        "Laden als Skelett wie in der Terminliste (PO 2026-12-15): Kachel, Team und Titel als Flächen, die Karte mit"
        " drei Zeilen; alles {bg.muted}, Ecken {radius.xl} bzw. {radius.md}. Darunter list-loading „Lädt …“"
        " ({typography.style.body-s-regular}, {text.muted}, role=status). Kein Spinner.",
        "„Termine“ ist sofort bedienbar. Die Aktionsplätze erscheinen erst mit den Daten.",
    ]),
    dict(caption="Termin-Detail · Zustand Fehler (Laden fehlgeschlagen)", draw=detail_screen(page_error), page=True,
         column=COLUMN, notes=[
        "Alert Fehler appointment-error „Der Termin konnte nicht geladen werden.“ ohne Schließen (role=alert) und"
        " Button sekundär appointments-retry „Erneut versuchen“ mit refresh-cw wie in der Terminliste. Fehler beim"
        " Laden sind Netz- oder Serverfehler; ein unbekannter oder verborgener Termin ist der nächste Zustand.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung (nicht gefunden)", draw=detail_screen(page_not_found),
         page=True, column=COLUMN, notes=[
        "„Nicht gefunden“ ist zugleich der Zustand Ohne Berechtigung: Der Server antwortet für einen unbekannten"
        " Termin, einen Termin ohne Mitgliedschaft und den Termin eines gelöschten Teams gleich (not_found), und die"
        " Seite zeigt in allen Fällen dieselbe Meldung, ohne Hinweis auf seine Existenz.",
        "h1 appointment-not-found-title „Termin nicht gefunden“ und Text appointment-not-found-text „Prüfe den Link"
        " oder wähle einen Termin aus der Liste.“ ({typography.style.body-m-regular}, {text.secondary}); der Weg"
        " zurück ist „Termine“. Kein Alert, es ist kein Fehler des Systems. Keine Aktionsplätze.",
    ]),
]

NOT_APPLICABLE = [
    "Termin-Detail, Leer: nicht zutreffend. Ein Termin hat immer Titel, Team und Beginn; leere Angaben (Ort,"
    " Beschreibung) lassen ihre Zeile weg. Der Fall „es gibt keinen Termin“ ist Nicht gefunden.",
    "Termin-Detail, Ohne Berechtigung: gezeichnet als Nicht gefunden (gleiche Meldung für unbekannt und fremd).",
]

REUSE = "\n".join([
    "Aus S105, S9 und der Terminliste wiederverwendet: App-Rahmen, Button (Maße), Alert, Datumskachel, Rücklink,"
    " durchgestrichener Titel, Fehlerblock. Neu im Symbolsatz der Wireframes: ellipsis (K-012 nennt es bisher nur"
    " für die Navigation; Vorschlag für die Symbole des Details in wiki/proposals). Im Story-Wireframe gezeichnet,"
    " keine Komponenten:",
    "· Karte „Wann und wo“ (Symbol und Angabe je Zeile): kommt bisher nur im Termin-Detail vor. Ob"
    " Veranstaltungen (F-004) dieselbe Karte brauchen, ist ohne Entwurf offen; zeigt sich das, kommt sie nach"
    " S105.",
    "· Skelett des Details und gestrichelte Plätze für Aktionen und Rückmeldungen.",
    "· Fehlende Tokens (Vorschlag in wiki/proposals, nichts erfunden): Spaltenbreite %d px (size.wide-max),"
    " Datumskachel %d px (size.date-tile-large, Vorschlag aus Task 269). Warnung-Alert weiter ohne"
    " border.warning, Rahmen ersatzweise {border.default} wie in S105." % (WIDE_MAX, DATE_TILE_LARGE),
])

CANVAS_NOTES = [
    "Story 239 „Termine ansehen“ (Ticket 239), Teil Termin-Detail (Task 270; die Terminliste steht in"
    " S239-terminliste, Task 269). Zu sehen: Normal als Treffen, mehrtägig, abgesagt und als Frist/Marke, Laden,"
    " Fehler, Nicht gefunden. Nicht Teil: Bearbeiten und Absagen (Story 15), Löschen (Story 143), Antworten und"
    " Nachrichten (F-005, Stories 18, 19, 73; nur Platzhalter), Zeitzone je Team und Termin (Story 16).",
    "Vorlage: Entwurf Richtung A, Ausblick Termin-Detail (designs/entwurf/richtung-a). Entscheidungen des Product"
    " Owners vom 2026-12-17: Zeitzone nicht anzeigen, Zeiten in die Zeitzone der Person umrechnen; Angaben kompakt"
    " mit Symbolen; „Bearbeiten“ oben rechts neben dem Rücklink, daneben ein Menü „…“ mit Absagen und Löschen;"
    " unten Platz für Rückmeldungen, auf Desktop zwei Spalten wie im Entwurf.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    REUSE,
]


def main():
    tl.write_wireframe("S239-termin-detail", "S239 Termin-Detail: Wireframe zu Ticket 239 (Task 270)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

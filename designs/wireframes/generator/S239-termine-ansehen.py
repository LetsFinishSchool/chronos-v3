"""Wireframe zu Story 239 „Termine ansehen“, Teil Termin-Detail (Task 242, Liste abgetrennt in Task 269).

Dieses Skript ist die Quelle von S239-termine-ansehen.excalidraw und S239-termine-ansehen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Terminliste steht in S239-terminliste.py; von dort kommen die Hilfen für Beispieldaten, Fehlerblock und
Rahmenlayout, die Bausteine (Button, Badge, Alert, Datumskachel, Ladeliste) aus S105-basiskomponenten.py. Das
Detail überarbeitet Task 270.

Aufruf: python3 -I designs/wireframes/generator/S239-termine-ansehen.py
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

SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
BADGE_CANCELLED = dict(s105.BADGE_VARIANTS[4], key="appointment.status.cancelled", sample="Abgesagt")

appt, MEETING, DEADLINE, TIME_ZONE = tl.appt, tl.MEETING, tl.DEADLINE, tl.TIME_ZONE
draw_date_tile = s105.draw_date_tile
DATE_TILE_LARGE = s105.DATE_TILE_LARGE
centered_screen = tl.centered_screen
error_block = tl.error_block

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

DETAIL_COMMON = [
    "Kopf wie im Entwurf: Rücklink appointment.back „Termine“ mit Winkel nach links ({text.brand},"
    " {typography.style.body-m-semibold}) führt zur Liste. Darunter die große Datumskachel (68 px, Maß ohne Token,"
    " im Entwurf size.date-tile-large; Fläche {bg.accent}, Text {text.on-accent}, Ecken {radius.xl}), rechts davon"
    " Art und Team ({typography.style.body-s-semibold}, {text.secondary}) und der Titel als h1"
    " ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2}, {text.primary}; lange Titel brechen um). Bei Absage darunter das Abzeichen.",
]

SCREENS = [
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
    "Termin-Detail, Leer: nicht zutreffend. Ein Termin hat immer Titel, Art, Team und Beginn; leere Angaben (Ort,"
    " Beschreibung) lassen ihre Zeile weg. Der Fall „es gibt keinen Termin“ ist Nicht gefunden.",
    "Termin-Detail, Ohne Berechtigung: gezeichnet als Nicht gefunden (gleiche Meldung für unbekannt und fremd).",
]

MISSING = "\n".join([
    "Aus S105 und S9 wiederverwendet: Button, Badge, Alert, Liste (laden), Datumskachel (seit Task 269 in S105)."
    " Fehlt im Design-System (Meldung für spätere Design-System-Tasks, nichts erfunden):",
    "· Beschriftung/Wert-Liste (Detailkarte): hier gezeichnet; kehrt bei Veranstaltung und Terminfindung wieder.",
    "· Datumskachel groß (68 px) ohne Token, Vorschlag size.date-tile-large. Der Rücklink zeichnet den Winkel noch"
    " aus zwei Linien; chevron-left ist seit Task 269 im Symbolsatz, Task 270 stellt um.",
    "· Warnung-Alert: weiter ohne Token border.warning, Rahmen ersatzweise {border.default}.",
])

CANVAS_NOTES = [
    "Story 239 „Termine ansehen“ (Ticket 239), Teil Termin-Detail: Normal als Treffen, abgesagt und als"
    " Frist/Marke, Laden, Fehler, Nicht gefunden. Die Terminliste steht seit Task 269 im Wireframe"
    " S239-terminliste; das Detail überarbeitet Task 270 und gleicht es dann an die Liste an. Nicht Teil:"
    " Ändern und Absagen (Ticket 15), Löschen (Ticket 143), Umrechnung auf die Zeitzone der Person (Ticket 16).",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026. Der App-Rahmen mit Navigation ist ein Platzhalter"
    " aus S105.",
    "Das Detail nennt das volle Datum je Angabe in der Zeitzone des Termins (Europe/Berlin), bis Ticket 16 sie"
    " auf die Person umrechnet; es zeigt die Zeitzone deshalb als Zeile.",
    MISSING,
]


def main():
    tl.write_wireframe("S239-termine-ansehen", "S239 Termin-Detail: Wireframe zu Ticket 239 (Task 242)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

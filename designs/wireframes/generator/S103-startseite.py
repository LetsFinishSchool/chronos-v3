"""Wireframe der Startseite zu Ticket 103 (Task 114), angepasst an die Richtung „Lagerfeuer“ (Task 229)
und an den nächsten Termin mit „Alle Termine“ ohne aktiven Menüpunkt (Task 272).

Dieses Skript ist die Quelle von S103-startseite.excalidraw und S103-startseite.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

App-Rahmen, Team-Kachel, „Als Nächstes“-Karte, Button und Alert stammen aus S105 (S105-basiskomponenten.py);
der Rahmen steht hier nur als Platzhalter mit seinem Namen.

Aufruf: python3 -I designs/wireframes/generator/S103-startseite.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import ANNOTATION_TEXT, CHROME_TEXT, Wireframe, measure_text, wrap  # noqa: E402

# Der Dateiname von S105 enthält einen Bindestrich und ist deshalb nicht per import ladbar.
_spec = importlib.util.spec_from_file_location("s105", os.path.join(GENERATOR_DIR, "S105-basiskomponenten.py"))
S105 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S105)

# Terminliste (S239): Beispieltermin und Platzhalter für die Antworten (F-005) kommen von dort.
_spec = importlib.util.spec_from_file_location("s239", os.path.join(GENERATOR_DIR, "S239-terminliste.py"))
S239 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S239)

T = S105.T
Pen = S105.Pen

CONTENT_MAX = "size.content-max"
BREAKPOINTS = [
    dict(name="Mobil", width=320, range="Mobil bis unter {breakpoint.tablet}", top="space.8", side="space.4"),
    dict(name="Tablet", width=T.px("breakpoint.tablet"), range="Tablet ab {breakpoint.tablet}", top="space.8",
         side="space.8"),
    dict(name="Desktop", width=T.px("breakpoint.desktop"), range="Desktop ab {breakpoint.desktop}",
         top="space.8", side="space.12"),
]
MIN_SCREEN_HEIGHT = 440
BOTTOM_ROOM = T.px("space.8")

TEAMS = ["Leitungsteam", "Jugendkreis", "Technik", "Küche"]
LOGIN = dict(S105.BUTTON_VARIANTS[0], key="auth-login", sample="Anmelden", icon="arrow-right")
HOME_LINK = dict(S105.BUTTON_VARIANTS[1], key="error-not-found-home", sample="Zur Startseite")
STATUS_LOADING = ("app-loading", "Wird geladen …")
HOME_TITLE = ("home-title", "Startseite")
ALL_APPOINTMENTS = ("home-appointments-all", "Alle Termine")
ALL_TEAMS = ("home-teams-all", "Alle Teams")
RETRY_NEXT = dict(S105.BUTTON_VARIANTS[1], key="home-next-retry", sample="Erneut versuchen", icon="refresh-cw")
RETRY_TEAMS = dict(S105.BUTTON_VARIANTS[1], key="home-teams-retry", sample="Erneut versuchen", icon="refresh-cw")
ALERT_ERROR = S105.ALERT_VARIANTS[3]
NEXT_ERROR = "Der nächste Termin konnte nicht geladen werden."
TEAMS_ERROR = "Deine Teams konnten nicht geladen werden."


def mobile(bp):
    return bp["width"] < T.px("breakpoint.tablet")


# --- Inhalte (je Zeichner: (pen, x, y, width, bp) -> (Höhe, Anmerkungen)) ---------

def page_head(pen, x, y, width, title_key, title):
    _, h = pen.text(x, y, title, "heading-h1", "text.primary", width=width)
    return h, ["h1 %s „%s“: {typography.style.heading-h1}, {text.primary}" % (title_key, title)]


def draw_all_link(pen, right, y, line, label):
    """Textlink „Alle …“ mit chevron-right ({text.brand}), rechtsbündig bei right, senkrecht mittig zur Zeile line."""
    lw, lh = Pen().text(0, 0, label, "nav", "text.brand")
    lx = right - lw - S105.ICON_SM - T.px("space.1")
    pen.text(lx, y + (line - lh) / 2, label, "nav", "text.brand")
    pen.icon("chevron-right", lx + lw + T.px("space.1"), y + (line - S105.ICON_SM) / 2, S105.ICON_SM, "text.brand")


def draw_error(pen, x, y, width, text, retry):
    ah = S105.draw_alert(dict(ALERT_ERROR, sample=text), False, width)(pen, x, y)[1]
    bh = S105.draw_button(retry, "normal")(pen, x, y + ah + T.px("space.4"))[1]
    return ah + T.px("space.4") + bh


def draw_next_section(pen, x, y, width, state, appointment=None, footer=None):
    """„Als Nächstes“ mit „Alle Termine“ rechts auf der Zeile der Überschrift; state: termin, leer, laden, fehler."""
    label_line = T.type_style("body-s-semibold")["line"]
    draw_all_link(pen, x + width, y, label_line, ALL_APPOINTMENTS[1])
    if state == "fehler":
        h = pen.text(x, y, S105.NEXT_LABEL[1], "body-s-semibold", "text.secondary")[1] + T.px("space.3")
        return h + draw_error(pen, x, y + h, width, NEXT_ERROR, RETRY_NEXT)
    return S105.draw_next_card(width, state, appointment, footer)(pen, x, y)[1]


def draw_teams_section(pen, x, y, width, bp, state="liste"):
    """„Meine Teams“ mit „Alle Teams“; state: liste, laden, fehler."""
    title_h = pen.text(x, y, "Meine Teams", "heading-h2", "text.primary")[1]
    draw_all_link(pen, x + width, y, title_h, ALL_TEAMS[1])
    y0 = y
    y += title_h + T.px("space.4")
    if state == "laden":
        y += S105.draw_list("laden", width)(pen, x, y)[1]
    elif state == "fehler":
        y += draw_error(pen, x, y, width, TEAMS_ERROR, RETRY_TEAMS)
    else:
        columns = 1 if mobile(bp) else 2
        gap = T.px("space.3")
        tile_w = (width - (columns - 1) * gap) / columns
        teams = TEAMS[:3 if mobile(bp) else 4]
        for i, team in enumerate(teams):
            row, col = divmod(i, columns)
            S105.draw_team_tile(team, tile_w)(pen, x + col * (tile_w + gap), y + row * (S105.TILE_MIN_HEIGHT + gap))
        rows = -(-len(teams) // columns)
        y += rows * S105.TILE_MIN_HEIGHT + (rows - 1) * gap
    return y - y0


NEXT_NOTES = [
    "„Als Nächstes“: Überschrift home-next ({typography.style.body-s-semibold}, {text.secondary}), rechts auf"
    " derselben Zeile der Link %s „%s“ mit chevron-right ({typography.style.nav}, {text.brand}), Form wie"
    " „Alle Teams“; Ziel ist die Terminliste (S239). Er steht in jedem Zustand von „Als Nächstes“."
    % ALL_APPOINTMENTS,
    "Die Karte ist die Komponente aus S105 (Zustand mit Termin) und ein Link zum Termin-Detail (S239). Sie zeigt den"
    " ersten kommenden Termin, der nicht abgesagt ist, Zeit in der Zeitzone der Person. Der Platz für die Antwort"
    " bleibt der gestrichelte Platzhalter aus Task 269 (F-005, Task 305).",
]
TEAMS_NOTES = [
    "Abschnitt „Meine Teams“: home-teams-title in {typography.style.heading-h2}, {text.primary}; rechts"
    " der Link home-teams-all „Alle Teams“ mit chevron-right ({typography.style.nav}, {text.brand}),"
    " Ziel Teamliste (S9).",
    "Team-Kacheln aus S105: höchstens vier Teams, unter {breakpoint.tablet} eine Spalte, darunter zwei Spalten;"
    " jede Kachel führt zur Teamliste.",
]
TITLE_NOTE = ("h1 %s „%s“: {typography.style.heading-h1}, {text.primary}. Seitentitel des Dokuments:"
              " „%s – Chronos“. Vorschlag (PO prüft im PR): Auf / ist kein Menüpunkt ausgewählt, deshalb passt weder"
              " „Termine“ noch „Teams“; das Logo im App-Rahmen führt hierher." % (HOME_TITLE + (HOME_TITLE[1],)))


def draw_home_in(pen, x, y, width, bp, next_state="termin", appointment=S239.NEXT, footer=S239.draw_answers,
                 teams="liste"):
    """Startseite für Angemeldete: Überschrift, „Als Nächstes“, darunter „Meine Teams“ (teams: liste, laden,
    fehler oder keine; ohne Teams entfällt der Abschnitt)."""
    top = y
    y += pen.text(x, y, HOME_TITLE[1], "heading-h1", "text.primary", width=width)[1] + T.px("space.6")
    y += draw_next_section(pen, x, y, width, next_state, appointment, footer) + T.px("space.10")
    if teams != "keine":
        y += draw_teams_section(pen, x, y, width, bp, teams)
    return y - top, [TITLE_NOTE] + NEXT_NOTES + ([] if teams == "keine" else TEAMS_NOTES)


def draw_home_out(pen, x, y, width, bp):
    """Startseite für Abgemeldete: Name, Claim und „Anmelden“; der Claim steht nur hier."""
    top = y
    style = "display-compact" if mobile(bp) else "display"
    th = pen.text(x, y, "Chronos", style, "text.primary")[1]
    y += th + T.px("space.2")
    y += pen.text(x, y, "Termine im Leitungsteam planen und Rückmeldungen einholen.", "body-m-regular",
                  "text.secondary", width=width)[1] + T.px("space.6")
    y += S105.draw_button(LOGIN, "normal")(pen, x, y)[1]
    return y - top, [
        "h1 start-title „Chronos“: {typography.style.%s}%s, {text.primary}"
        % (style, " (ab {breakpoint.tablet} {typography.style.display})" if mobile(bp) else ""),
        "Claim start-intro: {typography.style.body-m-regular}, {text.secondary}; er steht nur auf dieser Seite.",
        "Button primär auth-login „Anmelden“ mit arrow-right aus S105. Hinweise nach fehlgeschlagener oder"
        " abgelehnter Anmeldung und nach dem Abmelden stehen über dem Button (siehe S29).",
        "Dekor: schwebende Karten rechts bzw. dahinter (Animation unter prefers-reduced-motion: no-preference),"
        " im Wireframe nicht gezeichnet."]


def draw_loading(pen, x, y, _width, bp):
    top = y
    style = "display-compact" if mobile(bp) else "display"
    y += pen.text(x, y, "Chronos", style, "text.primary")[1] + T.px("space.2")
    y += pen.text(x, y, STATUS_LOADING[1], "body-s-regular", "text.muted")[1]
    return y - top, ["app-name „Chronos“: {typography.style.%s}, {text.primary}" % style,
                     "%s „%s“: {typography.style.body-s-regular}, {text.muted}; role=status"
                     % (STATUS_LOADING[0], STATUS_LOADING[1])]


def draw_not_found(pen, x, y, width, bp):
    top = y
    h, notes = page_head(pen, x, y, width, "error-not-found-title", "Seite nicht gefunden")
    y += h + T.px("space.2")
    y += pen.text(x, y, "Diese Adresse gibt es in Chronos nicht.", "body-m-regular", "text.secondary",
                  width=width)[1] + T.px("space.6")
    y += S105.draw_button(HOME_LINK, "normal")(pen, x, y)[1]
    return y - top, notes + [
        "error-not-found-text: {typography.style.body-m-regular}, {text.secondary}",
        "Button sekundär %s „%s“ aus S105, Ziel /; er ist der Seitenwechsel, den Ticket 116 testet."
        % (HOME_LINK["key"], HOME_LINK["sample"])]


def home(**kwargs):
    return lambda pen, x, y, w, bp: draw_home_in(pen, x, y, w, bp, **kwargs)


STATES = [
    dict(caption="Zustand: Normal, angemeldet, mit Termin", auth="in", active=None, draw=home(), notes=[
        "Startseite für Angemeldete: Kein Menüpunkt ist ausgewählt (Seitenleiste, Rail und Leiste). Der Claim entfällt;"
        " das Logo im App-Rahmen führt hierher. Die Entscheidung vom 2026-12-15 (Startseite = Terminliste, ohne"
        " „Meine Teams“) ist ersetzt (PO 2026-12-22).",
    ]),
    dict(caption="Zustand: Normal, angemeldet, nächster Termin läuft", auth="in", active=None, draw=home(), notes=[
        "Ein laufendes Treffen bleibt „Als Nächstes“ (wie in S239), die Karte sieht gleich aus (hier: Montag 19:30 Uhr"
        " bei 19:00 – 21:00 Uhr). Die Antwort ist dann nur lesbar (S18); die Karte trägt keine eigene Kennzeichnung.",
    ]),
    dict(caption="Zustand: Normal, angemeldet, Nur Zeitpunkt", auth="in", active=None,
         draw=home(appointment=S105.NEXT_SAMPLE_POINT, footer=None), notes=[
             "Termin „Nur Zeitpunkt“: nur eine Uhrzeit („23:59 Uhr“), kein Ort; ohne Antwortbereich, denn er sammelt"
             " keine Antworten. Kachel und Aufbau wie in S239.",
         ]),
    dict(caption="Zustand: Leer, angemeldet, ohne kommenden Termin", auth="in", active=None,
         draw=home(next_state="leer", appointment=None, footer=None), notes=[
             "Leerzustand der Karte (S105): home-next-empty-title und home-next-empty-text. Dasselbe gilt, wenn"
             " alle geladenen kommenden Termine abgesagt sind: Es gibt keinen nicht abgesagten Termin, die Karte ist"
             " leer; der Link „Alle Termine“ zeigt die abgesagten (Vorschlag, PO prüft im PR).",
         ]),
    dict(caption="Zustand: Leer, angemeldet, ohne Teams", auth="in", active=None,
         draw=home(next_state="leer", appointment=None, footer=None, teams="keine"), notes=[
             "Ohne Team entfällt „Meine Teams“, „Als Nächstes“ zeigt den Leerzustand. Die Teamliste (S9) bietet dann"
             " „Erstes Team anlegen“ an.",
         ]),
    dict(caption="Zustand: Normal, abgemeldet", auth="out", active=None, draw=draw_home_out, notes=[
        "Startseite ohne Sitzung (Details und Hinweise zur Anmeldung in S29). Der App-Rahmen zeigt nur die"
        " Kopfzeile mit „Anmelden“.",
    ]),
    dict(caption="Zustand: Laden, Hülle", auth=None, active=None, draw=draw_loading, notes=[
        "Hülle aus index.html, sichtbar bis das Skript geladen ist, noch ohne App-Rahmen. Kein Spinner, keine"
        " Skeleton-Komponente.",
        "Texte stehen statisch in index.html, nicht über t(). Wert aus dem Katalog übernehmen (V-3, Hinweis an Ticket 103).",
    ]),
    dict(caption="Zustand: Laden, angemeldet", auth="in", active=None,
         draw=home(next_state="laden", appointment=None, footer=None, teams="laden"), notes=[
             "Die Navigation steht sofort, der Inhalt lädt. „Als Nächstes“ und „Meine Teams“ laden getrennt:"
             " Platzhalter in {bg.muted}, „Lädt …“ (role=status), kein Spinner (S105). Die Links stehen schon.",
         ]),
    dict(caption="Zustand: Fehler, angemeldet, Termine nicht geladen", auth="in", active=None,
         draw=home(next_state="fehler", appointment=None, footer=None), notes=[
             "Ist nur „Als Nächstes“ fehlgeschlagen, bleibt „Meine Teams“ unberührt: Alert Fehler (S105,"
             " role=alert) %s und Button sekundär %s „%s“ mit refresh-cw lädt nur diesen Abschnitt neu."
             % (NEXT_ERROR, RETRY_NEXT["key"], RETRY_NEXT["sample"]),
         ]),
    dict(caption="Zustand: Fehler, angemeldet, Teams nicht geladen", auth="in", active=None,
         draw=home(teams="fehler"), notes=[
             "Ist nur „Meine Teams“ fehlgeschlagen, bleibt die Karte unberührt: Alert Fehler %s und Button"
             " sekundär %s „%s“ laden nur diesen Abschnitt neu. Fällt beides aus, erscheinen beide Hinweise."
             % (TEAMS_ERROR, RETRY_TEAMS["key"], RETRY_TEAMS["sample"]),
         ]),
    dict(caption="Zustand: Fehler (Adresse unbekannt)", auth="in", active=None, draw=draw_not_found, notes=[
        "Gilt für jede unbekannte Adresse; die Seite hat ein eigenes h1. Kein Navigationspunkt ist aktiv.",
        "Auch ohne Sitzung gilt die Seite; der App-Rahmen ist dann der abgemeldete (nur Kopfzeile).",
    ]),
]

NOT_APPLICABLE = [
    "Ohne Berechtigung: nicht zutreffend. Wer nicht angemeldet ist, sieht die Startseite für Abgemeldete.",
]

CANVAS_NOTES = [
    "Farben, Abstände und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften Klammern."
    " Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus;"
    " der dunkle nutzt dieselben Namen. Vorlage: designs/entwurf/richtung-a.",
    "Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Der Inhalt steht mittig in einer Spalte von höchstens {size.content-max}; der App-Rahmen (Kopfzeile,"
    " Navigation) ist die Komponente aus S105 und hier ein Platzhalter.",
]

CAPTION_HEIGHT = 44
ROW_GAP = 40
ANNOTATION_GAP = S105.ANNOTATION_GAP
ANNOTATION_WIDTH = S105.ANNOTATION_WIDTH
FRAME_GAP = S105.FRAME_GAP
FRAME_PADDING = S105.FRAME_PADDING
NOTE_SIZE = S105.NOTE_SIZE
NOTE_LINE = S105.NOTE_LINE
NOTE_PADDING = S105.NOTE_PADDING
CANVAS_WIDTH = S105.CANVAS_WIDTH


def column_width(bp, area_width):
    return min(area_width - 2 * T.px(bp["side"]), T.px(CONTENT_MAX))


def layout(bp, state):
    """Höhe des Bildschirms: Inhalt plus Platz unter der Leiste bzw. am Seitenende, mindestens MIN_SCREEN_HEIGHT."""
    width, auth = bp["width"], state["auth"]
    kind = S105.frame_kind(width)
    _, area = S105.draw_app_frame(width, 1000, auth or "out", state["active"])
    top = area[1] + T.px(bp["top"])
    content_h, _ = state["draw"](Pen(), 0, 0, column_width(bp, area[2]), bp)
    inset = BOTTOM_ROOM
    if auth == "in" and kind == "bar":
        inset += S105.BAR_HEIGHT + 2 * S105.FLOAT_GAP
    height = max(MIN_SCREEN_HEIGHT, top + content_h + inset)
    if auth is None:
        height = max(MIN_SCREEN_HEIGHT // 2, top + content_h + inset)
    return height


def draw_screen(wf, frame, bp, state, x, y, height):
    """Zeichnet einen Zustand und gibt seine Anmerkungen zurück."""
    width, auth = bp["width"], state["auth"]
    pen = Pen(wf, frame)
    notes = ["%s: Seite {bg.page}; Rand oben {%s}, seitlich {%s}" % (bp["range"], bp["top"], bp["side"])]
    if auth is None:
        wf.rect(x, y, width, height, fill=T.color("bg.page"), stroke=S105.CHROME_STROKE, frame=frame)
        area = (0, 0, width, height)
    else:
        draw_frame, area = S105.draw_app_frame(width, height, auth, state["active"])
        draw_frame(pen, x, y)
        notes.append("App-Rahmen (Platzhalter, Komponente aus S105), %s."
                     % ("abgemeldet: nur Kopfzeile" if auth == "out" else
                        {"bar": "Kopfzeile und Leiste unten", "rail": "Rail links",
                         "sidebar": "Seitenleiste links"}[S105.frame_kind(width)]))
    ax, ay, aw, _ = area
    column = column_width(bp, aw)
    content_x = x + ax + (aw - column) / 2
    _, content_notes = state["draw"](pen, content_x, y + ay + T.px(bp["top"]), column, bp)
    if aw - 2 * T.px(bp["side"]) > T.px(CONTENT_MAX):
        notes.append("Der Inhalt steht mittig in einer Spalte von höchstens {%s}." % CONTENT_MAX)
    return notes + content_notes + state["notes"]


def notes_height(notes):
    return measure_text("\n".join("· " + n for n in notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


def draw_breakpoint(wf, bp, x, y):
    width = bp["width"]
    na_text = "\n".join(NOT_APPLICABLE)
    na_height = len(wrap(na_text, width - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE + 2 * NOTE_PADDING
    heights = [layout(bp, st) for st in STATES]
    probes = [notes_height(draw_screen(Wireframe("probe", "probe"), None, bp, st, 0, 0, h))
              for st, h in zip(STATES, heights)]
    rows = [max(h, n) for h, n in zip(heights, probes)]
    frame_height = FRAME_PADDING + sum(CAPTION_HEIGHT + r + ROW_GAP for r in rows) + na_height + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], width), x, y, width, frame_height)
    annotation_x = x + width + ANNOTATION_GAP
    row_y = y + FRAME_PADDING
    for state, height, row in zip(STATES, heights, rows):
        wf.text(x + FRAME_PADDING, row_y, "\n".join(wrap(state["caption"], width - 2 * FRAME_PADDING, 16)), 16, 20,
                CHROME_TEXT, frame=frame)
        screen_y = row_y + CAPTION_HEIGHT
        notes = draw_screen(wf, frame, bp, state, x, screen_y, height)
        wf.text(annotation_x, screen_y, "\n".join("· " + n for n in notes), NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = screen_y + row + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, width - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=width - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S103-startseite", "chronos-v3/designs/wireframes/generator/S103-startseite.py")
    wf.text(0, 0, "S103 Startseite: Wireframe zu Ticket 103 (Task 114, angepasst in Task 229 und 272)", 28, 36, CHROME_TEXT)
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

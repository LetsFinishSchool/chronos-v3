"""Wireframe zu Story 14 „Termin anlegen“ (Task 130).

Dieses Skript ist die Quelle von S14-termin-anlegen.excalidraw und S14-termin-anlegen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Button, Feldrahmen, Meldungen, Alert, Radio und Overlay (Dialog und Bottom Sheet) kommen aus
S105-basiskomponenten.py, Seitenlayout und Zeilenaufbau aus S9 und S10 (beide über S10 geladen).

Aufruf: python3 -I designs/wireframes/generator/S14-termin-anlegen.py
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


s10 = load("S10-unter-teams-baum.py")
s9 = s10.s9
s105 = s10.s105

T = s105.T
Pen = s105.Pen
BREAKPOINTS = s9.BREAKPOINTS

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_OPEN = dict(PRIMARY, key="appointments.create", sample="Termin anlegen", icon="plus")
BTN_SUBMIT = dict(PRIMARY, key="appointment.create.submit", sample="Anlegen", icon="plus")
BTN_CANCEL = SECONDARY
BTN_CLOSE = s10.BTN_CLOSE
BTN_TEAMS = dict(PRIMARY, key="appointment.teams.go", sample="Zu den Teams")
BTN_RETRY = dict(s9.BTN_RETRY, key="appointment.teams.retry")

KINDS = [
    ("Mit Ende", "Beginn und Ende, Mitglieder sagen zu oder ab."),
    ("Nur Zeitpunkt", "Ein Zeitpunkt, ohne Ende und ohne Rückmeldung, zum Beispiel ein Anmeldeschluss."),
]
MEETING, DEADLINE = 0, 1

TEAM_OPTIONS = ["Jugendkreis", "Jugendkreis › Lagerleitung", "Leitungsteam", "Technik"]
TITLE_HINT = "Höchstens 100 Zeichen."
LOCATION_HINT = "Höchstens 100 Zeichen."
DESCRIPTION_HINT = "Höchstens 2000 Zeichen."
TIMEZONE_HINT = "Alle Zeiten gelten in Europe/Berlin."
DATE_PLACEHOLDER = "TT.MM.JJJJ"
TIME_PLACEHOLDER = "HH:MM"
TEAM_PLACEHOLDER = "Bitte wählen"

ROW_GAP = s9.ROW_GAP
SCREEN_BOTTOM = s9.SCREEN_BOTTOM
CAPTION_HEIGHT = s105.CAPTION_HEIGHT
ANNOTATION_GAP = s105.ANNOTATION_GAP
ANNOTATION_WIDTH = s105.ANNOTATION_WIDTH
FRAME_GAP = s105.FRAME_GAP
FRAME_PADDING = s105.FRAME_PADDING
NOTE_SIZE = s105.NOTE_SIZE
NOTE_LINE = s105.NOTE_LINE
NOTE_PADDING = s105.NOTE_PADDING
CANVAS_WIDTH = s105.CANVAS_WIDTH

BLOCK_GAP = T.px("space.4")
LABEL_GAP = T.px("space.1")
CONTROL = s105.CONTROL_HEIGHT
CHOICE = s105.CHOICE_SIZE
INSET = T.px("space.3")


# --- Formularbausteine -----------------------------------------------------

def legend(pen, x, y, text, disabled):
    """Beschriftung über einem Feld oder einer Gruppe; gibt die Höhe samt Abstand zum Feld zurück."""
    _, h = pen.text(x, y, text, "body-s-semibold", "text.muted" if disabled else "text.primary")
    return h + LABEL_GAP


def message(pen, x, y, width, hint, error, state):
    """Hinweis oder Fehlermeldung unter dem Feld (Höhe 0 ohne Text), samt Abstand zum Feld."""
    message_state = "Fehler" if state == "Fehler" else ("mit Hinweistext" if hint else "normal")
    h = s105.draw_message(pen, x, y + LABEL_GAP, width, dict(hint=hint, error=error), message_state)
    return LABEL_GAP + h if h else 0


def draw_control(pen, x, y, width, state, value, placeholder, kind="text"):
    """Rahmen mit Wert oder Platzhalter; kind: text, select oder textarea. Gibt die Höhe zurück."""
    h = s105.TEXTAREA_HEIGHT if kind == "textarea" else CONTROL
    s105.draw_control_box(pen, x, y, width, h, state)
    disabled = state == "deaktiviert"
    shown = value or placeholder
    if shown:
        room = width - 2 * INSET - (T.px("space.6") if kind == "select" else 0)
        top = y + (T.px("space.2") if kind == "textarea" else (h - 24) / 2)
        pen.text(x + INSET, top, s9.fit_one_line(shown, room), "body-m-regular",
                 "text.muted" if disabled or not value else "text.primary")
    if kind == "select":
        pen.chevron(x + width - T.px("space.5"), y + h / 2, 5,
                    T.color("text.muted" if disabled else "text.secondary"))
    return h


def field(pen, x, y, width, label, value, state, placeholder="", hint=None, error=None, kind="text"):
    """Beschriftung, Feld und darunter Hinweis oder Fehlermeldung; gibt die Höhe zurück."""
    cy = y + legend(pen, x, y, label, state == "deaktiviert")
    cy += draw_control(pen, x, cy, width, state, value, placeholder, kind)
    return cy + message(pen, x, cy, width, hint, error, state) - y


def date_time(pen, x, y, width, label, values, states, error=None):
    """Gruppe aus Datum und Uhrzeit nebeneinander mit gemeinsamer Fehlermeldung (fieldset mit legend)."""
    disabled = "deaktiviert" in states
    cy = y + legend(pen, x, y, label, disabled)
    half = (width - T.px("space.2")) / 2
    draw_control(pen, x, cy, half, states[0], values[0], DATE_PLACEHOLDER)
    draw_control(pen, x + half + T.px("space.2"), cy, half, states[1], values[1], TIME_PLACEHOLDER)
    cy += CONTROL
    failed = "Fehler" if "Fehler" in states else "normal"
    return cy + message(pen, x, cy, width, None, error, failed) - y


def kind_group(pen, x, y, width, selected, disabled):
    """Radiogruppe „Art“, jede Option mit einer Beschreibung darunter."""
    state = "deaktiviert" if disabled else "normal"
    cy = y + legend(pen, x, y, "Art", disabled)
    text_x = x + CHOICE + T.px("space.2")
    text_w = width - CHOICE - T.px("space.2")
    for i, (label, description) in enumerate(KINDS):
        s105.draw_choice(pen, x, cy, True, i == selected, state)
        _, lh = pen.text(text_x, cy, label, "body-m-semibold", "text.muted" if disabled else "text.primary",
                         width=text_w)
        _, dh = pen.text(text_x, cy + lh, description, "body-s-regular",
                         "text.muted" if disabled else "text.secondary", width=text_w)
        cy += max(CHOICE, lh + dh) + (T.px("space.3") if i < len(KINDS) - 1 else 0)
    return cy - y


def draw_popup(pen, x, y, width, options, highlighted):
    """Geöffnete Auswahlliste (das Betriebssystem zeichnet sie; hier nur als Skizze über den Feldern darunter)."""
    pen.rect(x, y, width, CONTROL * len(options), fill=T.color("bg.surface"), stroke=T.color("border.control"),
             radius=T.px("radius.md"))
    for i, option in enumerate(options):
        top = y + i * CONTROL
        if i == highlighted:
            pen.rect(x + 1, top + 1, width - 2, CONTROL - 2, fill=T.color("bg.brand-subtle"),
                     stroke=T.color("bg.brand-subtle"), radius=T.px("radius.md"))
        pen.text(x + INSET, top + (CONTROL - 24) / 2, option, "body-m-regular", "text.primary")


def form(**overrides):
    """Zustand des Formulars; state und errors sind je Feld (title, team, start, end, location, description)."""
    values = dict(kind=MEETING, title="", team="", start=("", ""), end=("", ""), location="", description="",
                  state={}, errors={}, disabled=False, team_loading=False, team_retry=False, popup=False,
                  zone_preview=None)
    values.update(overrides)
    return values


def draw_form(pen, x, y, width, f):
    st, er = f["state"], f["errors"]
    off = "deaktiviert" if f["disabled"] else None
    meeting = f["kind"] == MEETING
    cy = y + kind_group(pen, x, y, width, f["kind"], f["disabled"]) + BLOCK_GAP
    cy += field(pen, x, cy, width, "Titel", f["title"], off or st.get("title", "normal"), hint=TITLE_HINT,
                error=er.get("title")) + BLOCK_GAP
    team_state = off or ("deaktiviert" if f["team_loading"] else st.get("team", "normal"))
    team_top = cy
    cy += field(pen, x, cy, width, "Team", "Lädt …" if f["team_loading"] else f["team"], team_state,
                placeholder=TEAM_PLACEHOLDER, error=er.get("team"), kind="select")
    popup_top = team_top + legend(Pen(), 0, 0, "Team", False) + CONTROL + LABEL_GAP
    if f["team_retry"]:
        cy += T.px("space.2") + s9.button(pen, BTN_RETRY, "normal", x, cy + T.px("space.2"))[1]
    cy += BLOCK_GAP
    start_label = "Beginn" if meeting else "Zeitpunkt"
    cy += date_time(pen, x, cy, width, start_label, f["start"],
                    (off or st.get("start", "normal"),) * 2, er.get("start")) + BLOCK_GAP
    if meeting:
        cy += date_time(pen, x, cy, width, "Ende", f["end"], (off or st.get("end", "normal"),) * 2,
                        er.get("end")) + BLOCK_GAP
    cy += pen.text(x, cy, TIMEZONE_HINT, "body-s-regular", "text.secondary", width=width)[1]
    if f["zone_preview"]:
        cy += T.px("space.1") + pen.text(x, cy + T.px("space.1"), f["zone_preview"], "body-s-semibold",
                                         "text.primary", width=width)[1]
    cy += BLOCK_GAP
    cy += field(pen, x, cy, width, "Ort (optional)", f["location"], off or st.get("location", "normal"),
                hint=LOCATION_HINT, error=er.get("location")) + BLOCK_GAP
    cy += field(pen, x, cy, width, "Beschreibung (optional)", f["description"],
                off or st.get("description", "normal"), hint=DESCRIPTION_HINT, error=er.get("description"),
                kind="textarea")
    if f["popup"]:
        draw_popup(pen, x, popup_top, width, TEAM_OPTIONS, 0)
    return cy - y


def form_body(f, alert=None, alert_variant=ALERT_ERROR):
    def body(pen, x, y, width):
        h = draw_form(pen, x, y, width, f)
        if alert:
            _, ah = s9.draw_alert(pen, x, y + h + BLOCK_GAP, width, alert_variant, alert, False)
            h += BLOCK_GAP + ah
        return h
    return body


def text_body(text):
    def body(pen, x, y, width):
        return pen.text(x, y, text, "body-m-regular", "text.primary", width=width)[1]
    return body


def dialog_screen(body, buttons, title="Termin anlegen", busy=False):
    """Auf Mobil ein Bottom Sheet am unteren Rand, sonst ein Dialog in der Mitte."""
    def draw(pen, x, y, bp):
        mobile = s9.is_mobile(bp)
        width = bp["width"] if mobile else s9.content_width(bp)
        left = x if mobile else x + (bp["width"] - width) / 2
        top = T.px("space.12") if mobile else T.px(bp["top"])
        _, h = s105.draw_overlay(pen, left, y + top, width, title, body, buttons, sheet=mobile, busy=busy)
        return top + h + (0 if mobile else top)
    return s9.framed_dialog(draw, "termine")


def actions(submit_state="normal", cancel_state="normal"):
    return [(BTN_CANCEL, cancel_state), (BTN_SUBMIT, submit_state)]


# --- Terminliste (nur Kontext, gezeichnet im Wireframe S239) ----------------------

def draw_header(pen, x, y, width, bp):
    create = dict(BTN_OPEN, icon_only=True) if s9.is_mobile(bp) else BTN_OPEN
    _, h = pen.text(x, y, "Termine", "heading-h1", "text.primary", width=width)
    bw, bh = s9.button(Pen(), create, "normal", 0, 0)
    s9.button(pen, create, "normal", x + width - bw, y + (h - bh) / 2)
    return h


def draw_list_placeholder(pen, x, y, width):
    height = T.px("space.20")
    pen.rect(x, y, width, height, stroke=T.color("border.default"), radius=T.px("radius.lg"), dashed=True)
    pen.text(x + T.px("space.4"), y + T.px("space.4"), "Terminliste: Wireframes S239-terminliste und S239-termin-detail",
             "body-m-regular", "text.muted", width=width - 2 * T.px("space.4"))
    return height


def page_entry(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp),
            lambda pen, x, y: draw_list_placeholder(pen, x, y, width)]


def page_created(width, bp):
    return [lambda pen, x, y: draw_header(pen, x, y, width, bp),
            lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, "Termin „Leitungsrunde Dezember“ angelegt.",
                                            True)[1],
            lambda pen, x, y: draw_list_placeholder(pen, x, y, width)]


# --- Beispielwerte ---------------------------------------------------------

LONG_TITLE = ("Leitungsrunde mit Jahresplanung, Rückblick auf das Jahr, Ausblick auf die Winterfahrt und die"
              " Planung der Gruppenstunden im Frühjahr")
LONG_LOCATION = ("Gemeindehaus der evangelischen Kirchengemeinde Sankt Markus in der Hauptstraße 12, großer Saal im"
                 " Erdgeschoss neben dem Eingang")
LONG_DESCRIPTION = "Bitte Unterlagen zur Jahresplanung mitbringen und vorab die Protokolle der letzten Runden lesen"

MEETING_FILLED = form(title="Leitungsrunde Dezember", team="Leitungsteam", start=("14.12.2026", "19:00"),
                      end=("14.12.2026", "21:00"), location="Gemeindehaus St. Markus",
                      description="Jahresplanung und Rückblick.")
DEADLINE_FILLED = form(kind=DEADLINE, title="Anmeldeschluss Winterfahrt", team="Jugendkreis",
                       start=("18.12.2026", "23:59"), state={"title": "Fokus"})

# --- Zustände (Zeilen im Rahmen) ----------------------------------------------

DIALOG_NOTE = ("Mobil: Bottom Sheet am unteren Rand (Griff, volle Breite, Innenabstand {space.6}), höchstens"
               " Fensterhöhe minus {space.12}; der Inhalt scrollt, Titel und Aktionen bleiben stehen (siehe"
               " Anmerkungen oben). Ab Tablet: Dialog höchstens {size.text-max} breit in der Mitte. Beide aus S105"
               " (Overlay).")
TITLE_NOTE = ("Titel appointment.create.title „Termin anlegen“ ({typography.style.heading-h2}), Schließen"
              " dialog.close. Fokus beim Öffnen auf dem Titelfeld ({focus.ring}), nicht auf einem Button;"
              " Escape schließt, der Fokus bleibt im Dialog, die Seite dahinter ist inaktiv (inert).")
FIELD_NOTE = ("Felder aus S105: Beschriftung oben ({typography.style.body-s-semibold}), Feld {bg.muted} mit Rahmen"
              " {border.control}, Hinweistext {typography.style.body-s-regular} in {text.secondary}, Abstand"
              " zwischen den Feldern {space.4}. Auf allen Breiten eine Spalte.")
KIND_NOTE = ("Art: Radiogruppe (S105) appointment.kind.label „Art“ mit zwei Optionen, je mit Beschreibung darunter"
             " ({typography.style.body-s-regular}, {text.secondary}): appointment.kind.ranged „Mit Ende“ (Beginn"
             " und Ende, mit Rückmeldung) und appointment.kind.point „Nur Zeitpunkt“ (ein Zeitpunkt, ohne Ende und ohne"
             " Rückmeldung). Beim Öffnen ist „Mit Ende“ gewählt.")
SAVE_NOTE = ("Aktionen rechtsbündig, Abstand {space.2}: Button sekundär button.cancel „Abbrechen“ und Button"
             " primär appointment.create.submit „Anlegen“ mit Plus. Danach schließt der Dialog, die Terminliste"
             " lädt neu und die Statusmeldung appointments.created bestätigt (Zeile 2).")

SCREENS = [
    dict(caption="Terminliste (Kontext, gezeichnet im Wireframe S239) · Zustand Normal: Einstieg",
         draw=s9.framed_screen(page_entry, "termine"), notes=[
             "Nur angedeutet, nicht entworfen: Seitenkopf h1 appointments.title „Termine“"
             " ({typography.style.heading-h1}, {text.primary}) mit Button primär appointments.create „Termin"
             " anlegen“ und Plus-Symbol; auf Mobil nur das Symbol (Icon-Button, aria-label aus"
             " appointments.create), ab Tablet Symbol und Text. Gleiche Form wie „Team anlegen“ in S9.",
             "Der Button öffnet den Dialog in allen Zuständen der Liste. Die Liste und das Detail zeichnen die"
             " Wireframes S239-terminliste und S239-termin-detail; der gestrichelte Kasten steht nur als Platzhalter.",
         ]),
    dict(caption="Terminliste (Kontext) · Zustand Normal: nach dem Anlegen mit Statusmeldung",
         draw=s9.framed_screen(page_created, "termine"), notes=[
             "Statusmeldung appointments.created „Termin „Leitungsrunde Dezember“ angelegt.“ (Titel des neuen Termins):"
             " Alert Erfolg mit Schließen (S105), role=status, Abstand {space.6}.",
             "Der Dialog ist geschlossen, die Liste hat neu geladen und zeigt den neuen Termin (Lade- und"
             " Fehlerzustand der Liste: S239). Fokus zurück auf den Button „Termin anlegen“.",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Normal: Mit Ende, frisch geöffnet",
         draw=dialog_screen(form_body(form(state={"title": "Fokus"})), actions()), notes=[
             DIALOG_NOTE, TITLE_NOTE, FIELD_NOTE, KIND_NOTE,
             "Titel appointment.title.label „Titel“ mit Hinweis appointment.title.hint „Höchstens 100"
             " Zeichen.“. Team appointment.team.label „Team“ als Auswahl (S105) mit Platzhalter"
             " appointment.team.placeholder „Bitte wählen“; ist die Person nur in einem Team Mitglied, ist"
             " es vorgewählt.",
             "„Mit Ende“ hat Beginn und Ende: Gruppen appointment.start.label „Beginn“ und appointment.end.label"
             " „Ende“, jede aus einem Datum- und einem Uhrzeitfeld nebeneinander (Textfeld mit nativem"
             " Eingabetyp date und time; Platzhalter zeigt der Browser, Sprachtexte dafür gibt es nicht)."
             " Für Hilfstechnik tragen die Felder appointment.date.label „Datum“ und appointment.time.label"
             " „Uhrzeit“. Das Enddatum übernimmt das Beginndatum, solange es nicht von Hand geändert ist"
             " (Vorschlag, PO prüft).",
             "Zeitzone: keine Auswahl; Hinweis appointment.timezone.hint „Alle Zeiten gelten in Europe/Berlin.“"
             " unter den Zeiten (Auswahl kommt mit Ticket 16). Ort appointment.location.label „Ort (optional)“"
             " und Beschreibung appointment.description.label „Beschreibung (optional)“ (Textbereich,"
             " 96 px hoch) mit Hinweis auf die Höchstlänge.",
             SAVE_NOTE,
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Normal: Mit Ende, Team-Auswahl geöffnet",
         draw=dialog_screen(form_body(form(title="Leitungsrunde Dezember", popup=True,
                                           state={"team": "Fokus"})), actions()), notes=[
             DIALOG_NOTE,
             "Das Auswahlfeld Team zeigt nur Teams, in denen die Person Mitglied ist, auch durch Vererbung"
             " nach oben (Mitglied eines Unter-Teams ist es im Oberteam, Regel aus Ticket 187): hier ist die"
             " Person in „Lagerleitung“ Mitglied, „Jugendkreis“ erscheint deshalb mit. Unter-Teams stehen mit"
             " Pfad „Oberteam › Unter-Team“, damit gleiche Namen unter verschiedenen Oberteams unterscheidbar"
             " bleiben; Reihenfolge nach Pfad.",
             "Die Liste zeichnet der Browser (natives Auswahlfeld); hier nur skizziert über den Feldern"
             " darunter. Hervorhebung {bg.brand-subtle}.",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Normal: Nur Zeitpunkt, ausgefüllt",
         draw=dialog_screen(form_body(DEADLINE_FILLED), actions()), notes=[
             DIALOG_NOTE,
             "„Nur Zeitpunkt“ hat nur einen Zeitpunkt: die Gruppe heißt appointment.point.label „Zeitpunkt“,"
             " „Ende“ entfällt. Ohne Ende gibt es keine Rückmeldungen der Mitglieder (Beschreibung der Option).",
             "Der Wechsel der Art schaltet die Felder um, ohne Eingaben zu verlieren: Titel, Team und Datum und"
             " Uhrzeit des Beginns bleiben, der eingegebene Wert des Endes bleibt gespeichert und kehrt beim"
             " Zurückwechseln zu „Mit Ende“ wieder. Der Fokus bleibt auf der Radiogruppe, der Wechsel wird"
             " Hilfstechnik angesagt (aria-live).",
             "Ein Termin hat genau eine Art; sie lässt sich beim Anlegen frei wählen, das Bearbeiten ist nicht"
             " Teil dieser Story.",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Fehler: Pflichtfelder fehlen",
         draw=dialog_screen(form_body(form(
             state={"title": "Fehler", "team": "Fehler", "start": "Fehler", "end": "Fehler"},
             errors={"title": "Bitte einen Titel eingeben.", "team": "Bitte ein Team wählen.",
                     "start": "Bitte Datum und Uhrzeit angeben.", "end": "Bitte Datum und Uhrzeit angeben."})),
             actions()), notes=[
             DIALOG_NOTE,
             "Pflicht sind Art (immer gewählt), Titel, Team, Beginn und bei „Mit Ende“ das Ende. Geprüft wird beim"
             " Absenden; der Dialog bleibt offen, alle Eingaben bleiben stehen, der Fokus springt auf das"
             " erste Feld mit Fehler.",
             "Feldfehler: Rahmen {border.danger} 2 px, darunter Symbol circle-x und Meldung in {text.danger},"
             " per aria-describedby am Feld. Schlüssel appointment.title.error.required „Bitte einen Titel"
             " eingeben.“, appointment.team.error.required „Bitte ein Team wählen.“,"
             " appointment.start.error.required und appointment.end.error.required „Bitte Datum und Uhrzeit"
             " angeben.“ Bei Datum und Uhrzeit gilt eine Meldung für die Gruppe; beide Felder tragen den"
             " Fehlerrahmen (je Feld wäre die Meldung auf 320 px zu schmal).",
             "Bei „Nur Zeitpunkt“ entfällt das Ende, die übrigen Meldungen gelten unverändert (Zeitpunkt statt"
             " Beginn: appointment.point.error.required, gleicher Text).",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Fehler: Länge und Reihenfolge",
         draw=dialog_screen(form_body(form(
             title=LONG_TITLE, team="Leitungsteam", start=("14.12.2026", "21:00"), end=("14.12.2026", "19:00"),
             location=LONG_LOCATION, description=LONG_DESCRIPTION,
             state={"title": "Fehler", "end": "Fehler", "location": "Fehler", "description": "Fehler"},
             errors={"title": "Der Titel darf höchstens 100 Zeichen lang sein.",
                     "end": "Das Ende muss nach dem Beginn liegen.",
                     "location": "Der Ort darf höchstens 100 Zeichen lang sein.",
                     "description": "Die Beschreibung darf höchstens 2000 Zeichen lang sein."})), actions()),
         notes=[
             DIALOG_NOTE,
             "Annahmen der Planung, hier gezeichnet (PR bestätigt oder korrigiert): Titel höchstens 100 Zeichen,"
             " Ort höchstens 100, Beschreibung höchstens 2000. Titel und Ort haben hier über 100 Zeichen, die"
             " Beschreibung über 2000 (Beispiel gekürzt); die Felder zeigen nur den Anfang. Schlüssel"
             " appointment.title.error.too-long, appointment.location.error.too-long,"
             " appointment.description.error.too-long.",
             "Reihenfolge: appointment.end.error.before-start „Das Ende muss nach dem Beginn liegen.“ Fehler"
             " am Ende (Rahmen {border.danger}); Ende gleich Beginn gilt ebenso als Fehler. Ein Beginn in der"
             " Vergangenheit ist erlaubt und löst keine Meldung aus.",
             "Der Dialog bleibt offen, alle Werte bleiben stehen. Ohne Zeichenzähler (fehlt im Design-System)."
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Laden: Teams werden geladen",
         draw=dialog_screen(form_body(form(team_loading=True, state={"title": "Fokus"})),
                            actions("deaktiviert")), notes=[
             DIALOG_NOTE,
             "Beim Öffnen lädt die Teamliste des Auswahlfelds (team.list). Das Feld Team ist deaktiviert"
             " ({bg.muted}, {text.muted}, {border.default}) und zeigt appointment.team.loading „Lädt …“"
             " (aria-busy); die übrigen Felder sind schon bedienbar, der Fokus steht auf dem Titel.",
             "„Anlegen“ ist deaktiviert, bis die Teams da sind; „Abbrechen“ und Schließen bleiben aktiv. Kein"
             " Spinner (S105 kennt keinen). Ist das Ergebnis genau ein Team, wird es vorgewählt, ohne bereits"
             " eingegebenes zu überschreiben; ist es leer, wechselt der Dialog in den Zustand Leer (Zeile 12).",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Laden: Anlegen läuft",
         draw=dialog_screen(form_body(form(**{**MEETING_FILLED, "disabled": True})),
                            actions("laden", "deaktiviert"), busy=True), notes=[
             DIALOG_NOTE,
             "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy) ohne Symbol; Abbrechen, alle Felder, die"
             " Radiogruppe und der Schließen-Knopf sind deaktiviert ({bg.muted}, {text.muted},"
             " {border.default}); Escape und Wischen wirken nicht. Ein zweites Absenden ist so ausgeschlossen.",
             "Die Seite dahinter ist inaktiv. Endet das Anlegen, schließt der Dialog (Zeile 2) oder zeigt einen"
             " Fehler (Zeile 10).",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Fehler: Anlegen fehlgeschlagen",
         draw=dialog_screen(form_body(MEETING_FILLED,
                                      alert="Der Termin konnte nicht angelegt werden. Bitte erneut versuchen."),
                            actions()), notes=[
             DIALOG_NOTE,
             "Alert Fehler ohne Schließen (S105) appointment.create.error im Dialog über den Aktionen, Abstand"
             " {space.4}; alle Bedienelemente sind wieder aktiv. Fläche {bg.danger-subtle}, Rahmen"
             " {border.danger}, Symbol {text.danger}.",
             "Der Dialog bleibt offen, alle Werte bleiben stehen; „Anlegen“ versucht es erneut. Gilt für"
             " Netzwerk- und Serverfehler; Fehler der Eingabe stehen am Feld (Zeilen 6 und 7).",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Fehler: Teams konnten nicht geladen werden",
         draw=dialog_screen(form_body(form(
             state={"title": "Fokus", "team": "Fehler"},
             errors={"team": "Die Teams konnten nicht geladen werden."}, team_retry=True)),
             actions("deaktiviert")), notes=[
             DIALOG_NOTE,
             "Das Feld Team zeigt den Fehlerzustand mit appointment.team.error.load „Die Teams konnten nicht"
             " geladen werden.“, darunter Button sekundär appointment.teams.retry „Erneut versuchen“ mit"
             " Symbol refresh-cw (wie in S9); dabei erscheint wieder der Zustand Laden (Zeile 8).",
             "Bereits eingegebene Werte bleiben stehen. „Anlegen“ ist deaktiviert, denn ohne Team lässt sich"
             " der Termin nicht anlegen.",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Leer: kein Team",
         draw=dialog_screen(text_body("Du bist noch in keinem Team. Termine gehören immer zu einem Team. Lege"
                                      " zuerst ein Team an."),
                            [(BTN_CLOSE, "normal"), (BTN_TEAMS, "normal")]), notes=[
             DIALOG_NOTE,
             "Hat die Person kein Team (Auswahl leer), zeigt der Dialog statt des Formulars den Text"
             " appointment.teams.empty „Du bist noch in keinem Team. Termine gehören immer zu einem Team. Lege"
             " zuerst ein Team an.“ ({typography.style.body-m-regular}, {text.primary}).",
             "Weg zu den Teams: Button primär appointment.teams.go „Zu den Teams“ (öffnet die Teamliste, dort"
             " legt „Team anlegen“ eines an; Dialog schließt), daneben Button sekundär dialog.close"
             " „Schließen“. Fokus beim Öffnen auf dem Text beziehungsweise dem ersten Button, kein Formularfeld"
             " vorhanden.",
         ]),
    dict(caption="Dialog Termin anlegen · Zustand Ohne Berechtigung: Team nicht mehr erlaubt",
         draw=dialog_screen(form_body(form(**{**MEETING_FILLED, "team": "", "state": {"team": "Fokus"}}),
                                      alert="Du darfst in diesem Team keine Termine mehr anlegen. Wähle ein"
                                            " anderes Team.", alert_variant=ALERT_WARNING),
                            actions()), notes=[
             DIALOG_NOTE,
             "Wird die Person nach dem Öffnen aus dem Team entfernt oder das Team gelöscht, lehnt das Anlegen"
             " ab (M-002). Der Dialog bleibt offen und zeigt appointment.create.denied als Alert Warnung (S105,"
             " ohne Schließen): Fläche {bg.warning-subtle}, Symbol {text.warning}; es gibt kein border.warning,"
             " Ersatz {border.default}.",
             "Die Teamliste des Felds lädt neu, das ungültige Team ist abgewählt und der Fokus steht auf dem"
             " Feld Team; alle übrigen Eingaben bleiben. Bleibt kein Team übrig, wechselt der Dialog in den"
             " Zustand Leer (Zeile 12).",
             "Der Alert steht über den Aktionen und damit im sichtbaren Bereich des Dialogs (Aktionen bleiben"
             " stehen, Inhalt scrollt); der Fokus auf dem Feld Team ist die zweite Hilfe, nicht die einzige.",
             "Sonst gibt es keine Berechtigungsstufen: jedes Mitglied eines Teams (auch eines Unter-Teams im"
             " Oberteam) darf Termine anlegen (M-002).",
         ]),
]

STATES_TEXT = ("Zustände in jedem Rahmen: Normal (Zeilen 1 bis 5), Fehler (6, 7, 10, 11), Laden (8, 9), Leer (12:"
               " kein Team; die Terminliste ohne Termine zeichnet S239), Ohne Berechtigung (13). Alle zutreffend.")

MISSING = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button (primär, sekundär, Icon), Alert, Textfeld, Textbereich,"
    " Auswahl, Radiogruppe, Feldmeldung, Dialog und Bottom Sheet.",
    "Im Wireframe gezeichnet, keine Komponente (Regeln in designs/README.md, „Fehlende Komponenten“):",
    "· Datum und Uhrzeit: Textfeld mit nativem Eingabetyp date und time (Anzeige und Kalender des Browsers);"
    " zwei Felder nebeneinander mit gemeinsamer Meldung. Ohne Kalender- und Uhrsymbol, der Symbolsatz führt"
    " sie nicht (Design-System-Task, falls gewünscht). Ein eigenes Datumsfeld lohnt nicht, solange der Browser"
    " es leistet.",
    "· Art als Radiogruppe mit Beschreibung je Option statt der Kacheln des Entwurfs (Ausblick Termine): eine"
    " Kachel-Variante der Radiogruppe wäre Optik, die Radiogruppe erfüllt das Ziel und ist auf 320 px"
    " bedienbar. Wiederholt sich das Muster (Antwort in S19), kann der PO die Variante verlangen.",
    "· Bottom Sheet und Dialog mit langem Inhalt: S105 zeigt feste Höhe. Hier gilt zusätzlich: Höhe begrenzt,"
    " Inhalt scrollt, Titel und Aktionen bleiben stehen. Verhalten ohne eigenes Bild; für die Umsetzung des"
    " Overlays zu beachten.",
    "· Offen fehlend: Kalender- und Uhrsymbol, Zeichenzähler am Feld, Spinner, border.warning, Abdunklung hinter"
    " dem Dialog (wie in S9).",
])

CANVAS_NOTES = [
    "Story 14 „Termin anlegen“ (Ticket 14). Zu sehen: Einstieg auf der Terminliste (nur Kontext), Dialog mit Art"
    " (Mit Ende oder Nur Zeitpunkt), Titel, Team, Beginn und Ende oder Zeitpunkt, Ort und Beschreibung, Feld- und"
    " Berechtigungsfehler, Laden, kein Team, Statusmeldung nach dem Anlegen. Nicht Teil: Terminliste (S239),"
    " Serien, Zeitzonenauswahl (Ticket 16), Bearbeiten, Veranstaltung zuordnen.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Komponenten aus dem Wireframe S105; der App-Rahmen mit Navigation ist ein Platzhalter aus S105"
    " (Angleichung an die Richtung „Lagerfeuer“, Task 265). Vorlage für das Aussehen: Ausblick Termine in designs/entwurf (Richtung A).",
    "Festlegungen des Product Owners (2026-12-13, Beschriftung 2026-12-17): Zeitbereich mit Beginn und Ende („Mit Ende“) oder nur ein Zeitpunkt, das"
    " Formular schaltet die Felder um; keine Zeitzonenauswahl, Hinweis auf Europe/Berlin; Team nur aus eigenen"
    " Mitgliedschaften (auch geerbt), ohne Team ein Weg zu den Teams; nach dem Anlegen schließt der Dialog, die"
    " Liste lädt neu, eine Statusmeldung bestätigt; unter 768 px Bottom Sheet.",
    "Annahmen der Planung (PR bestätigt oder korrigiert): Titel Pflicht, höchstens 100 Zeichen; Ort optional,"
    " höchstens 100; Beschreibung optional, höchstens 2000; Beginn in der Vergangenheit erlaubt. Eigene"
    " Entscheidungen dieses Wireframes (PO prüft): Beginn und Ende haben je Datum und Uhrzeit (Termine über"
    " Mitternacht, etwa eine Nachtwanderung); Team bei nur einem Team vorgewählt; Enddatum übernimmt das"
    " Beginndatum.",
    MISSING,
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


def notes_text(screen, bp):
    first = s9.frame_line(bp, screen["caption"].startswith("Dialog"), "termine")
    return "\n".join("· " + n for n in [first] + screen["notes"])


def notes_height(screen, bp):
    return measure_text(notes_text(screen, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


def draw_breakpoint(wf, bp, x, y):
    states_height = len(wrap(STATES_TEXT, bp["width"] - 2 * FRAME_PADDING, NOTE_SIZE)) * NOTE_LINE \
        + 2 * NOTE_PADDING
    heights = [screen_height(s, bp) for s in SCREENS]
    rows = [max(h, notes_height(sc, bp)) for sc, h in zip(SCREENS, heights)]
    frame_height = FRAME_PADDING + sum(caption_height(sc, bp) + r + ROW_GAP for sc, r in zip(SCREENS, rows)) \
        + states_height + FRAME_PADDING
    frame = wf.frame("%s %d px" % (bp["name"], bp["width"]), x, y, bp["width"], frame_height)
    pen = Pen(wf, frame)
    row_y = y + FRAME_PADDING
    for screen, height in zip(SCREENS, heights):
        wf.text(x + FRAME_PADDING, row_y, screen["caption"], 16, 20, CHROME_TEXT,
                width=bp["width"] - 2 * FRAME_PADDING, frame=frame)
        top = row_y + caption_height(screen, bp)
        wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
        screen["draw"](pen, x, top, bp)
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, notes_text(screen, bp), NOTE_SIZE, NOTE_LINE,
                ANNOTATION_TEXT, width=ANNOTATION_WIDTH)
        row_y = top + max(height, notes_height(screen, bp)) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, states_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, STATES_TEXT, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S14-termin-anlegen", "chronos-v3/designs/wireframes/generator/S14-termin-anlegen.py")
    wf.text(0, 0, "S14 Termin anlegen: Wireframe zu Ticket 14 (Task 130)", 28, 36, CHROME_TEXT)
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

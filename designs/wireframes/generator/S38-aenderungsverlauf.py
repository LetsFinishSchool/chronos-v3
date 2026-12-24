"""Wireframe zu Story 38 „Änderungsverlauf einsehen“ (Task 410): Verlauf je Termin und je Team.

Dieses Skript ist die Quelle von S38-aenderungsverlauf.excalidraw und S38-aenderungsverlauf.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Seitenlayout, Rücklink, Fehlerblock, leere Karte und Rahmenraster kommen von S239-terminliste.py und S9, das Menü
„Weitere Aktionen“ von S15, die Teamliste mit Aktionen von S12 (und S10), die Weiterleitung ohne Anmeldung von S30,
Button und Alert aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S38-aenderungsverlauf.py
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
s15 = load("S15-termin-aendern-absagen.py")
s12 = load("S12-team-loeschen.py")
s30 = load("S30-profil.py")
tl = sd.tl
s9 = sd.s9
s105 = sd.s105
s10 = s12.s10

T = s105.T
Pen = s105.Pen
ICON_MD = s105.ICON_MD
CONTROL = s105.CONTROL

SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

TITLE = "Verlauf"
SENTENCE_STYLE = "body-m-regular"
TIME_STYLE = "body-s-regular"
NAME_STYLE = "body-s-regular"
TIME_COLUMN_SAMPLE = "12. Dez., 18:40 Uhr"
SKELETON_ROWS = 5
SKELETON_SENTENCE_SHARES = (0.7, 0.55, 0.62, 0.48, 0.66)
SKELETON_TIME_SHARE = 0.22
LOADING = "Lädt …"
COLUMN = "{size.content-max}"

BTN_MORE = dict(SECONDARY, key="history-more", sample="Mehr laden")
BTN_MORE_RETRY = dict(tl.BTN_RETRY, key="history-more-retry")
BTN_RETRY_TERMIN = dict(tl.BTN_RETRY, key="appointment-history-retry")
BTN_RETRY_TEAM = dict(tl.BTN_RETRY, key="team-history-retry")
# Symbol „history“ fehlt im Satz (Vorschlag in „Neue Komponenten“); ersatzweise clock wie in S19 für „Offen“.
BTN_HISTORY = dict(SECONDARY, key="team.history", sample="Verlauf", icon="clock", icon_only=True)
MENU_HISTORY = dict(icon="clock", label="Verlauf", hint="Wer was wann geändert hat.", live=True)

TERMIN = "Leiterrunde Dezember"
TERMIN_TEAM = "Leitungsteam"
TEAM = "Jugendkreis"

# --- Beispieldaten (erfunden; „heute“ ist Montag, der 14. Dezember 2026, 14:30 Uhr) ---------------------------

TERMIN_ENTRIES = [
    dict(text="Emma Brandt hat zugesagt", time="vor 5 Minuten"),
    dict(text="Jonas Keller hat den Termin geändert", time="vor 2 Stunden"),
    dict(text="Lena Vogt hat abgesagt", time="vor 3 Stunden"),
    dict(text="Emma Brandt hat den Termin wieder stattfinden lassen", time="12. Dez., 18:52 Uhr"),
    dict(text="Emma Brandt hat den Termin entfallen lassen", time="12. Dez., 18:40 Uhr"),
    dict(text="Mia Sommer hat geantwortet", time="9. Dez., 08:30 Uhr"),
    dict(text="Jonas Keller hat den Termin angelegt", time="8. Dez., 09:15 Uhr"),
]

KINDS_ENTRIES = [
    dict(text="Emma Brandt hat zugesagt", time="gerade eben"),
    dict(text="Eine Regel hat den Termin entfallen lassen", time="vor 40 Minuten"),
    dict(text="Eine unbekannte Person hat den Termin geändert", time="12. Dez., 18:40 Uhr"),
    dict(slot="Durch Assistent im Auftrag von <Name> (Story 85)"),
    dict(text="Jonas Keller hat den Termin angelegt", time="8. Dez., 09:15 Uhr"),
]

BUNDLE_NAMES = ["Zeltlager-Team", "Bezirk Süd", "Küche"]
TEAM_ENTRIES = [
    dict(text="Mia Sommer hat auf „Winterfahrt“ zugesagt", time="vor 12 Minuten"),
    dict(text="Jonas Keller hat den Termin „Winterfahrt“ geändert", time="vor 1 Stunde"),
    dict(text="Jonas Keller hat 3 Teams gelöscht", time="vor 2 Stunden", bundle=BUNDLE_NAMES),
    dict(text="Emma Brandt hat das Team umbenannt", time="12. Dez., 19:03 Uhr"),
    dict(text="Emma Brandt hat den Termin „Anmeldeschluss Winterfahrt“ angelegt", time="10. Dez., 20:15 Uhr"),
    dict(text="Ben Hartmann hat auf „Winterfahrt“ abgesagt", time="9. Dez., 17:45 Uhr"),
    dict(text="Lena Vogt hat auf „Winterfahrt“ geantwortet", time="9. Dez., 08:10 Uhr"),
    dict(text="Jonas Keller hat das Team angelegt", time="8. Dez., 09:10 Uhr"),
]
TEAM_EXPANDED = [dict(e, expanded=True) if e.get("bundle") else e for e in TEAM_ENTRIES]
TEAM_RESTORED = [dict(text="Emma Brandt hat das Team wiederhergestellt", time="vor 3 Minuten"),
                 dict(text="Jonas Keller hat das Team gelöscht", time="13. Dez., 12:20 Uhr")] + TEAM_ENTRIES[3:]
TEAM_SHORT = TEAM_ENTRIES[:2] + TEAM_ENTRIES[3:5]


# --- Zeilen ---------------------------------------------------------------------

def time_column():
    return Pen().text(0, 0, TIME_COLUMN_SAMPLE, TIME_STYLE, "text.secondary")[0]


def draw_slot_row(pen, x, y, width, label):
    """Platz für die Zeile „durch Assistent im Auftrag von …“: gestrichelte Pille, in der Oberfläche leer; der Text
    bricht um, die Pille wächst mit."""
    gap = T.px("space.2")
    inner = width - 2 * T.px("space.4")
    text_w = inner - 2 * T.px("space.3")
    text_h = Pen().text(0, 0, label, "body-s-regular", "text.muted", width=text_w)[1]
    h = max(CONTROL, text_h + 2 * gap)
    pen.rect(x + T.px("space.4"), y + gap, inner, h, stroke=T.color("border.default"), radius=min(h / 2, CONTROL / 2),
             dashed=True)
    pen.text(x + T.px("space.4") + T.px("space.3"), y + gap + (h - text_h) / 2, label, "body-s-regular",
             "text.muted", width=text_w)
    return h + 2 * gap


def draw_entry(pen, x, y, width, entry, bp, separator=False):
    """Eine Verlaufszeile: Satz mit Akteur, Aktion und Objekt, Zeitpunkt rechts (Mobil darunter), bei einem
    Bündel rechts ein Winkel und ausgeklappt die Namen darunter. Gibt die Höhe zurück."""
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    if entry.get("slot"):
        return draw_slot_row(pen, x, y, width, entry["slot"])
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.2")
    mobile = s9.is_mobile(bp)
    bundle = entry.get("bundle")
    toggle_w = (ICON_MD + gap) if bundle else 0
    time_w = 0 if mobile else time_column() + gap
    text_x = x + pad
    text_w = width - 2 * pad - time_w - toggle_w
    sentence_h = Pen().text(0, 0, entry["text"], SENTENCE_STYLE, "text.primary", width=text_w)[1]
    time_h = Pen().text(0, 0, entry["time"], TIME_STYLE, "text.secondary")[1]

    cy = y + pad_y
    pen.text(text_x, cy, entry["text"], SENTENCE_STYLE, "text.primary", width=text_w)
    cy += sentence_h
    if mobile:
        pen.text(text_x, cy, entry["time"], TIME_STYLE, "text.secondary")
        cy += time_h
    else:
        tw = Pen().text(0, 0, entry["time"], TIME_STYLE, "text.secondary")[0]
        line_m = T.type_style(SENTENCE_STYLE)["line"]
        pen.text(x + width - pad - toggle_w - tw, y + pad_y + (line_m - time_h) / 2, entry["time"], TIME_STYLE,
                 "text.secondary")
    if bundle:
        expanded = entry.get("expanded")
        line_m = T.type_style(SENTENCE_STYLE)["line"]
        pen.icon("chevron-down" if expanded else "chevron-right", x + width - pad - ICON_MD,
                 y + pad_y + (line_m - ICON_MD) / 2, ICON_MD, "text.secondary")
        if expanded:
            cy += T.px("space.1")
            for name in entry["bundle"]:
                cy += pen.text(text_x + T.px("space.4"), cy, name, NAME_STYLE, "text.secondary")[1] \
                    + T.px("space.1")
            cy -= T.px("space.1")
    return cy + pad_y - y


def draw_list(pen, x, y, width, entries, bp):
    """Verlauf als Liste in einer Karte, Trennlinien zwischen den Zeilen."""
    heights = [draw_entry(Pen(), x, 0, width, e, bp) for e in entries]
    pen.rect(x, y, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    top = y
    for n, (e, h) in enumerate(zip(entries, heights)):
        draw_entry(pen, x, top, width, e, bp, separator=n > 0)
        top += h
    return sum(heights)


def draw_skeleton(pen, x, y, width, bp):
    """Fünf Zeilen aus zwei Balken in {bg.muted} in der Karte, darunter „Lädt …“ (role=status)."""
    muted = T.color("bg.muted")
    pad, pad_y = T.px("space.4"), T.px("space.3")
    row_h = pad_y * 2 + T.type_style(SENTENCE_STYLE)["line"] + T.type_style(TIME_STYLE)["line"]
    pen.rect(x, y, width, row_h * SKELETON_ROWS, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    inner = width - 2 * pad
    for n in range(SKELETON_ROWS):
        top = y + n * row_h
        if n:
            pen.line(x, top, x + width, top, T.color("border.default"))
        pen.rect(x + pad, top + pad_y + 2, inner * SKELETON_SENTENCE_SHARES[n], T.px("space.4"), fill=muted,
                 stroke=muted, radius=T.px("radius.md"))
        pen.rect(x + pad, top + pad_y + T.type_style(SENTENCE_STYLE)["line"] + 2, inner * SKELETON_TIME_SHARE,
                 T.px("space.3"), fill=muted, stroke=muted, radius=T.px("radius.md"))
    status_y = y + row_h * SKELETON_ROWS + T.px("space.2")
    return row_h * SKELETON_ROWS + T.px("space.2") + pen.text(x, status_y, LOADING, "body-s-regular",
                                                              "text.muted")[1]


# --- Seiten ---------------------------------------------------------------------

def back_part(label):
    return lambda pen, x, y: tl.draw_link(pen, x, y, label, "chevron-left", icon_first=True)[1]


def head_part(context):
    """h1 „Verlauf“, darunter die Angabe, zu welchem Termin oder Team er gehört."""
    def draw(pen, x, y, width=None):
        h = pen.text(x, y, TITLE, "heading-h1", "text.primary")[1] + T.px("space.1")
        return h + pen.text(x, y + h, context, "body-m-regular", "text.secondary")[1]
    return draw


def list_part(entries, width, bp):
    return lambda pen, x, y: draw_list(pen, x, y, width, entries, bp)


def more_part(state, width):
    def draw(pen, x, y):
        return s9.button(pen, BTN_MORE, state, x, y)[1]
    return draw


def page(back, context, entries, more=None, more_error=False, empty=None, loading=False, error=None, retry=None):
    def factory(width, bp):
        parts = [back_part(back), head_part(context)]
        if error:
            parts.append(tl.error_block(width, error, retry))
        elif loading:
            parts.append(lambda pen, x, y: draw_skeleton(pen, x, y, width, bp))
        elif empty:
            parts.append(lambda pen, x, y: tl.draw_empty(pen, x, y, width, empty))
        else:
            parts.append(list_part(entries, width, bp))
            if more_error:
                parts.append(tl.error_block(width, "Weitere Einträge konnten nicht geladen werden.", BTN_MORE_RETRY))
            elif more:
                parts.append(more_part(more, width))
        return parts
    return factory


def not_found(back, title, text):
    def factory(width, bp):
        def message(pen, x, y):
            h = pen.text(x, y, title, "heading-h1", "text.primary", width=width)[1] + T.px("space.3")
            return h + pen.text(x, y + h, text, "body-m-regular", "text.secondary", width=width)[1]
        return [back_part(back), message]
    return factory


def screen(factory, active="termine"):
    return s9.framed_screen(factory, active)


def termin_page(**kw):
    return screen(page(TERMIN, "%s · %s" % (TERMIN, TERMIN_TEAM), **kw), "termine")


def team_page(**kw):
    return screen(page("Teams", TEAM, **kw), "teams")


def team_list_page():
    s10.ACTIONS = [s10.BTN_RENAME, s10.BTN_CHILD, s12.BTN_DELETE, BTN_HISTORY]
    return s10.centered_screen(s12.page_tree)


def layout_line(scr, bp):
    if scr.get("out"):
        return s30.layout_line(scr, bp)
    return s9.frame_line(bp, False, scr.get("active", "termine"), scr.get("column", COLUMN))


tl.layout_line = layout_line


# --- Anmerkungen ----------------------------------------------------------------

TIME_NOTE = (
    "Zeitpunkt in {typography.style.body-s-regular}, {text.secondary}, als time-Element mit datetime (UTC) und in der"
    " Zone der Person (K-007, Story 16, Intl.DateTimeFormat, Sprache der Oberfläche). Relativ, solange der Eintrag"
    " nah ist: unter einer Minute „gerade eben“, unter einer Stunde „vor 5 Minuten“, unter 24 Stunden „vor 2"
    " Stunden“; danach Datum und Uhrzeit „12. Dez., 18:40 Uhr“ (das Jahr nur, wenn es nicht das laufende ist)."
    " Der relative Text ändert sich nicht von selbst, erst beim Neuladen der Seite."
)

SENTENCE_NOTE = (
    "Zeile (Karte {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trennlinien {border.default}, Innenabstand"
    " {space.4} seitlich, {space.3} oben und unten): ein Satz mit Akteur, Aktion und Objekt in"
    " {typography.style.body-m-regular}, {text.primary}, etwa history-appointment-created „{ $actor } hat den Termin"
    " angelegt“. Neueste zuerst. Aktionen in Worten: angelegt, umbenannt, geändert, entfallen lassen, wieder"
    " stattfinden lassen (Wortwahl Story 391), gelöscht, wiederhergestellt, zugesagt, abgesagt, geantwortet. Ein Fluent-Schlüssel je"
    " Kombination aus Objekt und Aktion, damit Artikel und Endung stimmen (ADR-010). Ab Tablet steht der Zeitpunkt"
    " rechts in einer Spalte, auf Mobil unter dem Satz, damit nichts horizontal scrollt."
)

STATE_NOTE = (
    "Der Verlauf kennt keinen Zustand (K-004): Er zeigt, dass etwas geändert wurde, nicht den alten Wert. Bei"
    " Antworten hält schon der Aktionsname den Wert fest (PO 2026-12-24, Aktionen response.accepted und"
    " response.declined): history-response-accepted „{ $actor } hat zugesagt“, history-response-declined „{ $actor }"
    " hat abgesagt“. Ältere Einträge ohne Wert (Aktion response.set) zeigen history-response-set „{ $actor } hat"
    " geantwortet“; beide Fassungen stehen nebeneinander in der Liste. Rückgängig machen gibt es nicht."
)

TERMIN_NOTES = [
    "Seite mit eigener Adresse /termine/[id]/verlauf, Navigationspunkt Termine bleibt aktiv. Oben der Rücklink"
    " history-back mit dem Titel des Termins und chevron-left ({typography.style.nav}, {text.brand}) zum Termin-Detail,"
    " darunter h1 history-title „Verlauf“ ({typography.style.heading-h1}, {text.primary}) und eine Zeile mit Termin und"
    " Team ({typography.style.body-m-regular}, {text.secondary}). Abstand der Teile {space.6}.",
    SENTENCE_NOTE, STATE_NOTE, TIME_NOTE,
    "Der Termin-Verlauf zeigt den Termin und seine Antworten: angelegt, geändert, entfallen lassen, wieder stattfinden"
    " lassen, gelöscht, wiederhergestellt, zugesagt, abgesagt, geantwortet (ältere Einträge). Der Name des Termins steht nicht in jedem Satz, er steht in"
    " der Kopfzeile. Wer ihn sieht: Mitglieder des Teams, auch über ein Unter-Team (M-002).",
]

SCREENS_TERMIN = [
    dict(caption="Termin-Detail · Zugang zum Verlauf: Menü „Weitere Aktionen“ geöffnet", page=True, active="termine",
         column=sd.COLUMN, draw=sd.detail_screen(s15.detail_factory(
             s15.DETAIL_MEETING, menu=[MENU_HISTORY] + s15.PLANNED_MENU_ITEMS)), notes=[
        "Vorschlag Ort und Zugang (der Product Owner prüft ihn): eigene Unterseite statt Karte im Detail. Der Verlauf"
        " wächst ohne Grenze und lädt nachträglich in Seiten; eine Karte würde das Detail verlängern und die"
        " zwei Spalten auf Desktop (Antwortübersicht rechts, S19) verdrängen. Eine Unterseite hat eine Adresse zum"
        " Weitergeben und lässt das Detail unverändert.",
        "Zugang: Menüpunkt history-menu „Verlauf“ mit clock im Menü „Weitere Aktionen“ aus S15, an erster Stelle"
        " (harmlos vor Absagen und Löschen; hier liegt der Fokus beim Öffnen) und mit Erklärung „Wer was wann"
        " geändert hat.“ Er ist ein Link zu /termine/[id]/verlauf (aria: Menüpunkt mit Rolle menuitem, kein Button).",
        "Ohne Zahl der Einträge: Sie bräuchte eine eigene Abfrage bei jedem Öffnen des Details und sagt wenig; ein Link"
        " ohne Zahl lässt das Detail schnell laden. Auch kein eigener Button in der Kopfzeile: Dort sind die Plätze"
        " für Bearbeiten und das Menü belegt, auf Mobil ist kein Platz.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Normal", page=True, draw=termin_page(entries=TERMIN_ENTRIES),
         notes=TERMIN_NOTES),
    dict(caption="Termin-Verlauf · Zustand Normal (Akteur-Arten und Platz für den Assistenten)", page=True,
         draw=termin_page(entries=KINDS_ENTRIES), notes=[
        "Akteur-Art Regel: „Eine Regel hat …“ history-actor-rule. Unbekannter Name, etwa ein Mitglied ohne Namen oder"
        " eine nicht mehr auffindbare Person: „Eine unbekannte Person hat …“ history-actor-unknown. Beides ist"
        " Text im Satz und kein eigener Schriftstil; es gibt keinen leeren Namen.",
        "Variante, nicht umgesetzt: eine Zeile „durch Assistent im Auftrag von <Name>“ als gestrichelter Platz"
        " ({border.default}, Text {text.muted}) zwischen den übrigen Zeilen. In der Oberfläche leer, bis F-015"
        " (Story 85) die Akteur-Art liefert; das Layout ändert sich dann nicht.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Normal (Mehr laden)", page=True,
         draw=termin_page(entries=TERMIN_ENTRIES, more="normal"), notes=[
        "Lange Listen: Der Server liefert eine Seite (Cursor); darunter der Button sekundär history-more „Mehr laden“"
        " (S105), links bündig. Ein Klick hängt die nächste Seite unten an; die Liste springt nicht, der Fokus"
        " bleibt auf dem Button, bis er verschwindet (kein weiterer Cursor), dann auf dem ersten neuen Eintrag. Kein"
        " endloses Scrollen und keine Seitenzahlen.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Normal (Mehr laden läuft)", page=True,
         draw=termin_page(entries=TERMIN_ENTRIES, more="laden"), notes=[
        "Der Button zeigt den Zustand laden aus S105 „Lädt …“ (deaktiviert, aria-busy). Die Liste bleibt stehen.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Fehler (Mehr laden fehlgeschlagen)", page=True,
         draw=termin_page(entries=TERMIN_ENTRIES, more_error=True), notes=[
        "Fehler nur beim Nachladen: Alert Fehler history-more-error „Weitere Einträge konnten nicht geladen werden.“"
        " ohne Schließen (S105, role=alert) und Button sekundär history-more-retry „Erneut versuchen“ mit"
        " refresh-cw. Die bereits geladenen Einträge bleiben sichtbar.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Leer", page=True,
         draw=termin_page(entries=[], empty="Für diesen Termin gibt es noch keinen Verlauf. Änderungen erscheinen"
                                            " hier, sobald es welche gibt."), notes=[
        "Leer, etwa bei einem Termin nach einer Datenübernahme ohne Verlauf: Karte history-empty ({text.muted},"
        " {typography.style.body-m-regular}) ohne Button und ohne Schuldzuweisung („noch keinen“, nicht „niemand hat“)."
        " Wer neu angelegt hat, sieht mindestens „angelegt“; der Fall ist selten.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Laden", page=True, draw=termin_page(entries=[], loading=True), notes=[
        "Laden als Skelett (PO 2026-12-15): Rücklink und Titel stehen sofort; fünf Zeilen aus zwei Balken in"
        " {bg.muted} (Satz, Zeitpunkt), Ecken {radius.md}, darunter history-loading „Lädt …“"
        " ({typography.style.body-s-regular}, {text.muted}, role=status). Kein Spinner.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Fehler (Laden fehlgeschlagen)", page=True,
         draw=termin_page(entries=[], error="Der Verlauf konnte nicht geladen werden.", retry=BTN_RETRY_TERMIN), notes=[
        "Alert Fehler appointment-history-error „Der Verlauf konnte nicht geladen werden.“ ohne Schließen"
        " (role=alert) und Button sekundär appointment-history-retry „Erneut versuchen“ mit refresh-cw. Netz- oder"
        " Serverfehler; ein unbekannter oder verborgener Termin ist der nächste Zustand.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Ohne Berechtigung (nicht gefunden)", page=True,
         draw=screen(not_found("Termine", "Termin nicht gefunden",
                               "Prüfe den Link oder wähle einen Termin aus der Liste."), "termine"), notes=[
        "Nicht gefunden wie im Termin-Detail (S239): Der Server antwortet für einen unbekannten Termin, einen Termin"
        " ohne Mitgliedschaft und den Termin eines gelöschten Teams gleich (not_found); die Seite zeigt dieselbe"
        " Meldung und nennt nicht, ob der Termin existiert. Der Rücklink führt zur Terminliste.",
    ]),
    dict(caption="Termin-Verlauf · Zustand Ohne Anmeldung (Weiterleitung)", page=True, out=True,
         draw=s30.signed_out, notes=[
        "Ohne Sitzung zeigt die Seite den App-Rahmen abgemeldet mit auth-redirecting „Weiterleitung zur Anmeldung"
        " …“ (wie S30) und leitet zur Anmeldung weiter; danach kehrt die Person zu /termine/[id]/verlauf zurück."
        " Dasselbe gilt für /teams/[id]/verlauf.",
    ]),
]

TEAM_NOTES = [
    "Seite mit eigener Adresse /teams/[id]/verlauf, Navigationspunkt Teams bleibt aktiv. Oben der Rücklink history-back"
    " „Teams“ mit chevron-left ({typography.style.nav}, {text.brand}), darunter h1 history-title „Verlauf“ und der Name"
    " des Teams ({typography.style.body-m-regular}, {text.secondary}). Aufbau, Zeile und Zeitpunkt wie im"
    " Termin-Verlauf.",
    "Der Team-Verlauf enthält auch die Einträge der Termine des Teams (auch gelöschter) und deren Antworten: Der"
    " Satz nennt dann den Titel des Termins („hat den Termin „Winterfahrt“ geändert“, „hat auf „Winterfahrt“"
    " zugesagt“, „… abgesagt“, bei älteren Einträgen „… geantwortet“),"
    " bei Aktionen am Team „das Team“. Unter-Teams haben einen eigenen Verlauf.",
    STATE_NOTE,
]

SCREENS_TEAM = [
    dict(caption="Teamliste · Zugang zum Team-Verlauf: Aktion „Verlauf“ in der Zeile", page=True, active="teams",
         draw=lambda pen, x, y, bp: team_list_page()(pen, x, y, bp), notes=[
        "Vorschlag Zugang (der Product Owner prüft ihn): Es gibt keine Team-Detailseite, die Aktionen stehen in der"
        " Zeile der Teamliste (S10, S12). Dort kommt als vierte Aktion der Icon-Button sekundär team.history"
        " „Verlauf“ (aria-label) mit clock hinzu, ein Link zu /teams/[id]/verlauf, rechts von „Löschen“."
        " Auf Mobil stehen die vier Buttons wie bisher unter dem Namen, es entsteht kein Umbruch.",
        "Warum nicht in ein Menü „…“: In der Teamliste gibt es bisher keins; ein Menü für eine Aktion verlängert den"
        " Weg um einen Klick. Reicht der Platz einmal nicht mehr, folgt ein Menü wie im Termin-Detail.",
        "Teams ohne Mitgliedschaft (Badge „Nicht Mitglied“) haben die Aktion nicht: Den Verlauf sehen Mitglieder des"
        " Teams, auch über ein Unter-Team (M-002).",
    ]),
    dict(caption="Team-Verlauf · Zustand Normal", page=True, draw=team_page(entries=TEAM_ENTRIES),
         notes=TEAM_NOTES + [TIME_NOTE, SENTENCE_NOTE]),
    dict(caption="Team-Verlauf · Zustand Normal (gelöscht und wiederhergestellt)", page=True,
         draw=team_page(entries=TEAM_RESTORED), notes=[
        "Aktionen am Team in Worten: history-team-created „hat das Team angelegt“, history-team-renamed „hat das Team"
        " umbenannt“, history-team-deleted „hat das Team gelöscht“, history-team-restored „hat das Team"
        " wiederhergestellt“. Ein gelöschtes Team ist nach der Wiederherstellung wieder auffindbar (Wireframe"
        " „Gelöscht“, Ticket 409); bis dahin zeigt die Seite Nicht gefunden.",
    ]),
    dict(caption="Team-Verlauf · Zustand Normal (Bündel zusammengefasst)", page=True,
         draw=team_page(entries=TEAM_ENTRIES), notes=[
        "Vorschlag Bündel: Einträge mit gleicher bundle_id und gleichem Akteur werden zu einer Zeile, etwa wenn ein"
        " Team mit seinen Unter-Teams in einer Löschung gelöscht wird: „Jonas Keller hat 3 Teams gelöscht“"
        " (history-team-deleted-many, Fluent-Plural). Die Zeile ist ein Button mit aria-expanded und"
        " chevron-right ({text.secondary}) rechts; der Zeitpunkt rückt links daneben.",
    ]),
    dict(caption="Team-Verlauf · Zustand Normal (Bündel ausgeklappt)", page=True,
         draw=team_page(entries=TEAM_EXPANDED), notes=[
        "Ausgeklappt (chevron-down): Unter dem Satz stehen die Namen der Teams, eingerückt um {space.4},"
        " {typography.style.body-s-regular}, {text.secondary}, Abstand {space.1}; bei Bündeln aus Terminen die"
        " Titel. Das Ein- und Ausklappen merkt sich die Seite nicht über das Neuladen hinaus. Ein Bündel mit nur einem"
        " Eintrag ist keine Bündelzeile.",
    ]),
    dict(caption="Team-Verlauf · Zustand Normal (Mehr laden)", page=True,
         draw=team_page(entries=TEAM_SHORT, more="normal"), notes=[
        "Mehr laden, Laden und Fehler beim Nachladen wie im Termin-Verlauf (history-more, Zustände laden und"
        " Fehler mit history-more-retry).",
    ]),
    dict(caption="Team-Verlauf · Zustand Leer", page=True,
         draw=team_page(entries=[], empty="Für dieses Team gibt es noch keinen Verlauf. Änderungen erscheinen hier,"
                                          " sobald es welche gibt."), notes=[
        "Leer wie im Termin-Verlauf, zum Beispiel nach einer Datenübernahme ohne Verlauf; history-empty ohne Button"
        " und ohne Schuldzuweisung.",
    ]),
    dict(caption="Team-Verlauf · Zustand Laden", page=True, draw=team_page(entries=[], loading=True), notes=[
        "Skelett wie im Termin-Verlauf, mit history-loading „Lädt …“ (role=status).",
    ]),
    dict(caption="Team-Verlauf · Zustand Fehler (Laden fehlgeschlagen)", page=True,
         draw=team_page(entries=[], error="Der Verlauf konnte nicht geladen werden.", retry=BTN_RETRY_TEAM), notes=[
        "Alert Fehler team-history-error „Der Verlauf konnte nicht geladen werden.“ (role=alert) und Button sekundär"
        " team-history-retry „Erneut versuchen“ mit refresh-cw.",
    ]),
    dict(caption="Team-Verlauf · Zustand Ohne Berechtigung (nicht gefunden)", page=True,
         draw=screen(not_found("Teams", "Team nicht gefunden", "Prüfe den Link oder wähle ein Team aus der Liste."),
                     "teams"), active="teams", notes=[
        "Nicht gefunden: Der Server antwortet für ein unbekanntes, ein gelöschtes und ein Team ohne Mitgliedschaft"
        " gleich (not_found). Die Seite zeigt dieselbe Meldung ohne Hinweis auf die Existenz; der Rücklink führt"
        " zur Teamliste.",
    ]),
]

SCREENS = SCREENS_TERMIN + SCREENS_TEAM

NOT_APPLICABLE = [
    "Verlauf, Ohne Berechtigung: gezeichnet als Nicht gefunden (Termin und Team) und als abgemeldete Sitzung mit"
    " Weiterleitung. Es gibt keine Rollen (M-002), jedes Mitglied darf den Verlauf sehen.",
]

REUSE = "\n".join([
    "Aus S105, S9, S12, S15, S30 und der Terminliste wiederverwendet: App-Rahmen, Rücklink, Button sekundär, Alert"
    " Fehler, leere Karte, Fehlerblock, Menü „Weitere Aktionen“, Teamliste mit Aktionen, Weiterleitung. Im"
    " Story-Wireframe gezeichnet, Vorschläge für Komponenten (Neue Komponenten):",
    "· Verlaufsliste: Karte mit Zeilen aus Satz und Zeitpunkt, Trennlinien; dazu die ausklappbare Bündelzeile und"
    " das Skelett. Sie kommt nur in dieser Story vor; braucht eine zweite Story dasselbe Muster, wird sie nach"
    " S105 gehoben.",
    "· Mehr-laden-Block: Button sekundär, darunter bei Fehler Alert und „Erneut versuchen“. Er ist aus Bausteinen"
    " zusammengesetzt, keine neue Komponente.",
    "· Fehlende Symbole (nichts erfunden): history für „Verlauf“; ersatzweise steht clock wie in S19."
    " Vorschlag: history aus Lucide in den Symbolsatz übernehmen, sobald die Umsetzung (Ticket 417) startet.",
    "· Fehlende Tokens: keine. Spaltenbreite {size.content-max}, alle Abstände und Farben sind vorhanden.",
])

CANVAS_NOTES = [
    "Story 38 „Änderungsverlauf einsehen“ (Ticket 38), Task 410. Zu sehen: der Verlauf je Termin und je Team mit"
    " Zugang (Menü im Termin-Detail, Aktion in der Teamliste), Normal (Akteur-Arten, Mehr laden, Bündel), Leer,"
    " Laden, Fehler, Nicht gefunden und Ohne Anmeldung. Nicht Teil: Umsetzung der Oberfläche (Ticket 417), die"
    " Operation (Ticket 414), die Seite „Gelöscht“ (Wireframe Ticket 409), Rückgängig machen beliebiger Änderungen.",
    "Entscheidungen des Product Owners vom 2026-12-23: Der Verlauf zeigt auch die Antworten. Er kennt keinen Zustand"
    " (K-004): Er zeigt, dass etwas geändert wurde, nicht den alten Wert. Änderung des Product Owners vom 2026-12-24:"
    " Bei Antworten steht „hat zugesagt“ oder „hat abgesagt“, ältere Einträge ohne Wert „hat geantwortet“. Ort und Zugang sind Vorschläge des Wireframes; der Product Owner prüft sie"
    " im Pull Request.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026, 14:30 Uhr. Wortwahl für Termine nach Story 391"
    " („entfällt“).",
    REUSE,
]


def main():
    tl.write_wireframe("S38-aenderungsverlauf", "S38 Änderungsverlauf: Wireframe zu Ticket 38 (Task 410)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

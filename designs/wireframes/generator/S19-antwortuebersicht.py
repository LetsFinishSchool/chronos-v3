"""Wireframe zu Story 19 „Antwortübersicht je Termin“ (Task 132).

Dieses Skript ist die Quelle von S19-antwortuebersicht.excalidraw und S19-antwortuebersicht.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Der Bereich „Antwortübersicht“ ersetzt den gestrichelten Platz aus S239-termin-detail.py (Task 270). Seite, Kopf,
Angabenkarte und die übrigen Plätze kommen von dort, Rahmenlayout und Fehlerblock aus S239-terminliste.py, Alert und
Button aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S19-antwortuebersicht.py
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
ICON_MD = s105.ICON_MD
CONTROL = s105.CONTROL

TITLE = "Antworten"
TITLE_STYLE = "heading-h3"
GROUP_STYLE = "body-m-semibold"
NAME_STYLE = "body-m-regular"
NAME_COLUMN_MIN = 180  # Maß ohne Token: Mindestbreite einer Namensspalte
NAME_COLUMNS_MAX = 3
LIST_LIMIT = 500
SKELETON_GROUPS = 3
SKELETON_LABEL_SHARES = (0.45, 0.35, 0.4)
NOBODY = "Niemand"
LOADING = "Lädt …"
ZEITWEISE_SLOT = "Zeitweise (Story 55)"

BTN_RETRY = dict(tl.BTN_RETRY, key="answers-retry")

# Reihenfolge wie im Entwurf: zugesagt, zeitweise (später), abgesagt, offen. Symbole nur aus dem vorhandenen Satz:
# für „Offen“ nennt der Entwurf hourglass, das fehlt; ersatzweise clock (siehe Anmerkung).
GROUPS = [
    dict(key="zugesagt", label="Zugesagt", icon="circle-check", color="text.success"),
    dict(key="zeitweise", label=ZEITWEISE_SLOT, icon=None, color="text.muted"),
    dict(key="abgesagt", label="Abgesagt", icon="circle-x", color="text.danger"),
    dict(key="offen", label="Offen", icon="clock", color="text.muted"),
]

NAMES_ZUGESAGT = ["Emma Brandt", "Jonas Keller", "Lena Vogt", "Mia Sommer"]
NAMES_ABGESAGT = ["Paul Neumann"]
NAMES_OFFEN = ["Ben Hartmann", "Finn Roth"]
MORE_COUNT = 612
NAMES_LONG = ["Anna Albrecht", "Ben Arnold", "Clara Bauer", "David Beck", "Eva Berger", "Felix Böhm"]


def group_data(zugesagt, abgesagt, offen, offen_more=0):
    """Zahl und Namen je Gruppe; offen_more: Namen, die über das Limit hinaus nur als „und weitere“ erscheinen."""
    return {"zugesagt": (len(zugesagt), zugesagt, 0), "abgesagt": (len(abgesagt), abgesagt, 0),
            "offen": (LIST_LIMIT + offen_more if offen_more else len(offen), offen, offen_more)}


DATA_NORMAL = group_data(NAMES_ZUGESAGT, NAMES_ABGESAGT, NAMES_OFFEN)
DATA_LONG = group_data(NAMES_ZUGESAGT, NAMES_ABGESAGT, NAMES_LONG, MORE_COUNT)
DATA_NOBODY_ANSWERED = group_data([], [], ["Emma Brandt", "Jonas Keller", "Lena Vogt", "Mia Sommer"])
DATA_ONE_PERSON = group_data(["Du"], [], [])


# --- Bereich ------------------------------------------------------------------

def name_columns(inner):
    return max(1, min(NAME_COLUMNS_MAX, int(inner // NAME_COLUMN_MIN)))


def draw_names(pen, x, y, width, names, more):
    """Namen alphabetisch, spaltenweise; leere Gruppe „Niemand“, bei Überlänge zuletzt „und N weitere“."""
    line_gap = T.px("space.2")
    line = T.type_style(NAME_STYLE)["line"]
    if not names:
        return pen.text(x, y, NOBODY, NAME_STYLE, "text.muted", width=width)[1]
    columns = name_columns(width)
    rows = -(-len(names) // columns)
    col_w = width / columns
    for n, name in enumerate(names):
        col, row = divmod(n, rows)
        pen.text(x + col * col_w, y + row * (line + line_gap), name, NAME_STYLE, "text.primary", width=col_w)
    h = rows * line + (rows - 1) * line_gap
    if more:
        h += line_gap
        h += pen.text(x, y + h, "und %d weitere" % more, NAME_STYLE, "text.muted", width=width)[1]
    return h


def draw_group(pen, x, y, width, group, data, expanded):
    """Kopfzeile als Button (aria-expanded): Symbol, Name, Zahl, Winkel; darunter die Namen, wenn aufgeklappt."""
    gap = T.px("space.3")
    count, names, more = data
    line = T.type_style(GROUP_STYLE)["line"]
    cy = y + (CONTROL - line) / 2
    pen.icon(group["icon"], x, y + (CONTROL - ICON_MD) / 2, ICON_MD, group["color"])
    label_x = x + ICON_MD + gap
    lw = pen.text(label_x, cy, group["label"], GROUP_STYLE, "text.primary")[0]
    pen.text(label_x + lw + T.px("space.2"), cy, "(%d)" % count, GROUP_STYLE, "text.secondary")
    pen.icon("chevron-down" if expanded else "chevron-right", x + width - ICON_MD, y + (CONTROL - ICON_MD) / 2,
             ICON_MD, "text.secondary")
    h = CONTROL
    if expanded:
        h += T.px("space.1")
        h += draw_names(pen, label_x, y + h, width - ICON_MD - gap, names, more)
    return h


def draw_slot_row(pen, x, y, width):
    """Platz für die vierte Gruppe „Zeitweise“: gestrichelt, in der Oberfläche leer."""
    pen.rect(x, y, width, CONTROL, stroke=T.color("border.default"), radius=CONTROL / 2, dashed=True)
    pen.centered(x, y, width, CONTROL, ZEITWEISE_SLOT, "body-s-regular", "text.muted")
    return CONTROL


def draw_card(pen, x, y, width, body, note=None):
    """Karte wie „Wann und wo“ (card-soft): Titel h2, darunter der Inhalt; body(pen, x, y, w) gibt die Höhe zurück."""
    pad, gap = T.px("space.5"), T.px("space.3")
    inner = width - 2 * pad

    def content(pen_, top):
        cy = top + pen_.text(x + pad, top, TITLE, TITLE_STYLE, "text.primary", width=inner)[1] + gap
        cy += body(pen_, x + pad, cy, inner)
        return cy - top

    h = 2 * pad + content(Pen(), 0)
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.2xl"))
    content(pen, y + pad)
    return h


def groups_body(data, expanded):
    def draw(pen, x, y, width):
        cy = y
        for group in GROUPS:
            if cy > y:
                pen.line(x, cy + T.px("space.2"), x + width, cy + T.px("space.2"), T.color("border.default"))
                cy += T.px("space.2") * 2 + 1
            if group["key"] == "zeitweise":
                cy += draw_slot_row(pen, x, cy, width)
            else:
                cy += draw_group(pen, x, cy, width, group, data[group["key"]], group["key"] in expanded)
        return cy - y
    return draw


def skeleton_body(pen, x, y, width):
    """Drei Gruppenzeilen als Flächen in {bg.muted}, darunter „Lädt …“ (role=status)."""
    muted = T.color("bg.muted")
    cy = y
    for share in SKELETON_LABEL_SHARES[:SKELETON_GROUPS]:
        pen.rect(x, cy + (CONTROL - ICON_MD) / 2, ICON_MD, ICON_MD, fill=muted, stroke=muted, radius=T.px("radius.md"))
        pen.rect(x + ICON_MD + T.px("space.3"), cy + (CONTROL - T.px("space.4")) / 2, (width - ICON_MD) * share,
                 T.px("space.4"), fill=muted, stroke=muted, radius=T.px("radius.md"))
        cy += CONTROL + T.px("space.2")
    cy += pen.text(x, cy, LOADING, "body-s-regular", "text.muted")[1]
    return cy - y


def error_body(pen, x, y, width):
    return tl.error_block(width, "Die Antworten konnten nicht geladen werden.", BTN_RETRY)(pen, x, y)


def overview_block(body):
    def draw(pen, x, y, width):
        return draw_card(pen, x, y, width, body)
    return draw


# --- Seiten -------------------------------------------------------------------

def body_with(overview, item=sd.DETAIL_MEETING):
    """Wie sd.body_part, aber mit der Antwortübersicht statt des gestrichelten Platzes."""
    def factory(width, bp):
        def facts_block(pen, x, y, w):
            return sd.draw_facts_card(pen, x, y, w, item)

        def draw(pen, x, y):
            if not sd.is_desktop(bp):
                return sd.draw_column(pen, x, y, width, [facts_block, sd.feedback_slot(sd.SLOT_ANSWER),
                                                         sd.feedback_slot(sd.SLOT_MESSAGES), overview])
            gap = T.px("space.4")
            main_w = sd.main_width(width, bp)
            main = [facts_block, sd.feedback_slot(sd.SLOT_ANSWER), sd.feedback_slot(sd.SLOT_MESSAGES)]
            return max(sd.draw_column(pen, x, y, main_w, main),
                       sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, [overview]))
        return draw
    return factory


def page_with(body, item=sd.DETAIL_MEETING):
    def factory(width, bp):
        return [sd.head_part(width, bp, item), body_with(body, item)(width, bp)]
    return factory


def screen(body, item=sd.DETAIL_MEETING):
    return sd.detail_screen(page_with(overview_block(body), item))


# --- Zustände -----------------------------------------------------------------

ALL = {"zugesagt", "abgesagt", "offen"}

SCREENS = [
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Normal (alle Gruppen aufgeklappt)",
         draw=screen(groups_body(DATA_NORMAL, ALL)), page=True, column=sd.COLUMN, notes=[
        "Bereich answers im Termin-Detail eines Treffens, er ersetzt den gestrichelten Platz „Antwortübersicht (Story"
        " 19)“ aus S239-termin-detail (Task 270). Mobil und Tablet unter Angaben, Deiner Antwort und Nachrichten,"
        " Desktop in der rechten Spalte (2 von 5 Teilen). Die übrigen Plätze bleiben gestrichelt (Stories 18, 73).",
        "Karte wie „Wann und wo“ (card-soft: {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl},"
        " Innenabstand {space.5}) mit h2 answers-title „Antworten“ ({typography.style.heading-h3}, {text.primary}),"
        " Abstand zum Inhalt {space.3}. Der Titel nennt die Funktion, nicht die Story.",
        "Drei Gruppen (Reihenfolge wie im Entwurf): answers-group-yes „Zugesagt“, answers-group-no „Abgesagt“,"
        " answers-group-open „Offen“. Die Kopfzeile jeder Gruppe ist ein Button (Höhe {size.control}, aria-expanded,"
        " aria-controls auf die Liste): Symbol ({size.icon-md}) circle-check in {text.success}, circle-x in"
        " {text.danger}, clock in {text.muted}; Name und Zahl in Klammern ({typography.style.body-m-semibold},"
        " {text.primary} und {text.secondary}), rechts chevron-down (aufgeklappt) bzw. chevron-right (eingeklappt)"
        " in {text.secondary}. Zahl und Name stehen als Text, die Farbe ist nie der einzige Träger.",
        "Zwischen den Gruppen eine Trennlinie {border.default}, Abstand {space.2}. Namen in"
        " {typography.style.body-m-regular}, {text.primary}, alphabetisch (nach Anzeigename), eingerückt unter den"
        " Gruppennamen, Zeilenabstand {space.2}. Ab Tablet in bis zu drei Spalten (Mindestbreite 180 px, Maß ohne"
        " Token), spaltenweise gefüllt, damit die Reihenfolge lesbar bleibt.",
        "Wer sieht den Bereich: alle Mitglieder des Teams, ohne Rollen (PO 2026-12-18; Unter-Team-Mitglieder zählen"
        " mit, M-002). „Offen“ sind Team-Mitglieder ohne Antwort. Die eigene Person steht unter ihrem Namen, wie die"
        " übrigen (Entwurf: „Du“ ist nur Beispiel für Story 18).",
        "Grundzustand der Gruppen: aufgeklappt. Nach einer Antwort der Person (Story 18) wird der Bereich neu"
        " geladen; Aktualisierungen laufen ohne eigene Meldung.",
        "Vierte Gruppe „Zeitweise“ (Story 55): gestrichelte Pille wie die übrigen Plätze ({border.default},"
        " Text {text.muted}) zwischen Zugesagt und Abgesagt, in der Oberfläche leer. Kommt die Story, tritt dort eine"
        " Gruppe mit Symbol und Namen ein, das Layout ändert sich nicht.",
    ]),
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Normal (Gruppe eingeklappt, lange Liste)",
         draw=screen(groups_body(DATA_LONG, {"zugesagt", "offen"})), page=True, column=sd.COLUMN, notes=[
        "Eingeklappt (Abgesagt): nur die Kopfzeile mit Zahl und chevron-right; die Namen entfallen aus dem DOM. Das"
        " Ein- und Ausklappen merkt sich die Seite nicht über das Neuladen hinaus.",
        "Lange Listen: Es werden höchstens 500 Namen je Gruppe gezeigt, danach eine Zeile answers-more „und 612"
        " weitere“ ({typography.style.body-m-regular}, {text.muted}) mit der Zahl der nicht gezeigten Namen. Die Zahl"
        " in der Kopfzeile ist immer die Gesamtzahl. Hier sind aus Platzgründen nur sechs Namen gezeichnet.",
    ]),
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Leer (noch niemand geantwortet)",
         draw=screen(groups_body(DATA_NOBODY_ANSWERED, ALL)), page=True, column=sd.COLUMN, notes=[
        "Leer, Fall 1: Das Team hat noch nicht geantwortet. Zugesagt und Abgesagt zeigen die Zahl (0) und statt der"
        " Namen answers-nobody „Niemand“ ({typography.style.body-m-regular}, {text.muted}); Offen listet alle"
        " Team-Mitglieder. Die Gruppen bleiben sichtbar, damit sich der Bereich nicht umbaut, wenn Antworten kommen.",
        "Es gibt keinen eigenen Leertext und keinen Button: Antworten ist Sache von Story 18, Erinnern (Z-010) ist"
        " eine eigene Story.",
    ]),
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Leer (Team mit nur einer Person)",
         draw=screen(groups_body(DATA_ONE_PERSON, ALL)), page=True, column=sd.COLUMN, notes=[
        "Leer, Fall 2: Das Team besteht nur aus der angemeldeten Person. Sie hat zugesagt (Zugesagt 1), Abgesagt und"
        " Offen zeigen 0 und „Niemand“. Hätte sie noch nicht geantwortet, stünde sie unter Offen. Gleiche Darstellung"
        " wie Fall 1, keine Sonderbehandlung.",
    ]),
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Laden", draw=screen(skeleton_body), page=True,
         column=sd.COLUMN, notes=[
        "Laden als Skelett wie im Rest des Details (PO 2026-12-15): Der Titel „Antworten“ steht sofort, darunter drei"
        " Zeilen aus Symbolfläche und Balken in {bg.muted}, Ecken {radius.md}, und list-loading „Lädt …“"
        " ({typography.style.body-s-regular}, {text.muted}, role=status). Kein Spinner. Die gestrichelte Pille für"
        " „Zeitweise“ entfällt, solange geladen wird. Der Rest der Seite ist bedienbar.",
    ]),
    dict(caption="Termin-Detail · Antwortübersicht · Zustand Fehler (Laden fehlgeschlagen)", draw=screen(error_body),
         page=True, column=sd.COLUMN, notes=[
        "Fehler nur im Bereich: Alert Fehler answers-error „Die Antworten konnten nicht geladen werden.“ ohne"
        " Schließen (S105, role=alert) und Button sekundär answers-retry „Erneut versuchen“ mit refresh-cw, er lädt"
        " nur die Antworten neu. Angaben, Antwort und Nachrichten bleiben stehen. Gilt für Netz- und Serverfehler;"
        " der Termin selbst fehlt im nächsten Zustand.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung (Termin nicht mehr verfügbar)",
         draw=sd.detail_screen(sd.page_not_found), page=True, column=sd.COLUMN, notes=[
        "Ohne Berechtigung (PO 2026-12-18): Termin nicht mehr verfügbar, etwa weil die Person das Team verlassen hat,"
        " der Termin oder das Team gelöscht ist. Der Server antwortet für die Antworten wie für den Termin mit"
        " not_found; die Seite zeigt die Seite „Termin nicht gefunden“ aus S239-termin-detail, ohne Antwortbereich"
        " und ohne Hinweis, ob der Termin existiert. Kein eigener Bereichszustand: Wer den Termin nicht sieht, sieht"
        " auch die Antworten nicht.",
    ]),
    dict(caption="Termin-Detail · Termin „Nur Zeitpunkt“ (Bereich entfällt)",
         draw=sd.detail_screen(sd.page_detail(sd.DETAIL_DEADLINE)), page=True, column=sd.COLUMN, notes=[
        "Art „Nur Zeitpunkt“ sammelt keine Antworten (F-005): Der Bereich Antwortübersicht entfällt ganz, auch der"
        " gestrichelte Platz. Das Detail ist dasselbe wie in S239-termin-detail.",
    ]),
]

NOT_APPLICABLE = [
    "Antwortübersicht, Leer und Ohne Berechtigung: gezeichnet (Leer in zwei Fällen, Ohne Berechtigung als nicht mehr"
    " verfügbarer Termin). Die Übersicht hat keinen eigenen Zustand „Ohne Berechtigung“: Wer Mitglied des Teams ist,"
    " darf sie sehen (keine Rollen), alle anderen sehen den Termin nicht.",
]

REUSE = "\n".join([
    "Aus S105, S9 und S239: App-Rahmen, Alert Fehler, Button sekundär, Seite, Kopf, Angabenkarte und gestrichelte"
    " Plätze des Termin-Details, Fehlerblock. Im Story-Wireframe gezeichnet, keine Komponenten:",
    "· Karte „Antworten“ mit Gruppenzeilen (Button mit Symbol, Zahl und Winkel; Namensliste): kommt nur in diesem"
    " Termin-Detail vor. Brauchen Veranstaltungen (F-004) dasselbe Muster, wird es dann nach S105 gehoben.",
    "· Skelett des Bereichs.",
    "· Fehlt im Symbolsatz (nichts erfunden, Meldung als Kommentar im Ticket): hourglass für „Offen“ und contrast für"
    " „Zeitweise“ aus dem Entwurf. Ersatzweise steht clock für Offen; „Zeitweise“ ist nur ein gestrichelter Platz"
    " ohne Symbol. Ein Design-System-Task für die beiden Symbole ist möglich, aber nicht nötig, solange clock genügt.",
    "· Keine neuen Tokens: die Mindestbreite der Namensspalte (180 px) ist ein Maß ohne Token wie die Spaltenbreite"
    " des Details.",
])

CANVAS_NOTES = [
    "Story 19 „Antwortübersicht je Termin“ (Ticket 19), Task 132. Zu sehen: der Bereich im Termin-Detail als Normal"
    " (aufgeklappt, eingeklappt mit langer Liste), Leer (zwei Fälle), Laden, Fehler und Ohne Berechtigung, dazu der"
    " Termin „Nur Zeitpunkt“ ohne Bereich. Nicht Teil: Umsetzung der Oberfläche, Antworten (Story 18), Nachrichten"
    " (Story 73), „Zeitweise“ (Story 55, nur Platz), Erinnerungen.",
    "Vorlage: Entwurf Richtung A, Ausblick Termin-Detail (designs/entwurf/richtung-a): Zahlen und Namen je Gruppe,"
    " „Niemand“ bei leerer Gruppe. Festlegungen des Product Owners vom 2026-12-18: alle Mitglieder des Teams sehen"
    " Zahl und Namen (keine Rollen); „offen“ sind Team-Mitglieder ohne Antwort (Unter-Team-Mitglieder zählen mit);"
    " Namen alphabetisch; drei Gruppen mit Zahl und einklappbarer Namensliste; über 500 Namen „und weitere“; Platz"
    " für „Zeitweise“ als vierte Gruppe; Art „Nur Zeitpunkt“: Bereich entfällt.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden.",
    REUSE,
]


def main():
    tl.write_wireframe("S19-antwortuebersicht", "S19 Antwortübersicht: Wireframe zu Ticket 19 (Task 132)", CANVAS_NOTES,
                       SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

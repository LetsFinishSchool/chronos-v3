"""Wireframe zu Story 51 „Als Gast ohne Konto antworten“ (Task 450).

Dieses Skript ist die Quelle von S51-gastseite.excalidraw und S51-gastseite.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Gastseite hat einen eigenen, schlanken Rahmen (Logo, keine Navigation). Termin-Detail, Antwortblock,
Antwortübersicht und Terminzeilen kommen aus S239-termin-detail.py, S18-antwort-setzen.py und
S19-antwortuebersicht.py, Button, Alert, Eingabefeld und Logo aus S105-basiskomponenten.py, Rahmenlayout aus
S239-terminliste.py.

Aufruf: python3 -I designs/wireframes/generator/S51-gastseite.py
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


s18 = load("S18-antwort-setzen.py")
s19 = load("S19-antwortuebersicht.py")
sd = s18.sd
tl = s18.tl
s9 = s18.s9
s105 = s18.s105

T = s105.T
Pen = s105.Pen
CONTROL = s105.CONTROL

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

NARROW = "size.text-max"  # Einstiegsseiten: schmale Spalte, ein Feld und ein Button
MIN_HEIGHT = 440
LOADING = "Lädt …"
NAME_MAX = 64  # wie person.update_profile (wiki/code/profil.md)
GUEST_SUFFIX = "(Gast)"

TEAM_NAME = "Jugendkreis"
EVENT = sd.DETAIL_MEETING
GUEST_NAME = "Anna Berg"

BTN_NAME_NEXT = dict(PRIMARY, key="guest-name-submit", sample="Weiter", icon="arrow-right")
BTN_RETRY = dict(SECONDARY, key="guest-retry", sample="Erneut versuchen", icon="refresh-cw")

NAME_SPEC = dict(hint="Alle, die diesen Termin sehen, können deinen Namen lesen.",
                 error="Bitte gib deinen Namen an.")
NAME_SPEC_TEAM = dict(NAME_SPEC, hint="Alle im Team %s können deinen Namen lesen." % TEAM_NAME)
NAME_SPEC_TOO_LONG = dict(NAME_SPEC, error="Der Name darf höchstens %d Zeichen lang sein." % NAME_MAX)
TOO_LONG_NAME = "Anna Katharina Elisabeth Charlotte von Berg-Hohenstein-Rosenthal zu Nordhausen-Südfeld"


# --- Rahmen der Gastseite -----------------------------------------------------------

def draw_guest_header(pen, x, y, width, side):
    """Kopfzeile nur mit Logo: keine Navigation, kein „Anmelden“, kein Konto-Knopf."""
    _, logo_h = s105.draw_logo()(Pen(), 0, 0)
    s105.draw_logo()(pen, x + side, y + (s105.BAR_HEIGHT - logo_h) / 2)


def guest_screen(parts_factory, max_width=None):
    """Seite im Gast-Rahmen: Kopfzeile mit Logo, Inhalt mittig in der Spalte (NARROW oder max_width in px)."""
    def draw(pen, x, y, bp):
        side = T.px(bp["side"])
        column = min(bp["width"] - 2 * side, max_width or T.px(NARROW))
        parts = parts_factory(column, bp)
        top = s105.BAR_HEIGHT + T.px(s9.FRAME_TOP)
        height = max(MIN_HEIGHT, top + s9.stack(Pen(), 0, 0, parts) + T.px("space.8"))
        pen.rect(x, y, bp["width"], height, fill=T.color("bg.page"), stroke=s105.CHROME_STROKE)
        draw_guest_header(pen, x, y, bp["width"], side)
        s9.stack(pen, x + (bp["width"] - column) / 2, y + top, parts)
        return height
    return draw


def layout_line(screen, bp):
    column = screen.get("column", "{%s}" % NARROW)
    return ("%s: Seite {bg.page} mit Gast-Rahmen (Platzhalter: Kopfzeile mit Logo aus S105, ohne Navigation, ohne"
            " „Anmelden“), Inhalt mittig in höchstens %s; Rand oben {%s}, seitlich {%s}"
            % (bp["range"], column, s9.FRAME_TOP, bp["side"]))


tl.layout_line = layout_line


# --- Bausteine ----------------------------------------------------------------------

def title_style(bp):
    return "heading-h2" if s9.is_mobile(bp) else "heading-h1"


def block(*items):
    """Mehrere Zeichner mit Abstand space.4 zu einem Teil zusammenfassen."""
    def draw(pen, x, y):
        top = y
        for n, item in enumerate(items):
            if n:
                y += T.px("space.4")
            y += item(pen, x, y)
        return y - top
    return draw


def text_part(width, text, style, color):
    return lambda pen, x, y: pen.text(x, y, text, style, color, width=width)[1]


def button_part(variant, state="normal"):
    return lambda pen, x, y: s9.button(pen, variant, state, x, y)[1]


def alert_part(width, variant, text):
    return lambda pen, x, y: s9.draw_alert(pen, x, y, width, variant, text, False)[1]


def draw_name_field(pen, x, y, width, state, value, spec):
    """Textfeld „Dein Name“ mit Hinweis oder Fehlermeldung; leerer Wert zeigt den Platzhalter."""
    gap = T.px("space.1")
    cy = y + pen.text(x, y, "Dein Name", "body-s-semibold", "text.primary")[1] + gap
    s105.draw_control_box(pen, x, cy, width, s105.CONTROL_HEIGHT, state)
    text, color = (value, "text.primary") if value else ("Vor- und Nachname", "text.muted")
    pen.text(x + T.px("space.3"), cy + (s105.CONTROL_HEIGHT - 24) / 2,
             s9.fit_one_line(text, width - 2 * T.px("space.3")), "body-m-regular", color)
    cy += s105.CONTROL_HEIGHT
    message_state = "Fehler" if state == "Fehler" else "mit Hinweistext"
    cy += gap + s105.draw_message(pen, x, cy + gap, width, spec, message_state)
    return cy - y


NAME_INTRO = "Sag uns, wie du heißt, und antworte dann. Du brauchst dafür kein Konto."
NAME_INTRO_TEAM = ("Sag uns, wie du heißt. Als Gast siehst du die Termine von %s und kannst antworten."
                   " Du brauchst dafür kein Konto." % TEAM_NAME)


def name_step(width, bp, heading, field=("normal", "", NAME_SPEC), button_state="normal", alert=None, lead=None,
              intro=NAME_INTRO, back=False):
    """Schritt 1: Hinweis auf den Link („Einladung“ mit Termin oder Team), Name, Weiter; back: Rücklink zur Wahl."""
    def head(pen, x, y):
        cy = y
        if back:
            cy += tl.draw_link(pen, x, y, "Zurück", "chevron-left", icon_first=True)[1] + T.px("space.4")
        cy += pen.text(x, cy, lead or "Du bist eingeladen", "body-s-semibold", "text.secondary", width=width)[1]
        cy += T.px("space.1")
        cy += pen.text(x, cy, heading, title_style(bp), "text.primary", width=width)[1]
        cy += T.px("space.3")
        cy += pen.text(x, cy, intro, "body-m-regular", "text.secondary", width=width)[1]
        return cy - y
    parts = [head]
    if alert:
        parts.append(alert_part(width, *alert))
    parts += [lambda pen, x, y: draw_name_field(pen, x, y, width, *field), button_part(BTN_NAME_NEXT, button_state)]
    return parts


def uniform_error_page(width, bp):
    """Eine Seite für widerrufen, abgelaufen und unbekannt: ohne Daten, ohne Hinweis auf den Grund."""
    def message(pen, x, y):
        h = pen.text(x, y, "Dieser Link funktioniert nicht", title_style(bp), "text.primary", width=width)[1]
        h += T.px("space.3")
        return h + pen.text(x, y + h, "Er ist abgelaufen, wurde zurückgezogen oder stimmt nicht. Frag bei der"
                            " Person nach, die ihn dir geschickt hat, ob es einen neuen gibt.",
                            "body-m-regular", "text.secondary", width=width)[1]
    return [message]


def loading_page(width, bp):
    return [text_part(width, LOADING, "body-s-regular", "text.muted")]


# --- Terminseite des Gastes ---------------------------------------------------------

WIDE = sd.WIDE_MAX
WIDE_COLUMN = sd.COLUMN
YES, NO = s18.YES, s18.NO
GROUP_KEYS = ("zugesagt", "abgesagt", "offen")
GROUPS = [g for g in s19.GROUPS if g["key"] in GROUP_KEYS]  # „Zeitweise“ (Story 55) fehlt für Gäste ohne Platz


def guests(names, guest=()):
    """Namen mit Gast-Kennzeichen: (Name, ist Gast)."""
    return [(n, n in guest) for n in names]


GUEST_PEERS = ("Tom Albers",)
ROW_BEFORE = dict(
    zugesagt=guests(["Emma Brandt", "Jonas Keller", "Tom Albers"], GUEST_PEERS),
    abgesagt=guests(["Paul Neumann"]),
    offen=guests(["Ben Hartmann", "Finn Roth"]))
ROW_YES = dict(ROW_BEFORE, zugesagt=guests(["Anna Berg", "Emma Brandt", "Jonas Keller", "Tom Albers"],
                                            GUEST_PEERS + (GUEST_NAME,)))
ROW_NO = dict(ROW_BEFORE, abgesagt=guests(["Anna Berg", "Paul Neumann"], (GUEST_NAME,)))


def draw_names(pen, x, y, width, names):
    """Namen alphabetisch, spaltenweise; Gäste tragen den Zusatz „(Gast)“ in {text.muted}."""
    line_gap = T.px("space.2")
    line = T.type_style(s19.NAME_STYLE)["line"]
    if not names:
        return pen.text(x, y, s19.NOBODY, s19.NAME_STYLE, "text.muted", width=width)[1]
    columns = s19.name_columns(width)
    rows = -(-len(names) // columns)
    col_w = width / columns
    for n, (name, is_guest) in enumerate(names):
        col, row = divmod(n, rows)
        cx, cy = x + col * col_w, y + row * (line + line_gap)
        nw = pen.text(cx, cy, name, s19.NAME_STYLE, "text.primary", width=col_w)[0]
        if is_guest:
            pen.text(cx + nw + T.px("space.1"), cy, GUEST_SUFFIX, s19.NAME_STYLE, "text.muted")
    return rows * line + (rows - 1) * line_gap


def draw_group(pen, x, y, width, group, names):
    """Kopfzeile wie in S19 (Symbol, Name, Zahl, Winkel), darunter die Namen (hier immer aufgeklappt)."""
    gap = T.px("space.3")
    line = T.type_style(s19.GROUP_STYLE)["line"]
    cy = y + (CONTROL - line) / 2
    pen.icon(group["icon"], x, y + (CONTROL - s105.ICON_MD) / 2, s105.ICON_MD, group["color"])
    label_x = x + s105.ICON_MD + gap
    lw = pen.text(label_x, cy, group["label"], s19.GROUP_STYLE, "text.primary")[0]
    pen.text(label_x + lw + T.px("space.2"), cy, "(%d)" % len(names), s19.GROUP_STYLE, "text.secondary")
    pen.icon("chevron-down", x + width - s105.ICON_MD, y + (CONTROL - s105.ICON_MD) / 2, s105.ICON_MD,
             "text.secondary")
    h = CONTROL + T.px("space.1")
    return h + draw_names(pen, label_x, y + h, width - s105.ICON_MD - gap, names)


def groups_body(data):
    def draw(pen, x, y, width):
        cy = y
        for group in GROUPS:
            if cy > y:
                pen.line(x, cy + T.px("space.2"), x + width, cy + T.px("space.2"), T.color("border.default"))
                cy += T.px("space.2") * 2 + 1
            cy += draw_group(pen, x, cy, width, group, data[group["key"]])
        return cy - y
    return draw


def overview_block(data):
    return lambda pen, x, y, width: s19.draw_card(pen, x, y, width, groups_body(data))


def answer_block(st):
    return lambda pen, x, y, width: s18.draw_answer_card(pen, x, y, width, st)


def facts_block(item):
    return lambda pen, x, y, width: sd.draw_facts_card(pen, x, y, width, item)


def guest_head(width, bp, item, back=False):
    """Kopf wie im Termin-Detail (Datumskachel, Team, Titel); ohne Aktionsplätze, Rücklink nur beim Team-Gast."""
    def draw(pen, x, y):
        h = 0
        if back:
            h = sd.top_row(width, bp, actions=False)(pen, x, y) + T.px("space.2")
        return h + sd.draw_head(pen, x, y + h, width, bp, item)
    return draw


ACCOUNT_SLOT = "Konto anlegen (Story 54)"


def account_slot(pen, x, y):
    """Ruhiger Platz für „Konto anlegen“ (Story 54): gestrichelte Pille wie die übrigen Plätze, in der Oberfläche leer."""
    w, h = tl.slot_size(ACCOUNT_SLOT)
    tl.draw_slot(pen, x, y, w, h, ACCOUNT_SLOT)
    return h


def appointment_page(item, st, data=None, extra=(), back=False):
    """Terminseite des Gastes: Antwort zuerst (QA-005), dann Angaben, Antwortübersicht; extra: Blöcke nach der Antwort."""
    feedback = item["kind"] == sd.MEETING

    def factory(width, bp):
        def alert(pen, x, y):
            return s9.draw_alert(pen, x, y, width, sd.ALERT_WARNING, "Dieser Termin entfällt.", False)[1]

        def body(pen, x, y):
            main = ([answer_block(st)] + list(extra) if feedback else []) + [facts_block(item)]
            side = [overview_block(data)] if feedback else []
            if not sd.is_desktop(bp):
                return sd.draw_column(pen, x, y, width, main + side)
            gap = T.px("space.4")
            main_w = sd.main_width(width, bp)
            return max(sd.draw_column(pen, x, y, main_w, main),
                       sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, side))
        return [guest_head(width, bp, item, back)] + ([alert] if item["cancelled"] else []) + [body, account_slot]
    return factory


def page_screen(factory):
    return guest_screen(factory, max_width=WIDE)


def appointment_loading(width, bp):
    return [lambda pen, x, y: sd.draw_skeleton(pen, x, y, width, sd.main_width(width, bp))]


def appointment_error(width, bp):
    return [tl.error_block(width, "Der Termin konnte nicht geladen werden.", BTN_RETRY)]


# --- Bestätigung mit Rückkehr-Link --------------------------------------------------

RETURN_URL = "https://chronos.example/gast/zurueck#Qm4zXwP9tLd2Vn8aRk7YcEhB3sFg6JuT"
BTN_COPY = dict(SECONDARY, key="guest-return-copy", sample="Link kopieren")
BTN_COPIED = dict(SECONDARY, key="guest-return-copied", sample="Kopiert", icon="check")
BTN_RENEW = dict(SECONDARY, key="guest-return-renew", sample="Neuen Link erzeugen", icon="refresh-cw")
SAVED_TEXT = {YES: "Danke! Deine Zusage ist gespeichert.", NO: "Danke! Deine Absage ist gespeichert."}
CONFIRM_TITLE = "Antwort später ändern"
CONFIRM_INTRO = "Mit deinem persönlichen Link kommst du zurück und kannst deine Antwort ändern."
CONFIRM_ONCE = ("Aus Sicherheitsgründen zeigen wir den Link nur einmal. Brauchst du ihn noch einmal, erzeuge einen"
                " neuen; der alte funktioniert dann nicht mehr.")
CONFIRM_HINT = "Bewahre den Link gut auf. Wer ihn hat, kann in deinem Namen antworten."
CONFIRM_COPY_FAILED = "Kopieren hat nicht geklappt. Markiere den Link und kopiere ihn von Hand."
CONFIRM_PRIVACY = ("Datenschutz: Dein Name ist für alle sichtbar, die den Termin sehen, und wird später"
                   " anonymisiert: nach dem Termin, bei einem Team-Link nach Ablauf des Links.")


def draw_return_field(pen, x, y, width, state):
    """Schreibgeschütztes Feld mit dem Rückkehr-Link (eine Zeile, scrollt); bei Fokus markiert."""
    s105.draw_control_box(pen, x, y, width, s105.CONTROL_HEIGHT, state)
    pen.text(x + T.px("space.3"), y + (s105.CONTROL_HEIGHT - 24) / 2,
             s9.fit_one_line(RETURN_URL, width - 2 * T.px("space.3")), "body-m-regular", "text.primary")
    return s105.CONTROL_HEIGHT


def confirm_card(width_hint=None, mode="link", copy="normal", error=None):
    """Karte „Antwort später ändern“. mode: link (Link sichtbar, Kopieren) oder once (nur „Neuen Link erzeugen“)."""
    def draw(pen, x, y, width):
        pad, gap = T.px("space.4"), T.px("space.3")
        inner = width - 2 * pad

        def body(p, bx, by):
            cy = by + p.text(bx, by, CONFIRM_TITLE, "heading-h3", "text.primary", width=inner)[1] + gap
            cy += p.text(bx, cy, CONFIRM_INTRO, "body-s-regular", "text.secondary", width=inner)[1] + gap
            if mode == "link":
                field_state = "Fokus" if copy == "failed" else "normal"
                cy += draw_return_field(p, bx, cy, inner, field_state) + gap
                variant = BTN_COPIED if copy == "copied" else BTN_COPY
                cy += s9.button(p, variant, "normal", bx, cy)[1] + gap
                text, color = (CONFIRM_COPY_FAILED, "text.danger") if copy == "failed" else (CONFIRM_HINT,
                                                                                            "text.secondary")
                cy += p.text(bx, cy, text, "body-s-regular", color, width=inner)[1]
            else:
                cy += p.text(bx, cy, CONFIRM_ONCE, "body-s-regular", "text.secondary", width=inner)[1] + gap
                state = "laden" if error == "busy" else "normal"
                cy += s9.button(p, BTN_RENEW, state, bx, cy)[1]
                if error == "failed":
                    cy += gap
                    cy += s9.draw_alert(p, bx, cy, inner, ALERT_ERROR,
                                        "Der neue Link konnte nicht erzeugt werden. Der alte gilt weiter.", False)[1]
            cy += gap
            p.line(bx, cy, bx + inner, cy, T.color("border.default"))
            cy += gap
            cy += p.text(bx, cy, CONFIRM_PRIVACY, "body-s-regular", "text.secondary", width=inner)[1]
            return cy - by

        h = 2 * pad + body(Pen(), 0, 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        body(pen, x + pad, y + pad)
        return h
    return draw


def saved_alert(answer):
    return lambda pen, x, y, width: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, SAVED_TEXT[answer], False)[1]


def return_page_error(width, bp):
    return [tl.error_block(width, "Das hat nicht geklappt. Bitte versuche es noch einmal.", BTN_RETRY)]


# --- Team-Gast ----------------------------------------------------------------------

DEADLINE_JK = tl.appt("Anmeldeschluss Winterfahrt", TEAM_NAME, sd.DEADLINE, ("Do", "17", "Dez"), "23:59 Uhr",
                      answer=None)
TEAM_ROWS = [
    ("Diese Woche", [
        DEADLINE_JK,
        tl.appt("Winterfahrt", TEAM_NAME, sd.MEETING, ("Fr", "18", "Dez"), "Fr 18:00 – So 14:00 Uhr",
                "Jugendherberge Hohenfels", answer=YES),
    ]),
    ("Nächste Woche", [
        tl.appt("Elternabend Winterfahrt", TEAM_NAME, sd.MEETING, ("Di", "22", "Dez"), "19:30 – 21:00 Uhr",
                "Pfarrsaal", answer=None),
        tl.appt("Filmabend", TEAM_NAME, sd.MEETING, ("Mi", "23", "Dez"), "18:00 – 20:00 Uhr", "Jugendhaus",
                cancelled=True, answer=NO),
    ]),
    ("Januar 2027", [
        tl.appt("Neujahrsfrühstück", TEAM_NAME, sd.MEETING, ("Sa", "2", "Jan"), "10:00 – 12:00 Uhr",
                "Gemeindehaus St. Markus", answer=None),
    ]),
]
TEAM_EVENT = sd.appt("Winterfahrt", TEAM_NAME, sd.MEETING, ("Fr", "18", "Dez"), "Fr 18:00 – So 14:00 Uhr",
                     "Jugendherberge Hohenfels", date="Freitag, 18. – Sonntag, 20. Dezember")


def team_head(width, bp):
    def draw(pen, x, y):
        h = pen.text(x, y, "Du bist Gast", "body-s-semibold", "text.secondary", width=width)[1] + T.px("space.1")
        return h + pen.text(x, y + h, TEAM_NAME, title_style(bp), "text.primary", width=width)[1]
    return draw


def team_list_page(width, bp):
    return [team_head(width, bp)] + tl.groups(TEAM_ROWS, width, bp)


def team_empty_page(width, bp):
    return [team_head(width, bp), lambda pen, x, y: tl.draw_empty(pen, x, y, width,
                                                                   "Für %s stehen keine Termine an." % TEAM_NAME)]


def team_loading_page(width, bp):
    def skeleton(pen, x, y):
        h = tl.draw_skeleton_group(pen, x, y, width)
        return h + T.px("space.2") + pen.text(x, y + h + T.px("space.2"), LOADING, "body-s-regular", "text.muted")[1]
    return [team_head(width, bp), skeleton]


def team_error_page(width, bp):
    return [team_head(width, bp), tl.error_block(width, "Die Termine konnten nicht geladen werden.", BTN_RETRY)]


# --- Zustände -----------------------------------------------------------------------

SCREENS = []

ENTRY_NOTE = (
    "Einstieg /gast#token (Termin-Link) und /beitreten#token (Team-Link): eigene, schlanke Seite ohne Router (ADR-007),"
    " nur Logo in der Kopfzeile. Das Token steht im Fragment und wird sofort mit history.replaceState aus der"
    " Adresszeile entfernt; es geht nie an den Server außer im POST /guest/session.")

SCREENS += [
    dict(caption="Einstieg · Zustand Laden (Link wird geprüft)", draw=guest_screen(loading_page), page=True, notes=[
        ENTRY_NOTE,
        "Nach dem Öffnen steht sofort list-loading „Lädt …“ ({typography.style.body-s-regular}, {text.muted},"
        " role=status) in der Spalte, bis POST /guest/session antwortet. Kein Spinner, keine Daten. Die Seite wartet"
        " nicht auf das Laden von Schriften; Texte stammen aus dem eigenen kleinen Katalog (G-4).",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Normal (Name)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, EVENT["title"])), page=True, notes=[
        "Schritt 1 von 2, Antwort auf state „needs_name“ (nur Titel des Termins bzw. Name des Teams, sonst nichts"
        " vom Server). Reihenfolge: guest-name-lead „Du bist eingeladen“ ({typography.style.body-s-semibold},"
        " {text.secondary}), h1 mit dem Titel ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2},"
        " {text.primary}), guest-name-intro ({typography.style.body-m-regular}, {text.secondary}), Feld, Button."
        " Abstand Kopf–Feld {space.4}, Titelabstand {space.1} und {space.3}.",
        "Ein Feld: Textfeld guest-name-label „Dein Name“ (S105-Eingabefeld, Höhe {size.control}, Rahmen"
        " {border.control}) mit Hinweis guest-name-hint ({typography.style.body-s-regular}, {text.secondary}):"
        " Der Name ist für alle sichtbar, die den Termin sehen. Autocomplete=name, Sprache der Seite aus der"
        " Browsersprache (Rückfall Deutsch). Enter im Feld sendet.",
        "Button primär guest-name-submit „Weiter“ mit arrow-right ({brand.primary}, {text.on-brand}, Höhe"
        " {size.control}, Pille). Er speichert den Namen und legt Cookie und Rückkehr-Link an (POST /guest/session"
        " mit name); danach folgt die Terminseite. Interaktion 1: Namen eingeben, 2: „Weiter“, 3: Zusage oder Absage"
        " (QA-005, drei Interaktionen bis zur gespeicherten Antwort).",
        "Die Seite bietet nichts außer dem Namen an: kein Menü, keine Links in Mitgliederbereiche, keine Anmeldung.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Normal (Name ausgefüllt)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, EVENT["title"], field=("Fokus", GUEST_NAME, NAME_SPEC))),
         page=True, notes=[
        "Feld mit Fokus (2 px Ring {focus.ring}, Abstand 2 px) und eingetipptem Namen in {text.primary}. Der Button"
        " ist immer bedienbar; ein leeres Feld meldet erst beim Senden (nächster Zustand), damit niemand vor"
        " einem grauen Button steht.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Fehler (Name ungültig)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, EVENT["title"], field=("Fehler", "", NAME_SPEC))),
         page=True, notes=[
        "Name leer (validation_error, field name, reason empty): Feld mit Rahmen {border.danger} 2 px, darunter"
        " circle-x ({size.icon-sm}) und guest-name-error-empty „Bitte gib deinen Namen an.“ in {text.danger}; der"
        " Fokus springt ins Feld, die Meldung hängt per aria-describedby am Feld. Die Farbe ist nie der einzige"
        " Träger (K-012 Regel 2). Leerzeichen am Rand zählen nicht (getrimmt, wie person.update_profile).",
        "Zu lang (reason too_long, max 64): dieselbe Darstellung mit guest-name-error-too-long „Der Name darf"
        " höchstens 64 Zeichen lang sein.“; die Zahl kommt aus dem Fehler des Servers.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Fehler (Name ungültig, zu lang)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, EVENT["title"],
                                                   field=("Fehler", TOO_LONG_NAME, NAME_SPEC_TOO_LONG))),
         page=True, notes=[
        "Zu lange Eingabe: das Feld scrollt waagerecht, es bricht nicht um (im Wireframe mit „…“ gekürzt)."
        " Der Name wird nicht abgeschnitten, die Person kürzt selbst.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Laden (Name wird gespeichert)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, EVENT["title"], field=("normal", GUEST_NAME, NAME_SPEC),
                                                   button_state="laden")), page=True, notes=[
        "Button im Zustand laden (S105: Text „Lädt …“, deaktiviert, aria-busy), das Feld bleibt, ist aber nicht"
        " änderbar. Ein zweiter Klick legt keinen zweiten Gast an. Das dauert nur einen Augenblick.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Fehler (Speichern fehlgeschlagen)",
         draw=guest_screen(lambda w, bp: name_step(
             w, bp, EVENT["title"], field=("normal", GUEST_NAME, NAME_SPEC),
             alert=(ALERT_ERROR, "Das hat nicht geklappt. Bitte versuche es noch einmal."))), page=True, notes=[
        "Netz- oder Serverfehler beim Senden: Alert Fehler guest-error ohne Schließen (S105, role=alert) über dem"
        " Feld; Name und Button bleiben, „Weiter“ versucht es erneut. Kein eigener Button „Erneut versuchen“, die"
        " Eingabe geht nicht verloren. Der Text nennt keine Einzelheiten.",
    ]),
    dict(caption="Einstieg · Schritt 1 · Zustand Normal (Cookie verloren)",
         draw=guest_screen(lambda w, bp: name_step(
             w, bp, EVENT["title"], alert=(ALERT_INFO, "Hast du schon geantwortet? Öffne dann deinen persönlichen"
                                                       " Rückkehr-Link, statt den Namen noch einmal anzugeben."))),
         page=True, notes=[
        "Cookie verloren (anderes Gerät, Browserdaten gelöscht): Der Server erkennt das nicht und zeigt dasselbe"
        " needs_name; wer schon geantwortet hat, würde sonst als zweiter Gast erscheinen. Darum steht, auch ohne"
        " Fehler, in dieser Variante des Normalzustands ein Alert Info guest-name-returning ohne Schließen (S105, Ersatzfarben wie dort"
        " vermerkt) über dem Feld, der auf den Rückkehr-Link verweist. Wortlaut Vorschlag. Ob er in jedem Namensschritt"
        " stehen soll (er liegt im Pfad der drei Interaktionen) oder nur nach einem Hinweis des Servers, ist offen"
        " (Frage an den PO); die übrigen Namensschritte zeigen ihn nicht.",
        "Der Rückkehr-Link /gast/zurueck#token tauscht ein neues Cookie, die Antwort bleibt (Rückkehr-Seite siehe"
        " weiter unten). Wer den Link nicht mehr hat, antwortet als neuer Gast; der alte Eintrag bleibt dann"
        " als Doppelgänger in der Übersicht, bis die Gastdaten anonymisiert werden (Gastdaten bleiben bis zum Termin,"
        " Festlegung PO 2026-12-23/24 an Feature 49). Der Doppelgänger und der dauerhafte Hinweis im Pfad der drei"
        " Interaktionen sind Vorschlag und offene Frage an den PO.",
    ]),
    dict(caption="Einstieg · Zustand Ohne Berechtigung (Link widerrufen, abgelaufen oder unbekannt)",
         draw=guest_screen(uniform_error_page), page=True, notes=[
        "Eine einheitliche Seite für jeden unbrauchbaren Link (Festlegung PO 2026-12-24 an Story 51): widerrufen, abgelaufen"
        " (Termin-Link: Terminende + 30 Tage, Team-Link: 30 Tage) und unbekannt sehen gleich aus, auch in Status"
        " und Antwort des Servers (404 not_found). Kein Alert, es ist kein Systemfehler; kein Button, kein Link,"
        " kein Datum und kein Titel.",
        "h1 guest-invalid-title „Dieser Link funktioniert nicht“ ({typography.style.heading-h1}, auf Mobil"
        " {typography.style.heading-h2}, {text.primary}), Text guest-invalid-text ({typography.style.body-m-regular},"
        " {text.secondary}) nennt alle Gründe zusammen und verweist auf die Person, die den Link geschickt hat.",
        "Dieselbe Seite erscheint, wenn ein Link erst während der Nutzung ungültig wird (Widerruf, nächster Aufruf)"
        " und für einen unbrauchbaren Rückkehr-Link.",
    ]),
]


# --- Terminseite --------------------------------------------------------------------

PAGE_NOTE = (
    "Terminseite des Gastes (Adresse /gast nach dem Einstieg, der Gast bleibt auf dieser Seite). Sie zeigt die"
    " ganze Terminseite wie S239/S19: Kopf mit Datumskachel, Team und Titel, Angabenkarte „Wann und wo“,"
    " Antwortübersicht. Ohne Bearbeiten, Menü „…“, Entfallen lassen und Löschen (Festlegung PO"
    " 2026-12-24 an Story 51: Gäste lesen nur und setzen die eigene Antwort; Rücklink und Aufbau sind Vorschlag), ohne Links in Mitgliederbereiche.")
ORDER_NOTE = (
    "Reihenfolge anders als bei Mitgliedern (S239): Die Karte „Deine Antwort“ steht direkt unter dem Kopf, damit"
    " Zusage und Absage auf 320 px ohne Scrollen sichtbar sind (QA-005, höchstens drei Interaktionen). Danach"
    " Angaben, auf Mobil und Tablet zuletzt die Antwortübersicht; auf Desktop zwei Spalten (3 : 2), links Antwort"
    " und Angaben, rechts die Übersicht. Platz für Nachrichten gibt es nicht (Nachrichten sind F-010,"
    " nicht Teil von Story 51).")

SCREENS += [
    dict(caption="Terminseite · Zustand Normal (noch nicht geantwortet)",
         draw=page_screen(appointment_page(EVENT, s18.state(), ROW_BEFORE)), page=True, column=WIDE_COLUMN, notes=[
        PAGE_NOTE, ORDER_NOTE,
        "Schritt 2: Antwortkarte aus S18 (Zustand „Noch nicht geantwortet“ hervorgehoben, {bg.brand-subtle},"
        " {border.brand}, Badge Warnung response-status-open): response-title „Deine Antwort“, Buttons"
        " response-yes „Zusage“ mit check und response-no „Absage“ mit x (Höhe {size.control}). Zwei Sofort-Buttons statt Formular mit Radiogruppe (ADR-007 G-3 nennt ein form; Abweichung wegen QA-005, offen für den PO). Ein Tippen speichert"
        " sofort, kein Bestätigen. Das ist Interaktion 3.",
        "Antwortübersicht wie S19 (Karte „Antworten“, Gruppen Zugesagt, Abgesagt, Offen mit Zahl und Namen,"
        " alphabetisch; Gruppen aufgeklappt), mit zwei Abweichungen: Gäste stehen mit dem Zusatz guest-suffix"
        " „(Gast)“ ({typography.style.body-m-regular}, {text.muted}) hinter dem Namen, der Text ist die Kennzeichnung,"
        " nicht die Farbe; der Platz für „Zeitweise“ (Story 55) fehlt. „Offen“ sind nur Team-Mitglieder ohne"
        " Antwort; ein Gast ohne Antwort erscheint nirgends.",
        "Zeiten in der Zeitzone des Termins (Europe/Berlin): Gäste haben keine eigene Zone, Intl.DateTimeFormat mit"
        " der Zone des Termins und der Browsersprache.",
    ]),
    dict(caption="Terminseite · Zustand Laden (Termin wird geladen)",
         draw=page_screen(appointment_loading), page=True, column=WIDE_COLUMN, notes=[
        "Laden als Skelett wie im Termin-Detail (S239): Kachel, Team und Titel als Flächen, Karte mit drei Zeilen"
        " ({bg.muted}), darunter list-loading „Lädt …“ ({text.muted}, role=status). Kein Spinner. Es gibt noch"
        " keine Antwortkarte; sie erscheint mit den Daten.",
    ]),
    dict(caption="Terminseite · Zustand Fehler (Termin nicht geladen)",
         draw=page_screen(appointment_error), page=True, column=WIDE_COLUMN, notes=[
        "Netz- oder Serverfehler beim Lesen: Alert Fehler guest-appointment-error „Der Termin konnte nicht geladen"
        " werden.“ ohne Schließen (role=alert) und Button sekundär guest-retry „Erneut versuchen“ mit refresh-cw,"
        " er lädt den Termin neu. Ein ungültiger Link ist kein Fehler dieser Art (Seite „Dieser Link funktioniert"
        " nicht“).",
    ]),
    dict(caption="Terminseite · Zustand Laden (Antwort wird gespeichert)",
         draw=page_screen(appointment_page(EVENT, s18.state(busy=YES), ROW_BEFORE)), page=True,
         column=WIDE_COLUMN, notes=[
        "Wie in S18: der gewählte Button im Zustand laden, der andere deaktiviert, darunter response-saving"
        " „Antwort wird gespeichert …“ ({text.muted}). Der Rest der Seite bleibt lesbar.",
    ]),
    dict(caption="Terminseite · Zustand Fehler (Antwort nicht gespeichert)",
         draw=page_screen(appointment_page(EVENT, s18.state(msg="error"), ROW_BEFORE)), page=True,
         column=WIDE_COLUMN, notes=[
        "Alert Fehler response-error in der Antwortkarte (S18), beide Buttons wieder bedienbar. Der Gast versucht es"
        " erneut; der Name ist schon gespeichert, nur die Antwort fehlt.",
    ]),
    dict(caption="Terminseite · Zustand Normal (Termin entfällt)",
         draw=page_screen(appointment_page(sd.DETAIL_CANCELLED, s18.state(closed="cancelled"), ROW_BEFORE)),
         page=True, column=WIDE_COLUMN, notes=[
        "Wie S18/S239: Titel durchgestrichen, Alert Warnung „Dieser Termin entfällt.“, in der Antwortkarte statt der"
        " Buttons der Text „Der Termin entfällt.“ (response-closed-cancelled) und das Badge des Status. Keine Antwort"
        " mehr möglich. Der Gast sieht Angaben und Übersicht weiter, solange sein Link gilt.",
    ]),
    dict(caption="Terminseite · Zustand Normal (Termin hat begonnen)",
         draw=page_screen(appointment_page(EVENT, s18.state(closed="started"), ROW_BEFORE)), page=True,
         column=WIDE_COLUMN, notes=[
        "Beginnt der Termin, ist die Antwort nicht mehr änderbar (wie S18): response-closed-started „Der Termin hat"
        " begonnen.“ statt der Buttons, Badge „Nicht geantwortet“ bzw. die gespeicherte Antwort. Der Zustand gilt"
        " auch für einen Gast, der schon geantwortet hat; er behält seine Antwort.",
    ]),
    dict(caption="Terminseite · Zustand Normal (Nur Zeitpunkt)",
         draw=page_screen(appointment_page(sd.DETAIL_DEADLINE, s18.state(), None)), page=True,
         column=WIDE_COLUMN, notes=[
        "Art „Nur Zeitpunkt“ sammelt keine Antworten (F-005): nur Kopf und Angabenkarte, keine Antwortkarte und"
        " keine Übersicht. Die Seite ist für Gäste nur lesbar.",
    ]),
    dict(caption="Terminseite · Zustand Ohne Berechtigung (Link zwischenzeitlich widerrufen)",
         draw=guest_screen(uniform_error_page), page=True, notes=[
        "Wird der Link während der Nutzung widerrufen oder läuft er ab (Termin-Link: Terminende + 30 Tage), antwortet"
        " der nächste Aufruf mit not_found und die Seite zeigt dieselbe einheitliche Seite wie beim Einstieg, ohne"
        " Daten. Cookie und Antwort des Gastes bleiben bis zur Anonymisierung gespeichert, werden aber nicht mehr"
        " angezeigt. Dasselbe gilt für einen gelöschten Termin.",
        "Offene Frage an den PO: Nach dem Terminende werden Gäste laut Task 466 anonymisiert, der Link gilt aber"
        " noch 30 Tage. Was ein Termin-Gast in dieser Zeit sieht (Terminseite ohne eigene Antwort oder die"
        " einheitliche Seite), ist nicht festgelegt; gezeichnet ist nur der Zustand vor dem Terminende.",
    ]),
]


# --- Bestätigung --------------------------------------------------------------------

CONFIRM_NOTE = (
    "Nach dem Speichern bleibt der Gast auf der Terminseite; die Bestätigung erscheint zwischen Antwort und"
    " Angaben (Desktop: linke Spalte). Zwei Teile: Alert Erfolg guest-saved-yes „Danke! Deine Zusage ist"
    " gespeichert.“ bzw. guest-saved-no (S105, ohne Schließen, role=status, nimmt den Fokus nicht) und die Karte"
    " „Antwort später ändern“. Die Antwortkarte darüber zeigt die gewählte Antwort und lässt sich weiter ändern:"
    " ein Tippen auf die andere Antwort speichert sofort, die Bestätigung bleibt.")

SCREENS += [
    dict(caption="Bestätigung · Zustand Normal (Zusage gespeichert, Rückkehr-Link)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[saved_alert(YES), confirm_card()])), page=True,
         column=WIDE_COLUMN, notes=[
        CONFIRM_NOTE,
        "Karte (card-soft: {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.4}):"
        " h2 guest-return-title „Antwort später ändern“ ({typography.style.heading-h3}, {text.primary}), Text"
        " guest-return-intro ({typography.style.body-s-regular}, {text.secondary}), der persönliche Rückkehr-Link"
        " als schreibgeschütztes Textfeld (S105-Feld, Höhe {size.control}, eine Zeile, scrollt, ganzer Wert"
        " markierbar), darunter Button sekundär guest-return-copy „Link kopieren“ (ohne Symbol: der Symbolsatz"
        " enthält das Kopieren-Symbol nicht (icons.py), Ergänzung offen, nichts erfunden), darunter der Hinweis guest-return-hint. Abstand {space.3}.",
        "Der Rückkehr-Link (/gast/zurueck#token) erscheint nur jetzt: Der Server liefert den Token einmal"
        " (POST /guest/session) und die Seite hält ihn im Speicher, nie in localStorage. Wer die Seite neu lädt,"
        " sieht den nächsten Zustand.",
        "Unter einer Trennlinie ({border.default}) der Datenschutzhinweis guest-return-privacy ({text.secondary}):"
        " Name für alle sichtbar, die den Termin sehen; Anonymisierung nach dem Termin; kein Konto, keine"
        " Verfolgung. Der Wortlaut ist ein Vorschlag, der Hinweis ein Text, kein Link; eine Datenschutzerklärung der Instanz gibt es noch nicht.",
        "Ganz unten, nach Übersicht und Angaben, steht der ruhige Platz „Konto anlegen“ (Story 54): gestrichelte"
        " Pille wie die übrigen Plätze, in der Oberfläche leer; es gibt sonst keinen Hinweis auf Mitglieder-Funktionen.",
        "Die Übersicht führt den Gast sofort mit (Anna Berg „(Gast)“, in alphabetischer Reihenfolge).",
    ]),
    dict(caption="Bestätigung · Zustand Normal (Link kopiert)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[saved_alert(YES), confirm_card(copy="copied")])), page=True,
         column=WIDE_COLUMN, notes=[
        "Nach dem Kopieren zeigt der Button (Vorschlag) drei Sekunden „Kopiert“ mit check (guest-return-copied, role=status"
        " liest es vor), danach wieder „Link kopieren“. Das Feld bleibt unverändert.",
    ]),
    dict(caption="Bestätigung · Zustand Fehler (Kopieren fehlgeschlagen)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[saved_alert(YES), confirm_card(copy="failed")])), page=True,
         column=WIDE_COLUMN, notes=[
        "Die Zwischenablage ist gesperrt (ältere Browser, unsicherer Kontext): Das Feld erhält den Fokus und"
        " markiert den Link, der Hinweis wechselt zu guest-return-copy-failed „Kopieren hat nicht geklappt. Markiere"
        " den Link und kopiere ihn von Hand.“ in {text.danger}. Die Antwort ist selbst gespeichert, nur das"
        " Kopieren schlug fehl.",
    ]),
    dict(caption="Bestätigung · Zustand Normal (Antwort geändert, Absage)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=NO), ROW_NO,
                                           extra=[saved_alert(NO), confirm_card()])), page=True,
         column=WIDE_COLUMN, notes=[
        "Die Antwort lässt sich ändern: Absage statt Zusage, die Bestätigung lautet guest-saved-no, die Übersicht"
        " führt Anna Berg unter Abgesagt. Rot bleibt der eigenen Absage vorbehalten (S18).",
    ]),
    dict(caption="Bestätigung · Zustand Normal (nach Neuladen, Link nicht mehr sichtbar)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[confirm_card(mode="once")])), page=True,
         column=WIDE_COLUMN, notes=[
        "Nach dem Neuladen (das Cookie gilt, der Token im Speicher ist weg): kein Erfolgs-Alert mehr, die Karte"
        " guest-return-once „Aus Sicherheitsgründen zeigen wir den Link nur einmal …“ und der Button sekundär"
        " guest-return-renew „Neuen Link erzeugen“ mit refresh-cw. Er ruft POST /guest/return-link, ersetzt den alten"
        " Link und zeigt den neuen wie im ersten Zustand (Feld, Kopieren, Hinweis).",
    ]),
    dict(caption="Bestätigung · Zustand Laden (neuer Link wird erzeugt)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[confirm_card(mode="once", error="busy")])), page=True,
         column=WIDE_COLUMN, notes=[
        "Button im Zustand laden („Lädt …“, deaktiviert, aria-busy) bis die Antwort da ist.",
    ]),
    dict(caption="Bestätigung · Zustand Fehler (neuer Link nicht erzeugt)",
         draw=page_screen(appointment_page(EVENT, s18.state(sel=YES), ROW_YES,
                                           extra=[confirm_card(mode="once", error="failed")])), page=True,
         column=WIDE_COLUMN, notes=[
        "Alert Fehler guest-return-error in der Karte (S105, role=alert): Der alte Link gilt weiter, nichts ist"
        " verloren. Der Button ist wieder bedienbar.",
    ]),

    dict(caption="Rückkehr-Link · Zustand Laden (/gast/zurueck#token)", draw=guest_screen(loading_page),
         page=True, notes=[
        "Rückkehr-Link (aus der Bestätigung gesichert): eigene Adresse /gast/zurueck, Token im Fragment wie beim"
        " Einstieg, sofort mit history.replaceState entfernt. Die Seite ruft POST /guest/return; es kommt ein neues"
        " Cookie, die Antwort bleibt gespeichert, danach leitet sie zur Terminseite (mit der gespeicherten Antwort,"
        " Zustand Normal im Block Terminseite) weiter. Bis dahin „Lädt …“ wie beim Einstieg.",
    ]),
    dict(caption="Rückkehr-Link · Zustand Fehler (Netz oder Server)", draw=guest_screen(return_page_error),
         page=True, notes=[
        "Netz- oder Serverfehler: Alert Fehler guest-error und Button sekundär guest-retry „Erneut versuchen“. Das"
        " Token wurde schon aus der Adresszeile entfernt und liegt im Seitenzustand; „Erneut versuchen“ nutzt es"
        " noch einmal, ein Neuladen der Seite führt zur einheitlichen Seite „Dieser Link funktioniert nicht“.",
    ]),
    dict(caption="Rückkehr-Link · Zustand Ohne Berechtigung (Link ersetzt, widerrufen oder unbekannt)",
         draw=guest_screen(uniform_error_page), page=True, notes=[
        "Ein ersetzter Rückkehr-Link (nach „Neuen Link erzeugen“), ein abgelaufener und ein unbekannter ergeben"
        " dieselbe einheitliche Seite wie beim Einstieg, ohne Hinweis auf den Grund. Wer keinen gültigen"
        " Rückkehr-Link mehr hat, öffnet den Termin-Link noch einmal und antwortet als neuer Gast.",
    ]),
]

# --- Team-Gast ----------------------------------------------------------------------

TEAM_NOTE = (
    "Team-Link (/beitreten#token, Festlegung PO 2026-12-23/24 an Feature 49): gilt 30 Tage, vorher widerrufbar. Der Gast ist"
    " Mitglied nur in diesem Team, erbt nicht nach oben und sieht weder Unter-Teams noch das Oberteam. Er darf"
    " lesen und die eigene Antwort setzen, sonst nichts.")

SCREENS += [
    dict(caption="Team-Gast · Schritt 1 · Zustand Normal (Wurzel-Team, „Als Gast fortfahren“)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, TEAM_NAME, intro=NAME_INTRO_TEAM, back=True,
                                                   field=("normal", "", NAME_SPEC_TEAM))), page=True,
         notes=[
        TEAM_NOTE,
        "Für ein Wurzel-Team wählt die Person zuerst auf der Beitrittsseite (Konto oder Gast, Wireframe S52, Task 454;"
        " hier nicht gezeichnet). Dieser Schritt folgt auf „Als Gast fortfahren“: wie der Namensschritt des"
        " Termin-Links, mit dem Teamnamen statt des Termintitels und dem Text guest-name-intro-team, und einem"
        " Rücklink guest-back „Zurück“ mit chevron-left ({typography.style.nav}, {text.brand}) zur Wahl.",
        "Alle Zustände des Namensschritts (ungültig, Speichern, Laden, Cookie verloren) sind dieselben wie beim"
        " Termin-Link (Block Einstieg).",
    ]),
    dict(caption="Team-Gast · Schritt 1 · Zustand Normal (Unter-Team, nur Gast)",
         draw=guest_screen(lambda w, bp: name_step(w, bp, TEAM_NAME, intro=NAME_INTRO_TEAM,
                                                   field=("normal", "", NAME_SPEC_TEAM))), page=True, notes=[
        "Für ein Unter-Team gibt es nur den Gast-Link (guests_only): keine Wahl, kein Rücklink, der Namensschritt"
        " ist die erste Seite. Ein Beitritt mit Konto wird abgelehnt; die Seite bietet ihn nicht an. Der Server"
        " nennt nur den Teamnamen, nicht das Oberteam.",
    ]),
    dict(caption="Team-Gast · Terminliste · Zustand Normal",
         draw=page_screen(team_list_page), page=True, column=WIDE_COLUMN, notes=[
        "Schritt 2 des Team-Gastes: die Terminliste seines Teams (appointment.list). Kopf: guest-team-lead „Du bist"
        " Gast“ ({typography.style.body-s-semibold}, {text.secondary}) und h1 mit dem Teamnamen. Kein"
        " „Termin anlegen“, keine Navigation, kein Link zu Teams oder Konto.",
        "Gruppen und Zeilen wie in der Terminliste (S239): Wochengruppen, Datumskachel, Titel, Zeit, Ort, Team."
        " Rechts steht der Antwortstatus des Gastes (Badges aus S18: „Zugesagt“, „Abgesagt“, „Noch nicht"
        " geantwortet“; „Entfällt“ bei einem Termin, der entfällt; bei „Nur Zeitpunkt“ nichts). Jede Zeile ist ein Link"
        " zur Terminseite.",
        "Es erscheinen nur Termine des Teams selbst, nicht die von Unter-Teams oder des Oberteams (Task 449). Ein Platz „Konto anlegen“ fehlt in der Liste bewusst (ruhige Zeile nur auf der Terminseite). Vergangene"
        " Termine zeigt die Seite nicht; ob Gäste sie sehen sollen, ist offen (Frage an den PO im PR).",
        "Interaktionen bis zur ersten Antwort beim Team-Link: Name eingeben, „Weiter“, Termin öffnen, Zusage oder"
        " Absage, also vier. Die Grenze von drei Interaktionen (QA-005) gilt für den Termin-Link aus dem"
        " Messenger; beim Team-Link kommt die Wahl des Termins dazu.",
    ]),
    dict(caption="Team-Gast · Terminliste · Zustand Leer",
         draw=page_screen(team_empty_page), page=True, column=WIDE_COLUMN, notes=[
        "Keine kommenden Termine: Karte mit guest-team-empty „Für Jugendkreis stehen keine Termine an.“"
        " ({typography.style.body-m-regular}, {text.muted}), ohne Button (ein Gast legt keine Termine an).",
    ]),
    dict(caption="Team-Gast · Terminliste · Zustand Laden",
         draw=page_screen(team_loading_page), page=True, column=WIDE_COLUMN, notes=[
        "Skelett einer Gruppe wie in S239 ({bg.muted}) und „Lädt …“ (role=status). Der Kopf mit dem Teamnamen steht"
        " schon (er kam mit dem Einstieg).",
    ]),
    dict(caption="Team-Gast · Terminliste · Zustand Fehler (Laden fehlgeschlagen)",
         draw=page_screen(team_error_page), page=True, column=WIDE_COLUMN, notes=[
        "Alert Fehler guest-team-error „Die Termine konnten nicht geladen werden.“ ohne Schließen (role=alert) und"
        " Button sekundär guest-retry „Erneut versuchen“ mit refresh-cw.",
    ]),
    dict(caption="Team-Gast · Terminliste · Zustand Ohne Berechtigung (Team-Link widerrufen)",
         draw=guest_screen(uniform_error_page), page=True, notes=[
        "Wird der Team-Link widerrufen oder läuft er ab (30 Tage), wirkt das bei der nächsten Anfrage aller seiner Gäste"
        " zugleich (Mitgliedschaft zählt nur bei gültigem Link, Task 447); sie sehen dieselbe einheitliche Seite wie"
        " beim Einstieg, ohne Teamname und Termine.",
    ]),
    dict(caption="Team-Gast · Terminseite · Zustand Normal (aus der Liste geöffnet)",
         draw=page_screen(appointment_page(TEAM_EVENT, s18.state(sel=YES), ROW_YES, back=True)), page=True,
         column=WIDE_COLUMN, notes=[
        "Terminseite wie beim Termin-Link (Block Terminseite, alle Zustände dort; hier mit der in der Liste gezeigten Zusage), zusätzlich oben der Rücklink"
        " guest-back-appointments „Termine“ mit chevron-left ({typography.style.nav}, {text.brand}) zur Liste des"
        " Teams, wie in S239. Beim Termin-Link fehlt er, dort gibt es nur diesen einen Termin.",
    ]),
]

# --- Ende der Zustände --------------------------------------------------------------

NOT_APPLICABLE = [
    "Terminseite, Leer: nicht zutreffend. Ein Termin hat immer Titel, Team und Beginn; eine Übersicht ohne Antworten"
    " zeigt „Niemand“ je Gruppe wie in S19.",
    "Ohne Berechtigung: gezeichnet als die einheitliche Linkfehler-Seite (Einstieg); sie gilt für jeden Gastzugriff.",
    "Gastseite, Leer: nicht zutreffend beim Einstieg; die Daten kommen erst mit der Terminseite (siehe dort).",
]

REUSE = "\n".join([
    "Aus S105 und S9 wiederverwendet: Logo, Button, Alert, Eingabefeld (Rahmen und Meldung). Im Story-Wireframe"
    " gezeichnet, keine Komponenten:",
    "· Gast-Texte: rund 30 Schlüssel guest-* (ADR-007 G-4 schätzt etwa 20), zusätzlich die response-*-Schlüssel aus S18; das betrifft das Größenbudget G-5 der Tasks 451 und 452.",
    "· Gast-Rahmen (Kopfzeile nur mit Logo): eine Variante des Rahmens ohne Navigation; er kehrt nur auf den"
    " Gastseiten wieder, die ohnehin ein eigenes kleines Bundle haben (ADR-007). Betrachtete Alternativen:"
    " S105-App-Rahmen abgemeldet (zeigt „Anmelden“, das widerspricht „kein Hinweis auf Mitglieder-Funktionen“).",
])

CANVAS_NOTES = [
    "Story 51 „Als Gast ohne Konto antworten“ (Ticket 51), Task 450. Zu sehen: Einstieg /gast#token mit Namensschritt, Terminseite des Gastes, Bestätigung mit Rückkehr-Link, Team-Gast mit Terminliste.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden.",
    REUSE,
]


def main():
    tl.write_wireframe("S51-gastseite", "S51 Gastseite: Wireframe zu Ticket 51 (Task 450)", CANVAS_NOTES, SCREENS,
                       NOT_APPLICABLE)


if __name__ == "__main__":
    main()

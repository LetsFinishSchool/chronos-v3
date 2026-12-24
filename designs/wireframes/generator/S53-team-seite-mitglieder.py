"""Wireframe zu Story 53 „Mitglieder entfernen und Team verlassen“ (Task 457), gemeinsam für Story 460/461.

Dieses Skript ist die Quelle von S53-team-seite-mitglieder.excalidraw und S53-team-seite-mitglieder.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die neue Team-Seite /teams/[id] zeigt den Abschnitt „Mitglieder“. Rahmen, Seitenkopf, Teamliste und Alerts kommen aus
S9-team-anlegen-umbenennen.py, der Rücklink aus S239-terminliste.py, Dialoge, Felder, Abzeichen, Avatar und Buttons
aus S105-basiskomponenten.py. Der Abschnitt „Einladungslinks“ ist nur ein Platzhalter (Wireframe S52, Task 454).

Aufruf: python3 -I designs/wireframes/generator/S53-team-seite-mitglieder.py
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


tl = load("S239-terminliste.py")
s9 = tl.s9
s105 = tl.s105

T = s105.T
Pen = s105.Pen
CONTROL = s105.CONTROL
ICON_MD = s105.ICON_MD
AVATAR = s105.AVATAR_SIZE
BREAKPOINTS = s9.BREAKPOINTS

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]
BADGE_BRAND = s105.BADGE_VARIANTS[1]
BADGE_NEUTRAL = s105.BADGE_VARIANTS[0]

BTN_REMOVE = dict(SECONDARY, key="team-member-remove", sample="Entfernen")
BTN_LEAVE = dict(SECONDARY, key="team-leave", sample="Team verlassen", icon="log-out")
BTN_ADD = dict(SECONDARY, key="team-member-add", sample="Mitglied hinzufügen", icon="plus")
BTN_RETRY = dict(tl.BTN_RETRY, key="team-members-retry")
BTN_BACK_LIST = "Teams"

LIMIT = 500
MORE_COUNT = 612
LAST_MEMBER_HINT = ("Du bist das letzte Mitglied und kannst das Team nicht verlassen. Wenn du es nicht mehr brauchst,"
                    " lösche das Team in der Teamliste.")
ROOT_HINT = "Neue Mitglieder kommen über einen Einladungslink dazu."
LOAD_ERROR_TEXT = "Die Mitglieder konnten nicht geladen werden."
NOT_FOUND_TITLE = "Team nicht gefunden"
NOT_FOUND_TEXT = "Prüfe den Link oder wähle ein Team aus der Liste."
INVITE_SLOT = "Einladungslinks (S52)"
SKELETON_ROWS = 4


def member(name, kind="direct", via=None, me=False):
    """kind: direct (eigene Mitgliedschaft in diesem Team), via (geerbt über das Unter-Team via), guest (Team-Gast)."""
    return dict(name=name, kind=kind, via=via, me=me)


# „Du“ ist Anna Albrecht. Reihenfolge alphabetisch nach Anzeigename.
ROOT_TEAM = "Verband Mitte"
SUB_TEAM = "Bezirk Nord"
MEMBERS_ROOT = [
    member("Anna Albrecht", me=True),
    member("Emma Brandt"),
    member("Jonas Keller", "via", "Bezirk Nord"),
    member("Lena Vogt", "via", "Bezirk Nord"),
    member("Mia Sommer", "via", "Bezirk Süd"),
    member("Paul Neumann", "guest"),
]
MEMBERS_SUB = [
    member("Anna Albrecht", me=True),
    member("Emma Brandt"),
    member("Jonas Keller"),
    member("Lena Vogt"),
    member("Paul Neumann", "guest"),
]
MEMBERS_VIA = [
    member("Anna Albrecht", "via", SUB_TEAM, me=True),
    member("Emma Brandt"),
    member("Jonas Keller", "via", SUB_TEAM),
    member("Mia Sommer", "via", "Bezirk Süd"),
]
MEMBERS_LONG = [
    member("Anna Albrecht", me=True),
    member("Maximilian Alexander von Hohenstein-Rosenberg"),
    member("Paul Neumann", "guest"),
    member("Sophie-Charlotte Wagner-Lindenthal", "via", "Jugendkreis"),
]
MEMBERS_MANY = [member("Anna Albrecht", me=True)] + [member(n) for n in
                                                     ("Ben Arnold", "Clara Bauer", "David Beck", "Eva Berger")]
MEMBERS_ALONE = [member("Anna Albrecht", me=True)]
MEMBERS_LAST = [member("Anna Albrecht", me=True), member("Paul Neumann", "guest"), member("Zoe Winter", "guest")]
MEMBERS_AFTER_REMOVE = [m for m in MEMBERS_ROOT if m["name"] != "Emma Brandt"]
REMOVED = "Emma Brandt"


# --- Bausteine ---------------------------------------------------------------

def actions_of(m, last):
    """(Variante, Zustand) der Aktion in der Zeile oder None. Geerbte Zeilen haben nie eine Aktion."""
    if m["kind"] == "via":
        return None
    if m["me"]:
        return BTN_LEAVE, "deaktiviert" if last else "normal"
    return BTN_REMOVE, "normal"


def badges_of(m):
    result = []
    if m["me"]:
        result.append(dict(BADGE_BRAND, sample="Du", key="team-member-you"))
    if m["kind"] == "guest":
        result.append(dict(BADGE_NEUTRAL, sample="Gast", key="team-member-guest"))
    return result


def sub_line(pen, x, y, m):
    """Abzeichen und „über <Unter-Team>“ in einer Zeile; gibt die Höhe zurück (0 ohne Inhalt)."""
    badges = badges_of(m)
    via = "über %s" % m["via"] if m["kind"] == "via" else None
    if not badges and not via:
        return 0
    gap = T.px("space.2")
    height = max([s105.draw_badge(b)(Pen(), 0, 0)[1] for b in badges]
                 + [T.type_style("caption")["line"] if via else 0])
    cx = x
    for b in badges:
        w, h = s105.draw_badge(b)(pen, cx, y + (height - s105.draw_badge(b)(Pen(), 0, 0)[1]) / 2)
        cx += w + gap
    if via:
        line = T.type_style("caption")["line"]
        pen.text(cx, y + (height - line) / 2, via, "caption", "text.secondary")
    return height


def draw_member_row(pen, x, y, width, m, bp, last=False, separator=False):
    """Zeile: Initiale, Name, darunter Abzeichen und Herkunft; rechts (Mobil darunter) die Aktion."""
    pad, pad_y = T.px("space.4"), T.px("space.3")
    mobile = s9.is_mobile(bp)
    left = x + pad + AVATAR + T.px("space.3")
    right = x + width - pad
    action = actions_of(m, last)
    bw, bh = s9.button(Pen(), action[0], action[1], 0, 0) if action else (0, 0)
    text_w = right - left - (0 if mobile or not action else bw + T.px("space.3"))
    name_h = Pen().text(0, 0, m["name"], "body-m-semibold", "text.primary", width=text_w)[1]
    sub_h = sub_line(Pen(), 0, 0, m)
    text_h = name_h + (T.px("space.1") + sub_h if sub_h else 0)
    below = T.px("space.2") + bh if mobile and action else 0
    inner = max(AVATAR, text_h + below, bh if not mobile else 0)
    height = 2 * pad_y + inner
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    s105.draw_avatar(pen, x + pad, y + pad_y, m["name"])
    ty = y + pad_y + (0 if mobile else (inner - text_h) / 2)
    pen.text(left, ty, m["name"], "body-m-semibold", "text.primary", width=text_w)
    if sub_h:
        sub_line(pen, left, ty + name_h + T.px("space.1"), m)
    if action:
        if mobile:
            s9.button(pen, action[0], action[1], left, ty + text_h + T.px("space.2"))
        else:
            s9.button(pen, action[0], action[1], right - bw, y + pad_y + (inner - bh) / 2)
    return height


def card_heights(members, width, bp, last):
    return [draw_member_row(Pen(), 0, 0, width, m, bp, last) for m in members]


def draw_member_list(pen, x, y, width, members, bp, last=False, more=0):
    """Karte mit den Mitgliedern; bei Überlänge zuletzt eine Zeile „und N weitere“ ohne Aktion."""
    heights = card_heights(members, width, bp, last)
    more_h = 0
    if more:
        more_h = 2 * T.px("space.3") + T.type_style("body-m-regular")["line"]
    pen.rect(x, y, width, sum(heights) + more_h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    top = y
    for n, (m, h) in enumerate(zip(members, heights)):
        draw_member_row(pen, x, top, width, m, bp, last, separator=n > 0)
        top += h
    if more:
        pen.line(x, top, x + width, top, T.color("border.default"))
        pen.text(x + T.px("space.4"), top + T.px("space.3"), "und %d weitere" % more, "body-m-regular", "text.muted",
                 width=width - 2 * T.px("space.4"))
    return sum(heights) + more_h


def draw_back(pen, x, y):
    link_h = tl.draw_link(Pen(), 0, 0, BTN_BACK_LIST, "chevron-left", icon_first=True)[1]
    tl.draw_link(pen, x, y + (CONTROL - link_h) / 2, BTN_BACK_LIST, "chevron-left", icon_first=True)
    return CONTROL


def title_style(bp):
    return "heading-h2" if s9.is_mobile(bp) else "heading-h1"


def draw_title(pen, x, y, width, bp, name, parent=None):
    """Initiale und Teamname als h1; bei einem Unter-Team darunter „Unter-Team von <Oberteam>“."""
    left = x + AVATAR + T.px("space.3")
    style = title_style(bp)
    name_h = pen.text(left, y, name, style, "text.primary", width=width - AVATAR - T.px("space.3"))[1]
    sub_h = 0
    if parent:
        sub_h = T.px("space.1") + pen.text(left, y + name_h + T.px("space.1"), "Unter-Team von %s" % parent,
                                           "body-s-regular", "text.secondary",
                                           width=width - AVATAR - T.px("space.3"))[1]
    text_h = name_h + sub_h
    top = y + max(0, (text_h - AVATAR) / 2)
    s105.draw_avatar(pen, x, top, name)
    return max(AVATAR, text_h)


def add_variant(bp):
    return dict(BTN_ADD, icon_only=True) if s9.is_mobile(bp) else BTN_ADD


def draw_section_head(pen, x, y, width, bp, count, add=False, add_state="normal"):
    """h2 „Mitglieder“ mit Zahl; rechts „Mitglied hinzufügen“, nur bei Unter-Teams (auf Mobil nur das Symbol)."""
    h = pen.text(x, y, "Mitglieder", "heading-h2", "text.primary")[1]
    tw = Pen().text(0, 0, "Mitglieder", "heading-h2", "text.primary")[0]
    pen.text(x + tw + T.px("space.2"), y, "(%d)" % count, "heading-h2", "text.secondary")
    if add:
        v = add_variant(bp)
        bw, bh = s9.button(Pen(), v, "normal", 0, 0)
        s9.button(pen, v, add_state, x + width - bw, y + (h - bh) / 2)
        h = max(h, bh)
    return h


def draw_invite_slot(pen, x, y, width):
    """Platz für den Abschnitt „Einladungslinks“ (Wireframe S52): gestrichelt, in der Oberfläche leer."""
    h = 2 * CONTROL
    pen.rect(x, y, width, h, stroke=T.color("border.default"), radius=T.px("radius.xl"), dashed=True)
    pen.centered(x, y, width, h, INVITE_SLOT, "body-s-regular", "text.muted")
    return h


def draw_hint(pen, x, y, width, text, color="text.secondary"):
    return pen.text(x, y, text, "body-s-regular", color, width=width)[1]


def draw_skeleton_rows(pen, x, y, width):
    """Vier Zeilen aus Initialenfläche und zwei Balken in {bg.muted}, darunter „Lädt …“ (role=status)."""
    muted = T.color("bg.muted")
    pad, pad_y = T.px("space.4"), T.px("space.3")
    row_h = AVATAR + 2 * pad_y
    pen.rect(x, y, width, row_h * SKELETON_ROWS, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    left = x + pad + AVATAR + T.px("space.3")
    bar_w = x + width - pad - left
    for n in range(SKELETON_ROWS):
        top = y + n * row_h
        if n:
            pen.line(x, top, x + width, top, T.color("border.default"))
        pen.rect(x + pad, top + pad_y, AVATAR, AVATAR, fill=muted, stroke=muted, radius=T.px("radius.lg"))
        pen.rect(left, top + pad_y + 4, bar_w * 0.6, T.px("space.4"), fill=muted, stroke=muted,
                 radius=T.px("radius.md"))
        pen.rect(left, top + pad_y + 4 + T.px("space.4") + T.px("space.2"), bar_w * 0.35, T.px("space.3"),
                 fill=muted, stroke=muted, radius=T.px("radius.md"))
    return row_h * SKELETON_ROWS + T.px("space.2") + pen.text(x, y + row_h * SKELETON_ROWS + T.px("space.2"),
                                                              "Lädt …", "body-s-regular", "text.muted")[1]


# --- Seiten ------------------------------------------------------------------

def centered_screen(parts_factory):
    """Seite im App-Rahmen (S9), Navigationspunkt Teams."""
    return s9.framed_screen(parts_factory, "teams")


def section(blocks, gap="space.3"):
    """Blöcke eines Abschnitts untereinander; jeder Block ist (pen, x, y) -> Höhe."""
    def draw(pen, x, y):
        top = y
        for n, block in enumerate(blocks):
            if n:
                y += T.px(gap)
            y += block(pen, x, y)
        return y - top
    return draw


def page(members, name=ROOT_TEAM, parent=None, add=False, last=False, more=0, notice=None, hint=None, invite=True,
         add_state="normal"):
    """Team-Seite: Rücklink, Titel, (Meldung), Abschnitt Mitglieder, Platz für Einladungslinks."""
    def factory(width, bp):
        parts = [draw_back, lambda pen, x, y: draw_title(pen, x, y, width, bp, name, parent)]
        if notice:
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, notice, True)[1])
        blocks = [lambda pen, x, y: draw_section_head(pen, x, y, width, bp, len(members) + more, add, add_state)]
        if not add and not last and invite:
            blocks.append(lambda pen, x, y: draw_hint(pen, x, y, width, ROOT_HINT))
        blocks.append(lambda pen, x, y: draw_member_list(pen, x, y, width, members, bp, last, more))
        if hint:
            blocks.append(lambda pen, x, y: draw_hint(pen, x, y, width, hint))
        parts.append(section(blocks))
        if invite:
            parts.append(lambda pen, x, y: draw_invite_slot(pen, x, y, width))
        return parts
    return factory


def page_loading(width, bp):
    def title(pen, x, y):
        muted = T.color("bg.muted")
        pen.rect(x, y, AVATAR, AVATAR, fill=muted, stroke=muted, radius=T.px("radius.lg"))
        pen.rect(x + AVATAR + T.px("space.3"), y + (AVATAR - 2 * T.px("space.4")) / 2, width * 0.5,
                 2 * T.px("space.4"), fill=muted, stroke=muted, radius=T.px("radius.md"))
        return AVATAR
    return [draw_back, title, lambda pen, x, y: draw_skeleton_rows(pen, x, y, width)]


def page_error(width, bp):
    return [draw_back, tl.error_block(width, LOAD_ERROR_TEXT, BTN_RETRY)]


def page_not_found(width, bp):
    def message(pen, x, y):
        h = pen.text(x, y, NOT_FOUND_TITLE, "heading-h1", "text.primary", width=width)[1] + T.px("space.3")
        return h + pen.text(x, y + h, NOT_FOUND_TEXT, "body-m-regular", "text.secondary", width=width)[1]
    return [draw_back, message]


def page_list_after_leave(width, bp):
    return [lambda pen, x, y: s9.draw_header(pen, x, y, width, bp),
            lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS,
                                            "Du hast das Team „%s“ verlassen." % SUB_TEAM, True)[1],
            lambda pen, x, y: s9.draw_team_list(pen, x, y, width)[1]]


# --- Anmerkungen -------------------------------------------------------------

PAGE_NOTE = (
    "Neue Seite /teams/[id] (Vorschlag), erreichbar aus der Teamliste und dem Team-Baum (der Teamname wird dort"
    " zum Link; der Link „Teams“ oben führt zurück). Navigationspunkt Teams bleibt aktiv. Später wächst die Seite:"
    " Team-Einstellungen (Ticket 349) bekommen dort einen eigenen Abschnitt, sie sind nicht Teil dieses Wireframes.")
TITLE_NOTE = (
    "Kopf: Initiale des Teams (S105, Avatar) und Teamname als h1 team-title ({typography.style.heading-h1}, auf Mobil"
    " {typography.style.heading-h2}, {text.primary}). Bei einem Unter-Team darunter team-parent „Unter-Team von"
    " Verband Mitte“ ({typography.style.body-s-regular}, {text.secondary}).")
LIST_NOTE = (
    "Abschnitt „Mitglieder“: h2 team-members-title mit Zahl in Klammern ({typography.style.heading-h2}, Zahl"
    " {text.secondary}); die Zahl zählt alle sichtbaren Personen einschließlich Gäste. Die Liste ist eine Karte"
    " ({bg.surface}, {border.default}, Ecken {radius.xl}, Zeilen mit Trennlinie) wie die Teamliste (S9). Zeile: Initiale"
    " der Person, Name ({typography.style.body-m-semibold}), darunter Abzeichen und Herkunft; Zeilenabstand innen"
    " {space.3}. Reihenfolge alphabetisch nach Anzeigename; die eigene Person steht nicht oben, sondern trägt das"
    " Abzeichen „Du“.")
ROWS_NOTE = (
    "Zeilenarten: direktes Mitglied (kein Zusatz, Aktion „Entfernen“); geerbtes Mitglied: Zusatz team-member-via"
    " „über Jugendkreis“ ({typography.style.caption}, {text.secondary}), keine Aktion; Team-Gast: Abzeichen"
    " team-member-guest „Gast“ (S105, neutral, {bg.muted}), Aktion „Entfernen“; die eigene Person: Abzeichen"
    " team-member-you „Du“ (S105, Marke, {bg.brand-subtle}), Aktion „Team verlassen“ mit Symbol log-out. Die"
    " Unterscheidung steht immer als Text, nie nur in Farbe.")
ACTION_NOTE = (
    "Aktionen sind Buttons sekundär (S105) mit sichtbarer Beschriftung, kein Papierkorb: „Entfernen“ trägt als"
    " aria-label team-member-remove mit dem Namen („Emma Brandt entfernen“), damit Screenreader die Zeilen"
    " unterscheiden. Ab Tablet rechts in der Zeile, auf Mobil unter dem Namen. Ein Klick öffnet den"
    " Bestätigungsdialog, nie wird direkt entfernt.")
ROOT_NOTE = (
    "Wurzel-Team: kein Button „Mitglied hinzufügen“. Statt dessen steht unter der Überschrift der Satz"
    " team-members-root-hint „Neue Mitglieder kommen über einen Einladungslink dazu.“ ({typography.style.body-s-regular},"
    " {text.secondary}); der Abschnitt „Einladungslinks“ darunter kommt in Wireframe S52 (Task 454), hier nur ein"
    " gestrichelter Platzhalter „Einladungslinks (S52)“ (Höhe 2 × {size.control}, {border.default}, {text.muted}).")


# --- Zustände (Zeilen im Rahmen) ---------------------------------------------

def screen(factory):
    return centered_screen(factory)


SCREENS = [
    dict(caption="Team-Seite · Zustand Normal (Wurzel-Team mit direkten, geerbten und Gast-Mitgliedern)",
         draw=screen(page(MEMBERS_ROOT)), page=True, notes=[
        PAGE_NOTE, TITLE_NOTE, LIST_NOTE, ROWS_NOTE, ACTION_NOTE, ROOT_NOTE,
        "Hier ist „Anna Albrecht“ (Du) direktes Mitglied von „Verband Mitte“: Sie darf „Emma Brandt“ und den Gast"
        " „Paul Neumann“ entfernen und selbst das Team verlassen. „Jonas Keller“, „Lena Vogt“ (über „Bezirk Nord“) und"
        " „Mia Sommer“ (über „Bezirk Süd“) sind über Unter-Teams Mitglied; sie lassen sich hier nicht entfernen,"
        " sondern nur im Unter-Team selbst.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (Unter-Team mit „Mitglied hinzufügen“)",
         draw=screen(page(MEMBERS_SUB, SUB_TEAM, ROOT_TEAM, add=True)), page=True, notes=[
        TITLE_NOTE,
        "Nur bei Unter-Teams: Button sekundär team-member-add „Mitglied hinzufügen“ mit plus rechts neben der"
        " Überschrift „Mitglieder“ (auf Mobil nur das Symbol, aria-label bleibt). Er öffnet den Dialog „Mitglied"
        " hinzufügen“ (Auswahl aus dem Oberteam, siehe unten). Der Satz zum Einladungslink entfällt hier, weil"
        " ein Unter-Team nur Gast-Links kennt; deren Abschnitt steht im Platzhalter (S52).",
        "Im Unter-Team gibt es keine geerbten Zeilen mit „über …“, solange es selbst keine Unter-Teams hat; hat es"
        " welche, erscheinen sie wie im Wurzel-Team.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (Mitglied eines Unter-Teams sieht das Oberteam)",
         draw=screen(page(MEMBERS_VIA)), page=True, notes=[
        "Wer nur im Unter-Team „Bezirk Nord“ Mitglied ist, ist über die Vererbung nach oben auch Mitglied von"
        " „Verband Mitte“ und sieht dessen Seite. Die eigene Zeile trägt „Du“ und „über Bezirk Nord“ und hat"
        " keine Aktion: Verlassen geht nur im Unter-Team, in dem die Mitgliedschaft liegt.",
        "Auch die geerbten Zeilen („Jonas Keller“ über „Bezirk Nord“, „Mia Sommer“ über „Bezirk Süd“) haben keine"
        " Aktion. Nur das direkte Mitglied „Emma Brandt“ hat „Entfernen“, weil jedes Mitglied Mitglieder"
        " entfernen darf (Story 53, Kriterium 1). Annahme zur Prüfung durch den Product Owner: Das gilt auch für"
        " Personen, die nur über ein Unter-Team Mitglied sind.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (lange Namen)", draw=screen(page(MEMBERS_LONG)), page=True, notes=[
        "Lange Namen brechen im Textblock um; Abzeichen, Herkunft und Aktion bleiben in der Zeile erreichbar."
        " Auf Mobil stehen Aktion und Abzeichen unter dem Namen. Namen werden nie abgeschnitten.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (viele Mitglieder, Grenze 500)",
         draw=screen(page(MEMBERS_MANY, more=MORE_COUNT)), page=True, notes=[
        "Es werden höchstens 500 Mitglieder gezeigt, danach eine Zeile team-members-more „und 612 weitere“"
        " ({typography.style.body-m-regular}, {text.muted}) ohne Aktion, wie bei S19. Die Zahl in der Überschrift ist die"
        " Gesamtzahl (hier 617). Aus Platzgründen sind nur fünf Namen gezeichnet. Wer nicht in den ersten 500 steht,"
        " lässt sich hier nicht entfernen; die Grenze ist eine Annahme aus Story 19, der Product Owner prüft sie.",
    ]),
    dict(caption="Team-Seite · Zustand Leer (nur man selbst)",
         draw=screen(page(MEMBERS_ALONE, last=True, hint=LAST_MEMBER_HINT)), page=True, notes=[
        "Leer heißt hier: nur die eigene Person, keine Gäste. Die Liste zeigt die eine Zeile mit „Du“. „Team"
        " verlassen“ ist deaktiviert ({bg.muted}, {text.muted}, {border.default}); der Hinweis team-members-last"
        " darunter ({typography.style.body-s-regular}, {text.secondary}, per aria-describedby mit dem Button"
        " verbunden) nennt den Grund und verweist auf „Team löschen“ in der Teamliste (Festlegung PO 2026-12-24:"
        " das letzte Mitglied kann nicht gehen). Es gibt keinen eigenen Leertext, die Liste ist nie ohne Zeile.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (letztes Mitglied, nur noch Gäste dabei)",
         draw=screen(page(MEMBERS_LAST, last=True, hint=LAST_MEMBER_HINT)), page=True, notes=[
        "Letztes Mitglied mit Gästen: „Team verlassen“ bleibt deaktiviert mit demselben Hinweis, die Gäste lassen"
        " sich weiter „Entfernen“. Offene Frage an den Product Owner: Zählen Gäste für „das letzte Mitglied“"
        " nicht mit (so ist es hier gezeichnet), oder reichen Gäste, damit die einzige Person mit Konto gehen darf?",
    ]),
    dict(caption="Team-Seite · Zustand Laden", draw=screen(page_loading), page=True, notes=[
        "Skelett wie in den Listen: Titel und Zeilen als Flächen in {bg.muted} (Ecken {radius.md} und {radius.lg}),"
        " darunter team-members-loading „Lädt …“ ({typography.style.body-s-regular}, {text.muted}, role=status), kein"
        " Spinner. Der Rücklink „Teams“ bleibt bedienbar. Der Teamname steht erst, wenn die Mitglieder da sind.",
    ]),
    dict(caption="Team-Seite · Zustand Fehler (Laden fehlgeschlagen)", draw=screen(page_error), page=True, notes=[
        "Alert Fehler team-members-error „Die Mitglieder konnten nicht geladen werden.“ ohne Schließen (S105,"
        " role=alert) und Button sekundär team-members-retry „Erneut versuchen“ mit refresh-cw, der nur die Seite neu"
        " lädt. Gilt für Netz- und Serverfehler; ein unbekanntes oder fremdes Team ist der nächste Zustand.",
    ]),
    dict(caption="Team-Seite · Zustand Ohne Berechtigung (Nichtmitglied oder Team gelöscht)",
         draw=screen(page_not_found), page=True, notes=[
        "Wer nicht Mitglied ist, sieht die Seite nicht: Der Server antwortet für ein fremdes, gelöschtes und ein"
        " nie vorhandenes Team gleich mit not_found; die Seite zeigt h1 team-not-found-title „Team nicht gefunden“ und"
        " team-not-found-text „Prüfe den Link oder wähle ein Team aus der Liste.“, ohne Hinweis, ob es das Team gibt"
        " (wie „Termin nicht gefunden“ in S239). Der Rücklink „Teams“ bleibt.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (nach „Entfernen“: Meldung, Liste ohne die Person)",
         draw=screen(page(MEMBERS_AFTER_REMOVE, notice="„Emma Brandt“ wurde aus dem Team entfernt.")), page=True,
         notes=[
        "Statusmeldung team-member-removed „„Emma Brandt“ wurde aus dem Team entfernt.“: Alert Erfolg mit"
        " Schließen (S105, role=status) über dem Abschnitt, Abstand {space.6}. Der Dialog ist zu, die Liste ist neu"
        " geladen und die Zahl in der Überschrift um eins kleiner. Der Fokus geht auf die Meldung, weil die Zeile mit"
        " dem ausgelösten Button nicht mehr existiert.",
    ]),
    dict(caption="Teamliste · Zustand Normal (nach „Team verlassen“)",
         draw=s9.framed_screen(page_list_after_leave, "teams"), page=True, notes=[
        "Nach dem Verlassen verschwindet die Team-Seite für die Person: Sie landet auf der Teamliste (S9) mit Alert"
        " Erfolg team-left „Du hast das Team „Bezirk Nord“ verlassen.“ (role=status, Schließen). Das Team steht"
        " nicht mehr in der Liste, wenn die Person es nur über diese Mitgliedschaft sah; war es ein Unter-Team,"
        " das das Oberteam sichtbar hielt, bleibt das Oberteam stehen (hier der Einfachheit halber nicht gezeichnet).",
    ]),
]

NOT_APPLICABLE = [
    "Team-Seite, Leer: gezeichnet als „nur man selbst“, weil die Liste nie ohne Zeile ist (wer die Seite sieht, ist"
    " Mitglied). Ohne Berechtigung: gezeichnet als „Team nicht gefunden“, die Seite hat keine Teilrechte (jedes"
    " Mitglied darf alles Gezeichnete, keine Rollen).",
]

REUSE = "\n".join([
    "Aus S9, S105 und S239 wiederverwendet: App-Rahmen, Seitenkopf der Teamliste, Teamliste, Avatar, Abzeichen"
    " (Marke, neutral), Alert, Button, Rücklink und Fehlerblock. Im Story-Wireframe gezeichnet, keine Komponenten:",
    "· Mitgliederzeile (Initiale, Name, Abzeichen und Herkunft, Aktion): kommt nur in dieser Liste vor; ähnlich zur"
    " Teamliste, aber mit eigenem Aufbau. Brauchen weitere Stories dasselbe Muster (etwa Gäste eines Termins), wird es"
    " dann nach S105 gehoben.",
    "· Skelett der Liste, Platzhalter „Einladungslinks“ (gestrichelt).",
    "· Fehlt im Symbolsatz (nichts erfunden): ein Symbol „search“ für das Suchfeld im Dialog „Mitglied hinzufügen“ und"
    " ein Symbol „user-minus“ für „Entfernen“. Das Suchfeld bleibt ohne Symbol, „Entfernen“ trägt nur den Text.",
    "· Keine neuen Tokens.",
])

CANVAS_NOTES = [
    "Story 53 „Mitglieder entfernen und Team verlassen“ (Ticket 53), Task 457. Zu sehen: die neue Team-Seite"
    " /teams/[id] mit Abschnitt „Mitglieder“ in allen Zuständen. Nicht Teil: Umsetzung der Oberfläche, neue Tokens,"
    " Einladungslinks (Wireframe S52, Task 454), Team-Einstellungen (Ticket 349).",
    "Festlegungen des Product Owners (2026-12-23/24): Die Liste zeigt direkte und über Unter-Teams geerbte Mitglieder"
    " sowie Team-Gäste; geerbte sind nicht entfernbar. Das letzte Mitglied kann nicht gehen und nicht entfernt werden."
    " Direktes Hinzufügen gibt es nur für Unter-Teams und nur aus dem Oberteam; Wurzel-Teams kommen per Link."
    " Benachrichtigt wird nach M-004: hinzugefügte Person; entfernte Person und übrige Mitglieder; beim Verlassen die"
    " übrigen Mitglieder.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „Du“ ist Anna Albrecht.",
    REUSE,
]


# --- Layout der Rahmen -------------------------------------------------------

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


def caption_height(sc, bp):
    lines = len(wrap(sc["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(sc, bp):
    return sc["draw"](Pen(), 0, 0, bp)


def notes_text(sc, bp):
    return "\n".join("· " + n for n in [s9.frame_line(bp, not sc.get("page"))] + sc["notes"])


def notes_height(sc, bp):
    return measure_text(notes_text(sc, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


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
    for sc, height in zip(SCREENS, heights):
        wf.text(x + FRAME_PADDING, row_y, sc["caption"], 16, 20, CHROME_TEXT, width=bp["width"] - 2 * FRAME_PADDING,
                frame=frame)
        top = row_y + caption_height(sc, bp)
        wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
        sc["draw"](pen, x, top, bp)
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, notes_text(sc, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = top + max(height, notes_height(sc, bp)) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S53-team-seite-mitglieder", "chronos-v3/designs/wireframes/generator/S53-team-seite-mitglieder.py")
    wf.text(0, 0, "S53 Team-Seite mit Mitgliederliste: Wireframe zu Ticket 53 (Task 457)", 28, 36, CHROME_TEXT)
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

"""Wireframe zu Story 52 „Per Team-Link einladen und beitreten“ (Task 454).

Dieses Skript ist die Quelle von S52-einladungslink-beitritt.excalidraw und S52-einladungslink-beitritt.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Zwei Teile: der Abschnitt „Einladungslinks“ auf der Team-Seite /teams/[id] (Rahmen, Titel, Mitgliederliste und Dialoge
aus S53-team-seite-mitglieder.py, Zeilen und Dialogbausteine der Links aus S50-termin-link-teilen.py) und die
Beitrittsseite /beitreten#token (Gast-Rahmen und Namensschritt aus S51-gastseite.py). Button, Alert, Abzeichen und
Dialog kommen aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S52-einladungslink-beitritt.py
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


s51 = load("S51-gastseite.py")
s53 = load("S53-team-seite-mitglieder.py")
s50 = load("S50-termin-link-teilen.py")
tl = s51.tl
s9 = s51.s9
s105 = s51.s105

T = s105.T
Pen = s105.Pen
CONTROL = s105.CONTROL

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

ROOT_TEAM = s53.ROOT_TEAM
SUB_TEAM = s53.SUB_TEAM
ME = "Anna Albrecht"
LOADING = "Lädt …"

BTN_JOIN_ACCOUNT = dict(PRIMARY, key="join-account", sample="Mit Konto beitreten", icon="circle-user")
BTN_JOIN_GUEST = dict(SECONDARY, key="join-guest", sample="Als Gast fortfahren", icon="arrow-right")
BTN_JOIN = dict(PRIMARY, key="join-submit", sample="Beitreten", icon="check")
BTN_TO_TEAM = dict(PRIMARY, key="join-to-team", sample="Zum Team", icon="arrow-right")
BTN_RETRY = dict(SECONDARY, key="join-retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_NAME_NEXT = dict(s51.BTN_NAME_NEXT, key="join-guest-name-submit")

NAME_SPEC_JOIN = dict(s51.NAME_SPEC, hint="Alle im Team können deinen Namen lesen.")
NAME_INTRO_ROOT = ("Sag uns, wie du heißt. Als Gast siehst du die Termine von %s und kannst antworten. Du brauchst"
                   " dafür kein Konto." % ROOT_TEAM)
NAME_INTRO_SUB = ("Sag uns, wie du heißt. Als Gast siehst du die Termine von %s und kannst antworten. Du brauchst"
                  " dafür kein Konto." % SUB_TEAM)

CHOICE_INTRO = "Du wurdest zu diesem Team eingeladen. Wie möchtest du beitreten?"
ACCOUNT_TEXT = ("Du meldest dich an und wirst Mitglied von %s: Du siehst die Termine, antwortest und legst selbst"
                " Termine an." % ROOT_TEAM)
GUEST_TEXT = "Ohne Konto: Du gibst nur deinen Namen an, siehst die Termine des Teams und kannst antworten. Mehr nicht."
SUB_NOTICE = ("Dieser Link ist nur für Gäste. Hast du ein Konto, bitte ein Mitglied des Teams, dich direkt"
              " hinzuzufügen.")
SUB_DENIED = ("Mit einem Konto kannst du über diesen Link nicht beitreten. Bitte ein Mitglied des Teams, dich direkt"
              " hinzuzufügen, oder fahre als Gast fort.")
ALREADY_TEXT = "Du bist schon Mitglied von %s." % ROOT_TEAM
JOINED_TEXT = "Du bist jetzt Mitglied von %s." % ROOT_TEAM
JOIN_ERROR = "Das hat nicht geklappt. Bitte versuche es noch einmal."
PREVIEW_ERROR = "Der Link konnte nicht geprüft werden. Bitte versuche es noch einmal."


# --- Bausteine der Beitrittsseite ---------------------------------------------------

title_style = s51.title_style
text_part = s51.text_part
button_part = s51.button_part
alert_part = s51.alert_part


def join_head(width, bp, team, intro, back=None):
    """Kopf: „Du bist eingeladen“, Teamname als h1, Einleitung; back: Rücklink zur Wahl."""
    def draw(pen, x, y):
        cy = y
        if back:
            cy += tl.draw_link(pen, x, cy, back, "chevron-left", icon_first=True)[1] + T.px("space.4")
        cy += pen.text(x, cy, "Du bist eingeladen", "body-s-semibold", "text.secondary", width=width)[1]
        cy += T.px("space.1")
        cy += pen.text(x, cy, team, title_style(bp), "text.primary", width=width)[1]
        if intro:
            cy += T.px("space.3")
            cy += pen.text(x, cy, intro, "body-m-regular", "text.secondary", width=width)[1]
        return cy - y
    return draw


def option_card(width, text, variant, state="normal"):
    """Karte mit Erklärung und Button: ein Weg zum Beitritt."""
    pad, gap = T.px("space.4"), T.px("space.3")
    inner = width - 2 * pad

    def body(pen, x, y):
        cy = y + pen.text(x, y, text, "body-s-regular", "text.secondary", width=inner)[1] + gap
        return cy + s9.button(pen, variant, state, x, cy)[1] - y

    def draw(pen, x, y):
        h = 2 * pad + body(Pen(), 0, 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        body(pen, x + pad, y + pad)
        return h
    return draw


def choice_page(width, bp, state="normal"):
    """Besucher mit Wurzel-Team-Link: zwei Wege."""
    busy = "deaktiviert" if state == "laden" else "normal"
    return [join_head(width, bp, ROOT_TEAM, CHOICE_INTRO),
            option_card(width, ACCOUNT_TEXT, BTN_JOIN_ACCOUNT, busy),
            option_card(width, GUEST_TEXT, BTN_JOIN_GUEST, busy)]


def sub_team_page(width, bp):
    """Besucher mit Unter-Team-Link: nur der Gast-Weg, erster Schritt ist der Name."""
    return s51.name_step(width, bp, SUB_TEAM, intro=NAME_INTRO_SUB, field=("normal", "", NAME_SPEC_JOIN),
                         alert=(ALERT_INFO, SUB_NOTICE))


def guest_name_page(width, bp):
    """Wurzel-Team, „Als Gast fortfahren“: Namensschritt wie S51 mit Rücklink zur Wahl."""
    return s51.name_step(width, bp, ROOT_TEAM, intro=NAME_INTRO_ROOT, back=True,
                         field=("normal", "", NAME_SPEC_JOIN))


def member_page(width, bp, button=BTN_JOIN, state="normal", alert=None, intro=None):
    """Angemeldet: Name der Person, Beitreten in einer Interaktion."""
    def who(pen, x, y):
        return pen.text(x, y, "Angemeldet als %s" % ME, "body-s-regular", "text.secondary", width=width)[1]
    parts = [join_head(width, bp, ROOT_TEAM, intro or "Du wurdest zu diesem Team eingeladen."), who]
    if alert:
        parts.append(alert_part(width, *alert))
    if button:
        parts.append(button_part(button, state))
    return parts


def denied_page(width, bp):
    """Angemeldet, Unter-Team-Link: Beitritt mit Konto abgelehnt, Hinweis und Gast-Weg."""
    return [join_head(width, bp, SUB_TEAM, None),
            alert_part(width, ALERT_WARNING, SUB_DENIED),
            button_part(BTN_JOIN_GUEST)]


def already_page(width, bp):
    return [join_head(width, bp, ROOT_TEAM, None),
            alert_part(width, ALERT_INFO, ALREADY_TEXT),
            button_part(BTN_TO_TEAM)]


def joined_page(width, bp):
    return [join_head(width, bp, ROOT_TEAM, None),
            alert_part(width, ALERT_SUCCESS, JOINED_TEXT),
            button_part(BTN_TO_TEAM)]


def loading_page(width, bp):
    return [text_part(width, LOADING, "body-s-regular", "text.muted")]


def preview_error_page(width, bp):
    return [tl.error_block(width, PREVIEW_ERROR, BTN_RETRY)]


def guest(factory):
    return s51.guest_screen(factory)


# --- Anmerkungen zur Beitrittsseite --------------------------------------------------

ENTRY_NOTE = (
    "Adresse /beitreten#token (Team-Link, ADR-007): eigene, schlanke Seite im Gast-Rahmen (S51), nur Logo in der"
    " Kopfzeile, ohne Navigation. Das Token steht im Fragment und geht nie an den Server außer in der Prüfung"
    " (team_link.preview) und beim Beitritt (team_link.redeem); es wird sofort mit history.replaceState aus der"
    " Adresszeile entfernt.")
CARD_NOTE = (
    "Jeder Weg ist eine Karte (card-soft: {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand"
    " {space.4}) mit Erklärung ({typography.style.body-s-regular}, {text.secondary}) und Button (Höhe {size.control});"
    " Abstand {space.6}. Die Erklärung sagt, was der Weg bedeutet, damit niemand ein Konto anlegt, der nur antworten"
    " will.")

JOIN_SCREENS = [
    dict(caption="Beitrittsseite · Zustand Laden (Link wird geprüft)", guest=True, page=True,
         draw=guest(loading_page), notes=[
        ENTRY_NOTE,
        "Sofort steht join-loading „Lädt …“ ({typography.style.body-s-regular}, {text.muted}, role=status), bis"
        " team_link.preview antwortet. Kein Spinner, keine Daten, kein Teamname vorher.",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (Besucher, Wurzel-Team: zwei Wege)", guest=True, page=True,
         draw=guest(choice_page), notes=[
        "Antwort der Prüfung: Teamname und Art des Links (Wurzel-Team: Konto oder Gast). Kopf: join-lead „Du bist"
        " eingeladen“ ({typography.style.body-s-semibold}, {text.secondary}), h1 mit dem Teamnamen"
        " ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2}, {text.primary}), join-intro"
        " „Du wurdest zu diesem Team eingeladen. Wie möchtest du beitreten?“ ({typography.style.body-m-regular},"
        " {text.secondary}). Der Server nennt nur den Teamnamen.",
        CARD_NOTE,
        "„Mit Konto beitreten“ (Button primär join-account mit circle-user): Weiterleitung zur Anmeldung (S29), danach"
        " die Bestätigung (Zustand „Angemeldet“ weiter unten). „Als Gast fortfahren“ (Button sekundär join-guest mit"
        " arrow-right): der Namensschritt wie in S51 (zwei Schritte weiter unten). Beide Wege sind gleich nah, damit sich"
        " niemand zum Konto gedrängt fühlt.",
        "Offene Frage an den PO und an Task 456: Das Token liegt im Fragment und geht bei der Weiterleitung zur"
        " Anmeldung verloren. Vorschlag: die Seite hält das Token in sessionStorage (nur bis zur Rückkehr, danach"
        " gelöscht) und stellt die Seite nach der Anmeldung her; die Alternative wäre, die Person den Link nach der"
        " Anmeldung noch einmal öffnen zu lassen (zusätzliche Interaktion).",
    ]),
    dict(caption="Beitrittsseite · Zustand Laden (Weiterleitung zur Anmeldung)", guest=True, page=True,
         draw=guest(lambda w, bp: choice_page(w, bp, "laden")), notes=[
        "Nach „Mit Konto beitreten“ sind beide Buttons deaktiviert ({bg.muted}, {text.muted}, {border.default}), bis"
        " der Browser zur Anmeldung wechselt. Kein eigener Text, das dauert nur einen Augenblick.",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (Besucher, Unter-Team: nur Gast)", guest=True, page=True,
         draw=guest(sub_team_page), notes=[
        "Ein Unter-Team-Link kennt nur den Gast-Weg (guests_only): keine Wahl, der Namensschritt ist die erste Seite,"
        " genau wie der Unter-Team-Link in S51. Über dem Feld steht der Alert Info join-guests-only „Dieser Link ist nur"
        " für Gäste. Hast du ein Konto, bitte ein Mitglied des Teams, dich direkt hinzuzufügen.“ (S105, ohne Schließen,"
        " role=status, Ersatzfarben wie dort vermerkt). Er erklärt, warum es nur einen Weg gibt, und nennt den Ausweg für Personen mit Konto"
        " (direktes Hinzufügen, Story 53).",
        "Alle Zustände des Namensschritts (leer, zu lang, Speichern, Fehler) gelten wie in S51.",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (Gast-Weg, Wurzel-Team: Name)", guest=True, page=True,
         draw=guest(guest_name_page), notes=[
        "Nach „Als Gast fortfahren“: Namensschritt wie in S51 mit Teamname und Rücklink join-back „Zurück“ mit"
        " chevron-left ({typography.style.nav}, {text.brand}) zur Wahl. Der Gast ist Mitglied nur dieses Teams, erbt nicht"
        " nach oben und darf lesen und die eigene Antwort setzen (Festlegung PO 2026-12-24). Danach folgen die Terminliste"
        " und die Termine des Gastes (S51, Team-Gast).",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (angemeldet: Beitreten in einer Interaktion)", guest=True, page=True,
         draw=guest(member_page), notes=[
        "Wer angemeldet ist (oder von der Anmeldung zurückkommt), sieht Kopf, die Zeile join-account-name „Angemeldet"
        " als Anna Albrecht“ ({typography.style.body-s-regular}, {text.secondary}) und den Button primär join-submit"
        " „Beitreten“ mit check: eine Interaktion bis zum Beitritt. Die Seite fragt nicht noch einmal nach dem Weg.",
        "Bleibt die Seite im Gast-Rahmen: Die Person ist noch nicht im Team, die Navigation der App würde Teams zeigen,"
        " die sie nicht hat. Nach dem Beitritt kommt der App-Rahmen mit der Team-Seite.",
    ]),
    dict(caption="Beitrittsseite · Zustand Laden (Beitritt läuft)", guest=True, page=True,
         draw=guest(lambda w, bp: member_page(w, bp, state="laden")), notes=[
        "Button im Zustand laden (S105: Text „Lädt …“, deaktiviert, aria-busy). Ein zweiter Klick tritt nicht ein"
        " zweites Mal bei.",
    ]),
    dict(caption="Beitrittsseite · Zustand Fehler (Beitritt fehlgeschlagen)", guest=True, page=True,
         draw=guest(lambda w, bp: member_page(w, bp, alert=(ALERT_ERROR, JOIN_ERROR))), notes=[
        "Netz- oder Serverfehler bei team_link.redeem: Alert Fehler join-error ohne Schließen (S105, role=alert) über dem"
        " Button; „Beitreten“ versucht es erneut. Ein Link, der inzwischen ungültig wurde, ist kein Fehler dieser Art"
        " (Seite „Dieser Link funktioniert nicht“).",
    ]),
    dict(caption="Beitrittsseite · Zustand Fehler (Beitritt mit Konto zu einem Unter-Team abgelehnt)", guest=True,
         page=True, draw=guest(denied_page), notes=[
        "Ein Beitritt mit Konto zu einem Unter-Team wird abgelehnt (Festlegung PO 2026-12-24). Das erkennt die Seite schon"
        " an der Prüfung (guests_only) und zeigt statt „Beitreten“ den Alert Warnung join-account-denied (S105, ohne"
        " Schließen, {bg.warning-subtle}, {text.warning}) mit dem Ausweg und den Button sekundär join-guest „Als Gast"
        " fortfahren“; er führt zum Namensschritt des Unter-Team-Links. Dieselbe Seite erscheint, wenn der Server den"
        " Beitritt trotzdem ablehnt (zum Beispiel weil ein Link verändert wurde).",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (bereits Mitglied)", guest=True, page=True,
         draw=guest(already_page), notes=[
        "Ist die angemeldete Person schon Mitglied, tritt sie nicht noch einmal bei: Alert Info join-already „Du bist"
        " schon Mitglied von Verband Mitte.“ (S105, ohne Schließen, role=status) und Button primär join-to-team „Zum"
        " Team“ mit arrow-right, der zur Team-Seite /teams/[id] führt. Kein Fehler, nichts wurde geändert.",
    ]),
    dict(caption="Beitrittsseite · Zustand Normal (Erfolg, Weiterleitung zum Team)", guest=True, page=True,
         draw=guest(joined_page), notes=[
        "Nach dem Beitritt: Alert Erfolg join-done „Du bist jetzt Mitglied von Verband Mitte.“ (S105, ohne Schließen,"
        " role=status) und Button primär join-to-team „Zum Team“. Die Seite leitet außerdem selbst zur Team-Seite weiter;"
        " der Button ist der Weg, falls die Weiterleitung nicht klappt oder Hilfstechnik die Meldung zuerst lesen soll."
        " Auf der Team-Seite erscheint die Person in der Mitgliederliste (S53).",
    ]),
    dict(caption="Beitrittsseite · Zustand Fehler (Link nicht prüfbar)", guest=True, page=True,
         draw=guest(preview_error_page), notes=[
        "Netz- oder Serverfehler bei team_link.preview: Alert Fehler join-preview-error ohne Schließen (role=alert) und"
        " Button sekundär join-retry „Erneut versuchen“ mit refresh-cw. Das Token wurde schon aus der Adresszeile"
        " entfernt und liegt im Seitenzustand; ein Neuladen führt zur einheitlichen Seite.",
    ]),
    dict(caption="Beitrittsseite · Zustand Ohne Berechtigung (Link ungültig, abgelaufen oder widerrufen)", guest=True,
         page=True, draw=guest(s51.uniform_error_page), notes=[
        "Eine einheitliche Seite für jeden unbrauchbaren Link (S51): widerrufen, abgelaufen (30 Tage) und unbekannt"
        " sehen gleich aus, ohne Teamname und ohne Hinweis auf den Grund; kein Button. Dieselbe Seite erscheint, wenn der"
        " Link während des Beitritts widerrufen wird.",
    ]),
]


# --- Abschnitt „Einladungslinks“ auf der Team-Seite -----------------------------------

BADGE_ACTIVE = s50.BADGE_ACTIVE
BADGE_EXPIRED = s50.BADGE_EXPIRED
BADGE_REVOKED = s50.BADGE_REVOKED

BTN_CREATE = dict(SECONDARY, key="invite-link-create", sample="Neuen Link erzeugen", icon="plus")
BTN_RETRY_LIST = s50.BTN_RETRY

# „Heute“ ist Donnerstag, der 24. Dezember 2026; ein Link gilt 30 Tage ab Erzeugung.
LINKS = [
    dict(by="Emma Brandt", created="22. Dez. 2026", note="Gültig bis 21. Jan. 2027", badge=BADGE_ACTIVE),
    dict(by="Jonas Keller", created="10. Dez. 2026", note="Gültig bis 9. Jan. 2027", badge=BADGE_ACTIVE),
    dict(by="Emma Brandt", created="2. Dez. 2026", note="Widerrufen am 9. Dez. 2026", badge=BADGE_REVOKED),
    dict(by="Jonas Keller", created="20. Nov. 2026", note="Abgelaufen am 20. Dez. 2026", badge=BADGE_EXPIRED),
]
LINKS_SUB = [dict(LINKS[0]), dict(LINKS[2])]

ROOT_HINT = ("Mit Konto wird man Mitglied dieses Teams, als Gast ohne Konto gehört man nur zu diesem Team und darf"
             " lesen und antworten. Ein Link gilt 30 Tage; vorher lässt er sich widerrufen. Gäste verlieren den Zugang, wenn der"
             " Link abläuft oder widerrufen wird.")
SUB_HINT = ("Nur Gäste: Der Link gibt keinen Zugang zum Oberteam, Mitglieder mit Konto fügst du direkt hinzu.")
CREATE_ERROR = "Der Link konnte nicht erzeugt werden. Bitte erneut versuchen."
REVOKED_NOTICE = "Der Link von Jonas Keller (erzeugt am 10. Dez. 2026) wurde widerrufen."


def create_variant(bp):
    return dict(BTN_CREATE, icon_only=True) if s9.is_mobile(bp) else BTN_CREATE


def draw_invite_head(pen, x, y, width, bp, state="normal"):
    """h2 „Einladungslinks“, rechts „Neuen Link erzeugen“ (auf Mobil nur das Symbol)."""
    h = pen.text(x, y, "Einladungslinks", "heading-h2", "text.primary")[1]
    v = create_variant(bp)
    bw, bh = s9.button(Pen(), v, "normal", 0, 0)
    s9.button(pen, v, state, x + width - bw, y + (h - bh) / 2)
    return max(h, bh)


def draw_skeleton_links(pen, x, y, width):
    """Zwei Zeilen aus Balken in {bg.muted}, darunter „Lädt …“ (role=status)."""
    muted = T.color("bg.muted")
    pad = T.px("space.4")
    row_h = 2 * pad + 3 * T.px("space.4") + 2 * T.px("space.2")
    for n in range(2):
        top = y + n * (row_h + T.px("space.3"))
        pen.rect(x, top, width, row_h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.xl"))
        for k, share in enumerate((0.45, 0.6, 0.35)):
            pen.rect(x + pad, top + pad + k * (T.px("space.4") + T.px("space.2")), (width - 2 * pad) * share,
                     T.px("space.4"), fill=muted, stroke=muted, radius=T.px("radius.md"))
    total = 2 * row_h + T.px("space.3")
    return total + T.px("space.2") + pen.text(x, y + total + T.px("space.2"), LOADING, "body-s-regular",
                                              "text.muted")[1]


def invite_block(width, bp, links, sub, mode="list", create_state="normal", revoke_state="normal", alert=None):
    """Abschnitt: Kopf, Hinweis (Wurzel oder Unter-Team), optional Meldung, dann Liste, Leer, Laden oder Fehler."""
    def draw(pen, x, y):
        top = y
        y += draw_invite_head(pen, x, y, width, bp, create_state) + T.px("space.3")
        y += s9.draw_alert(pen, x, y, width, ALERT_INFO, SUB_HINT if sub else ROOT_HINT, False)[1] + T.px("space.3")
        if alert:
            y += s9.draw_alert(pen, x, y, width, *alert)[1] + T.px("space.3")
        if mode == "list":
            y += s50.link_list(links, revoke_state)(pen, x, y, width)
        elif mode == "empty":
            y += s50.empty_block(pen, x, y, width)
        elif mode == "loading":
            y += draw_skeleton_links(pen, x, y, width)
        else:
            y += s50.retry_block(pen, x, y, width)
        return y - top
    return draw


def members_placeholder(pen, x, y, width):
    """Platz für den Abschnitt „Mitglieder“ (Wireframe S53): gestrichelt, in der Oberfläche die Mitgliederliste."""
    h = 2 * CONTROL
    pen.rect(x, y, width, h, stroke=T.color("border.default"), radius=T.px("radius.xl"), dashed=True)
    pen.centered(x, y, width, h, "Mitglieder (S53)", "body-s-regular", "text.muted")
    return h


def team_page(links, sub=False, members=False, **kwargs):
    """Team-Seite /teams/[id] im App-Rahmen: Rücklink, Titel, Mitglieder (Platzhalter oder gezeichnet), Einladungslinks."""
    name, parent = (SUB_TEAM, ROOT_TEAM) if sub else (ROOT_TEAM, None)

    def factory(width, bp):
        def member_part(pen, x, y):
            if not members:
                return members_placeholder(pen, x, y, width)
            m = s53.MEMBERS_ROOT[:3] + [s53.MEMBERS_ROOT[-1]]
            h = s53.draw_section_head(pen, x, y, width, bp, len(m))
            return h + T.px("space.3") + s53.draw_member_list(pen, x, y + h + T.px("space.3"), width, m, bp)
        return [s53.draw_back, lambda pen, x, y: s53.draw_title(pen, x, y, width, bp, name, parent), member_part,
                invite_block(width, bp, links, sub, **kwargs)]
    return s9.framed_screen(factory, "teams")


def page_denied(width, bp):
    return s53.page_not_found(width, bp)


PAGE_NOTE = (
    "Team-Seite /teams/[id] aus S53 (Rücklink „Teams“, Kopf mit Initiale und Teamname, Navigationspunkt Teams aktiv);"
    " dieser Wireframe ergänzt den Abschnitt „Einladungslinks“ unter „Mitglieder“. Der Abschnitt „Mitglieder“ ist hier"
    " nur als Platz „Mitglieder (S53)“ gezeichnet, in der Oberfläche steht dort die Mitgliederliste aus S53.")
HEAD_NOTE = (
    "Kopf: h2 invite-links-title „Einladungslinks“ ({typography.style.heading-h2}, {text.primary}), rechts Button"
    " sekundär invite-link-create „Neuen Link erzeugen“ mit plus (auf Mobil nur das Symbol, aria-label bleibt), wie"
    " „Mitglied hinzufügen“ in S53. Ein Klick erzeugt sofort einen Link und öffnet den Dialog „Neuer Link“ (Dialoge"
    " weiter unten); es gibt keine Rückfrage.")
HINT_NOTE = (
    "Hinweis darunter als Alert Info (S105, ohne Schließen, role=status; Ersatzfarben {bg.brand-subtle}, {border.brand},"
    " {text.info} wie dort vermerkt, {space.3} Abstand). Immer sichtbar, damit klar ist, was ein Link bewirkt, bevor man"
    " einen erzeugt. Wurzel-Team: invite-links-hint-root: Mit Konto wird man Mitglied dieses Teams, als Gast ohne Konto"
    " gehört man nur zu diesem Team und darf lesen und antworten; 30 Tage gültig, vorher widerrufbar; Gäste verlieren den Zugang, wenn er abläuft oder widerrufen wird (Vorschlag, siehe offene Frage im Dialog „Link widerrufen“).")
ROW_NOTE = (
    "Eine Zeile je Link wie in S50 (Karte {bg.surface}, {border.default}, {radius.xl}, {space.4}): Erzeuger"
    " ({typography.style.body-m-semibold}), „Erzeugt am“, „Gültig bis“ bzw. „Widerrufen am“ bzw. „Abgelaufen am“"
    " ({typography.style.body-s-regular}, {text.secondary}), darunter Abzeichen (Aktiv {bg.success-subtle}, Abgelaufen"
    " {bg.muted}, Widerrufen {bg.danger-subtle}; der Zustand steht immer als Text) und bei „Aktiv“ rechts Button"
    " sekundär invite-link-revoke „Widerrufen“. Sortiert nach Erzeugungsdatum, der neueste oben. Der Link selbst steht"
    " nicht da: Er ist nur beim Erzeugen sichtbar (in der Datenbank steht nur der Hash). „Gültig bis“ ist Erzeugung"
    " + 30 Tage.")
MEMBERS_NOTE = (
    "Beispiel mit gezeichneter Mitgliederliste (S53), damit die Reihenfolge der Seite sichtbar ist: Kopf, Mitglieder,"
    " Einladungslinks. Jedes Mitglied darf Links erzeugen und widerrufen (wie beim Termin-Link, S50); Gäste und"
    " Nichtmitglieder sehen die Seite nicht.")

TEAM_SCREENS = [
    dict(caption="Team-Seite · Zustand Normal (Wurzel-Team, Einladungslinks mit Mitgliederliste)",
         draw=team_page(LINKS, members=True), page=True, notes=[PAGE_NOTE, MEMBERS_NOTE, HEAD_NOTE, HINT_NOTE, ROW_NOTE]),
    dict(caption="Team-Seite · Zustand Normal (Unter-Team: Nur Gäste)",
         draw=team_page(LINKS_SUB, sub=True), page=True, notes=[
        "Unter-Team „Bezirk Nord“ (Oberteam „Verband Mitte“, Kopf wie in S53): Der Hinweis invite-links-hint-sub lautet"
        " „Nur Gäste: Der Link gibt keinen Zugang zum Oberteam, Mitglieder mit Konto fügst du direkt hinzu.“ Er steht"
        " im selben Alert Info über der Liste, damit er nicht übersehen wird; „Mitglieder mit Konto fügst du direkt"
        " hinzu“ verweist auf „Mitglied hinzufügen“ im Abschnitt „Mitglieder“ (S53), das nur bei Unter-Teams da ist.",
        "Der Rest ist wie beim Wurzel-Team: Liste, Zustände und Aktionen sind gleich, nur die Wirkung des Links"
        " (Gast statt Mitglied) steht anders im Hinweis. Die Links eines Unter-Teams gelten nur für dieses Team.",
    ]),
    dict(caption="Team-Seite · Zustand Leer (noch kein Link)",
         draw=team_page([], mode="empty"), page=True, notes=[
        "Statt der Liste invite-links-empty „Noch kein Link erzeugt.“ ({typography.style.body-m-regular},"
        " {text.muted}) im gestrichelten Rahmen wie in S50. Der Hinweis und „Neuen Link erzeugen“ bleiben, so ist"
        " der nächste Schritt klar. Bei einem Unter-Team ist es derselbe Zustand mit dem Hinweis „Nur Gäste“.",
    ]),
    dict(caption="Team-Seite · Zustand Laden (Links werden geladen)",
         draw=team_page([], mode="loading", create_state="deaktiviert"), page=True, notes=[
        "Skelett aus zwei Zeilen in {bg.muted} (Ecken {radius.md}) und invite-links-loading „Lädt …“"
        " ({typography.style.body-s-regular}, {text.muted}, role=status), kein Spinner. „Neuen Link erzeugen“ ist"
        " deaktiviert ({bg.muted}, {text.muted}, {border.default}), bis die Liste da ist: Ohne Liste wüsste niemand, welche"
        " Links es schon gibt. Mitglieder und Kopf der Seite sind schon da.",
    ]),
    dict(caption="Team-Seite · Zustand Fehler (Links nicht ladbar)",
         draw=team_page([], mode="error", create_state="deaktiviert"), page=True, notes=[
        "Alert Fehler invite-links-error „Die Links konnten nicht geladen werden.“ ohne Schließen (S105, role=alert) und"
        " darunter Button sekundär invite-link-retry „Erneut versuchen“ mit refresh-cw, der nur den Abschnitt neu lädt."
        " Die Mitglieder der Seite bleiben bedienbar; „Neuen Link erzeugen“ bleibt deaktiviert.",
    ]),
    dict(caption="Team-Seite · Zustand Laden (Link wird erzeugt)",
         draw=team_page(LINKS, create_state="laden", revoke_state="deaktiviert"), page=True, notes=[
        "Der Button zeigt button.loading „Lädt …“ (aria-busy); die „Widerrufen“-Buttons der Zeilen sind deaktiviert,"
        " damit nicht zugleich erzeugt und widerrufen wird. Danach öffnet der Dialog „Neuer Link“ mit dem Link.",
    ]),
    dict(caption="Team-Seite · Zustand Fehler (Erzeugen fehlgeschlagen)",
         draw=team_page(LINKS, alert=(ALERT_ERROR, CREATE_ERROR, False)), page=True, notes=[
        "Alert Fehler invite-link-create-error „Der Link konnte nicht erzeugt werden. Bitte erneut versuchen.“ ohne"
        " Schließen (role=alert) über der Liste; alle Bedienelemente sind wieder aktiv, „Neuen Link erzeugen“ versucht"
        " es erneut. Es wurde kein Link angelegt, die Liste ist unverändert.",
    ]),
    dict(caption="Team-Seite · Zustand Ohne Berechtigung (Nichtmitglied, Gast oder Team gelöscht)",
         draw=s9.framed_screen(page_denied, "teams"), page=True, notes=[
        "Wer nicht Mitglied ist, sieht die Seite und damit die Links nicht: Der Server antwortet für ein fremdes,"
        " gelöschtes und ein nie vorhandenes Team gleich, die Seite zeigt „Team nicht gefunden“ (S53). Auch ein"
        " Team-Gast sieht sie nicht: Er hat über den Link nur Lese- und Antwortrechte, keine Team-Seite. Es gibt keine"
        " Teilrechte: Jedes Mitglied darf Links erzeugen und widerrufen.",
    ]),
]

# --- Dialoge: Link erzeugt, Widerrufen ------------------------------------------------

paragraph = s53.paragraph
stack_body = s53.stack_body
alert_block = s53.alert_block
DIALOG_NOTE = s53.DIALOG_NOTE

BTN_DONE = s50.BTN_DONE
BTN_CLOSE = s50.BTN_CLOSE
BTN_KEEP = dict(s50.BTN_KEEP, key="invite-link-revoke-keep")
BTN_REVOKE_SUBMIT = s50.BTN_REVOKE_SUBMIT

# Das Fenster aus S50 zeigt den Link über diese Konstante; hier ist es eine Beitritts-Adresse (ADR-007).
s50.LINK_TEXT = "https://chronos.example/beitreten#7Hk2xQpL9mWc4TvRn8ZsYd3Jb6Ae"

CREATED_TITLE = "Neuer Link"
CREATED_ROOT = "Neuer Einladungslink für „%s“. Er gilt bis 23. Jan. 2027." % ROOT_TEAM
CREATED_SUB = "Neuer Gast-Link für „%s“. Er gilt bis 23. Jan. 2027." % SUB_TEAM
SHOWN_ONCE = s50.SHOWN_ONCE_TEXT
COPIED = s50.COPIED_TEXT
REVOKE_TITLE = "Link widerrufen?"
REVOKE_TEXT = ("Der Link von Jonas Keller (erzeugt am 10. Dez. 2026) funktioniert danach nicht mehr. Gäste, die über"
               " diesen Link beigetreten sind, verlieren den Zugang. Mitglieder mit Konto bleiben im Team.")
REVOKE_ERROR = "Der Link konnte nicht widerrufen werden. Bitte erneut versuchen."
DENIED_TEXT = ("Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Seite wird neu geladen.")


def created_dialog(text, variants, status=None):
    """Dialog mit dem neuen Link (nur jetzt sichtbar), Kopieren und Teilen; Aktion „Fertig“."""
    parts = [paragraph(text, "body-m-regular", "text.primary"), s50.link_box, alert_block(ALERT_WARNING, SHOWN_ONCE),
             s50.share_buttons(variants)]
    if status:
        parts.append(alert_block(ALERT_SUCCESS, status))
    return s53.dialog(CREATED_TITLE, stack_body(parts), [(BTN_DONE, "Fokus")], stacked=True)


def revoke_dialog(state="normal", alert=None):
    parts = [paragraph(REVOKE_TEXT, "body-m-regular", "text.primary")]
    if alert:
        parts.append(alert_block(ALERT_ERROR, alert))
    busy = state == "laden"
    return s53.dialog(REVOKE_TITLE, stack_body(parts), [(BTN_KEEP, "deaktiviert" if busy else "Fokus"),
                                                        (BTN_REVOKE_SUBMIT, state)], busy=busy, stacked=True)


def denied_dialog():
    return s53.dialog("Nicht mehr möglich", stack_body([alert_block(ALERT_WARNING, DENIED_TEXT)]),
                      [(BTN_CLOSE, "normal")], stacked=True)


DIALOG_SCREENS = [
    dict(caption="Dialog Neuer Link · Zustand Normal (Wurzel-Team, mit Teilen)",
         draw=created_dialog(CREATED_ROOT, [s50.BTN_COPY, s50.BTN_SHARE]), notes=[
        DIALOG_NOTE,
        "Öffnet sich, sobald „Neuen Link erzeugen“ gelungen ist. Titel invite-link-created-title „Neuer Link“"
        " ({typography.style.heading-h2}), Text invite-link-created-root nennt Team und Ablauf (30 Tage), darunter"
        " der Link vollständig und umbrechend in einer Fläche {bg.muted} ({border.default}, {radius.xl}), markierbar;"
        " das Token steht im Fragment (ADR-007), die Adresse ist /beitreten#token.",
        "Alert Warnung (role=status) invite-link-shown-once „Dieser Link wird nur jetzt angezeigt. Kopiere ihn, bevor"
        " du den Dialog schließt.“: In der Datenbank steht nur der Hash. Button primär invite-link-copy „Kopieren“ mit"
        " copy und Button sekundär invite-link-share „Teilen“ mit share-2 (Web Share, wo vorhanden), auf Mobil"
        " untereinander, wenn sie nicht nebeneinander passen. Aktion: Button sekundär invite-link-done „Fertig“"
        " (Fokus beim Öffnen); danach steht der Link als „Aktiv“ oben in der Liste, der Fokus liegt auf dem Abschnitt.",
        "Alles wie im Dialog „Link teilen“ aus S50 (Bausteine geteilt); nur Text und Anlass unterscheiden sich.",
    ]),
    dict(caption="Dialog Neuer Link · Zustand Normal (Unter-Team, Gast-Link)",
         draw=created_dialog(CREATED_SUB, [s50.BTN_COPY, s50.BTN_SHARE]), notes=[
        DIALOG_NOTE,
        "Bei einem Unter-Team nennt der Text invite-link-created-sub „Gast-Link“, damit klar ist, dass über diesen"
        " Link niemand mit Konto beitritt. Alles andere ist gleich.",
    ]),
    dict(caption="Dialog Neuer Link · Zustand Normal (kopiert, ohne Web Share)",
         draw=created_dialog(CREATED_ROOT, [s50.BTN_COPIED], COPIED), notes=[
        DIALOG_NOTE,
        "Nach „Kopieren“ wechselt der Button zu invite-link-copied „Kopiert“ mit check, und die Statusmeldung"
        " invite-link-copied-status „Link kopiert.“ (Alert Erfolg, role=status) bestätigt es auch für Hilfstechnik."
        " Wo das Gerät Web Share nicht kennt, fehlt „Teilen“. Schlägt das Kopieren fehl, bleibt der Link markierbar und"
        " die Meldung invite-link-copy-failed lautet „Kopieren nicht möglich. Markiere den Link und kopiere ihn von"
        " Hand.“ (wie S50).",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Normal (Bestätigung)", draw=revoke_dialog(), notes=[
        DIALOG_NOTE,
        "„Widerrufen“ in einer Zeile öffnet diese Bestätigung. Titel invite-link-revoke-title „Link widerrufen?“, Text"
        " invite-link-revoke-text nennt Erzeuger und Erzeugungsdatum (der Link selbst ist nicht sichtbar) und die"
        " Folge: Der Link funktioniert nicht mehr, Gäste, die über ihn beigetreten sind, verlieren den Zugang"
        " (Mitgliedschaft zählt nur bei gültigem Link, S51), Mitglieder mit Konto bleiben. Bei einem Unter-Team entfällt der"
        " letzte Satz, weil dort niemand mit Konto über einen Link beitritt.",
        "Aktionen: Button sekundär invite-link-revoke-keep „Link behalten“ (Fokus beim Öffnen, nicht auf der"
        " Gefahr-Aktion) und Button Gefahr invite-link-revoke-submit „Link widerrufen“ ({bg.danger}, {text.on-brand})."
        " Danach steht die Zeile als „Widerrufen“ in der Liste (nächster Zustand).",
        "Offene Frage an den PO: Dass Gäste mit dem Link den Zugang verlieren, folgt aus der Festlegung, dass der Link"
        " 30 Tage gilt und widerrufbar ist (Task 447); gezeichnet ist es als Folge, die der Text offen nennt.",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Laden (Widerrufen läuft)", draw=revoke_dialog("laden"), notes=[
        DIALOG_NOTE,
        "Gefahr-Button zeigt button.loading „Lädt …“ (aria-busy), „Link behalten“ und der Schließen-Knopf sind"
        " deaktiviert; Escape und Wischen wirken nicht.",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Fehler (Widerrufen fehlgeschlagen)",
         draw=revoke_dialog(alert=REVOKE_ERROR), notes=[
        DIALOG_NOTE,
        "Alert Fehler invite-link-revoke-error ohne Schließen (role=alert) unter dem Text; der Dialog bleibt offen, alles"
        " ist wieder bedienbar, „Link widerrufen“ versucht es erneut. Der Link gilt weiter, bis es gelingt.",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Ohne Berechtigung (Mitgliedschaft oder Team weg)",
         draw=denied_dialog(), notes=[
        DIALOG_NOTE,
        "Fällt die Mitgliedschaft weg oder wird das Team gelöscht, während ein Dialog offen ist, antwortet der Server"
        " gleich für beides: Alert Warnung invite-link-denied (S105, ohne Schließen, {bg.warning-subtle},"
        " {text.warning}) und nur „Schließen“ (Titel invite-link-denied-title „Nicht mehr möglich“, neutral für beide Dialoge); danach lädt die Seite neu und zeigt „Team nicht gefunden“. Gilt ebenso"
        " für den Dialog „Neuer Link“.",
    ]),
    dict(caption="Team-Seite · Zustand Normal (nach „Widerrufen“: Meldung, Zeile widerrufen)",
         draw=team_page([LINKS[0], dict(LINKS[1], note="Widerrufen am 24. Dez. 2026", badge=BADGE_REVOKED)]
                        + LINKS[2:], alert=(ALERT_SUCCESS, REVOKED_NOTICE, True)), page=True, notes=[
        "Statusmeldung invite-link-revoked „Der Link von Jonas Keller (erzeugt am 10. Dez. 2026) wurde widerrufen.“"
        " (Alert Erfolg mit Schließen, role=status) über der Liste; die Zeile trägt „Widerrufen am“ und das Abzeichen"
        " „Widerrufen“, der Button entfällt. Der Fokus geht auf die Meldung, weil der auslösende Button nicht mehr"
        " existiert. Das Widerrufen steht im Änderungsverlauf.",
    ]),
]

SCREENS = TEAM_SCREENS + DIALOG_SCREENS + JOIN_SCREENS


# --- Ende der Zustände --------------------------------------------------------------

NOT_APPLICABLE = [
    "Beitrittsseite, Leer: nicht zutreffend. Die Seite zeigt immer den Teamnamen und die Wege; eine Seite ohne Inhalt"
    " ist ein ungültiger Link (Ohne Berechtigung).",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button, Alert, Abzeichen, Dialog und Bottom Sheet, Logo,"
    " Eingabefeld; aus S50 Zeile eines Links und Fläche für den neuen Link; aus S51 Gast-Rahmen und Namensschritt;"
    " aus S53 Seitenrahmen, Kopf und Dialograhmen. Im Wireframe gezeichnet, keine Komponenten: Karte „Weg zum Beitritt“"
    " (Erklärung und Button, nur auf der Beitrittsseite), Abschnittskopf „Einladungslinks“ mit Aktion und das Skelett"
    " der Linkzeilen.",
    "· Fehlt im Symbolsatz (nichts erfunden): „log-in“ für „Mit Konto beitreten“ (stattdessen circle-user).",
    "· Keine neuen Tokens.",
])

CANVAS_NOTES = [
    "Story 52 „Per Team-Link einladen und beitreten“ (Ticket 52), Task 454. Zu sehen: der Abschnitt „Einladungslinks“"
    " auf der Team-Seite /teams/[id] (Wurzel-Team und Unter-Team; Liste, Erzeugen mit Kopieren und Teilen, Widerrufen"
    " mit Bestätigung) und die Beitrittsseite /beitreten#token (Besucher mit Konto oder als Gast, angemeldet, bereits"
    " Mitglied, Erfolg, ungültiger Link). Nicht Teil: Umsetzung der Oberfläche, neue Tokens, Mitgliederliste (Wireframe"
    " S53), Termin-Gastlink (Wireframe S50), Gast-Oberfläche nach dem Namensschritt (Wireframe S51).",
    "Festlegungen des Product Owners (2026-12-23/24): Zwei Linkarten, je Ziel mehrere gleichzeitig, nur beim Erzeugen"
    " sichtbar (Datenbank: Hash). Team-Link: gilt 30 Tage, vorher widerrufbar; Wurzel-Team: Beitritt mit Konto oder Gast"
    " ohne Konto (nur dieses Team, nicht nach oben), Unter-Team: nur Gast-Link, Beitritt mit Konto wird abgelehnt."
    " Gäste lesen und setzen die eigene Antwort, sonst nichts. Abweichung vom Ticket: Der Satz „Beitritt mit Konto macht"
    " volles Mitglied (inklusive Unter-Teams)“ ist durch die Entscheidung des PO vom 2026-12-24 („keine Vererbung"
    " zwischen Teams“, Kommentar an Feature 49) überholt; der Wireframe sagt nur „Mitglied dieses Teams“.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „Du“ ist Anna Albrecht.",
    REUSE,
]


def layout_line(screen, bp):
    if screen.get("guest"):
        return s51.layout_line(screen, bp)
    return s9.frame_line(bp, "Dialog" in screen["caption"], "teams", screen.get("column", "{size.content-max}"))


tl.layout_line = layout_line


def main():
    tl.write_wireframe("S52-einladungslink-beitritt", "S52 Einladungslink und Beitrittsseite: Wireframe zu Ticket 52"
                       " (Task 454)", CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

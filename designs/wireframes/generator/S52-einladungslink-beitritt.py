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

SCREENS = [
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


# --- Ende der Zustände --------------------------------------------------------------

NOT_APPLICABLE = [
    "Beitrittsseite, Leer: nicht zutreffend. Die Seite zeigt immer den Teamnamen und die Wege; eine Seite ohne Inhalt"
    " ist ein ungültiger Link (Ohne Berechtigung).",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button, Alert, Logo, Eingabefeld; aus S51 der Gast-Rahmen und der"
    " Namensschritt. Im Wireframe gezeichnet, keine Komponenten: Karte „Weg zum Beitritt“ (Erklärung und Button),"
    " sie kommt nur auf dieser Seite vor.",
    "· Fehlt im Symbolsatz (nichts erfunden): „log-in“ für „Mit Konto beitreten“ (stattdessen circle-user).",
    "· Keine neuen Tokens.",
])

CANVAS_NOTES = [
    "Story 52 „Per Team-Link einladen und beitreten“ (Ticket 52), Task 454. Zu sehen: die Beitrittsseite"
    " /beitreten#token. Nicht Teil: Umsetzung der Oberfläche, neue Tokens.",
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

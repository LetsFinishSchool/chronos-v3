"""Wireframe zu Story 54 „Gast-Identität ins Konto übernehmen“ (Task 464).

Dieses Skript ist die Quelle von S54-konto-uebernehmen.excalidraw und S54-konto-uebernehmen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Zwei Teile: der ruhige Hinweis „Konto anlegen und Antworten übernehmen“ auf der Terminseite des Gastes (Gast-Rahmen,
Terminseite, Antwort und Übersicht aus S51-gastseite.py) und die Seite nach der Anmeldung, auf der die Antworten
übernommen werden. Zum Schluss die Terminseite des Kontos (App-Rahmen, Angaben, Antwort und Übersicht aus S239 und S51).
Button, Alert und Karte kommen aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S54-konto-uebernehmen.py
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
tl = s51.tl
s9 = s51.s9
s18 = s51.s18
sd = s51.sd
s105 = s51.s105

T = s105.T
Pen = s105.Pen

SECONDARY = s105.BUTTON_VARIANTS[1]
PRIMARY = s105.BUTTON_VARIANTS[0]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

TEAM_NAME = s51.TEAM_NAME
EVENT = s51.EVENT
TEAM_EVENT = s51.TEAM_EVENT
YES = s18.YES
ME = "Anna Albrecht"
LOADING = s51.LOADING

BTN_CLAIM = dict(SECONDARY, key="claim-start", sample="Konto anlegen", icon="circle-user")
BTN_CONNECT = dict(SECONDARY, key="claim-connect", sample="Konto verbinden", icon="link")
BTN_ADD = dict(PRIMARY, key="claim-add", sample="Zu meinem Konto hinzufügen", icon="plus")
BTN_STAY_GUEST = dict(SECONDARY, key="claim-stay-guest", sample="Als Gast weitermachen", icon="arrow-right")
BTN_OPEN_APPOINTMENT = dict(PRIMARY, key="claim-open-appointment", sample="Termin öffnen", icon="arrow-right")
BTN_OPEN_TEAM = dict(PRIMARY, key="claim-open-team", sample="Zum Team", icon="arrow-right")
BTN_HOME = dict(SECONDARY, key="claim-home", sample="Zur Startseite", icon="arrow-right")
BTN_RETRY = dict(SECONDARY, key="claim-retry", sample="Erneut versuchen", icon="refresh-cw")

CARD_TITLE = "Konto anlegen und Antworten übernehmen"
CARD_TEXT_APPOINTMENT = ("Mit einem Konto behältst du deine Antworten, auch wenn du den Link verlierst, und kannst"
                         " diesen Termin weiter öffnen.")
CARD_TEXT_TEAM = "Mit einem Konto wirst du Mitglied von %s und behältst deine Antworten." % TEAM_NAME
CARD_HAS_ACCOUNT = ("Du hast schon ein Konto? Verbinde es: Du meldest dich an, bestätigst, und dieser Termin gehört zu"
                    " deinem Konto. Du bleibst dabei Gast, nicht Mitglied des Teams.")
CARD_UNCHANGED = ("Ohne Konto bleibt alles, wie es ist: Dein Name und deine Antworten bleiben als Gast gespeichert."
                  " Wer sich anmeldet oder verbindet, gibt den Gast-Link dabei auf.")
CARD_CANCELLED = "Die Anmeldung wurde abgebrochen. Du bist weiterhin Gast, nichts hat sich geändert."
CARD_ERROR = "Das hat nicht geklappt. Bitte versuche es noch einmal."

DONE = "Deine Antworten wurden übernommen."
DONE_TEAM = "Du bist jetzt Mitglied von %s. %s" % (TEAM_NAME, DONE)
CLAIM_OPEN = ("Du kannst den Termin weiter öffnen. Er steht dir bis 30 Tage nach seinem Ende offen; Mitglied des"
              " Teams bist du dadurch nicht.")
CLAIM_CONFLICT = ("Für diesen Termin hattest du mit deinem Konto schon geantwortet. Diese Antwort bleibt bestehen,"
                  " deine Antwort als Gast wurde nicht übernommen.")
CLAIM_CONFLICT_TEAM = ("Deine Antworten wurden übernommen, bis auf eine: Bei „Elternabend Winterfahrt“ hattest du mit"
                       " deinem Konto schon geantwortet. Diese Antwort bleibt bestehen.")
CLAIM_NOTHING = ("Der Termin gehört jetzt zu deinem Konto. Es gab nichts zu übernehmen: Als Gast hattest du noch nicht"
                 " geantwortet.")
ADD_TEXT = ("Dieser Termin wurde dir als Gast geschickt. Füge ihn deinem Konto hinzu: Du siehst ihn dann auch"
            " angemeldet und kannst deine eigene Antwort setzen. Du bleibst Gast, nicht Mitglied des Teams.")
ADD_ANSWERED = "Deine bisherige Antwort als Gast: Zusage. Sie wird mit übernommen."
ADD_UNANSWERED = "Du hast als Gast noch nicht geantwortet. Hinzufügen kannst du den Termin trotzdem."
ADD_HAVE = "Dieser Termin ist schon in deinem Konto. Du musst nichts tun."
ADD_ERROR = "Das hat nicht geklappt. Bitte versuche es noch einmal."
CLAIM_ERROR = "Die Übernahme hat nicht geklappt. Deine Antworten als Gast sind unverändert."
CLAIM_GONE = ("Diese Übernahme ist nicht mehr möglich. Dein Gast-Zugang wurde schon übernommen oder durch einen"
              " neuen Link ersetzt.")
ACCESS_NOTICE = ("Du hast Zugang zu diesem Termin bis 30 Tage nach seinem Ende. Du siehst ihn und kannst deine eigene"
                 " Antwort ändern; das Team siehst du nicht.")


# --- Hinweis auf der Terminseite des Gastes ---------------------------------------------

def claim_card(text, state="normal"):
    """Ruhige Karte unter der Terminseite: Überschrift, Erklärung, zwei sekundäre Buttons (neues Konto, bestehendes
    Konto verbinden), Hinweis „bleibt unverändert“.

    state: normal, laden (Weiterleitung zur Anmeldung), fehler (Rückkehr-Token nicht geholt), abgebrochen."""
    def draw(pen, x, y, width):
        pad, gap = T.px("space.4"), T.px("space.3")
        inner = width - 2 * pad

        def body(p, bx, by):
            cy = by + p.text(bx, by, CARD_TITLE, "heading-h3", "text.primary", width=inner)[1] + gap
            if state == "abgebrochen":
                cy += s9.draw_alert(p, bx, cy, inner, ALERT_INFO, CARD_CANCELLED, False)[1] + gap
            cy += p.text(bx, cy, text, "body-s-regular", "text.secondary", width=inner)[1] + gap
            if state == "fehler":
                cy += s9.draw_alert(p, bx, cy, inner, ALERT_ERROR, CARD_ERROR, False)[1] + gap
            busy = "laden" if state == "laden" else "normal"
            cy += s9.button(p, BTN_CLAIM, busy, bx, cy)[1] + gap
            cy += p.text(bx, cy, CARD_HAS_ACCOUNT, "body-s-regular", "text.secondary", width=inner)[1] + gap
            cy += s9.button(p, BTN_CONNECT, busy, bx, cy)[1] + gap
            p.line(bx, cy, bx + inner, cy, T.color("border.default"))
            cy += gap
            cy += p.text(bx, cy, CARD_UNCHANGED, "body-s-regular", "text.secondary", width=inner)[1]
            return cy - by

        h = 2 * pad + body(Pen(), 0, 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        body(pen, x + pad, y + pad)
        return h
    return draw


def terminseite(item, data, card, back=False):
    """Terminseite des Gastes wie in S51 mit der Karte statt des Platzes „Konto anlegen“."""
    def factory(width, bp):
        def body(pen, x, y):
            main = [s51.facts_block(item), s51.answer_block(s18.state(sel=YES)), card]
            side = [s51.overview_block(data)]
            if not sd.is_desktop(bp):
                return sd.draw_column(pen, x, y, width, main + side)
            gap = T.px("space.4")
            main_w = sd.main_width(width, bp)
            return max(sd.draw_column(pen, x, y, main_w, main),
                       sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, side))
        return [s51.guest_head(width, bp, item, back), body]
    return s51.page_screen(factory)


# --- Seite nach der Anmeldung ----------------------------------------------------------

def claim_head(width, bp):
    def draw(pen, x, y):
        h = pen.text(x, y, "Angemeldet als %s" % ME, "body-s-regular", "text.secondary", width=width)[1]
        h += T.px("space.1")
        return h + pen.text(x, y + h, "Antworten übernehmen", s51.title_style(bp), "text.primary", width=width)[1]
    return draw


def claim_page(*parts):
    """Gast-Rahmen mit Kopf und den Teilen; jeder Teil ist ein Zeichner (pen, x, y) oder ein Baustein aus S51."""
    def factory(width, bp):
        return [claim_head(width, bp)] + [part(width) for part in parts]
    return s51.guest_screen(factory)


def alert(variant, text):
    return lambda width: s51.alert_part(width, variant, text)


def text(content, color="text.secondary", style="body-m-regular"):
    return lambda width: s51.text_part(width, content, style, color)


def button(variant, state="normal"):
    return lambda width: s51.button_part(variant, state)


def conflict_list(width):
    """Zwei Termine des Team-Gastes: einer übernommen, einer blieb beim Konto."""
    rows = [("Winterfahrt", "Deine Zusage wurde übernommen."),
            ("Elternabend Winterfahrt", "Dein Konto hatte schon geantwortet, diese Antwort bleibt.")]

    def draw(pen, x, y):
        cy = y
        for n, (title, result) in enumerate(rows):
            if n:
                pen.line(x, cy + T.px("space.2"), x + width, cy + T.px("space.2"), T.color("border.default"))
                cy += T.px("space.2") * 2 + 1
            cy += pen.text(x, cy, title, "body-m-semibold", "text.primary", width=width)[1]
            cy += pen.text(x, cy, result, "body-s-regular", "text.secondary", width=width)[1]
        return cy - y
    return draw


def add_head(width, bp):
    """Kopf der Bestätigungsseite: Angemeldet als …, Titel „Termin zu deinem Konto hinzufügen“."""
    def draw(pen, x, y):
        h = pen.text(x, y, "Angemeldet als %s" % ME, "body-s-regular", "text.secondary", width=width)[1]
        h += T.px("space.1")
        return h + pen.text(x, y + h, "Termin zu deinem Konto hinzufügen", s51.title_style(bp), "text.primary",
                            width=width)[1]
    return draw


def add_summary(item):
    """Karte mit Datumskachel-freier Kurzangabe des Termins (Titel, Team, Zeit)."""
    def part(width):
        def draw(pen, x, y):
            pad, gap = T.px("space.4"), T.px("space.1")
            inner = width - 2 * pad
            body = [(item["title"], "body-m-semibold", "text.primary"),
                    ("%s · %s" % (item["team"], item["time"]), "body-s-regular", "text.secondary")]
            h = 2 * pad + sum(Pen().text(0, 0, t, st, c, width=inner)[1] for t, st, c in body) + gap
            pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                     radius=T.px("radius.2xl"))
            cy = y + pad
            for t, st, c in body:
                cy += pen.text(x + pad, cy, t, st, c, width=inner)[1] + gap
            return h
        return draw
    return part


def add_page(*parts, state="normal"):
    """Gast-Rahmen für einen angemeldeten Besucher des Gastlinks (oder nach der Anmeldung): Kopf, Termin, Teile."""
    def factory(width, bp):
        return [add_head(width, bp)] + [part(width) for part in parts]
    return s51.guest_screen(factory)


# --- Terminseite des Kontos -------------------------------------------------------------

ROW_ACCOUNT = {key: [(name.replace("Anna Berg", ME), name in s51.GUEST_PEERS) for name, _ in names]
               for key, names in s51.ROW_YES.items()}


def account_appointment(item, data):
    """Konto mit Termin-Zugang im App-Rahmen: Angaben, Antwort, Übersicht; ohne Aktionen und ohne Teamlink."""
    def factory(width, bp):
        def notice(pen, x, y):
            return s9.draw_alert(pen, x, y, width, ALERT_INFO, ACCESS_NOTICE, False)[1]

        def body(pen, x, y):
            main = [s51.facts_block(item), s51.answer_block(s18.state(sel=YES))]
            side = [s51.overview_block(data)]
            if not sd.is_desktop(bp):
                return sd.draw_column(pen, x, y, width, main + side)
            gap = T.px("space.4")
            main_w = sd.main_width(width, bp)
            return max(sd.draw_column(pen, x, y, main_w, main),
                       sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, side))
        return [lambda pen, x, y: sd.draw_head(pen, x, y, width, bp, item), notice, body]
    return s9.framed_screen(factory, active="termine", max_width=s51.WIDE)


# --- Zustände -----------------------------------------------------------------------

CLAIM_NOTE = (
    "Übernahme (Task 465, Operation guest.claim aus Task 463): Der Gast legt über denselben Link ein Konto an. Vor der"
    " Weiterleitung holt die Seite den Rückkehr-Token (POST /guest/return-link), hält ihn in sessionStorage und löscht ihn"
    " nach der Übernahme; nach der Anmeldung ruft sie guest.claim damit auf. Das Token im Fragment des Gast-Links wird"
    " dazu nicht noch einmal gebraucht.")

SCREENS = [
    dict(caption="Hinweis · Terminseite des Gastes (Termin-Link) · Zustand Normal",
         draw=terminseite(EVENT, s51.ROW_YES, claim_card(CARD_TEXT_APPOINTMENT)), page=True, column=s51.WIDE_COLUMN,
         notes=[
        "Auf der Gastseite (S51) ersetzt die Karte „Konto anlegen und Antworten übernehmen“ den bisherigen Platz am Ende"
        " der Seite, nach Angaben, Antwort und Übersicht. Ruhig: Karte card-soft ({bg.surface}, Rahmen {border.default},"
        " Ecken {radius.2xl}, Innenabstand {space.4}), kein Banner, nichts über der Antwort, damit die Antwort"
        " (QA-005) im Vordergrund bleibt. Die Karte erscheint erst, wenn der Gast einen Namen hat.",
        "Texte: claim-title (h3, {typography.style.heading-h3}, {text.primary}), claim-text, claim-has-account und"
        " claim-unchanged ({typography.style.body-s-regular}, {text.secondary}), Trenner {border.default}. Button"
        " sekundär claim-start „Konto anlegen“ mit circle-user (S105, Höhe {size.control}), bewusst nicht primär.",
        "Ohne Registrierung bleibt die Gast-Identität unverändert: Der letzte Absatz sagt es offen (kein Druck, kein"
        " Ablauf, keine Frist). Name, Antworten, Cookie und Rückkehr-Link bleiben, solange der Gast den Link nicht"
        " aufgibt. Wer sich anmeldet, gibt den Gast-Link auf (der Rückkehr-Token wird bei der Übernahme verbraucht).",
        "Zwei Wege, beide sekundär und gleich nah: „Konto anlegen“ (claim-start, circle-user) führt zur Registrierung"
        " (S29, Keycloak) und übernimmt danach automatisch; „Konto verbinden“ (claim-connect, link, S105)"
        " führt zur Anmeldung und danach zur Bestätigungsseite „Termin zu deinem Konto hinzufügen“ (Block"
        " Bestätigung). Beide holen vorher den Rückkehr-Token. Der Gast bleibt Gast: kein Mitglied des Teams.",
        CLAIM_NOTE,
    ]),
    dict(caption="Hinweis · Terminseite des Gastes (Team-Link) · Zustand Normal",
         draw=terminseite(TEAM_EVENT, s51.ROW_YES, claim_card(CARD_TEXT_TEAM), back=True), page=True,
         column=s51.WIDE_COLUMN, notes=[
        "Beim Team-Link wird das Konto Mitglied des Teams (Task 453, Entscheidung PO 2026-12-25); der Text sagt es"
        " (claim-text-team). Die Karte steht nur auf der Terminseite, nicht in der Terminliste (wie in S51).",
        "Nur bei einem Wurzel-Team: Bei einem Unter-Team gibt es nur den Gast-Link, ein Beitritt mit Konto wird"
        " abgelehnt (Festlegung PO 2026-12-24). Dort erscheint die Karte nicht; wer ein Konto hat, bittet ein Mitglied,"
        " ihn hinzuzufügen (S53), und die Antworten bleiben beim Gast.",
    ]),
    dict(caption="Hinweis · Terminseite des Gastes · Zustand Laden (Weiterleitung zur Anmeldung)",
         draw=terminseite(EVENT, s51.ROW_YES, claim_card(CARD_TEXT_APPOINTMENT, "laden")), page=True,
         column=s51.WIDE_COLUMN, notes=[
        "Nach „Konto anlegen“ steht der Button im Zustand laden (S105: Text „Lädt …“, deaktiviert, aria-busy), bis der"
        " Browser zur Anmeldung wechselt. Ein zweiter Klick holt keinen zweiten Rückkehr-Token.",
    ]),
    dict(caption="Hinweis · Terminseite des Gastes · Zustand Fehler (Rückkehr-Token nicht geholt)",
         draw=terminseite(EVENT, s51.ROW_YES, claim_card(CARD_TEXT_APPOINTMENT, "fehler")), page=True,
         column=s51.WIDE_COLUMN, notes=[
        "POST /guest/return-link schlägt fehl (Netz oder Server): Alert Fehler claim-error ohne Schließen (S105,"
        " role=alert) über dem Button; die Anmeldung beginnt nicht, nichts ist verloren. „Konto anlegen“ versucht es"
        " erneut. Der Text nennt keine Einzelheiten.",
    ]),
    dict(caption="Hinweis · Terminseite des Gastes · Zustand Normal (Anmeldung abgebrochen)",
         draw=terminseite(EVENT, s51.ROW_YES, claim_card(CARD_TEXT_APPOINTMENT, "abgebrochen")), page=True,
         column=s51.WIDE_COLUMN, notes=[
        "Bricht die Person die Anmeldung ab oder wird sie abgelehnt (S29: ?login=denied), führt die Seite zur"
        " Terminseite zurück; der Gast-Cookie ist unverändert. Alert Info claim-cancelled in der Karte (S105, ohne"
        " Schließen, role=status): „Du bist weiterhin Gast, nichts hat sich geändert.“ Der Rückkehr-Token in"
        " sessionStorage wird gelöscht.",
        "Offen an Task 465: Wie die Seite nach einem abgebrochenen Anmelden zur Gastseite zurückfindet (Rückkehradresse"
        " vor der Weiterleitung merken); das Token im Fragment des Links geht dabei verloren, der Cookie nicht.",
    ]),

    dict(caption="Bestätigung (angemeldet) · Zustand Normal (mit bisheriger Antwort)",
         draw=add_page(add_summary(EVENT), text(ADD_TEXT), text(ADD_ANSWERED, "text.primary", "body-s-semibold"),
                       button(BTN_ADD), button(BTN_STAY_GUEST)), page=True, notes=[
        "Zweiter Weg, „bestehendes Konto verbinden“: Ein Gast mit Konto kommt auf zwei Arten hierher: Er war schon"
        " angemeldet, als er den Gastlink (/gast#token) öffnete, oder er hat „Konto verbinden“ gedrückt,"
        " sich angemeldet und kommt zurück (Rückkehr aus Keycloak). Dieselbe Seite, im Gast-Rahmen wie die Übernahmeseite."
        " Kopf: claim-lead „Angemeldet als Anna Albrecht“, h1 claim-add-title „Termin zu deinem Konto hinzufügen“"
        " ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2}, {text.primary}).",
        "Karte mit Titel und Team/Zeit des Termins (card-soft: {bg.surface}, Rahmen {border.default}, Ecken"
        " {radius.2xl}), claim-add-text ({typography.style.body-m-regular}, {text.secondary}) und die bisherige Antwort"
        " claim-add-answered ({typography.style.body-s-semibold}, {text.primary}). Button primär claim-add „Zu meinem"
        " Konto hinzufügen“ mit plus, darunter Button sekundär claim-stay-guest „Als Gast weitermachen“ mit arrow-right"
        " (zurück zur Gastseite, nichts ändert sich).",
        "Der Gast bleibt in der Gast-Rolle: kein Mitglied des Teams, nur Zugang zu diesem Termin (lesen, eigene Antwort"
        " setzen) bis Terminende + 30 Tage (Task 531, Story 54). Weg 1 („Konto anlegen“) übernimmt nach der Registrierung"
        " ohne weiteren Klick; Weg 2 fragt hier einmal nach, weil das bestehende Konto schon Antworten haben kann.",
        "Beim Team-Link tritt das Konto stattdessen dem Team bei (S52, Task 453) und wird Mitglied; die Seite ist dann die"
        " Beitrittsseite aus S52.",
    ]),
    dict(caption="Bestätigung (angemeldet) · Zustand Normal (ohne bisherige Antwort)",
         draw=add_page(add_summary(EVENT), text(ADD_TEXT), text(ADD_UNANSWERED, "text.primary", "body-s-semibold"),
                       button(BTN_ADD), button(BTN_STAY_GUEST)), page=True, notes=[
        "Auch ohne Antwort lässt sich der Termin dem Konto hinzufügen (claim-add-unanswered): Der Zugang ist der Zweck,"
        " die Antwort kann später im Konto gesetzt werden.",
    ]),
    dict(caption="Bestätigung (angemeldet) · Zustand Laden (wird hinzugefügt)",
         draw=add_page(add_summary(EVENT), text(ADD_TEXT), text(ADD_ANSWERED, "text.primary", "body-s-semibold"),
                       button(BTN_ADD, "laden"), button(BTN_STAY_GUEST, "deaktiviert")), page=True, notes=[
        "Button primär im Zustand laden (S105: „Lädt …“, deaktiviert, aria-busy), der zweite deaktiviert. Ein zweiter"
        " Klick ruft guest.claim nicht noch einmal auf.",
    ]),
    dict(caption="Bestätigung (angemeldet) · Zustand Fehler (Hinzufügen fehlgeschlagen)",
         draw=add_page(add_summary(EVENT), alert(ALERT_ERROR, ADD_ERROR), text(ADD_ANSWERED, "text.primary",
                                                                              "body-s-semibold"),
                       button(BTN_ADD), button(BTN_STAY_GUEST)), page=True, notes=[
        "Netz- oder Serverfehler bei guest.claim: Alert Fehler claim-add-error ohne Schließen (S105, role=alert) über den"
        " Buttons; „Zu meinem Konto hinzufügen“ versucht es erneut, die Gast-Antworten sind unverändert.",
    ]),
    dict(caption="Bestätigung (angemeldet) · Zustand Normal (Konto hat den Termin schon)",
         draw=add_page(add_summary(EVENT), alert(ALERT_INFO, ADD_HAVE), button(BTN_OPEN_APPOINTMENT)), page=True,
         notes=[
        "Das Konto ist schon Mitglied des Teams oder hat den Termin schon über einen Gastlink hinzugefügt: Alert Info"
        " claim-add-have (S105, ohne Schließen, role=status) und Button primär „Termin öffnen“ zur Terminseite des Kontos"
        " (letzter Rahmen). Nichts wird geändert, die Gast-Person bleibt unberührt.",
    ]),
    dict(caption="Bestätigung (angemeldet) · Zustand Ohne Berechtigung (Link ungültig oder abgelaufen)",
         draw=s51.guest_screen(s51.uniform_error_page), page=True, notes=[
        "Ein widerrufener, abgelaufener (Terminende + 30 Tage) oder unbekannter Gastlink zeigt auch Angemeldeten die"
        " einheitliche Seite aus S51 ohne Hinweis auf den Grund; hinzufügen lässt sich nichts. Ein abgelaufener Zugang des"
        " Kontos selbst endet auf „Nicht gefunden“ (S239).",
    ]),

    dict(caption="Übernahme · Zustand Laden (nach der Anmeldung)",
         draw=claim_page(text("Deine Antworten werden übernommen …", "text.muted", "body-s-regular")), page=True,
         notes=[
        "Nach der Anmeldung (Rückkehr aus Keycloak) liest die Seite den Rückkehr-Token aus sessionStorage und ruft"
        " guest.claim auf; bis die Antwort da ist, steht claim-loading „Deine Antworten werden übernommen …“"
        " ({typography.style.body-s-regular}, {text.muted}, role=status). Kopf: claim-lead „Angemeldet als Anna"
        " Albrecht“ ({typography.style.body-s-regular}, {text.secondary}), h1 claim-title-page „Antworten"
        " übernehmen“ ({typography.style.heading-h1}, auf Mobil {typography.style.heading-h2}, {text.primary}). Gast-Rahmen"
        " wie die Beitrittsseite S52; die Person ist noch in keinem Team, die Navigation der App würde Teams zeigen, die"
        " sie nicht hat.",
        "Beim Team-Link tritt die Seite zuerst bei (team_link.redeem, S52) und übernimmt danach; die Reihenfolge ist"
        " für die Person unsichtbar, sie sieht nur diese Seite.",
    ]),
    dict(caption="Übernahme · Zustand Normal (Erfolg, Termin-Link)",
         draw=claim_page(alert(ALERT_SUCCESS, DONE), text(CLAIM_OPEN), button(BTN_OPEN_APPOINTMENT)), page=True,
         notes=[
        "Bestätigung nach der Anmeldung: Alert Erfolg claim-done „Deine Antworten wurden übernommen.“ (S105, ohne"
        " Schließen, role=status), claim-access „Du kannst den Termin weiter öffnen …“ ({typography.style.body-m-regular},"
        " {text.secondary}) und Button primär claim-open-appointment „Termin öffnen“ mit arrow-right (Ziel: Terminseite"
        " des Kontos, letzter Zustand dieses Blocks). Eine Interaktion bis zum Termin.",
        "Bei einem Termin-Link erhält das Konto Zugang nur zu diesem Termin (lesen, eigene Antwort setzen), nicht zum"
        " Team, bis Terminende + 30 Tage (Entscheidung PO 2026-12-25, Task 531). Der Text sagt es, damit niemand ein"
        " Teammitglied erwartet.",
        "Der Gast als Person wird anonymisiert, Cookie und Rückkehr-Link werden ungültig; der alte Link zeigt danach"
        " „Dieser Link funktioniert nicht“ (S51).",
    ]),
    dict(caption="Übernahme · Zustand Normal (Erfolg, Team-Link)",
         draw=claim_page(alert(ALERT_SUCCESS, DONE_TEAM), button(BTN_OPEN_TEAM)), page=True, notes=[
        "Beim Team-Link wird das Konto Mitglied (Entscheidung PO 2026-12-25): Alert Erfolg claim-done-team nennt"
        " beides; Button primär claim-open-team „Zum Team“ mit arrow-right führt zur Team-Seite /teams/[id] (S53). Die"
        " Person erscheint dort in der Mitgliederliste.",
    ]),
    dict(caption="Übernahme · Zustand Normal (Konflikt: Konto hatte schon geantwortet, Termin-Link)",
         draw=claim_page(alert(ALERT_INFO, CLAIM_CONFLICT), text(CLAIM_OPEN), button(BTN_OPEN_APPOINTMENT)),
         page=True, notes=[
        "Konflikt je Termin: Hat das Konto schon eine Antwort, bleibt sie (Task 463); die Antwort des Gastes wird nicht"
        " übernommen und geht verloren. Alert Info claim-conflict (S105, ohne Schließen, role=status) sagt das ohne"
        " Schuld und ohne Fehlerton; es ist kein Fehler. Der Zugang zum Termin entsteht trotzdem.",
    ]),
    dict(caption="Übernahme · Zustand Normal (Konflikt bei einem von mehreren Terminen, Team-Link)",
         draw=claim_page(alert(ALERT_WARNING, CLAIM_CONFLICT_TEAM), conflict_list, button(BTN_OPEN_TEAM)),
         page=True, notes=[
        "Beim Team-Link kann ein Gast mehrere Antworten haben: Alert Warnung claim-conflict-team (S105, ohne Schließen,"
        " {bg.warning-subtle}, {text.warning}) nennt die Zahl der Konflikte, darunter eine Zeile je Termin"
        " ({typography.style.body-m-semibold}, {text.primary}) mit Ergebnis ({typography.style.body-s-regular},"
        " {text.secondary}), getrennt durch {border.default}. Die Zeilen nennen den Termin als Text, die Warnfarbe"
        " ist nie der einzige Träger (K-012 Regel 2).",
    ]),
    dict(caption="Übernahme · Zustand Leer (nichts zu übernehmen)",
         draw=claim_page(alert(ALERT_INFO, CLAIM_NOTHING), text(CLAIM_OPEN), button(BTN_OPEN_APPOINTMENT)),
         page=True, notes=[
        "Der Gast hatte noch nicht geantwortet (nur Namen angegeben): Alert Info claim-nothing „Es gab nichts zu"
        " übernehmen …“ (S105, ohne Schließen, role=status). Kein Fehler; das Konto hat trotzdem Zugang zum Termin"
        " bzw. ist Mitglied (Team-Link), der Button führt dorthin.",
    ]),
    dict(caption="Übernahme · Zustand Fehler (Übernahme fehlgeschlagen)",
         draw=claim_page(alert(ALERT_ERROR, CLAIM_ERROR), button(BTN_RETRY)), page=True, notes=[
        "Netz- oder Serverfehler bei guest.claim: Alert Fehler claim-error-page ohne Schließen (S105, role=alert) und"
        " Button sekundär claim-retry „Erneut versuchen“ mit refresh-cw. Der Rückkehr-Token bleibt in sessionStorage,"
        " das erneute Versuchen nutzt ihn; guest.claim ist so geschnitten, dass ein halber Lauf nichts verliert. Der"
        " Text beruhigt: Die Antworten als Gast sind unverändert.",
    ]),
    dict(caption="Übernahme · Zustand Ohne Berechtigung (Token verbraucht oder ersetzt)",
         draw=claim_page(alert(ALERT_WARNING, CLAIM_GONE), button(BTN_HOME)), page=True, notes=[
        "Ein falscher, ersetzter oder schon verbrauchter Rückkehr-Token wird abgelehnt (Task 463), zum Beispiel nach"
        " einem zweiten Tab oder „Neuen Link erzeugen“. Alert Warnung claim-gone (S105, ohne Schließen) ohne Hinweis auf"
        " den Grund und Button sekundär claim-home „Zur Startseite“. Der Token wird aus sessionStorage gelöscht, damit"
        " die Seite nicht in einer Schleife ruft.",
    ]),

    dict(caption="Terminseite des Kontos · Zustand Normal (nach „Termin öffnen“)",
         draw=account_appointment(EVENT, ROW_ACCOUNT), page=True, column=s51.WIDE_COLUMN, app=True, notes=[
        "Das Konto sieht die Terminseite im App-Rahmen (S105, aktiv: Termine): Angaben, „Deine Antwort“ mit der"
        " übernommenen Antwort und die Antwortübersicht, in der Anna Berg nun als Mitglied-Antwort ohne Zusatz „(Gast)“"
        " steht. Kein „Bearbeiten“, kein Menü, kein Teamlink im Kopf: ändern, absagen und löschen bleiben Mitgliedern"
        " vorbehalten (Task 531).",
        "Darüber der Alert Info claim-access-notice (S105, ohne Schließen, role=status): Der Zugang gilt bis Terminende"
        " + 30 Tage, das Team sieht die Person nicht. Der Termin erscheint nicht in Terminlisten, nur über den Link und"
        " über diesen Button (Task 531).",
        "Danach, wenn der Zugang abgelaufen ist, zeigt die Adresse die Seite „Nicht gefunden“ wie in S239.",
    ]),
]

NOT_APPLICABLE = [
    "Hinweis, Leer: nicht zutreffend. Die Karte hat immer Titel, Erklärung und Button; sie erscheint nur für einen Gast"
    " mit Namen.",
    "Hinweis, Ohne Berechtigung: nicht zutreffend, die Karte zeigt sich nur auf einer Seite, die der Gast schon sieht."
    " Ein ungültiger Link zeigt die einheitliche Seite aus S51.",
    "Terminseite des Kontos, Leer, Laden, Fehler und Ohne Berechtigung: wie die Terminseite in S239 (Skelett, Fehler,"
    " „Nicht gefunden“); hier nur der neue Zustand mit Termin-Zugang gezeichnet.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button, Alert, Karte (card-soft), Logo, App-Rahmen; aus S51 Gast-Rahmen,"
    " Terminseite, Antwort und Übersicht; aus S239 Kopf und Angaben. Im Wireframe gezeichnet, keine Komponenten:"
    " Karte „Konto anlegen und Antworten übernehmen“ (einmalige Anordnung nur auf der Gastseite) und die Ergebnisliste"
    " der Übernahme.",
    "· Keine neuen Tokens.",
])

CANVAS_NOTES = [
    "Story 54 „Gast-Identität ins Konto übernehmen“ (Ticket 54), Task 464. Zu sehen: der ruhige Hinweis „Konto anlegen"
    " und Antworten übernehmen“ auf der Gastseite (S51) mit zwei Wegen (neues Konto anlegen, bestehendes Konto verbinden), die Bestätigung für Angemeldete („Termin zu deinem Konto hinzufügen“), die Weiterleitung zur Anmeldung, die Seite nach der Anmeldung"
    " mit Bestätigung („Deine Antworten wurden übernommen“), Konflikt, „nichts zu übernehmen“ und Fehler, und die"
    " Terminseite des Kontos. Nicht Teil: Umsetzung der Oberfläche, neue Tokens, die Anmeldung selbst (S29).",
    "Festlegungen des Product Owners (2026-12-23/24 und 2026-12-25): Ohne Registrierung bleibt die Gast-Identität"
    " unverändert. Termin-Gastlink: Das Konto erhält Zugang nur zu diesem Termin (lesen, eigene Antwort setzen), nicht"
    " zum Team, bis Terminende + 30 Tage. Team-Link: Das Konto wird Mitglied des Teams (nur Wurzel-Team; bei einem"
    " Unter-Team gibt es nur den Gast-Link). Bei einem Konflikt bleibt die Antwort des Kontos.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „Du“ ist Anna Albrecht, früher Gast „Anna Berg“.",
    REUSE,
]


def layout_line(screen, bp):
    if screen.get("app"):
        return s9.frame_line(bp, False, "termine", screen.get("column", "{size.content-max}"))
    return s51.layout_line(screen, bp)


tl.layout_line = layout_line


def main():
    tl.write_wireframe("S54-konto-uebernehmen", "S54 Konto anlegen und Antworten übernehmen: Wireframe zu Ticket 54"
                       " (Task 464)", CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

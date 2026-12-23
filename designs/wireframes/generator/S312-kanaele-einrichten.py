"""Wireframe zu Story 312 „E-Mail-Adresse bestätigen und Web Push aktivieren“ (Task 327).

Dieses Skript ist die Quelle von S312-kanaele-einrichten.excalidraw und S312-kanaele-einrichten.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

App-Rahmen, Button, Badge, Alert, Eingabefeld-Rahmen und Logo kommen aus S105-basiskomponenten.py, Seitenlayout und
Rahmenraster aus S9 und S239-terminliste.py, das Texte-Muster (Fehlerblock, Weiterleitung) aus S30-profil.py.

Aufruf: python3 -I designs/wireframes/generator/S312-kanaele-einrichten.py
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
s30 = load("S30-profil.py")
s9 = tl.s9
s105 = tl.s105
T = s105.T
Pen = s105.Pen

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_INFO, ALERT_SUCCESS, ALERT_WARNING, ALERT_ERROR = s105.ALERT_VARIANTS
BADGE_WARNING = s105.BADGE_VARIANTS[3]
BADGE_SUCCESS = s105.BADGE_VARIANTS[2]
BADGE_NEUTRAL = s105.BADGE_VARIANTS[0]

# --- Texte (Beispieltexte zu Fluent-Schlüsseln, ADR-010) ----------------------

ADDRESS = "maria.becker@example.org"
NEW_ADDRESS = "maria@example.com"
INVALID_ADDRESS = "maria.becker@"

BTN_EMAIL_SAVE = dict(PRIMARY, key="notify-email-save", sample="Adresse speichern", icon="check")
BTN_EMAIL_RESEND = dict(SECONDARY, key="notify-email-resend", sample="Erneut senden", icon="refresh-cw")
BTN_EMAIL_REMOVE = dict(SECONDARY, key="notify-email-remove", sample="Adresse entfernen", icon="trash-2")
DANGER = s105.BUTTON_VARIANTS[2]
BTN_DIALOG_CANCEL = dict(SECONDARY, key="dialog-cancel", sample="Abbrechen")
BTN_EMAIL_REMOVE_CONFIRM = dict(DANGER, key="notify-email-remove-confirm", sample="Adresse entfernen")
BTN_PUSH_REMOVE_CONFIRM = dict(DANGER, key="notify-push-remove-confirm", sample="Gerät entfernen")
BTN_LOAD_RETRY = dict(SECONDARY, key="notify-load-retry", sample="Erneut versuchen", icon="refresh-cw")

BADGE_PENDING = dict(BADGE_WARNING, key="notify-email-badge-pending", sample="Bestätigung ausstehend", icon="clock")
BADGE_CONFIRMED = dict(BADGE_SUCCESS, key="notify-email-badge-confirmed", sample="Bestätigt", icon="circle-check")
BADGE_NONE = dict(BADGE_NEUTRAL, key="notify-email-badge-none", sample="Keine Adresse")

TITLE = "Profil"
SECTION_TITLE = "Benachrichtigungen"
SECTION_INTRO = "Hier richtest du ein, auf welchen Wegen Chronos dich erreichen kann."
EMAIL_TITLE = "E-Mail-Adresse"
EMAIL_LABEL = "E-Mail-Adresse"
EMAIL_PLACEHOLDER = "name@example.org"
EMAIL_HINT = "Wir schicken dir eine Mail mit einem Bestätigungslink."
EMAIL_NONE_TEXT = "Es gehen keine Benachrichtigungen per E-Mail raus, solange keine Adresse bestätigt ist."
EMAIL_PENDING_TEXT = ("Wir haben eine Mail an %s geschickt. Klicke auf den Link darin. Bis dahin bekommst du keine"
                      " Benachrichtigungen per E-Mail." % ADDRESS)
EMAIL_CONFIRMED_TEXT = "Benachrichtigungen per E-Mail gehen an diese Adresse."
EMAIL_CHANGE_HINT = ("Die neue Adresse gilt erst, wenn du sie bestätigt hast. Nach dem Speichern bekommst du bis"
                     " dahin keine Benachrichtigungen per E-Mail.")
EMAIL_ERROR_INVALID = "Gib eine gültige E-Mail-Adresse ein."
EMAIL_RESENT = "Wir haben die Mail erneut geschickt."
EMAIL_RESEND_FAILED = "Die Mail konnte nicht gesendet werden. Bitte versuche es erneut."
EMAIL_RATE_LIMIT = "Du hast zu viele Mails angefordert. Versuche es in einer Stunde noch einmal."
EMAIL_SAVE_FAILED = "Die Adresse konnte nicht gespeichert werden. Bitte versuche es erneut."
LOAD_ERROR = "Die Benachrichtigungen konnten nicht geladen werden."
REDIRECT = s30.REDIRECT

BTN_PUSH_ENABLE = dict(PRIMARY, key="notify-push-enable", sample="Auf diesem Gerät aktivieren")
BTN_PUSH_REMOVE = dict(SECONDARY, key="notify-push-remove", sample="Gerät entfernen", icon="trash-2")
BTN_PUSH_RELOAD = dict(SECONDARY, key="notify-push-reload", sample="Seite neu laden", icon="refresh-cw")
BADGE_PUSH_OFF = dict(BADGE_NEUTRAL, key="notify-push-badge-off", sample="Nicht aktiv")
BADGE_PUSH_ON = dict(BADGE_SUCCESS, key="notify-push-badge-on", sample="Auf diesem Gerät aktiv", icon="circle-check")

PUSH_TITLE = "Push auf diesem Gerät"
PUSH_INTRO = ("Chronos schickt dir Benachrichtigungen direkt auf dieses Gerät, auch wenn Chronos gerade nicht"
              " geöffnet ist.")
PUSH_OFF_TEXT = "Auf diesem Gerät sind Benachrichtigungen aus."
PUSH_ON_TEXT = "Benachrichtigungen kommen auf diesem Gerät an. Andere Geräte richtest du dort selbst ein."
PUSH_UNSUPPORTED = "Dieser Browser kann keine Push-Benachrichtigungen empfangen."
PUSH_IOS_INSTALL = ("Auf iPhone und iPad geht Push nur in der installierten App. Tippe auf „Teilen“ und „Zum"
                    " Home-Bildschirm“, öffne Chronos von dort und aktiviere Push dann hier.")
PUSH_DENIED = ("Benachrichtigungen sind für Chronos blockiert. Erlaube sie in den Einstellungen deines Browsers und"
               " lade diese Seite neu.")
PUSH_ERROR = "Push konnte nicht aktiviert werden. Bitte versuche es erneut."
PUSH_LIMIT = "Du hast schon 10 Geräte eingerichtet. Entferne Push auf einem anderen Gerät, um dieses hinzuzufügen."
PUSH_REMOVE_ERROR = "Das Gerät konnte nicht entfernt werden. Bitte versuche es erneut."

BTN_TO_PROFILE = dict(PRIMARY, key="email-confirm-profile", sample="Zum Profil", icon="arrow-right")
BTN_CONFIRM_RETRY = dict(SECONDARY, key="email-confirm-retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_OFFLINE_RETRY = dict(PRIMARY, key="offline-retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_OFFLINE_RETRY_EN = dict(BTN_OFFLINE_RETRY, sample="Try again")

CONFIRM_TITLE = "E-Mail-Adresse bestätigen"
CONFIRM_LOADING = "Deine Adresse wird bestätigt …"
CONFIRM_DONE = "Deine E-Mail-Adresse ist bestätigt. Benachrichtigungen gehen ab jetzt auch dorthin."
CONFIRM_INVALID = "Der Link ist abgelaufen oder ungültig."
CONFIRM_INVALID_HELP = "Fordere im Profil mit „Erneut senden“ eine neue Mail an."
CONFIRM_ERROR = "Die Adresse konnte nicht bestätigt werden. Bitte versuche es erneut."

OFFLINE = dict(title="Keine Verbindung", button=BTN_OFFLINE_RETRY,
               text="Chronos braucht eine Internetverbindung. Prüfe dein WLAN oder deine mobilen Daten und versuche"
                    " es dann erneut.")
OFFLINE_EN = dict(title="No connection", button=BTN_OFFLINE_RETRY_EN,
                  text="Chronos needs an internet connection. Check your Wi-Fi or mobile data and try again.")

EMAIL_REMOVE_TITLE = "Adresse entfernen?"
EMAIL_REMOVE_TEXT = ("Chronos schickt dir danach keine Benachrichtigungen mehr per E-Mail. Du kannst jederzeit eine"
                     " neue Adresse eintragen und bestätigen.")
EMAIL_REMOVE_PENDING_TEXT = "Der Link in der Bestätigungsmail wird ungültig."
EMAIL_REMOVE_ERROR = "Die Adresse konnte nicht entfernt werden. Bitte versuche es erneut."
EMAIL_REMOVED = "Die Adresse wurde entfernt."
PUSH_REMOVE_TITLE = "Gerät entfernen?"
PUSH_REMOVE_TEXT = ("Dieses Gerät bekommt danach keine Push-Benachrichtigungen mehr. Du kannst Push hier jederzeit"
                    " wieder aktivieren.")
PUSH_REMOVED = "Das Gerät wurde entfernt."

GAP = T.px("space.4")
GAP_SMALL = T.px("space.3")
CARD_PAD = T.px("space.4")


# --- Bausteine ----------------------------------------------------------------

def vstack(pen, x, y, items, gap):
    """Zeichnet Teile untereinander mit festem Abstand; gibt die Höhe zurück."""
    top = y
    for i, item in enumerate(items):
        if i:
            y += gap
        y += item(pen, x, y)
    return y - top


def text_part(text, style="body-s-regular", color="text.secondary", width=None):
    return lambda pen, x, y: pen.text(x, y, text, style, color, width=width)[1]


def alert_part(variant, text, closable, width):
    return lambda pen, x, y: s9.draw_alert(pen, x, y, width, variant, text, closable)[1]


def badge_part(variant):
    return lambda pen, x, y: s105.draw_badge(variant)(pen, x, y)[1]


def status_part(badge, text, width):
    """Badge, darunter der erklärende Text."""
    parts = ([badge_part(badge)] if badge else []) + [text_part(text, width=width)]
    return lambda pen, x, y: vstack(pen, x, y, parts, T.px("space.2"))


def button_row(buttons, width):
    """Buttons nebeneinander mit Abstand {space.3}; was nicht passt, bricht in die nächste Zeile um."""
    def draw(pen, x, y):
        cx, cy, row_h = x, y, 0
        for variant, state in buttons:
            bw, bh = s9.button(Pen(), variant, state, 0, 0)
            if bw > width and not variant.get("icon"):
                variant = dict(variant, width=width)  # Text bricht um, siehe S105 „gestapelte Aktionen“
                bw, bh = s9.button(Pen(), variant, state, 0, 0)
            if cx > x and cx + bw > x + width:
                cx, cy, row_h = x, cy + row_h + GAP_SMALL, 0
            s9.button(pen, variant, state, cx, cy)
            cx += bw + GAP_SMALL
            row_h = max(row_h, bh)
        return cy + row_h - y
    return draw


def field_part(width, value, state="normal", color="text.primary", hint=None, error=None):
    """Textfeld mit Beschriftung (Muster aus S30), Hinweis oder Fehler darunter; ohne beides ohne Leerzeile."""
    def draw(pen, x, y):
        gap = T.px("space.1")
        disabled = state == "deaktiviert"
        cy = y + pen.text(x, y, EMAIL_LABEL, "body-s-semibold", "text.muted" if disabled else "text.primary")[1] + gap
        s105.draw_control_box(pen, x, cy, width, s105.CONTROL_HEIGHT, state)
        pen.text(x + T.px("space.3"), cy + (s105.CONTROL_HEIGHT - 24) / 2,
                 s9.fit_one_line(value, width - 2 * T.px("space.3")), "body-m-regular", "text.muted" if disabled else color)
        cy += s105.CONTROL_HEIGHT
        if hint or error:
            spec = dict(hint=hint, error=error)
            cy += gap + s105.draw_message(pen, x, cy + gap, width, spec, "Fehler" if error else "mit Hinweistext")
        return cy - y
    return draw


def card(width, parts, title):
    """Karte wie die leere Teamliste (S9): Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}."""
    inner = width - 2 * CARD_PAD
    items = ([text_part(title, "heading-h3", "text.primary", inner)] if title else []) + [p(inner) for p in parts]

    def draw(pen, x, y):
        height = vstack(Pen(), 0, 0, items, GAP) + 2 * CARD_PAD
        pen.rect(x, y, width, height, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        vstack(pen, x + CARD_PAD, y + CARD_PAD, items, GAP)
        return height
    return draw


def skeleton_part(rows):
    """Skelett einer Karte: Balken in {bg.muted}, wie in S30."""
    def make(inner):
        def draw(pen, x, y):
            muted = T.color("bg.muted")
            top = y
            for i in range(rows):
                if i:
                    y += T.px("space.3")
                pen.rect(x, y, inner if i % 2 else inner * 0.6, s105.CONTROL, fill=muted, stroke=muted,
                         radius=T.px("radius.lg"))
                y += s105.CONTROL
            return y - top
        return draw
    return make


# --- Karte E-Mail-Adresse -----------------------------------------------------

def email_card(width, value="", state="normal", color="text.primary", status=(None, EMAIL_NONE_TEXT), hint=None,
               error=None, notices=(), buttons=(), save_state="deaktiviert"):
    """Karte: Titel, Status (Badge und Text), Hinweise, Feld, Buttons. status = (Badge oder None, Text)."""
    def make(inner):
        parts = [status_part(status[0], status[1], inner)]
        parts += [alert_part(v, t, c, inner) for v, t, c in notices]
        parts.append(field_part(inner, value or EMAIL_PLACEHOLDER, state,
                                "text.muted" if not value else color, hint, error))
        parts.append(button_row([(BTN_EMAIL_SAVE, save_state)] + list(buttons), inner))
        return lambda pen, x, y: vstack(pen, x, y, parts, GAP_SMALL)
    return card(width, [make], EMAIL_TITLE)


def email_card_loading(width):
    return card(width, [skeleton_part(2)], EMAIL_TITLE)


def section_error(width):
    """Fehlerkarte statt beider Karten, wenn der Abschnitt nicht lädt."""
    def make(inner):
        return lambda pen, x, y: vstack(pen, x, y, [alert_part(ALERT_ERROR, LOAD_ERROR, False, inner),
                                                    button_row([(BTN_LOAD_RETRY, "normal")], inner)], GAP)
    return card(width, [make], None)


EMAIL_EMPTY = dict(status=(BADGE_NONE, EMAIL_NONE_TEXT), hint=EMAIL_HINT)
EMAIL_PENDING = dict(value=ADDRESS, status=(BADGE_PENDING, EMAIL_PENDING_TEXT),
                     buttons=[(BTN_EMAIL_RESEND, "normal"), (BTN_EMAIL_REMOVE, "normal")])
EMAIL_CONFIRMED = dict(value=ADDRESS, status=(BADGE_CONFIRMED, EMAIL_CONFIRMED_TEXT),
                       buttons=[(BTN_EMAIL_REMOVE, "normal")])


# --- Karte Push auf diesem Gerät ----------------------------------------------

def push_card(width, status=(BADGE_PUSH_OFF, PUSH_OFF_TEXT), notices=(), buttons=((BTN_PUSH_ENABLE, "normal"),)):
    """Karte: Titel, Erklärung, Status (Badge und Text, optional), Hinweise, Buttons."""
    def make(inner):
        parts = [text_part(PUSH_INTRO, width=inner)]
        if status:
            parts.append(status_part(status[0], status[1], inner))
        parts += [alert_part(n[0], n[1], len(n) > 2 and n[2], inner) for n in notices]
        if buttons:
            parts.append(button_row(list(buttons), inner))
        return lambda pen, x, y: vstack(pen, x, y, parts, GAP_SMALL)
    return card(width, [make], PUSH_TITLE)


def push_card_loading(width):
    return card(width, [skeleton_part(2)], PUSH_TITLE)


PUSH_OFF = dict()
PUSH_LOADING = dict(buttons=[(BTN_PUSH_ENABLE, "laden")])
PUSH_UNSUPPORTED_STATE = dict(status=None, notices=[(ALERT_INFO, PUSH_UNSUPPORTED)], buttons=[])
PUSH_IOS_STATE = dict(status=None, notices=[(ALERT_INFO, PUSH_IOS_INSTALL)], buttons=[])
PUSH_DENIED_STATE = dict(status=None, notices=[(ALERT_WARNING, PUSH_DENIED)], buttons=[(BTN_PUSH_RELOAD, "normal")])
PUSH_ACTIVE = dict(status=(BADGE_PUSH_ON, PUSH_ON_TEXT), buttons=[(BTN_PUSH_REMOVE, "normal")])


# --- Seite --------------------------------------------------------------------

def form_placeholder(width):
    """Platzhalter des Formulars Anzeigename und Sprache aus S30."""
    def draw(pen, x, y):
        height = T.px("space.12")
        pen.rect(x, y, width, height, stroke=s105.CHROME_STROKE, dashed=True)
        pen.centered(x, y, width, height, "Formular Anzeigename und Sprache (S30)", "body-s-regular", "text.muted")
        return height
    return draw


def page(email, push=None):
    """Profilseite mit dem Abschnitt „Benachrichtigungen“; email und push sind Funktionen der Kartenbreite."""
    def factory(width, bp):
        head = [text_part(TITLE, "heading-h1", "text.primary", width), form_placeholder(width),
                text_part(SECTION_TITLE, "heading-h2", "text.primary", width),
                text_part(SECTION_INTRO, "body-m-regular", "text.secondary", width), email(width)]
        if push:
            head.append(push(width))
        return head
    return factory


def framed(parts_factory):
    return s9.framed_screen(parts_factory, "profil")


def push_page(**kwargs):
    """Seite mit der E-Mail-Karte im Zustand bestätigt, damit nur die Push-Karte wechselt."""
    return framed(page(lambda width: email_card(width, **EMAIL_CONFIRMED), lambda width: push_card(width, **kwargs)))


def email_page(**kwargs):
    return framed(page(lambda width: email_card(width, **kwargs), push_card))


# --- Bildschirme --------------------------------------------------------------

PAGE_NOTE = ("Der Abschnitt h2 notify-title „Benachrichtigungen“ ({typography.style.heading-h2}, {text.primary}) steht"
             " auf /profil unter dem Formular aus S30 (dort als gestrichelter Platzhalter), mit dem Satz"
             " notify-intro ({typography.style.body-m-regular}, {text.secondary}). Darunter je eine Karte für E-Mail"
             " und Push: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.4},"
             " Titel {typography.style.heading-h3}, Abstand der Teile {space.3}. Mobil, Tablet und Desktop zeigen"
             " dieselbe Spalte.")
EMAIL_STATUS_NOTE = ("Status: oben in der Karte ein Badge (S105) mit Symbol und Text, darunter ein Satz"
                     " ({typography.style.body-s-regular}, {text.secondary}). Die Bedeutung steht immer im Text, nie"
                     " allein in der Farbe (K-012 Regel 2).")
SAVE_NOTE = ("Adresse speichern (primär, check, S105) ist deaktiviert ({bg.muted}, {text.muted}), solange das Feld"
             " den gespeicherten Wert zeigt: Erneutes Speichern derselben Adresse würde die Bestätigung"
             " zurücksetzen (person.set_email) und bleibt so ausgeschlossen.")

EMAIL_SCREENS = [
    dict(caption="E-Mail-Adresse · Zustand Leer: keine Adresse", page=True, draw=email_page(**EMAIL_EMPTY), notes=[
        PAGE_NOTE, EMAIL_STATUS_NOTE,
        "Leer: Badge neutral notify-email-badge-none „Keine Adresse“, Satz notify-email-none, darunter das Feld"
        " notify-email-label „E-Mail-Adresse“ mit Platzhalter notify-email-placeholder ({text.muted}) und dem Hinweis"
        " notify-email-hint ({typography.style.body-s-regular}, {text.secondary}). Eingabe vom Typ E-Mail, die"
        " Adresse wird selbst eingegeben und nicht aus Keycloak übernommen (PO 2026-12-18).",
        SAVE_NOTE,
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: eingegeben, Bestätigung ausstehend", page=True,
         draw=email_page(**EMAIL_PENDING), notes=[
        "Nach dem Speichern (person.set_email) schickt Chronos die Bestätigungsmail. Badge Warnung"
        " notify-email-badge-pending „Bestätigung ausstehend“ mit clock ({bg.warning-subtle}, {text.warning}),"
        " Satz notify-email-pending-text mit der Adresse; bis zur Bestätigung geht nichts an diese Adresse (K-002).",
        "Zweite Aktion: Button sekundär notify-email-resend „Erneut senden“ mit refresh-cw"
        " (person.request_email_confirmation, S105); dritte: notify-email-remove „Adresse entfernen“ mit trash-2"
        " (person.clear_email), sekundär; sie öffnet einen Bestätigungsdialog (Zeilen 29 bis 33)."
        " Auf Mobil und Tablet brechen die Buttons untereinander um.",
        SAVE_NOTE,
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: Mail erneut gesendet", page=True,
         draw=email_page(**dict(EMAIL_PENDING, notices=[(ALERT_SUCCESS, EMAIL_RESENT, True)])), notes=[
        "Nach „Erneut senden“ bleibt die Seite stehen; Alert Erfolg mit Schließen notify-email-resent"
        " (S105, role=status) steht zwischen Status und Feld. Der Fokus bleibt am Button; die Meldung wird"
        " vorgelesen, ohne den Fokus zu nehmen.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: bestätigt", page=True, draw=email_page(**EMAIL_CONFIRMED), notes=[
        "Bestätigt: Badge Erfolg notify-email-badge-confirmed „Bestätigt“ mit circle-check ({bg.success-subtle},"
        " {text.success}), Satz notify-email-confirmed-text. Es gibt nichts erneut zu senden; die Aktion"
        " „Adresse entfernen“ bleibt.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: bestätigte Adresse wird geändert (Hinweis)", page=True,
         draw=email_page(**dict(EMAIL_CONFIRMED, value=NEW_ADDRESS, state="Fokus", save_state="normal",
                                notices=[(ALERT_INFO, EMAIL_CHANGE_HINT, False)])), notes=[
        "Wer den Text im Feld ändert, sieht sofort den Alert Info ohne Schließen notify-email-change-hint (S105): Die"
        " neue Adresse gilt erst nach der Bestätigung, bis dahin geht nichts per E-Mail raus (auch nicht an die"
        " bisherige, denn person.set_email setzt die Bestätigung zurück). Badge und Satz darüber zeigen bis zum Speichern noch den gespeicherten Stand. Der Hinweis steht vor dem Speichern, damit"
        " niemand überrascht wird.",
        "Der Button „Adresse speichern“ ist jetzt aktiv. Nach dem Speichern gilt der Zustand „Bestätigung"
        " ausstehend“ (Zeile 2) für die neue Adresse; das Badge „Bestätigt“ verschwindet.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Laden: Speichern läuft", page=True,
         draw=email_page(**dict(EMAIL_PENDING, value=NEW_ADDRESS, state="deaktiviert", save_state="laden",
                                buttons=[(BTN_EMAIL_RESEND, "deaktiviert"), (BTN_EMAIL_REMOVE, "deaktiviert")])),
         notes=[
        "Während des Speicherns sind Feld und alle Buttons deaktiviert ({bg.muted}, {text.muted}); der Speichern-Button"
        " zeigt button.loading „Lädt …“ (aria-busy). Ein zweites Absenden ist so ausgeschlossen. Kein Spinner (der"
        " Symbolsatz hat keinen, siehe S105). Gleiches gilt für „Erneut senden“ während es läuft; das Entfernen läuft im Dialog (Zeilen 31 und 35).",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Laden: Abschnitt wird geladen", page=True,
         draw=framed(page(email_card_loading, push_card_loading)), notes=[
        "Beim Öffnen der Seite lädt person.notification_targets. Titel und Rahmen beider Karten stehen sofort, Feld"
        " und Button als Balken in {bg.muted} (wie das Skelett in S30); der Abschnitt meldet sich als Ladebereich"
        " (aria-busy). Das Formular aus S30 lädt unabhängig davon.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Adresse ungültig", page=True,
         draw=email_page(value=INVALID_ADDRESS, state="Fehler", status=(BADGE_NONE, EMAIL_NONE_TEXT),
                         error=EMAIL_ERROR_INVALID, save_state="normal"), notes=[
        "Ungültige Adresse (validation_error am Feld, Grund invalid): Fehlerrahmen {border.danger} und darunter"
        " circle-x mit notify-email-error-invalid „Gib eine gültige E-Mail-Adresse ein.“ ({text.danger}); der Hinweis"
        " entfällt, solange der Fehler da ist. Weitere Gründe mit eigenem Schlüssel: notify-email-error-empty"
        " „Gib eine E-Mail-Adresse ein.“, notify-email-error-too-long „Die Adresse darf höchstens 254 Zeichen lang"
        " sein.“",
        "Der Fehler erscheint beim Absenden, nicht bei jedem Tastendruck; der Fokus springt auf das Feld."
        " Gespeichert und gesendet wird nichts.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Mail nicht versandt", page=True,
         draw=email_page(**dict(EMAIL_PENDING, notices=[(ALERT_ERROR, EMAIL_RESEND_FAILED, False)])), notes=[
        "Schlägt „erneut senden“ fehl (Netz- oder Serverfehler), steht Alert Fehler ohne Schließen"
        " notify-email-error-resend zwischen Status und Feld. Die Seite bleibt bedienbar, ein neuer Klick versucht"
        " es noch einmal. Ob die Mail den Posteingang erreicht, weiß die Oberfläche nicht (Versand läuft über den"
        " Worker); der Satz im Status sagt deshalb „Klicke auf den Link darin“ und verspricht keine Ankunft.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: zu viele Mails angefordert", page=True,
         draw=email_page(**dict(EMAIL_PENDING, notices=[(ALERT_WARNING, EMAIL_RATE_LIMIT, False)])), notes=[
        "Mehr als 5 Bestätigungen je Person und Stunde lehnt Chronos ab (Task 329, validation_error). Alert Warnung"
        " ohne Schließen notify-email-error-rate; „erneut senden“ bleibt sichtbar und bedienbar, die Person kann"
        " es später noch einmal versuchen.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Speichern fehlgeschlagen", page=True,
         draw=email_page(**dict(EMAIL_PENDING, value=NEW_ADDRESS, save_state="normal",
                                notices=[(ALERT_ERROR, EMAIL_SAVE_FAILED, False)])), notes=[
        "Netz- oder Serverfehler beim Speichern: Alert Fehler ohne Schließen notify-email-error-save zwischen Status"
        " und Feld. Die Eingabe bleibt stehen, alle Bedienelemente sind wieder aktiv; erneutes Speichern versucht es"
        " noch einmal.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Abschnitt nicht ladbar", page=True,
         draw=framed(page(section_error)), notes=[
        "Laden fehlgeschlagen: eine Karte ohne Titel ersetzt beide Karten, darin Alert Fehler ohne Schließen"
        " notify-load-error und Button sekundär notify-load-retry „Erneut versuchen“ mit refresh-cw (Muster aus"
        " S30); kein Feld, damit nichts Leeres gespeichert wird.",
    ]),
]

# --- Seite „E-Mail-Adresse bestätigen“ ----------------------------------------

def confirm_head(width):
    return text_part(CONFIRM_TITLE, "heading-h1", "text.primary", width)


def confirm_page(*body):
    """Überschrift und Teile; body sind Funktionen der Spaltenbreite."""
    def factory(width, bp):
        return [confirm_head(width)] + [part(width) for part in body]
    return framed(factory)


def confirm_alert(variant, text):
    return lambda width: alert_part(variant, text, False, width)


def confirm_buttons(*buttons):
    return lambda width: button_row([(b, "normal") for b in buttons], width)


def confirm_text(text, style="body-m-regular", color="text.secondary"):
    return lambda width: text_part(text, style, color, width)


def confirm_loading(width):
    def draw(pen, x, y):
        muted = T.color("bg.muted")
        h = pen.text(x, y, CONFIRM_LOADING, "body-m-regular", "text.muted", width=width)[1]
        pen.rect(x, y + h + GAP_SMALL, width * 0.6, s105.CONTROL, fill=muted, stroke=muted, radius=s105.CONTROL / 2)
        return h + GAP_SMALL + s105.CONTROL
    return draw


CONFIRM_NOTE = ("Eigene Seite /profil/email-bestaetigen im App-Rahmen (S105) mit h1 email-confirm-title"
                " „E-Mail-Adresse bestätigen“ ({typography.style.heading-h1}, {text.primary}). Sie ist das Ziel des Links"
                " aus der Bestätigungsmail; das Token steht im Fragment der Adresse (#token=…), nicht im Pfad, und wird"
                " nach dem Aufruf aus der Adresszeile entfernt. Seiteninhalt untereinander mit Abstand {space.6}.")

CONFIRM_SCREENS = [
    dict(caption="Bestätigen · Zustand Laden: Adresse wird bestätigt", page=True,
         draw=confirm_page(confirm_loading), notes=[
        CONFIRM_NOTE,
        "Beim Öffnen ruft die Seite person.confirm_email einmal mit dem Token auf. Solange die Antwort fehlt, steht"
        " email-confirm-loading „Deine Adresse wird bestätigt …“ ({typography.style.body-m-regular}, {text.muted},"
        " role=status) über einem Balken in {bg.muted}; kein Spinner (S105). Die Seite hat kein Formular und keine"
        " Eingabe.",
    ]),
    dict(caption="Bestätigen · Zustand Normal: Adresse bestätigt", page=True,
         draw=confirm_page(confirm_alert(ALERT_SUCCESS, CONFIRM_DONE), confirm_buttons(BTN_TO_PROFILE)), notes=[
        "Erfolg: Alert Erfolg ohne Schließen email-confirm-done (S105, role=status) und der Button primär"
        " email-confirm-profile „Zum Profil“ mit arrow-right (S105); er führt zu /profil, wo die Karte E-Mail im"
        " Zustand bestätigt steht (Zeile 4 der E-Mail-Bildschirme). Die Adresse selbst nennt die Seite nicht, denn"
        " sie steht im Profil.",
        "Wer die Seite neu lädt oder zurückgeht, sieht den Zustand „ungültig“ (Zeile 24), denn das Token ist"
        " verbraucht und aus der Adresszeile entfernt.",
    ]),
    dict(caption="Bestätigen · Zustand Fehler: Link abgelaufen oder ungültig", page=True,
         draw=confirm_page(confirm_alert(ALERT_ERROR, CONFIRM_INVALID), confirm_text(CONFIRM_INVALID_HELP),
                           confirm_buttons(BTN_TO_PROFILE)), notes=[
        "Abgelaufen (24 Stunden), schon benutzt, fehlend oder fremd (nicht das Token dieser Person) und Adresse"
        " inzwischen geändert: alle Fälle zeigen denselben Alert Fehler ohne Schließen email-confirm-invalid, damit"
        " die Seite nichts über fremde Token verrät. email-confirm-invalid-help erklärt den Ausweg; der Button"
        " „Zum Profil“ führt dorthin, wo „Erneut senden“ steht.",
    ]),
    dict(caption="Bestätigen · Zustand Fehler: Bestätigen fehlgeschlagen", page=True,
         draw=confirm_page(confirm_alert(ALERT_ERROR, CONFIRM_ERROR), confirm_buttons(BTN_CONFIRM_RETRY)), notes=[
        "Netz- oder Serverfehler: Alert Fehler ohne Schließen email-confirm-error und Button sekundär"
        " email-confirm-retry „Erneut versuchen“ mit refresh-cw (Muster aus S30). Der Versuch läuft mit demselben Token"
        " noch einmal; die Seite behält das Token dafür bis zum Erfolg im Speicher.",
    ]),
    dict(caption="Bestätigen · Zustand Ohne Berechtigung: nicht angemeldet", out=True, draw=s30.signed_out, notes=[
        "Ohne Sitzung zeigt die Seite den App-Rahmen abgemeldet mit auth-redirecting „Weiterleitung zur Anmeldung …“"
        " (wie S30) und leitet zur Anmeldung weiter. Nach der Anmeldung kehrt die Person zu derselben Seite zurück,"
        " das Token geht auf dem Weg nicht verloren; erst dann wird bestätigt.",
        "Eine Bestätigung, die zu einer anderen Person gehört, wird nicht bestätigt, sondern zeigt Zeile 24: Das Token"
        " gehört der angemeldeten Person (Task 329).",
    ]),
]


# --- Offline-Rückfallseite ----------------------------------------------------

OFFLINE_LOGO = s105.draw_logo()


def offline_screen(text):
    """Statische Seite ohne App-Rahmen: Logo, Überschrift, Satz, Button, mittig in size.text-max."""
    def draw(pen, x, y, bp):
        column = min(bp["width"] - 2 * T.px(bp["side"]), T.px("size.text-max"))
        left = x + (bp["width"] - column) / 2
        parts = [lambda p, px, py: OFFLINE_LOGO(p, px, py)[1],
                 text_part(text["title"], "heading-h1", "text.primary", column),
                 text_part(text["text"], "body-m-regular", "text.secondary", column),
                 button_row([(text["button"], "normal")], column)]
        content = vstack(Pen(), 0, 0, parts, T.px("space.6"))
        height = max(s9.MIN_FRAME_HEIGHT, content + 2 * T.px("space.16"))
        pen.rect(x, y, bp["width"], height, fill=T.color("bg.page"), stroke=s105.CHROME_STROKE)
        vstack(pen, left, y + (height - content) / 2, parts, T.px("space.6"))
        return height
    return draw


OFFLINE_SCREENS = [
    dict(caption="Offline-Seite · Zustand Normal: Deutsch", plain=True, draw=offline_screen(OFFLINE), notes=[
        "Die Offline-Rückfallseite (ADR-008 Abschnitt 5) ist eine eigene statische Datei offline.html, keine Seite der"
        " App: kein App-Rahmen, keine Navigation, kein Skript der App. Der Service Worker liefert sie, wenn eine"
        " Navigationsanfrage am Netz scheitert; sonst sieht man sie nie.",
        "Inhalt untereinander mit Abstand {space.6}, mittig in höchstens {size.text-max}, senkrecht mittig in der"
        " Seite: Logo Glutbogen mit Wortmarke (S105), h1 offline-title „Keine Verbindung“"
        " ({typography.style.heading-h1}, {text.primary}), Satz offline-text ({typography.style.body-m-regular},"
        " {text.secondary}) und der Button primär offline-retry „Erneut versuchen“ mit refresh-cw (S105), der die Seite"
        " neu lädt. Die Seite legt weder Termine noch Daten vor: Es gibt keinen Zwischenspeicher (ADR-008).",
        "Die Datei lädt ihre Farben aus tokens.css, nicht aus der App, und folgt dem Farbschema des Geräts. Sie kennt"
        " die Sprache der Person nicht (keine Sitzung): Sie wählt aus navigator.language zwischen Deutsch und"
        " English, Rückfall Deutsch; die Texte stehen als eingebettete Schlüssel in der Datei (Task 330).",
    ]),
    dict(caption="Offline-Seite · Zustand Normal: English", plain=True, draw=offline_screen(OFFLINE_EN), notes=[
        "Dieselben Schlüssel, englische Texte (offline-title „No connection“, offline-text, offline-retry"
        " „Try again“). Layout und Komponenten unverändert.",
    ]),
]

PUSH_CARD_NOTE = ("Karte „Push auf diesem Gerät“: Titel notify-push-title ({typography.style.heading-h3}), Satz"
                  " notify-push-intro ({typography.style.body-s-regular}, {text.secondary}) erklärt, was Push ist,"
                  " dann Status und Aktion. Die E-Mail-Karte darüber steht hier im Zustand bestätigt (Zeile 4 der"
                  " E-Mail-Bildschirme).")
ACTIVATE_NOTE = ("Aktivieren: Button primär notify-push-enable „Auf diesem Gerät aktivieren“ (S105). Er ist die einzige"
                 " Stelle, die die Browser-Abfrage auslöst: Push wird nur auf Klick angelegt, nie beim Laden der Seite"
                 " (ADR-008 Abschnitt 5; iOS verlangt eine Benutzeraktion).")

PUSH_SCREENS = [
    dict(caption="Push · Zustand Leer: auf diesem Gerät nicht aktiviert", page=True, draw=push_page(**PUSH_OFF),
         notes=[
        PUSH_CARD_NOTE, ACTIVATE_NOTE,
        "Badge neutral notify-push-badge-off „Nicht aktiv“, Satz notify-push-off. Welche Zustände die Karte zeigt,"
        " bestimmt die Seite beim Laden in dieser Reihenfolge: API fehlt (Zeile 14), iOS ohne installierte App"
        " (Zeile 15), Berechtigung verweigert (Zeile 16), dieses Gerät hat ein Abo (aktiv, Zeile 17), sonst dieser"
        " Zustand. Offen für den Umsetzungstask: push_subscription.list liefert keinen Endpunkt, die Seite kann das"
        " Abo des Geräts also nicht daran erkennen. Der Browser kennt es über pushManager.getSubscription(); für"
        " „Gerät entfernen“ braucht push_subscription.remove die Abo-Kennung. Wege: Kennung beim Anlegen lokal"
        " merken oder die Operation um einen Endpunkt-Abgleich erweitern (Klärung vor Ticket 331).",
    ]),
    dict(caption="Push · Zustand Fehler: Browser unterstützt kein Push", page=True,
         draw=push_page(**PUSH_UNSUPPORTED_STATE), notes=[
        "Fehlen Service Worker, PushManager oder Notification im Browser, steht statt Status und Button der Alert Info"
        " ohne Schließen notify-push-unsupported (S105). Kein Button, denn es gibt nichts zu tun; der E-Mail-Weg"
        " bleibt nutzbar.",
    ]),
    dict(caption="Push · Zustand Fehler: auf iOS nur in der installierten App", page=True,
         draw=push_page(**PUSH_IOS_STATE), notes=[
        "iPhone und iPad im Browser-Tab: Push geht nur in der installierten App (ADR-008 Abschnitt 5, als ungeprüft"
        " vermerkt). Alert Info ohne Schließen notify-push-ios-install erklärt den Weg („Teilen“, „Zum"
        " Home-Bildschirm“, App öffnen). Kein Aktivieren-Button, bis die Seite in der installierten App läuft; dort"
        " gilt der Zustand aus Zeile 13.",
    ]),
    dict(caption="Push · Zustand Fehler: Berechtigung verweigert", page=True, draw=push_page(**PUSH_DENIED_STATE),
         notes=[
        "Steht die Browser-Berechtigung auf „verweigert“ (Notification.permission = denied), ist das Anlegen nicht mehr"
        " möglich. Alert Warnung ohne Schließen notify-push-denied sagt, wo man es erlaubt, dazu der Button sekundär"
        " notify-push-reload „Seite neu laden“ mit refresh-cw. Die Sperre hebt nur die Person im Browser auf.",
    ]),
    dict(caption="Push · Zustand Normal: auf diesem Gerät aktiv", page=True, draw=push_page(**PUSH_ACTIVE), notes=[
        "Aktiv: Badge Erfolg notify-push-badge-on „Auf diesem Gerät aktiv“ mit circle-check, Satz notify-push-on,"
        " dazu Button sekundär notify-push-remove „Gerät entfernen“ mit trash-2: meldet das Abo im Browser ab"
        " (unsubscribe) und löscht es auf dem Server (push_subscription.remove). Er öffnet einen"
        " Bestätigungsdialog (Zeilen 34 bis 36). Meldet der Push-Dienst 404 oder 410, löscht der Server das Abo selbst;"
        " beim nächsten Laden zeigt die Karte dann Zeile 13.",
        "Andere Geräte der Person erscheinen hier nicht. Die Operation push_subscription.list kann sie liefern; eine"
        " Geräteliste ist nicht Teil dieser Story und bleibt eine offene Frage an den Product Owner (siehe Zeile 20).",
    ]),
    dict(caption="Push · Zustand Laden: wird aktiviert", page=True, draw=push_page(**PUSH_LOADING), notes=[
        "Nach dem Klick fragt der Browser nach der Berechtigung und legt das Abo an; der Button zeigt button.loading"
        " „Lädt …“ (aria-busy) und ist deaktiviert. Kein Spinner (S105). Antwortet der Browser nicht, bleibt der Zustand"
        " stehen, bis die Person die Abfrage beantwortet.",
    ]),
    dict(caption="Push · Zustand Fehler: Aktivieren fehlgeschlagen", page=True,
         draw=push_page(status=None, notices=[(ALERT_ERROR, PUSH_ERROR)]), notes=[
        "Schlägt das Anlegen fehl (Abo beim Push-Dienst oder push_subscription.add), steht Alert Fehler ohne Schließen"
        " notify-push-error statt des Status; der Button „Auf diesem Gerät aktivieren“ bleibt und versucht es erneut."
        " Ein zurückgenommener Browser-Dialog (Berechtigung weder erteilt noch verweigert) ist kein Fehler: Die Karte"
        " bleibt im Zustand aus Zeile 13.",
    ]),
    dict(caption="Push · Zustand Fehler: Grenze von zehn Geräten erreicht", page=True,
         draw=push_page(status=None, notices=[(ALERT_WARNING, PUSH_LIMIT)]), notes=[
        "Mehr als 10 Abos je Person lehnt Chronos ab (push_subscription.add, Grund limit_reached). Alert Warnung ohne"
        " Schließen notify-push-error-limit. Weil die Seite keine Geräteliste zeigt, kann die Person nur auf einem"
        " anderen Gerät entfernen. Offene Frage an den Product Owner: Soll dieser Fall eine Liste der Geräte"
        " (Gerätename aus user_agent, Anlegedatum) bekommen? Das wäre ein eigenes Ticket.",
    ]),
    dict(caption="Push · Zustand Normal: Gerät entfernt (Meldung)", page=True,
         draw=push_page(status=(BADGE_PUSH_OFF, PUSH_OFF_TEXT), notices=[(ALERT_SUCCESS, PUSH_REMOVED, True)]),
         notes=[
        "Nach dem Bestätigen im Dialog (Zeile 34) schließt dieser, und die Karte zeigt wieder „Nicht aktiv“ mit dem"
        " Button zum Aktivieren (Zeile 13). Alert Erfolg mit Schließen notify-push-removed (S105, role=status) steht"
        " über dem Button. Der Fokus wandert auf den Button „Auf diesem Gerät aktivieren“, denn „Gerät entfernen“ ist"
        " verschwunden.",
    ]),
]

# --- Bestätigungsdialoge ------------------------------------------------------

def confirm_dialog(title, body, buttons, busy=False):
    """Mobil ein Bottom Sheet mit gestapelten Aktionen, ab Tablet ein Dialog in der Mitte (Muster aus S15 und S143)."""
    def draw(pen, x, y, bp):
        mobile = s9.is_mobile(bp)
        width = bp["width"] if mobile else s9.content_width(bp)
        left = x if mobile else x + (bp["width"] - width) / 2
        top = T.px("space.12") if mobile else T.px(bp["top"])
        _, h = s105.draw_overlay(pen, left, y + top, width, title, body, buttons, sheet=mobile, busy=busy,
                                 stacked=mobile)
        return top + h + (0 if mobile else top)
    return s9.framed_dialog(draw, "profil")


def paragraph(text, style="body-m-regular", color="text.primary"):
    return lambda pen, x, y, w: pen.text(x, y, text, style, color, width=w)[1]


def stack_body(items):
    """Teile des Dialoginhalts untereinander, Abstand {space.4}; gibt die Höhe zurück."""
    def draw(pen, x, y, w):
        top = y
        for i, item in enumerate(items):
            if i:
                y += T.px("space.4")
            y += item(pen, x, y, w)
        return y - top
    return draw


def email_remove_body(pending=False, error=None):
    items = [paragraph(ADDRESS, "body-m-semibold"), paragraph(EMAIL_REMOVE_TEXT)]
    if pending:
        items.append(paragraph(EMAIL_REMOVE_PENDING_TEXT, "body-s-regular", "text.secondary"))
    if error:
        items.append(lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, ALERT_ERROR, error, False)[1])
    return stack_body(items)


def push_remove_body(error=None):
    items = [paragraph(PUSH_REMOVE_TEXT)]
    if error:
        items.append(lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, ALERT_ERROR, error, False)[1])
    return stack_body(items)


EMAIL_REMOVE_ACTIONS = [(BTN_DIALOG_CANCEL, "Fokus"), (BTN_EMAIL_REMOVE_CONFIRM, "normal")]
EMAIL_REMOVE_BUSY = [(BTN_DIALOG_CANCEL, "deaktiviert"), (BTN_EMAIL_REMOVE_CONFIRM, "laden")]
PUSH_REMOVE_ACTIONS = [(BTN_DIALOG_CANCEL, "Fokus"), (BTN_PUSH_REMOVE_CONFIRM, "normal")]
PUSH_REMOVE_BUSY = [(BTN_DIALOG_CANCEL, "deaktiviert"), (BTN_PUSH_REMOVE_CONFIRM, "laden")]

DIALOG_NOTE = ("Mobil: Bottom Sheet mit gestapelten Aktionen am unteren Rand (S105, Haupt-Aktion oben), ab Tablet"
               " Dialog mittig in höchstens {size.text-max}; Fläche {bg.surface}, Rahmen {border.default}, Ecken"
               " {radius.2xl}, Innenabstand {space.6}, Titel {typography.style.heading-h2}, Schließen-Knopf oben"
               " rechts. Die Seite dahinter ist mit {overlay.scrim} abgedunkelt (nicht gezeichnet, im Rahmen steht nur"
               " der App-Rahmen). Fokus beim Öffnen auf „Abbrechen“, damit Enter nichts Zerstörendes auslöst; Escape,"
               " Schließen-Knopf und „Abbrechen“ schließen ohne Wirkung; danach zurück zum Auslöser.")

DIALOG_SCREENS = [
    dict(caption="Dialog Adresse entfernen · Zustand Normal: Adresse bestätigt", page=False,
         draw=confirm_dialog(EMAIL_REMOVE_TITLE, email_remove_body(), EMAIL_REMOVE_ACTIONS), notes=[
        DIALOG_NOTE,
        "Titel notify-email-remove-title „Adresse entfernen?“. Inhalt: die Adresse ({typography.style.body-m-semibold})"
        " und der Satz notify-email-remove-text. Aktionen: sekundär dialog-cancel „Abbrechen“ und Gefahr"
        " notify-email-remove-confirm „Adresse entfernen“ ({bg.danger}, {text.on-brand}); der Gefahr-Button löst"
        " person.clear_email aus. Gefahr, weil danach keine Benachrichtigung mehr per E-Mail ankommt.",
    ]),
    dict(caption="Dialog Adresse entfernen · Zustand Normal: Bestätigung ausstehend", page=False,
         draw=confirm_dialog(EMAIL_REMOVE_TITLE, email_remove_body(pending=True), EMAIL_REMOVE_ACTIONS), notes=[
        "Ist die Adresse noch nicht bestätigt, steht zusätzlich der Satz notify-email-remove-pending"
        " ({typography.style.body-s-regular}, {text.secondary}): Der Link in der Bestätigungsmail wird ungültig."
        " Sonst unverändert.",
    ]),
    dict(caption="Dialog Adresse entfernen · Zustand Laden: Entfernen läuft", page=False,
         draw=confirm_dialog(EMAIL_REMOVE_TITLE, email_remove_body(), EMAIL_REMOVE_BUSY, busy=True), notes=[
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy); „Abbrechen“ und der Schließen-Knopf sind deaktiviert"
        " ({bg.muted}, {text.muted}); Escape und Wischen wirken nicht. Ein zweites Absenden ist so ausgeschlossen."
        " Kein Spinner (S105).",
    ]),
    dict(caption="Dialog Adresse entfernen · Zustand Fehler: Entfernen fehlgeschlagen", page=False,
         draw=confirm_dialog(EMAIL_REMOVE_TITLE, email_remove_body(error=EMAIL_REMOVE_ERROR),
                             EMAIL_REMOVE_ACTIONS), notes=[
        "Alert Fehler ohne Schließen notify-email-remove-error im Dialog über den Aktionen, Abstand {space.4}; alle"
        " Bedienelemente sind wieder aktiv, der Dialog bleibt offen, „Adresse entfernen“ versucht es erneut. Gilt für"
        " Netz- und Serverfehler. Ist die Adresse inzwischen schon weg, ist das kein Fehler (die Operation ist"
        " wiederholbar): Der Dialog schließt und die Seite zeigt Zeile 33.",
    ]),
    dict(caption="Profil · Zustand Leer: Adresse entfernt (Meldung)", page=True,
         draw=email_page(**dict(EMAIL_EMPTY, notices=[(ALERT_SUCCESS, EMAIL_REMOVED, True)])), notes=[
        "Nach dem Bestätigen schließt der Dialog, und die Karte zeigt den Zustand leer (Zeile 1). Alert Erfolg mit"
        " Schließen notify-email-removed (S105, role=status) steht zwischen Status und Feld. Der Fokus wandert in das"
        " Feld „E-Mail-Adresse“, denn „Adresse entfernen“ ist verschwunden.",
    ]),
    dict(caption="Dialog Gerät entfernen · Zustand Normal: Bestätigung", page=False,
         draw=confirm_dialog(PUSH_REMOVE_TITLE, push_remove_body(), PUSH_REMOVE_ACTIONS), notes=[
        DIALOG_NOTE,
        "Titel notify-push-remove-title „Gerät entfernen?“, Inhalt notify-push-remove-text, Aktionen sekundär"
        " dialog-cancel „Abbrechen“ und Gefahr notify-push-remove-confirm „Gerät entfernen“. Der Gefahr-Button meldet"
        " das Abo im Browser ab (unsubscribe) und löscht es auf dem Server (push_subscription.remove).",
    ]),
    dict(caption="Dialog Gerät entfernen · Zustand Laden: Entfernen läuft", page=False,
         draw=confirm_dialog(PUSH_REMOVE_TITLE, push_remove_body(), PUSH_REMOVE_BUSY, busy=True), notes=[
        "Wie Zeile 31: Haupt-Button „Lädt …“, „Abbrechen“ und Schließen-Knopf deaktiviert.",
    ]),
    dict(caption="Dialog Gerät entfernen · Zustand Fehler: Entfernen fehlgeschlagen", page=False,
         draw=confirm_dialog(PUSH_REMOVE_TITLE, push_remove_body(error=PUSH_REMOVE_ERROR), PUSH_REMOVE_ACTIONS),
         notes=[
        "Alert Fehler ohne Schließen notify-push-remove-error im Dialog über den Aktionen; der Dialog bleibt offen,"
        " alle Bedienelemente sind wieder aktiv, „Gerät entfernen“ versucht es erneut. Meldet der Push-Dienst 404 oder"
        " 410 oder kennt der Server das Abo nicht mehr, ist das kein Fehler: Der Dialog schließt, die Karte zeigt"
        " Zeile 21.",
    ]),
]

SCREENS = EMAIL_SCREENS + PUSH_SCREENS + CONFIRM_SCREENS + OFFLINE_SCREENS + DIALOG_SCREENS

NOT_APPLICABLE = [
    "Ohne Berechtigung: Es gibt keine Berechtigungsstufen (M-002), jede Person pflegt nur ihre eigenen Zustellwege"
    " (K-002). Wer /profil ohne Sitzung aufruft, wird zur Anmeldung weitergeleitet (S30, Zeile 12); für die Seite"
    " „E-Mail-Adresse bestätigen“ ist der Fall gezeichnet (Zeile 26). Die Offline-Seite braucht keine Sitzung.",
    "Leer: Die Seite „E-Mail-Adresse bestätigen“ und die Offline-Seite zeigen keine Listen, ein Leerzustand"
    " entfällt; die leere E-Mail-Karte steht in Zeile 1.",
    "Laden und Fehler der Offline-Seite: Die Seite ist statisch und kennt weder; sie ist selbst der Fehlerfall."
    " Fehler der Aktion „Erneut versuchen“: Der Browser lädt neu und zeigt bei fehlendem Netz wieder diese Seite.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: App-Rahmen mit Navigation, Button (primär, sekundär, Laden), Badge"
    " (neutral, Erfolg, Warnung, mit Symbol), Alert (Info, Erfolg, Warnung, Fehler), Eingabefeld-Rahmen und Meldung,"
    " Logo, Dialog (ab Tablet mittig) und Bottom Sheet mit gestapelten Aktionen (Mobil); aus S9 Seitenlayout, aus S30 Weiterleitung für abgemeldete Personen.",
    "Im Wireframe gezeichnet, keine Komponenten (Regeln in designs/README.md, „Fehlende Komponenten“): Karte mit"
    " Titel für einen Einstellungsblock (Muster der leeren Teamliste in S9), Skelett aus Balken, Statuszeile aus"
    " Badge und Satz, Seite der Offline-Datei; die Dialoginhalte sind einfache Absätze. Fehlende Tokens und Symbole: keine neuen (der Button zum Aktivieren"
    " trägt kein Symbol, der Symbolsatz hat keine Glocke). Offen wie in S15: Spinner, border.warning.",
])

CANVAS_NOTES = [
    "Story 312 „E-Mail-Adresse bestätigen und Web Push aktivieren“ (Ticket 312, Task 327). Zu sehen: (1) der"
    " Abschnitt „Benachrichtigungen“ auf der Profilseite mit der Karte E-Mail-Adresse (Zeilen 1 bis 12) und der Karte"
    " Push auf diesem Gerät (Zeilen 13 bis 21), (2) die Seite „E-Mail-Adresse bestätigen“ (Zeilen 22 bis 26), (3) die"
    " Offline-Rückfallseite der App (Zeilen 27 und 28), (4) die Bestätigungsdialoge zum Entfernen der Adresse und des Geräts (Zeilen 29 bis 36). Nicht Teil: Umsetzung der Oberfläche, neue Tokens,"
    " Einstellungen je Ereignisart (Story 25), Adressen und Abos Externer.",
    "Festlegungen des Product Owners: Die Adresse wird selbst eingegeben und per Mail bestätigt (2026-12-18);"
    " „Adresse speichern“ bleibt bei unverändertem Wert deaktiviert, alle ungültigen Token zeigen denselben Text, und"
    " „Adresse entfernen“ sowie „Gerät entfernen“ fragen vorher in einem Bestätigungsdialog nach (alle drei"
    " 2026-12-23). Die Geräteliste bleibt außerhalb des Umfangs (offene Frage in Zeile 20).",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden.",
    REUSE,
]


def layout_line(screen, bp):
    if "Dialog" in screen["caption"]:
        return ("%s: Dialog über der Seite im App-Rahmen (Platzhalter, Komponente aus S105; kein Navigationspunkt aktiv);"
                " Mobil als Bottom Sheet, Rand oben {%s}" % (bp["range"], bp["top"]))
    if screen.get("plain"):
        return ("%s: Seite {bg.page} ohne App-Rahmen (eigenständige statische Datei), Inhalt mittig in höchstens"
                " {size.text-max}; Rand seitlich {%s}" % (bp["range"], bp["side"]))
    if screen.get("out"):
        return ("%s: Seite {bg.page} mit App-Rahmen abgemeldet (nur Kopfzeile, Komponente aus S105), Inhalt mittig in"
                " höchstens {size.content-max}; Rand oben {%s}, seitlich {%s}" % (bp["range"], s9.FRAME_TOP, bp["side"]))
    return ("%s: Seite {bg.page} mit App-Rahmen (Platzhalter, Komponente aus S105; kein Navigationspunkt aktiv, /profil"
            " gehört zum Konto), Inhalt mittig in höchstens {size.content-max}; Rand oben {%s}, seitlich {%s}"
            % (bp["range"], s9.FRAME_TOP, bp["side"]))


tl.layout_line = layout_line


def main():
    tl.write_wireframe("S312-kanaele-einrichten",
                       "S312 E-Mail-Adresse und Push einrichten: Wireframe zu Ticket 312 (Task 327)", CANVAS_NOTES,
                       SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

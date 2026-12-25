"""Wireframe zu Story 502 „Als Gast Benachrichtigungen bekommen“ (Task 521): E-Mail und Web Push auf der Gastseite.

Dieses Skript ist die Quelle von S55-gast-benachrichtigung.excalidraw und S55-gast-benachrichtigung.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Gast-Rahmen, Terminseite, Antwortblock und die einheitliche Linkfehler-Seite kommen aus S51-gastseite.py, die Karten
„E-Mail-Adresse“ und „Push auf diesem Gerät“ samt Bausteinen aus S312-kanaele-einrichten.py (dort für die Profilseite
gezeichnet), Button, Alert, Badge und Dialog aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S55-gast-benachrichtigung.py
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


s312 = load("S312-kanaele-einrichten.py")
s51 = load("S51-gastseite.py")
s18, s9, s105, sd, tl = s51.s18, s51.s9, s51.s105, s51.sd, s51.tl
T, Pen = s105.T, s105.Pen

PRIMARY, SECONDARY, DANGER = s105.BUTTON_VARIANTS[0], s105.BUTTON_VARIANTS[1], s105.BUTTON_VARIANTS[2]
ALERT_INFO, ALERT_SUCCESS, ALERT_WARNING, ALERT_ERROR = s105.ALERT_VARIANTS

ADDRESS, NEW_ADDRESS, INVALID_ADDRESS = s312.ADDRESS, s312.NEW_ADDRESS, s312.INVALID_ADDRESS
YES = s51.YES

# --- Texte (Beispieltexte zu Fluent-Schlüsseln, ADR-010) ----------------------

SECTION_TITLE = "Benachrichtigungen"
SECTION_INTRO = ("Wenn du magst, sagen wir dir per E-Mail oder Push Bescheid, wenn sich ein Termin ändert. Das ist"
                 " freiwillig, du kannst auch ohne antworten.")
SECTION_PRIVACY = ("Deine Adresse und dein Gerät sind für andere nie sichtbar, auch nicht für die Leitung des Teams."
                   " Wird dein Name später anonymisiert, löschen wir sie mit.")
EMAIL_SAVED = "Gespeichert. Wir haben eine Mail an %s geschickt." % ADDRESS
PUSH_IOS_GUEST = ("Auf iPhone und iPad bekommen Gäste kein Push, weil die installierte App dein Gast-Cookie nicht"
                  " kennt. Gib oben deine E-Mail-Adresse an.")
PUSH_REMOVE_FAILED = "Das Gerät konnte nicht entfernt werden. Bitte versuche es erneut."

BTN_PUSH_REMOVE_CONFIRM = s312.BTN_PUSH_REMOVE_CONFIRM
BTN_EMAIL_REMOVE_CONFIRM = s312.BTN_EMAIL_REMOVE_CONFIRM
BTN_CANCEL = s312.BTN_DIALOG_CANCEL
BTN_BACK = dict(PRIMARY, key="guest-email-confirm-back", sample="Zum Termin", icon="arrow-right")
BTN_CONFIRM_RETRY = dict(SECONDARY, key="guest-email-confirm-retry", sample="Erneut versuchen", icon="refresh-cw")

CONFIRM_TITLE = "E-Mail-Adresse bestätigen"
CONFIRM_LOADING = "Deine Adresse wird bestätigt …"
CONFIRM_DONE = "Deine E-Mail-Adresse ist bestätigt. Wir schreiben dir ab jetzt auch dorthin."
CONFIRM_INVALID = "Der Link ist abgelaufen oder ungültig."
CONFIRM_INVALID_HELP = ("Öffne ihn in dem Browser, in dem du den Termin geöffnet hast. Eine neue Mail bekommst du"
                        " auf der Terminseite mit „Erneut senden“.")
CONFIRM_ERROR = "Die Adresse konnte nicht bestätigt werden. Bitte versuche es erneut."

GAP = s312.GAP
GAP_SMALL = s312.GAP_SMALL

# --- Bausteine ----------------------------------------------------------------


def push_card(width, **kwargs):
    return s312.push_card(width, **kwargs)


def email_card(width, **kwargs):
    return s312.email_card(width, **kwargs)


def section(email, push):
    """Abschnitt „Benachrichtigungen“ unter der Terminseite; ab Desktop stehen die Karten nebeneinander."""
    def part(width, bp):
        def draw(pen, x, y):
            head = [s312.text_part(SECTION_TITLE, "heading-h2", "text.primary", width),
                    s312.text_part(SECTION_INTRO, "body-m-regular", "text.secondary", width),
                    s312.text_part(SECTION_PRIVACY, "body-s-regular", "text.secondary", width)]
            top = s312.vstack(pen, x, y, head, GAP_SMALL) + GAP
            if sd.is_desktop(bp):
                half = (width - GAP) / 2
                return top + max(email(half)(pen, x, y + top), push(half)(pen, x + half + GAP, y + top))
            return top + s312.vstack(pen, x, y + top, [email(width), push(width)], GAP)
        return draw
    return part


def terminseite(email, push):
    """Terminseite des Gastes (S51, bestätigte Zusage) mit dem Abschnitt vor dem Platz „Konto anlegen“."""
    base = s51.appointment_page(s51.EVENT, s18.state(sel=YES), s51.ROW_YES)

    def factory(width, bp):
        parts = base(width, bp)
        return parts[:-1] + [section(email, push)(width, bp)] + parts[-1:]
    return s51.page_screen(factory)


def e_page(**kwargs):
    return terminseite(lambda w: email_card(w, **kwargs), lambda w: push_card(w, **s312.PUSH_OFF))


def p_page(**kwargs):
    return terminseite(lambda w: email_card(w, **s312.EMAIL_CONFIRMED), lambda w: push_card(w, **kwargs))


def loading_page():
    return terminseite(s312.email_card_loading, s312.push_card_loading)


def error_page():
    return terminseite(s312.section_error, lambda w: (lambda pen, x, y: 0))


# --- Bestätigungsseite --------------------------------------------------------


def confirm_screen(*body):
    def factory(width, bp):
        head = s312.text_part(CONFIRM_TITLE, "heading-h1", "text.primary", width)
        return [head] + [b(width) for b in body]
    return s51.guest_screen(factory)


def c_alert(variant, text):
    return lambda width: s312.alert_part(variant, text, False, width)


def c_buttons(button):
    return lambda width: s312.button_row([(button, "normal")], width)


def c_text(text):
    return lambda width: s312.text_part(text, "body-m-regular", "text.secondary", width)


def invalid_confirm_page(width, bp):
    """Wie die einheitliche Linkfehler-Seite (S51) mit dem Hinweis auf den Browser."""
    return s51.uniform_error_page(width, bp) + [s312.text_part(CONFIRM_INVALID_HELP, "body-m-regular",
                                                                "text.secondary", width)]


# --- Dialoge ------------------------------------------------------------------


def guest_dialog(title, body, buttons, busy=False):
    """Dialog über der Terminseite im Gast-Rahmen: Mobil Bottom Sheet mit gestapelten Aktionen, sonst mittig."""
    def draw(pen, x, y, bp):
        mobile = s9.is_mobile(bp)
        width = bp["width"] if mobile else s9.content_width(bp)
        top = T.px("space.12") if mobile else T.px(bp["top"])
        _, h = s105.draw_overlay(Pen(), 0, 0, width, title, body, buttons, sheet=mobile, busy=busy, stacked=mobile)
        height = max(s51.MIN_HEIGHT, top + h + (0 if mobile else top))
        s51.guest_screen(lambda w, b: [s312.text_part("Terminseite (S51)", "body-s-regular", "text.muted", w)])(
            pen, x, y, dict(bp, _h=height))
        left = x if mobile else x + (bp["width"] - width) / 2
        s105.draw_overlay(pen, left, y + (height - h if mobile else top), width, title, body, buttons, sheet=mobile,
                          busy=busy, stacked=mobile)
        return height
    return draw


def dialog_body(address=None, text="", error=None):
    items = ([s312.paragraph(address, "body-m-semibold")] if address else []) + [s312.paragraph(text)]
    if error:
        items.append(lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, ALERT_ERROR, error, False)[1])
    return s312.stack_body(items)


# --- Bildschirme --------------------------------------------------------------

SECTION_NOTE = (
    "Der Abschnitt h2 guest-notify-title „Benachrichtigungen“ ({typography.style.heading-h2}, {text.primary}) steht"
    " auf der Terminseite des Gastes (S51) unter Angaben, Antwort und Übersicht, vor dem ruhigen Platz „Konto anlegen“;"
    " beim Team-Gast auf jeder Terminseite, die Einstellungen gehören der Person und sind überall gleich. Er"
    " erscheint nur für Gäste mit gültigem Link. Darunter guest-notify-intro ({typography.style.body-m-regular},"
    " {text.secondary}) und guest-notify-privacy ({typography.style.body-s-regular}, {text.secondary}): freiwillig,"
    " für andere nie sichtbar, mit der Anonymisierung gelöscht. Danach je eine Karte für E-Mail und Push (Fläche"
    " {bg.surface}, Rahmen {border.default}, Ecken {radius.2xl}, Innenabstand {space.4}); Desktop nebeneinander, sonst"
    " untereinander, Abstand {space.4}. Kein Badge am Abschnitt, keine Zahl: Er bleibt ruhig, solange nichts"
    " eingerichtet ist. Die Karten sind die aus S312 (Profil), nur ohne Menü und Navigation.")
KEYS_NOTE = ("Texte: Die Schlüssel der Karten sind dieselben wie im Profil (notify-*, S312), die Gastseite braucht sie"
             " aber in ihrem eigenen kleinen Katalog guest.ftl (ADR-007); das zählt zum Größenbudget G-5 (60 KB, keine"
             " Webschriften) der Gast-Tasks.")

EMAIL_SCREENS = [
    dict(caption="E-Mail-Adresse · Zustand Leer: keine Adresse hinterlegt", page=True, draw=e_page(**s312.EMAIL_EMPTY),
         notes=[SECTION_NOTE, KEYS_NOTE,
                "Leer: Badge neutral „Keine Adresse“, Feld mit Platzhalter, Hinweis „Wir schicken dir eine Mail mit"
                " einem Bestätigungslink.“ „Adresse speichern“ ist deaktiviert, bis eine Adresse im Feld steht"
                " (wie S312). Die Adresse wird selbst eingegeben; das Feld ist vom Typ E-Mail (autocomplete=email)."
                " Der Server legt sie bei der Gast-Person ab (guest.set_email), nicht beim Link."]),
    dict(caption="E-Mail-Adresse · Zustand Normal: gespeichert, Bestätigung ausstehend", page=True,
         draw=e_page(**s312.EMAIL_PENDING), notes=[
        "Nach dem Speichern schickt Chronos die Bestätigungsmail; Badge Warnung „Bestätigung ausstehend“ mit clock,"
        " Satz mit der Adresse. Bis zur Bestätigung geht nichts an diese Adresse. Aktionen: „Erneut senden“"
        " (refresh-cw, sekundär) und „Adresse entfernen“ (trash-2, sekundär, mit Bestätigungsdialog, siehe unten).",
        "Ändern: Wer den Text im Feld ändert, kann mit „Adresse speichern“ eine neue Adresse eintragen; sie gilt"
        " erst nach der Bestätigung (Hinweis wie in S312, Zustand „bestätigte Adresse wird geändert“).",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: gespeichert (Meldung)", page=True,
         draw=e_page(**dict(s312.EMAIL_PENDING, notices=[(ALERT_SUCCESS, EMAIL_SAVED, True)])), notes=[
        "Direkt nach dem Speichern steht Alert Erfolg mit Schließen guest-notify-email-saved (S105, role=status)"
        " zwischen Status und Feld. Der Fokus bleibt am Button. Dasselbe Muster zeigt „Mail erneut gesendet“"
        " (s312, notify-email-resent).",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Normal: bestätigt", page=True, draw=e_page(**s312.EMAIL_CONFIRMED),
         notes=[
        "Bestätigt: Badge Erfolg „Bestätigt“ mit circle-check, Satz „Benachrichtigungen per E-Mail gehen an diese"
        " Adresse.“ Es bleibt „Adresse entfernen“; ändern geht im Feld wie oben.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Adresse ungültig", page=True,
         draw=e_page(value=INVALID_ADDRESS, state="Fehler", status=(s312.BADGE_NONE, s312.EMAIL_NONE_TEXT),
                     error=s312.EMAIL_ERROR_INVALID, save_state="normal"), notes=[
        "Ungültige Adresse (validation_error am Feld): Rahmen {border.danger}, darunter circle-x und „Gib eine"
        " gültige E-Mail-Adresse ein.“ in {text.danger}; der Hinweis entfällt. Fehler erst beim Absenden, der Fokus"
        " springt ins Feld. Weitere Gründe (leer, zu lang) wie S312.",
    ]),
    dict(caption="E-Mail-Adresse · Zustand Laden: Speichern läuft", page=True,
         draw=e_page(**dict(s312.EMAIL_PENDING, value=NEW_ADDRESS, state="deaktiviert", save_state="laden",
                            buttons=[(s312.BTN_EMAIL_RESEND, "deaktiviert"), (s312.BTN_EMAIL_REMOVE, "deaktiviert")])),
         notes=["Feld und Buttons deaktiviert ({bg.muted}, {text.muted}); „Adresse speichern“ zeigt „Lädt …“"
                " (aria-busy). Ein zweites Absenden ist ausgeschlossen. Kein Spinner (S105)."]),
    dict(caption="E-Mail-Adresse · Zustand Fehler: Speichern fehlgeschlagen", page=True,
         draw=e_page(**dict(s312.EMAIL_PENDING, value=NEW_ADDRESS, save_state="normal",
                            notices=[(ALERT_ERROR, s312.EMAIL_SAVE_FAILED, False)])), notes=[
        "Netz- oder Serverfehler: Alert Fehler ohne Schließen zwischen Status und Feld; die Eingabe bleibt, alles"
        " ist wieder bedienbar. Scheitert „Erneut senden“, gilt Alert Fehler „Die Mail konnte nicht gesendet werden“"
        " (s312); bei mehr als 5 Mails je Stunde Alert Warnung (s312, notify-email-error-rate).",
    ]),
]

PUSH_SCREENS = [
    dict(caption="Push · Zustand Leer: auf diesem Gerät nicht erlaubt", page=True,
         draw=p_page(**s312.PUSH_OFF), notes=[
        "Karte „Push auf diesem Gerät“ mit Satz, Badge neutral „Nicht aktiv“ und Button primär „Auf diesem Gerät"
        " aktivieren“. Der Klick ist die einzige Stelle, die die Browser-Abfrage auslöst (ADR-008). Das Abo gehört"
        " der Gast-Person und diesem Gerät; Web Push gibt es nur mit eigenem Abo (Entscheidung PO 2026-11-27)."
        " Welcher Zustand erscheint, bestimmt die Seite beim Laden: Browser kann kein Push, iOS, Berechtigung"
        " verweigert, Abo vorhanden, sonst dieser.",
        "Offen (S312, Geräteabgleich): Das Gerät kennt sein Abo über pushManager.getSubscription(); die Kennung für"
        " „Gerät entfernen“ liefert bei Konten push_subscription.find (Task 383). Task 522 schneidet für Gäste nur"
        " guest.push_subscription_add|remove; Offene Frage an Task 522 und den PO: Gäste brauchen auch eine Abfrage der Abo-Kennung (find).",
    ]),
    dict(caption="Push · Zustand Normal: auf diesem Gerät erlaubt", page=True, draw=p_page(**s312.PUSH_ACTIVE), notes=[
        "Badge Erfolg „Auf diesem Gerät aktiv“, Satz, Button sekundär „Gerät entfernen“ (trash-2) mit"
        " Bestätigungsdialog (siehe unten). Andere Geräte der Person erscheinen nicht.",
    ]),
    dict(caption="Push · Zustand Laden: wird aktiviert", page=True, draw=p_page(**s312.PUSH_LOADING), notes=[
        "Nach dem Klick fragt der Browser nach der Berechtigung; der Button zeigt „Lädt …“ (aria-busy), deaktiviert.",
    ]),
    dict(caption="Push · Zustand Fehler: vom Browser blockiert", page=True, draw=p_page(**s312.PUSH_DENIED_STATE),
         notes=["Berechtigung „verweigert“: Alert Warnung ohne Schließen, wo man sie erlaubt, dazu der Button"
                " „Seite neu laden“. Die Sperre hebt nur die Person im Browser auf."]),
    dict(caption="Push · Zustand Fehler: vom Gerät nicht unterstützt", page=True,
         draw=p_page(**s312.PUSH_UNSUPPORTED_STATE), notes=[
        "Fehlen Service Worker, PushManager oder Notification, steht statt Status und Button der Alert Info ohne"
        " Schließen „Dieser Browser kann keine Push-Benachrichtigungen empfangen.“ Kein Button; E-Mail bleibt nutzbar.",
    ]),
    dict(caption="Push · Zustand Fehler: iPhone und iPad im Browser", page=True,
         draw=p_page(status=None, notices=[(ALERT_INFO, PUSH_IOS_GUEST)], buttons=[]), notes=[
        "Entscheidung des Wireframes (Annahme, ungeprüft, Frage an den PO im PR): iOS erlaubt Push nur in der"
        " installierten App. Deren Speicher ist vom Browser getrennt, das Gast-Cookie (__Host-chronos_guest) und der"
        " Rückkehr-Link wären dort nicht vorhanden; ein Gast käme in der App nicht an seinen Termin. Darum bietet die"
        " Gastseite auf iOS im Browser kein Push an und verweist auf E-Mail (anders als S312 für Konten).",
    ]),
    dict(caption="Push · Zustand Fehler: Aktivieren fehlgeschlagen", page=True,
         draw=p_page(status=None, notices=[(ALERT_ERROR, s312.PUSH_ERROR)]), notes=[
        "Schlägt das Abo fehl (Push-Dienst oder guest.push_subscription_add), steht Alert Fehler ohne Schließen statt des"
        " Status; „Auf diesem Gerät aktivieren“ bleibt. Zehn Geräte erreicht: Alert Warnung (s312, notify-push-error-limit)."
        " Ein zurückgenommener Browser-Dialog ist kein Fehler.",
    ]),
    dict(caption="Push · Zustand Fehler: Gerät entfernen fehlgeschlagen", page=True,
         draw=p_page(**dict(s312.PUSH_ACTIVE, notices=[(ALERT_ERROR, PUSH_REMOVE_FAILED)])), notes=[
        "Scheitert „Gerät entfernen“ im Dialog, bleibt dieser offen mit Alert Fehler (siehe Dialog). Danach steht die"
        " Karte unverändert; meldet der Push-Dienst 404 oder 410, löscht der Server das Abo selbst und die Karte zeigt"
        " „Nicht aktiv“.",
    ]),
]

SECTION_STATE_SCREENS = [
    dict(caption="Benachrichtigungen · Zustand Laden: Abschnitt wird geladen", page=True, draw=loading_page(), notes=[
        "Beim Öffnen lädt der Abschnitt Adresse und Geräte (offene Frage an Task 522 und den PO: eine Leseoperation für Gäste fehlt im Taskschnitt). Titel und Rahmen beider Karten stehen sofort, Feld und Button"
        " als Balken in {bg.muted}; der Abschnitt ist ein Ladebereich (aria-busy). Die Terminseite darüber lädt"
        " unabhängig davon.",
    ]),
    dict(caption="Benachrichtigungen · Zustand Fehler: Abschnitt nicht ladbar", page=True, draw=error_page(), notes=[
        "Eine Karte ohne Titel ersetzt beide: Alert Fehler ohne Schließen „Die Benachrichtigungen konnten nicht"
        " geladen werden.“ und Button „Erneut versuchen“ (s312). Kein Feld, damit nichts Leeres gespeichert wird.",
    ]),
    dict(caption="Benachrichtigungen · Zustand Ohne Berechtigung: Link nicht mehr gültig", page=True,
         draw=s51.guest_screen(s51.uniform_error_page), notes=[
        "Ist der Termin-Link widerrufen oder abgelaufen (Terminende + 30 Tage) oder der Team-Link nicht mehr gültig,"
        " zeigt jede Gastseite, auch der Abschnitt, nur die neutrale Seite aus S51: „Dieser Link funktioniert nicht“,"
        " ohne Termin, ohne Adresse, ohne Grund. Die Anfragen des Abschnitts (guest.*) liefern"
        " dann nicht gefunden. Benachrichtigungen an diese Gast-Person stoppen mit dem Link (Empfänger sind nur Gäste"
        " mit gültigem Link, Story 502).",
    ]),
]

CONFIRM_NOTE = (
    "Bestätigungslink aus der E-Mail für Gäste (Festlegung dieses Wireframes): eigene Seite /gast/email-bestaetigen"
    " im schlanken Gast-Rahmen, Token im Fragment (#token=…), nach dem Aufruf mit history.replaceState entfernt (wie"
    " beim Einstieg, S51). Die Seite ruft die Bestätigungsoperation für Gäste (offene Frage an Task 522 und den PO: im Taskschnitt fehlt guest.confirm_email) mit dem Gast-Cookie; das Token gehört der Gast-Person."
    " Der Link in der Mail verweist auf diese Seite statt auf /profil/email-bestaetigen (Profil, S312): Der Planer"
    " (Task 523) wählt den Pfad nach Art der Person. Ein Gast ohne Konto hat kein Profil.")

CONFIRM_SCREENS = [
    dict(caption="Bestätigen · Zustand Laden: Adresse wird bestätigt", page=True,
         draw=confirm_screen(lambda w: s312.confirm_loading(w)), notes=[
        CONFIRM_NOTE,
        "Solange die Antwort fehlt: guest-email-confirm-loading „Deine Adresse wird bestätigt …“"
        " ({typography.style.body-m-regular}, {text.muted}, role=status) über einem Balken in {bg.muted}.",
    ]),
    dict(caption="Bestätigen · Zustand Normal: Adresse bestätigt", page=True,
         draw=confirm_screen(c_alert(ALERT_SUCCESS, CONFIRM_DONE), c_buttons(BTN_BACK)), notes=[
        "Alert Erfolg ohne Schließen guest-email-confirm-done (role=status), dazu Button primär"
        " guest-email-confirm-back „Zum Termin“ mit arrow-right zur Gastseite (/gast, beim Team-Gast die Liste). Dort"
        " steht die Karte im Zustand „bestätigt“. Die Adresse nennt die Seite nicht.",
    ]),
    dict(caption="Bestätigen · Zustand Fehler: Link abgelaufen oder ungültig", page=True,
         draw=confirm_screen(c_alert(ALERT_ERROR, CONFIRM_INVALID), c_text(CONFIRM_INVALID_HELP),
                             c_buttons(BTN_BACK)), notes=[
        "Abgelaufen (24 Stunden), schon benutzt, fremd oder Adresse inzwischen geändert: alle Fälle zeigen denselben"
        " Alert Fehler ohne Schließen (wie S312). Der Hinweis nennt den Ausweg: im selben Browser öffnen, sonst auf"
        " der Terminseite „Erneut senden“.",
    ]),
    dict(caption="Bestätigen · Zustand Fehler: Bestätigen fehlgeschlagen", page=True,
         draw=confirm_screen(c_alert(ALERT_ERROR, CONFIRM_ERROR), c_buttons(BTN_CONFIRM_RETRY)), notes=[
        "Netz- oder Serverfehler: Alert Fehler ohne Schließen und Button sekundär „Erneut versuchen“ mit refresh-cw;"
        " das Token bleibt dafür im Speicher der Seite.",
    ]),
    dict(caption="Bestätigen · Zustand Ohne Berechtigung: kein gültiges Gast-Cookie oder Link nicht mehr gültig",
         page=True, draw=s51.guest_screen(invalid_confirm_page), notes=[
        "Ohne Gast-Cookie (anderes Gerät oder Browser, Daten gelöscht) oder bei nicht mehr gültigem Link ist die"
        " Anfrage nicht angemeldet; beide Fälle sind nicht zu unterscheiden. Die Seite zeigt die einheitliche"
        " Linkfehler-Seite aus S51 und den Hinweis, den Link im Browser der Einladung zu öffnen. Es gibt kein"
        " Konto zum Anmelden: Die Seite leitet nicht zur Anmeldung weiter (anders als S312).",
    ]),
]

DIALOG_SCREENS = [
    dict(caption="Dialog Adresse entfernen · Zustand Normal: Bestätigung", page=False,
         draw=guest_dialog(s312.EMAIL_REMOVE_TITLE, dialog_body(ADDRESS, s312.EMAIL_REMOVE_TEXT),
                           [(BTN_CANCEL, "Fokus"), (BTN_EMAIL_REMOVE_CONFIRM, "normal")]), notes=[
        s312.DIALOG_NOTE.replace("der App-Rahmen", "der Gast-Rahmen"),
        "Titel „Adresse entfernen?“ mit Adresse und Satz; Aktionen sekundär „Abbrechen“ und Gefahr „Adresse"
        " entfernen“ (guest.clear_email). Laden und Fehler wie in S312 (Haupt-Button „Lädt …“, Alert Fehler im"
        " Dialog); ist die Adresse noch unbestätigt, nennt ein Zusatzsatz, dass der Link in der Mail ungültig wird.",
    ]),
    dict(caption="Dialog Gerät entfernen · Zustand Fehler: Entfernen fehlgeschlagen", page=False,
         draw=guest_dialog(s312.PUSH_REMOVE_TITLE, dialog_body(None, s312.PUSH_REMOVE_TEXT, PUSH_REMOVE_FAILED),
                           [(BTN_CANCEL, "Fokus"), (BTN_PUSH_REMOVE_CONFIRM, "normal")]), notes=[
        "Titel „Gerät entfernen?“, Satz, Alert Fehler ohne Schließen über den Aktionen; der Dialog bleibt offen und"
        " „Gerät entfernen“ versucht es erneut. Im Normalzustand fehlt nur der Alert. Der Gefahr-Button meldet das Abo"
        " im Browser ab und löscht es auf dem Server (guest.push_subscription_remove).",
    ]),
]

SCREENS = EMAIL_SCREENS + PUSH_SCREENS + SECTION_STATE_SCREENS + CONFIRM_SCREENS + DIALOG_SCREENS

NOT_APPLICABLE = [
    "Alle Zustände sind für Mobil, Tablet und Desktop gezeichnet. Die Karten stehen auf Mobil und Tablet"
    " untereinander, auf Desktop nebeneinander.",
    "Leer der Bestätigungsseite: nicht zutreffend, sie zeigt keine Liste. Leer des Abschnitts: gezeichnet als"
    " „keine Adresse“ und „nicht erlaubt“.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Gast-Rahmen (S51), Button (primär, sekundär, Gefahr, Laden), Badge,"
    " Alert, Eingabefeld-Rahmen, Dialog und Bottom Sheet mit gestapelten Aktionen. Aus S312: die Karten E-Mail-Adresse"
    " und Push (im Wireframe gezeichnet, keine Komponenten) mit Bausteinen und Texten. Betrachtete Alternative: eigene"
    " Kartenkomponente in S105; abgelehnt, weil nur zwei Stellen (Profil, Gastseite) dasselbe Muster zeigen und die"
    " Umsetzung die Svelte-Bausteine des Profils (Task 331) teilen kann. Keine neuen Tokens, keine neuen Symbole.",
])

CANVAS_NOTES = [
    "Story 502 „Als Gast Benachrichtigungen bekommen“ (Feature 49), Task 521. Zu sehen: der Abschnitt"
    " „Benachrichtigungen“ auf der Terminseite des Gastes (S51) mit E-Mail-Adresse (hinterlegen, ändern, entfernen,"
    " bestätigen) und Web Push auf diesem Gerät (erlauben, abschalten), die Bestätigungsseite für den Link aus der"
    " E-Mail, die neutrale Seite bei nicht mehr gültigem Link und die Bestätigungsdialoge. Nicht Teil: Umsetzung der"
    " Oberfläche, neue Tokens.",
    "Entscheidungen PO (Feature 49, Story 502, 2026-12-25): Gäste hinterlegen freiwillig eine E-Mail-Adresse und"
    " erlauben auf ihrem Gerät Web Push; beides gehört der Gast-Person und ist für andere nie sichtbar. Web Push nur"
    " mit eigenem Abo. Keine Vererbung zwischen Teams. Gastdaten werden anonymisiert (Task 466), Adresse und Abos"
    " werden dann mitgelöscht.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden.",
    REUSE,
]


def layout_line(screen, bp):
    if "Dialog" in screen["caption"]:
        return ("%s: Dialog über der Terminseite im Gast-Rahmen (Platzhalter, nur Logo in der Kopfzeile); Mobil als"
                " Bottom Sheet, Rand oben {%s}" % (bp["range"], bp["top"]))
    if "Bestätigen" in screen["caption"] or "Link nicht mehr gültig" in screen["caption"]:
        return s51.layout_line(screen, bp)
    return s51.layout_line(dict(screen, column=s51.WIDE_COLUMN), bp)


tl.layout_line = layout_line


def main():
    tl.write_wireframe("S55-gast-benachrichtigung",
                       "S55 Benachrichtigung auf der Gastseite: Wireframe zu Story 502 (Task 521)", CANVAS_NOTES,
                       SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

"""Wireframe zu Story 30 „Profil mit Anzeigename“ (Task 134).

Dieses Skript ist die Quelle von S30-profil.excalidraw und S30-profil.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

App-Rahmen mit Konto-Menü, Button, Alert und Eingabefeld-Rahmen kommen aus S105-basiskomponenten.py, Seitenlayout,
Fehlerblock und Rahmenraster aus S9 und S239-terminliste.py. Das Konto-Menü bekommt dort den Anzeigenamen und den
Eintrag „Profil“ (Parameter account).

Aufruf: python3 -I designs/wireframes/generator/S30-profil.py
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
s9 = tl.s9
s105 = tl.s105
T = s105.T
Pen = s105.Pen

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_SAVE = dict(PRIMARY, key="profile-save", sample="Speichern", icon="check")
BTN_SAVE_EN = dict(BTN_SAVE, sample="Save")
BTN_RETRY = dict(SECONDARY, key="profile-retry", sample="Erneut versuchen", icon="refresh-cw")

NAME = "Maria Becker"
NAME_TOO_LONG = "Maria Katharina Sophia Charlotte Elisabeth von Hohenlohe-Langenburg-Schillingsfürst"
ACCOUNT = dict(name=NAME, items=[dict(label="Profil", icon="circle-user"), s105.ACCOUNT_ITEMS[0]])

DE = dict(title="Profil", name="Anzeigename", name_hint="Höchstens 64 Zeichen.", language="Sprache",
          language_hint="Gilt nach dem Speichern auf jedem Gerät, auf dem du dich anmeldest.",
          privacy="Chronos speichert hier nur deinen Anzeigenamen und deine Sprache. Weitere Daten aus der Anmeldung,"
                  " etwa die E-Mail-Adresse, übernimmt Chronos nicht.",
          saved="Profil gespeichert", button=BTN_SAVE)
EN = dict(title="Profile", name="Display name", name_hint="At most 64 characters.", language="Language",
          language_hint="Applies after saving on every device you sign in on.",
          privacy="Chronos only stores your display name and your language here. It does not take over other data from"
                  " the sign-in, such as your email address.",
          saved="Profile saved", button=BTN_SAVE_EN)
EMPTY_NAME_ERROR = "Gib einen Anzeigenamen ein."
LONG_NAME_ERROR = "Der Name darf höchstens 64 Zeichen lang sein."
SAVE_ERROR = "Das Profil konnte nicht gespeichert werden. Bitte versuche es erneut."
LOAD_ERROR = "Das Profil konnte nicht geladen werden."
REDIRECT = "Weiterleitung zur Anmeldung …"
SKELETON_LABEL = 72


# --- Formular -----------------------------------------------------------------

def draw_field(pen, x, y, width, label, value, state, color, message):
    """Textfeld oder Auswahl (value mit chevron, wenn message[0] == "select"); gibt die Höhe zurück."""
    kind, hint, error = message
    gap = T.px("space.1")
    disabled = state == "deaktiviert"
    cy = y + pen.text(x, y, label, "body-s-semibold", "text.muted" if disabled else "text.primary")[1] + gap
    s105.draw_control_box(pen, x, cy, width, s105.CONTROL_HEIGHT, state)
    room = width - 2 * T.px("space.3") - (T.px("space.5") if kind == "select" else 0)
    pen.text(x + T.px("space.3"), cy + (s105.CONTROL_HEIGHT - 24) / 2, s9.fit_one_line(value, room),
             "body-m-regular", "text.muted" if disabled else color)
    if kind == "select":
        pen.chevron(x + width - T.px("space.5"), cy + s105.CONTROL_HEIGHT / 2, 5,
                    T.color("text.muted" if disabled else "text.secondary"))
    cy += s105.CONTROL_HEIGHT
    spec = dict(hint=hint, error=error)
    cy += gap + s105.draw_message(pen, x, cy + gap, width, spec, "Fehler" if state == "Fehler" else "mit Hinweistext")
    return cy - y


def form(width, text=DE, name=NAME, name_state="normal", name_color="text.primary", language_value="Deutsch",
         language_state="normal", button_state="normal", name_error=None, save_error=False, saved=False,
         head_text=None):
    """Seite: Überschrift, Statusmeldung, Formular mit einem Speichern-Button, Hinweis zur Datensparsamkeit."""
    def heading(pen, x, y):
        return pen.text(x, y, head_text or text["title"], "heading-h1", "text.primary", width=width)[1]

    def notice(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, text["saved"], True)[1]

    def the_form(pen, x, y):
        top = y
        y += draw_field(pen, x, y, width, text["name"], name, name_state, name_color,
                        ("text", text["name_hint"], name_error)) + T.px("space.4")
        y += draw_field(pen, x, y, width, text["language"], language_value, language_state, "text.primary",
                        ("select", text["language_hint"], None)) + T.px("space.6")
        if save_error:
            y += s9.draw_alert(pen, x, y, width, ALERT_ERROR, SAVE_ERROR, False)[1] + T.px("space.4")
        y += s105.draw_button(text["button"], button_state)(pen, x, y)[1]
        return y - top

    def privacy(pen, x, y):
        return pen.text(x, y, text["privacy"], "body-s-regular", "text.secondary", width=width)[1]
    parts = [heading] + ([notice] if saved else []) + [the_form, privacy]
    return parts


def page(**kwargs):
    return lambda width, bp: form(width, **kwargs)


def skeleton(width, bp):
    """Profil lädt: Überschrift steht, Felder und Button als Balken in {bg.muted}."""
    muted = T.color("bg.muted")

    def bars(pen, x, y):
        top = y
        for _ in range(2):
            pen.rect(x, y, SKELETON_LABEL, T.type_style("body-s-semibold")["line"], fill=muted, stroke=muted,
                     radius=T.px("radius.md"))
            y += T.type_style("body-s-semibold")["line"] + T.px("space.1")
            pen.rect(x, y, width, s105.CONTROL_HEIGHT, fill=muted, stroke=muted, radius=T.px("radius.lg"))
            y += s105.CONTROL_HEIGHT + T.px("space.4")
        y += T.px("space.2")
        pen.rect(x, y, 120, s105.CONTROL, fill=muted, stroke=muted, radius=s105.CONTROL / 2)
        return y + s105.CONTROL - top
    return [lambda pen, x, y: pen.text(x, y, DE["title"], "heading-h1", "text.primary", width=width)[1], bars]


def load_error(width, bp):
    return [lambda pen, x, y: pen.text(x, y, DE["title"], "heading-h1", "text.primary", width=width)[1],
            tl.error_block(width, LOAD_ERROR, BTN_RETRY)]


# --- Bildschirme --------------------------------------------------------------

def menu_screen(parts_factory):
    """Seite im App-Rahmen (S105) mit geöffnetem Konto-Menü; sonst wie s9.framed_screen, ohne aktiven Navigationspunkt."""
    def draw(pen, x, y, bp):
        _, (ax, ay, aw, _) = s105.draw_app_frame(bp["width"], 1000, "in", "profil")
        column = min(aw - 2 * T.px(bp["side"]), T.px("size.content-max"))
        parts = parts_factory(column, bp)
        top = ay + T.px(s9.FRAME_TOP)
        height = s9.frame_height(bp, top + s9.stack(Pen(), 0, 0, parts))
        draw_frame, _ = s105.draw_app_frame(bp["width"], height, "in", "profil", True, account=ACCOUNT)
        draw_frame(pen, x, y, "frame")
        s9.stack(pen, x + ax + (aw - column) / 2, y + top, parts)
        draw_frame(pen, x, y, "menu")
        return height
    return draw


def signed_out(pen, x, y, bp):
    """Ohne Sitzung: App-Rahmen abgemeldet (nur Kopfzeile), darunter die Weiterleitung."""
    height = s9.MIN_FRAME_HEIGHT
    draw_frame, (ax, ay, aw, _) = s105.draw_app_frame(bp["width"], height, "out")
    draw_frame(pen, x, y)
    column = min(aw - 2 * T.px(bp["side"]), T.px("size.content-max"))
    pen.text(x + ax + (aw - column) / 2, y + ay + T.px(s9.FRAME_TOP), REDIRECT, "body-s-regular", "text.muted",
             width=column)
    return height


def framed(parts_factory):
    return s9.framed_screen(parts_factory, "profil")


def layout_line(screen, bp):
    if screen.get("out"):
        return ("%s: Seite {bg.page} mit App-Rahmen abgemeldet (nur Kopfzeile, Komponente aus S105), Inhalt mittig in"
                " höchstens {size.content-max}; Rand oben {%s}, seitlich {%s}" % (bp["range"], s9.FRAME_TOP, bp["side"]))
    return ("%s: Seite {bg.page} mit App-Rahmen (Platzhalter, Komponente aus S105; kein Navigationspunkt aktiv, /profil"
            " gehört zum Konto), Inhalt mittig in höchstens {size.content-max}; Rand oben {%s}, seitlich {%s}"
            % (bp["range"], s9.FRAME_TOP, bp["side"]))


tl.layout_line = layout_line

PAGE_NOTE = ("Seite /profil: h1 profile-title „Profil“ ({typography.style.heading-h1}, {text.primary}), darunter"
             " ein Formular mit Abstand {space.6}, Felder untereinander mit Abstand {space.4}. Mobil, Tablet und"
             " Desktop zeigen dieselbe Spalte; es gibt keine zweite Spalte.")
FIELD_NOTE = ("Felder aus S105: Beschriftung oben ({typography.style.body-s-semibold}), Feld {size.control} hoch,"
              " Fläche {bg.surface}, Rahmen {border.control}, Ecken {radius.lg}, Hinweis darunter"
              " ({typography.style.body-s-regular}, {text.secondary}). Anzeigename: profile-name-label, Hinweis"
              " profile-name-hint; Sprache: Auswahlfeld profile-language-label mit Hinweis profile-language-hint.")

SCREENS = [
    dict(caption="Profil · Zustand Normal: Profil geladen", page=True, draw=framed(page()), notes=[
        PAGE_NOTE, FIELD_NOTE,
        "Ein Formular, ein Button: primär profile-save „Speichern“ mit check ({brand.primary}, {text.on-brand}). Name"
        " und Sprache werden gemeinsam gespeichert (Operation person.update_profile); der Button ist immer aktiv,"
        " Fehler zeigt erst das Absenden.",
        "Sprache: Auswahl „Browsersprache“, „Deutsch“, „English“ (profile-language-browser, -de, -en). Ist noch keine"
        " Sprache gewählt (leer am Konto), steht „Browsersprache“ gewählt und die Oberfläche folgt dem Browser."
        " Optionsnamen in der eigenen Sprache, damit man sie auch in der falschen Sprache findet (Vorschlag, PO prüft).",
        "Hinweis zur Datensparsamkeit profile-privacy ({typography.style.body-s-regular}, {text.secondary}) unter"
        " dem Formular: nur Name und Sprache, keine weiteren Daten aus der Anmeldung (QA-007, RB-006).",
    ]),
    dict(caption="Profil · Zustand Normal: Konto-Menü der Navigation geöffnet", page=True,
         draw=menu_screen(page()), notes=[
        "Das Konto-Menü aus S105 mit den Ergänzungen dieses Tasks (Parameter account): unter der Überschrift"
        " „Konto“ steht der Anzeigename account-menu-name „Maria Becker“ ({typography.style.body-m-semibold},"
        " {text.primary}), dann die Einträge account-menu-profile „Profil“ (circle-user) und auth-logout „Abmelden“"
        " (log-out, wie S29). Fokus beim Öffnen auf „Profil“.",
        "Mobil öffnet der Konto-Knopf in der Kopfzeile das Menü unter sich, ab Tablet öffnet es der Konto-Punkt der"
        " Rail bzw. Seitenleiste nach oben. Der Eintrag „Profil“ führt zu /profil. Der Name im Menü zeigt immer den"
        " gespeicherten Namen; nach dem Speichern ist er sofort neu.",
        "Keine neue Komponente: dasselbe Menü, nur um Namen und einen Eintrag erweitert. Ist der Name noch leer"
        " (Zeile 11), entfällt die Namenszeile, die Einträge „Profil“ und „Abmelden“ bleiben.",
    ]),
    dict(caption="Profil · Zustand Normal: gespeichert, Statusmeldung", page=True,
         draw=framed(page(name="Maria B.", saved=True)), notes=[
        "Nach erfolgreichem Speichern bleibt die Seite stehen; Alert Erfolg mit Schließen profile-saved „Profil"
        " gespeichert“ (S105, role=status) steht zwischen Überschrift und Formular, Abstand {space.6}. Die Felder"
        " zeigen die gespeicherten Werte (hier der Name auf „Maria B.“ geändert), das Konto-Menü (Zeile 2) den neuen Namen.",
        "Der Fokus bleibt am Speichern-Button; die Meldung wird vorgelesen, ohne den Fokus zu nehmen.",
    ]),
    dict(caption="Profil · Zustand Normal: gespeichert, Sprache auf English gewechselt", page=True,
         draw=framed(page(text=EN, name="Maria B.", language_value="English", saved=True)), notes=[
        "Sprachwechsel wirkt nach dem Speichern: Ab sofort stehen alle Texte der Seite in der gewählten Sprache"
        " (RB-001, Katalog aus Ticket 47), auch die Meldung. Dieselben Schlüssel, andere Texte; es gibt keinen Neustart"
        " und keine Vorschau vor dem Speichern.",
        "Die Wahl liegt am Konto und gilt bei der nächsten Anmeldung auf jedem Gerät. Gespeichert wird erst mit dem"
        " Button; wer die Auswahl ändert und die Seite verlässt, behält die alte Sprache.",
    ]),
    dict(caption="Profil · Zustand Laden: Speichern läuft", page=True,
         draw=framed(page(name_state="deaktiviert", language_state="deaktiviert", button_state="laden")), notes=[
        "Während des Speicherns sind beide Felder deaktiviert ({bg.muted}, {text.muted}); der Button zeigt"
        " button.loading „Lädt …“ (aria-busy). Ein zweites Absenden ist so ausgeschlossen. Kein Spinner (der"
        " Symbolsatz hat keinen, siehe S105).",
    ]),
    dict(caption="Profil · Zustand Fehler: Name leer (Pflichtfeld)", page=True,
         draw=framed(page(name="Dein Anzeigename", name_state="Fehler", name_color="text.muted",
                          name_error=EMPTY_NAME_ERROR)), notes=[
        "Der Name ist Pflicht (getrimmt, nicht leer, wie beim Teamnamen). Das Feld bekommt den Fehlerrahmen"
        " {border.danger} und darunter circle-x mit profile-name-error-empty „Gib einen Anzeigenamen ein.“"
        " ({text.danger}); der Hinweis „Höchstens 64 Zeichen.“ entfällt, solange der Fehler da ist.",
        "Der Fehler erscheint beim Absenden, nicht bei jedem Tastendruck. Der Fokus springt auf das Feld. Gespeichert"
        " wird nichts, auch die Sprache nicht.",
    ]),
    dict(caption="Profil · Zustand Fehler: Name zu lang", page=True,
         draw=framed(page(name=NAME_TOO_LONG, name_state="Fehler", name_error=LONG_NAME_ERROR)), notes=[
        "Zu langer Name: Fehlermeldung profile-name-error-too-long „Der Name darf höchstens 64 Zeichen lang sein.“"
        " am Feld. Obergrenze 64 Zeichen (Festlegung PO 2026-12-18). Lange Eingaben werden im Feld mit „…“ gekürzt gezeichnet, das Feld scrollt.",
    ]),
    dict(caption="Profil · Zustand Fehler: Speichern fehlgeschlagen", page=True,
         draw=framed(page(save_error=True)), notes=[
        "Netz- oder Serverfehler beim Speichern: Alert Fehler ohne Schließen profile-save-error über dem Button,"
        " Abstand {space.4}. Die Eingaben bleiben stehen, alle Bedienelemente sind wieder aktiv; erneutes Speichern"
        " versucht es noch einmal.",
    ]),
    dict(caption="Profil · Zustand Laden: Profil wird geladen", page=True, draw=framed(skeleton), notes=[
        "Die Überschrift steht sofort, Felder und Button als Balken in {bg.muted} (wie das Skelett in S239); das"
        " Formular ist erst bedienbar, wenn das Profil da ist. Die Seite meldet sich als Ladebereich (aria-busy).",
    ]),
    dict(caption="Profil · Zustand Fehler: Profil nicht ladbar", page=True, draw=framed(load_error), notes=[
        "Laden fehlgeschlagen: Alert Fehler ohne Schließen profile-load-error und der Button sekundär profile-retry"
        " „Erneut versuchen“ mit refresh-cw (Muster aus S9 und S239); kein Formular, damit nichts Leeres gespeichert"
        " werden kann.",
    ]),
    dict(caption="Profil · Zustand Leer: Konto ohne Namen", page=True,
         draw=framed(page(name="Dein Anzeigename", name_color="text.muted")), notes=[
        "Bestehende Konten ohne Namen bekommen ihn beim nächsten Login nachgetragen (Festlegung PO 2026-12-18);"
        " bis dahin ist das Feld leer und zeigt den Platzhalter profile-name-placeholder ({text.muted}). Das Konto-Menü"
        " zeigt dann keine Namenszeile (Menü wie in Zeile 2, nur ohne Namen). Speichern ohne Namen führt zum Fehler in Zeile 6.",
        "Ein Profil ohne Daten gibt es sonst nicht: Ein neues Konto hat den Namen aus Keycloak (Claim name, Rückfall"
        " preferred_username).",
    ]),
    dict(caption="Profil · Zustand Ohne Berechtigung: abgemeldet, Weiterleitung zur Anmeldung", out=True,
         draw=signed_out, notes=[
        "Wer /profil ohne Sitzung aufruft (oder dessen Sitzung abläuft), sieht den App-Rahmen abgemeldet und wird zur"
        " Anmeldung weitergeleitet: Text auth-redirecting „Weiterleitung zur Anmeldung …“ ({typography.style.body-s-regular},"
        " {text.muted}, role=status), wie in S29 (Laden). Nach der Anmeldung kehrt die Person zu /profil zurück.",
        "Eine feinere Berechtigung gibt es nicht: Die Operation gilt nur für die Person selbst (K-002), die Seite zeigt"
        " nie das Profil einer anderen Person.",
    ]),
]

NOT_APPLICABLE = [
    "Leer: Das Profil hat immer Werte; der Sonderfall Konto ohne Namen steht in Zeile 11.",
    "Ohne Berechtigung: Es gibt keine Berechtigungsstufen (M-002), jede Person bearbeitet nur ihr eigenes Profil"
    " (K-002). Gezeichnet ist die Sitzung, die fehlt (Zeile 12).",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: App-Rahmen mit Navigation und Konto-Menü (um Namen und Eintrag"
    " „Profil“ erweitert, Parameter account, Standard unverändert), Button (primär, sekundär, Laden), Alert (Erfolg,"
    " Fehler), Eingabefeld-Rahmen und Meldung; aus S9 Seitenlayout, aus S239 Fehlerblock und Skelett-Muster.",
    "Im Wireframe gezeichnet, keine Komponenten (Regeln in designs/README.md, „Fehlende Komponenten“): Auswahlfeld"
    " mit Wert und Winkel (S105 zeichnet es nur als Platzhalterwert), Formular-Skelett aus Balken. Fehlende Tokens und"
    " Symbole: keine neuen. Offen wie in S15: Spinner, border.warning.",
])

CANVAS_NOTES = [
    "Story 30 „Profil mit Anzeigename“ (Ticket 30, Task 134). Zu sehen: die Seite /profil im App-Rahmen mit einem"
    " Formular (Anzeigename, Sprache, ein Speichern-Button), Hinweis zur Datensparsamkeit, das Konto-Menü der Navigation"
    " mit Namen sowie den Einträgen „Profil“ und „Abmelden“, alle Zustände von Normal bis abgemeldet. Nicht Teil:"
    " Umsetzung der Oberfläche, weitere Profilfelder, neue Tokens und Komponenten.",
    "Festlegungen des Product Owners 2026-12-18 (Ticket 30): Anzeigename ist ein Chronos-Feld, vorbelegt aus Keycloak,"
    " Name und Sprache in einem Formular mit einem Button, Sprache ohne Wahl folgt dem Browser, Namensregel wie beim"
    " Teamnamen, Obergrenze 64 Zeichen. Eigene Vorschläge (PO prüft im PR): Option „Browsersprache“ im Auswahlfeld,"
    " Fehler erst beim Absenden, Meldung „Profil gespeichert“ statt Weiterleitung.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden.",
    REUSE,
]


def main():
    tl.write_wireframe("S30-profil", "S30 Profil mit Anzeigename: Wireframe zu Ticket 30 (Task 134)", CANVAS_NOTES,
                       SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

"""Wireframe zu Story 25 „Kanäle je Ereignisart ein- und ausschalten“ (Task 133).

Dieses Skript ist die Quelle von S25-kanaele-einstellen.excalidraw und S25-kanaele-einstellen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Seite, Karte, Alert, Button und Rahmenraster kommen aus S312-kanaele-einrichten.py (und über dieses aus S105, S9, S30
und S239-terminliste.py); die Auswahlkästchen aus S105.

Aufruf: python3 -I designs/wireframes/generator/S25-kanaele-einstellen.py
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


n = load("S312-kanaele-einrichten.py")
tl, s9, s105, T, Pen = n.tl, n.s9, n.s105, n.T, n.Pen

# --- Texte (Beispieltexte zu Fluent-Schlüsseln, ADR-010) ----------------------

PREF_TITLE = "Meldungen je Ereignis"
PREF_INTRO = ("Lege fest, auf welchen Wegen du jedes Ereignis bekommst. Eine Änderung gilt sofort, auch für Meldungen,"
              " die schon geplant, aber noch nicht verschickt sind.")
CHANNEL_PUSH = "Web Push"
CHANNEL_EMAIL = "E-Mail"
NO_MESSAGE = "Du bekommst keine Meldung zu diesem Ereignis."
PUSH_MISSING = "Web Push ist noch auf keinem deiner Geräte eingerichtet. Deine Wahl gilt, sobald du Push einrichtest."
EMAIL_MISSING = ("Für E-Mail fehlt eine bestätigte Adresse. Deine Wahl gilt, sobald du eine Adresse bestätigt hast.")
BOTH_MISSING = ("Weder Web Push noch E-Mail sind eingerichtet. Deine Wahl gilt, sobald du einen Weg eingerichtet hast.")
SET_UP_LINK = "Wege oben einrichten"
SAVING = "Speichert …"
SAVED = "Gespeichert"
SAVE_FAILED = "Die Einstellung konnte nicht gespeichert werden. Sie steht wieder auf dem alten Wert."
LOAD_FAILED = "Die Einstellungen konnten nicht geladen werden."

EVENTS = [
    dict(key="invited", name="Einladung zu einem Termin", note="Ein Termin wird angelegt und du bist eingeladen."),
    dict(key="changed", name="Termin geändert oder verschoben", note="Zeit, Ort oder Titel eines Termins ändern sich."),
    dict(key="cancelled", name="Termin abgesagt", note="Ein Termin, zu dem du eingeladen bist, fällt aus."),
]

BTN_RETRY = dict(n.SECONDARY, key="notify-pref-retry", sample="Erneut versuchen", icon="refresh-cw")

CHANNEL_COLUMN = 96
WIDE_FROM = 480
CHOICE = s105.CHOICE_SIZE
ROW_GAP = n.T.px("space.3")

# --- Auswahlkästchen ----------------------------------------------------------


def draw_checkbox(pen, x, y, checked, state="normal"):
    """Kästchen aus S105; S105 zeichnet nur ungewählt, gewählt ist {brand.primary} mit check (Lücke, siehe Anmerkung)."""
    if not checked:
        s105.draw_choice(pen, x, y, False, False, state)
        return
    fill = "text.muted" if state == "deaktiviert" else "brand.primary"
    error = state == "Fehler"
    pen.rect(x, y, CHOICE, CHOICE, fill=T.color(fill), stroke=T.color("border.danger" if error else fill),
             radius=T.px("radius.md") / 2, stroke_width=2 if error else 1)
    pen.icon("check", x + 2, y + 2, CHOICE - 4, "text.on-brand")
    if state == "Fokus":
        ring = s105.FOCUS_GAP + s105.FOCUS_RING_WIDTH / 2
        pen.rect(x - ring, y - ring, CHOICE + 2 * ring, CHOICE + 2 * ring, stroke=T.color("focus.ring"),
                 radius=T.px("radius.md") / 2 + ring, stroke_width=s105.FOCUS_RING_WIDTH)


def cell_checkbox(pen, x, y, cell):
    draw_checkbox(pen, x, y, cell["on"], cell.get("state", "normal"))


# --- Matrix -------------------------------------------------------------------

def warning_line(width):
    """Hinweis unter einer Ereignisart ohne jeden Kanal: Symbol und Text, nie nur Farbe."""
    def draw(pen, x, y):
        pen.icon("triangle-alert", x, y + 2, T.px("size.icon-md"), "text.warning")
        indent = T.px("size.icon-md") + T.px("space.2")
        _, h = pen.text(x + indent, y, NO_MESSAGE, "body-s-regular", "text.warning", width=width - indent)
        return max(h, T.px("size.icon-md"))
    return draw


def event_head(event, width):
    def draw(pen, x, y):
        h = pen.text(x, y, event["name"], "body-m-semibold", "text.primary", width=width)[1]
        h += pen.text(x, y + h, event["note"], "body-s-regular", "text.secondary", width=width)[1]
        return h
    return draw


def narrow_row(event, cells, inner):
    """Mobil: Name und Satz, darunter je Kanal eine Zeile von Höhe {size.control} mit Kästchen und Beschriftung."""
    def draw(pen, x, y):
        top = y
        y += event_head(event, inner)(pen, x, y) + T.px("space.1")
        for label, cell in ((CHANNEL_PUSH, cells[0]), (CHANNEL_EMAIL, cells[1])):
            disabled = cell.get("state") == "deaktiviert"
            cell_checkbox(pen, x, y + (s105.CONTROL - CHOICE) / 2, cell)
            pen.text(x + CHOICE + T.px("space.2"), y + (s105.CONTROL - 24) / 2, label, "body-m-regular",
                     "text.muted" if disabled else "text.primary")
            y += s105.CONTROL
        if not cells[0]["on"] and not cells[1]["on"]:
            y += T.px("space.1") + warning_line(inner)(pen, x, y + T.px("space.1"))
        return y - top
    return draw


def wide_row(event, cells, inner):
    """Ab Tablet: Name und Satz links, rechts je Kanal eine Spalte mit dem Kästchen mittig."""
    text_w = inner - 2 * CHANNEL_COLUMN

    def draw(pen, x, y):
        head_h = event_head(event, text_w)(pen, x, y)
        row_h = max(head_h, s105.CONTROL)
        for i, cell in enumerate(cells):
            cx = x + text_w + i * CHANNEL_COLUMN + (CHANNEL_COLUMN - CHOICE) / 2
            cell_checkbox(pen, cx, y + (row_h - CHOICE) / 2, cell)
        if not cells[0]["on"] and not cells[1]["on"]:
            row_h += T.px("space.1") + warning_line(text_w)(pen, x, y + row_h + T.px("space.1"))
        return row_h
    return draw


def column_heads(inner):
    def draw(pen, x, y):
        text_w = inner - 2 * CHANNEL_COLUMN
        for i, label in enumerate((CHANNEL_PUSH, CHANNEL_EMAIL)):
            tw, th = Pen().text(0, 0, label, "body-s-semibold", "text.primary")
            pen.text(x + text_w + i * CHANNEL_COLUMN + (CHANNEL_COLUMN - tw) / 2, y, label, "body-s-semibold",
                     "text.primary")
        return 20
    return draw


def divider(inner):
    def draw(pen, x, y):
        pen.line(x, y, x + inner, y, T.color("border.default"))
        return 1
    return draw


def matrix(inner, rows):
    """rows: je Ereignisart (push-Zelle, e-mail-Zelle); Mobil Blöcke, ab {WIDE_FROM} px eine Tabelle mit Spalten."""
    wide = inner >= WIDE_FROM
    parts = [column_heads(inner)] if wide else []
    for i, (event, cells) in enumerate(zip(EVENTS, rows)):
        if i or wide:
            parts.append(divider(inner))
        parts.append((wide_row if wide else narrow_row)(event, cells, inner))
    return lambda pen, x, y: n.vstack(pen, x, y, parts, n.GAP_SMALL)


def status_line(kind):
    """Rückmeldung zum Speichern über der Matrix; role=status."""
    def make(inner):
        def draw(pen, x, y):
            if kind == "saving":
                return pen.text(x, y, SAVING, "body-s-regular", "text.muted")[1]
            pen.icon("circle-check", x, y + 2, T.px("size.icon-md"), "text.success")
            return pen.text(x + T.px("size.icon-md") + T.px("space.2"), y, SAVED, "body-s-regular",
                            "text.success")[1]
        return draw
    return make


def setup_link(inner):
    """Verweis auf die Karten oberhalb: Textlink, Farbe {text.brand}."""
    def draw(pen, x, y):
        w, h = pen.text(x, y, SET_UP_LINK, "body-s-semibold", "text.brand")
        pen.line(x, y + h - 2, x + w, y + h - 2, T.color("text.brand"))
        return h
    return draw


def cell(on, state="normal"):
    return dict(on=on, state=state)


ALL_ON = [(cell(True), cell(True))] * 3
MIXED = [(cell(True), cell(True)), (cell(True), cell(False)), (cell(False), cell(False))]


def pref_card(width, rows=ALL_ON, missing=None, status=None, error=None):
    """Karte „Meldungen je Ereignis“: Satz, optional Hinweis auf fehlende Wege, Status, Matrix."""
    def make(inner):
        parts = [n.text_part(PREF_INTRO, width=inner)]
        if missing:
            parts.append(n.alert_part(n.ALERT_INFO, missing, False, inner))
            parts.append(setup_link(inner))
        if error:
            parts.append(n.alert_part(n.ALERT_ERROR, error, False, inner))
        if status:
            parts.append(status_line(status)(inner))
        parts.append(matrix(inner, rows))
        return lambda pen, x, y: n.vstack(pen, x, y, parts, n.GAP_SMALL)
    return n.card(width, [make], PREF_TITLE)


def pref_loading(width):
    return n.card(width, [n.skeleton_part(3)], PREF_TITLE)


def pref_error(width):
    def make(inner):
        return lambda pen, x, y: n.vstack(pen, x, y, [n.alert_part(n.ALERT_ERROR, LOAD_FAILED, False, inner),
                                                       n.button_row([(BTN_RETRY, "normal")], inner)], n.GAP)
    return n.card(width, [make], PREF_TITLE)


# --- Seite --------------------------------------------------------------------

def above_placeholder(width):
    """Platzhalter der Karten E-Mail-Adresse und Push aus S312."""
    def draw(pen, x, y):
        height = T.px("space.12")
        pen.rect(x, y, width, height, stroke=s105.CHROME_STROKE, dashed=True)
        pen.centered(x, y, width, height, "Karten E-Mail-Adresse und Push (S312)", "body-s-regular", "text.muted")
        return height
    return draw


def page(card):
    def factory(width, bp):
        return [n.text_part(n.TITLE, "heading-h1", "text.primary", width), n.form_placeholder(width),
                n.text_part(n.SECTION_TITLE, "heading-h2", "text.primary", width), above_placeholder(width),
                card(width)]
    return n.framed(factory)


# --- Bildschirme --------------------------------------------------------------

PAGE_NOTE = ("Die Karte „Meldungen je Ereignis“ ist der letzte Teil des Abschnitts h2 notify-title „Benachrichtigungen“"
             " auf /profil (S312, Task 327), unter den Karten E-Mail-Adresse und Push (hier als gestrichelter Platz"
             " gezeichnet) und kein eigener Menüpunkt. Fläche {bg.surface}, Rahmen {border.default}, Ecken"
             " {radius.2xl}, Innenabstand {space.4}, Titel notify-pref-title ({typography.style.heading-h3}), Satz"
             " notify-pref-intro ({typography.style.body-s-regular}, {text.secondary}), Abstand der Teile {space.3}.")
MATRIX_NOTE = ("Je Ereignisart nach M-004 eine Zeile (heute notify-pref-invited, notify-pref-changed,"
               " notify-pref-cancelled) mit Namen ({typography.style.body-m-semibold}, {text.primary}) und einem Satz"
               " ({typography.style.body-s-regular}, {text.secondary}), je Kanal ein Auswahlkästchen aus S105 (24 × 24"
               " px, Rahmen {border.control}). Alle Ereignisarten sind je Kanal abschaltbar, es gibt keine"
               " Pflichtmeldungen (PO 2026-12-23). Standard ist „an“; die Liste wächst mit neuen Ereignisarten, ohne dass"
               " sich das Muster ändert (Erinnerungszeitpunkte gehören zu Ticket 26, nicht hierher). Gezeigt sind die drei"
               " Ereignisarten, die der Planer heute kennt; die übrigen Ereignisse aus M-004 (Zusammenfassung, Nachricht,"
               " Team-Änderungen u. a.) werden erst mit ihren Stories geplant und kommen dann als weitere Zeilen hinzu."
               " Offene Frage an den PO: Gruppierung, falls die Liste über etwa zehn Zeilen wächst (auf 320 px wären"
               " es Blöcke von je rund 170 px).")
LAYOUT_NOTE = {
    "narrow": ("Mobil: je Ereignisart ein Block mit zwei Zeilen von Höhe {size.control} (44 px), Kästchen links,"
               " Beschriftung rechts daneben. Die ganze Zeile ist klickbar (QA-005); nichts läuft auf 320 px über."),
    "wide": ("Ab Tablet: Tabelle mit den Spalten notify-pref-push „Web Push“ und notify-pref-email „E-Mail“"
             " ({typography.style.body-s-semibold}), je Spalte 96 px, Kästchen mittig. Die Beschriftung der Kästchen"
             " steht nur für Hilfstechnik (aria-label „Web Push: Einladung zu einem Termin“); Ereignisart und Kanal"
             " sind so auch ohne die Zeile daneben zu verstehen. Zwischen den Zeilen eine Linie {border.default}."),
}
SAVE_NOTE = ("Sofort speichern: Das Umschalten ruft notification_preference.set auf, es gibt keinen Speichern-Button"
             " (Annahme der Planung; Operationen und Zustelllauf sind noch nicht vorhanden, sie entstehen in Task 394"
             " und 395, die Namen sind deren Planungsstand). Der Zustelllauf prüft die Einstellung vor dem Versand und beim Rückfall erneut,"
             " deshalb gilt die Änderung auch für Meldungen, die schon geplant sind (PO 2026-12-23); der Satz"
             " notify-pref-intro sagt das vor dem Ändern.")
CHECKBOX_GAP = ("Lücke in S105: Die Checkbox kennt nur den Zustand ungewählt. Gewählt ist hier lokal gezeichnet"
                " ({brand.primary} gefüllt mit check in {text.on-brand}, deaktiviert {text.muted}, Fehler mit Rahmen"
                " {border.danger} 2 px wie ungewählt); Meldung im Ticket, keine neue Komponente.")


def screen(caption, card, notes, **extra):
    return dict(caption=caption, page=True, draw=page(card), notes=notes, **extra)


SCREENS = [
    screen("Kanäle · Zustand Normal: alle Meldungen an, beide Wege eingerichtet", lambda w: pref_card(w), [
        PAGE_NOTE, MATRIX_NOTE, SAVE_NOTE, CHECKBOX_GAP,
        "Mobil und Tablet zeigen dieselben Zustände wie Desktop; nur die Anordnung der Kanäle wechselt bei 480 px"
        " Kartenbreite (Mobil Blöcke, darüber Tabelle).",
    ]),
    screen("Kanäle · Zustand Normal: einzelne Kanäle abgeschaltet", lambda w: pref_card(w, MIXED), [
        LAYOUT_NOTE["narrow"], LAYOUT_NOTE["wide"],
        "Zeile 2: E-Mail ist für „Termin geändert oder verschoben“ aus. Zeile 3: beide Kanäle aus, darunter steht"
        " die Warnzeile notify-pref-none „Du bekommst keine Meldung zu diesem Ereignis.“ mit triangle-alert"
        " ({text.warning}). Das ist ein Hinweis, kein Fehler: Die Person darf alles abschalten.",
    ]),
    screen("Kanäle · Zustand Normal: gerade gespeichert", lambda w: pref_card(w, MIXED, status="saved"), [
        "Nach dem Speichern erscheint über der Matrix notify-pref-saved „Gespeichert“ mit circle-check"
        " ({text.success}). Es ist ein Statusbereich (role=status), der Fokus bleibt am Kästchen und die Meldung"
        " wird vorgelesen. Sie verschwindet bei der nächsten Änderung oder nach dem Verlassen der Seite.",
    ]),
    screen("Kanäle · Zustand Leer: ohne Push-Abo", lambda w: pref_card(w, missing=PUSH_MISSING), [
        "Hat die Person kein Push-Abo, bleibt die Spalte „Web Push“ sichtbar und bedienbar. Darüber steht der Alert"
        " Info ohne Schließen notify-pref-push-missing (S105) und der Textlink notify-pref-setup „Wege oben"
        " einrichten“ ({text.brand}, unterstrichen), der zu den Karten darüber springt und den Fokus auf die Karte"
        " Push setzt. Grund für „bedienbar“: Die Wahl wird gespeichert und wirkt, sobald ein Abo existiert; ein"
        " gesperrtes Kästchen ließe die Person raten, was dort gilt (Annahme der Planung, der PO prüft im PR).",
    ]),
    screen("Kanäle · Zustand Leer: ohne bestätigte E-Mail-Adresse", lambda w: pref_card(w, missing=EMAIL_MISSING), [
        "Gleiche Regel für E-Mail: Alert Info notify-pref-email-missing und derselbe Link. „Bestätigt“ ist die"
        " Voraussetzung, eine nur eingegebene Adresse (S312, Zeile 2) zählt nicht.",
    ]),
    screen("Kanäle · Zustand Leer: weder Push noch E-Mail eingerichtet",
           lambda w: pref_card(w, missing=BOTH_MISSING), [
        "Fehlen beide Wege, steht nur ein Alert Info notify-pref-both-missing mit dem Link; die Matrix bleibt"
        " vollständig. Die Karte ist nie leer, weil die Ereignisarten feststehen.",
    ]),
    screen("Kanäle · Zustand Laden: Einstellungen werden geladen", pref_loading, [
        "Beim Öffnen der Seite lädt notification_preference.list. Titel und Rahmen der Karte stehen sofort, drei Balken"
        " in {bg.muted} (wie in S312) ersetzen Satz und Matrix; der Abschnitt meldet sich als Ladebereich (aria-busy).",
    ]),
    screen("Kanäle · Zustand Laden: Speichern läuft", lambda w: pref_card(
        w, [(cell(True), cell(True)), (cell(True), cell(False, "deaktiviert")), (cell(False), cell(False))],
        status="saving"), [
        "Während notification_preference.set läuft, zeigt das geänderte Kästchen den neuen Wert, ist aber deaktiviert"
        " ({bg.muted}, {text.muted}) und die Zeile über der Matrix meldet notify-pref-saving „Speichert …“ (aria-busy)."
        " Die übrigen Kästchen bleiben bedienbar; jede Änderung ist ein eigener Aufruf. Kein Spinner (S105).",
    ]),
    screen("Kanäle · Zustand Fehler: Speichern fehlgeschlagen", lambda w: pref_card(
        w, [(cell(True), cell(True)), (cell(True), cell(True, "Fehler")), (cell(False), cell(False))],
        error=SAVE_FAILED), [
        "Schlägt notification_preference.set fehl, steht das Kästchen wieder auf dem alten Wert (hier „an“) mit Rahmen"
        " {border.danger} 2 px; der Alert Fehler ohne Schließen notify-pref-error nennt das. Es gibt keinen"
        " Wiederholen-Button, die Person schaltet erneut um. Gilt für Netz- und Serverfehler; ein veralteter Stand"
        " ist kein Fehler, weil die Operation den Wert setzt, nicht umschaltet.",
    ]),
    screen("Kanäle · Zustand Fehler: Einstellungen nicht ladbar", pref_error, [
        "Schlägt notification_preference.list fehl, steht statt Satz und Matrix der Alert Fehler ohne Schließen"
        " notify-pref-load-error und der Button sekundär notify-pref-retry „Erneut versuchen“ mit refresh-cw (S105)."
        " Die Karten E-Mail und Push darüber sind davon unabhängig.",
    ]),
]

NOT_APPLICABLE = [
    "Ohne Berechtigung: nicht zutreffend. Es gibt keine Berechtigungsstufen (M-002), jede Person stellt nur ihre eigenen"
    " Meldungen ein (K-002). Wer /profil ohne Sitzung aufruft, wird zur Anmeldung weitergeleitet (S30, Zeile 12).",
    "Pflichtmeldungen: nicht zutreffend, alle Ereignisarten sind je Kanal abschaltbar (PO 2026-12-23).",
]

REUSE = ("Neue Komponenten: keine. Genutzt aus S105: App-Rahmen, Alert (Info, Fehler), Button sekundär, Checkbox"
         " (ungewählt, Fokus, Fehler, deaktiviert). Im Wireframe gezeichnet, keine Komponenten: Karte mit Titel (wie"
         " S312), Matrix als Blöcke oder Tabelle, Warnzeile, Statuszeile, Textlink. Lücken: Checkbox „gewählt“ in S105"
         " (hier lokal gezeichnet), kein Schalter (Switch) im Symbol- und Komponentensatz; das Kästchen mit Sofortspeichern"
         " genügt, ein Schalter wäre nur Optik, deshalb keine neue Komponente. Keine neuen Tokens oder Symbole.")

CANVAS_NOTES = [
    "Story 25 „Kanäle je Ereignisart ein- und ausschalten“ (Ticket 25, Task 133). Zu sehen: die Karte „Meldungen je"
    " Ereignis“ im Abschnitt „Benachrichtigungen“ auf /profil mit allen Zuständen (Zeilen 1 bis 10). Nicht Teil:"
    " Umsetzung der Oberfläche, neue Tokens oder Komponenten, Erinnerungszeitpunkte (Ticket 26).",
    "Festlegungen des Product Owners 2026-12-23: Alle Ereignisarten sind je Kanal abschaltbar; die Einstellung wirkt"
    " sofort, auch auf geplante, noch nicht versandte Meldungen. Annahmen der Planung (hier begründet umgesetzt, der PO"
    " prüft im PR): Abschnitt auf /profil statt eigener Menüpunkt, je Ereignisart zwei Kästchen, sofort speichern,"
    " Hinweis bei fehlendem Weg, Hinweis wenn beide Kanäle aus sind.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}.",
    REUSE,
]


def main():
    n.tl.layout_line = n.layout_line
    tl.write_wireframe("S25-kanaele-einstellen", "S25 Kanäle je Ereignisart einstellen: Wireframe zu Ticket 25 (Task 133)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

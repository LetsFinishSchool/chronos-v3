"""Wireframe zu Story 143 „Termin löschen“ (Task 288).

Dieses Skript ist die Quelle von S143-termin-loeschen.excalidraw und S143-termin-loeschen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Das Menü „…“, der Dialograhmen und der Dialog „Termin entfallen lassen“ kommen aus
S15-termin-aendern-absagen.py, die
Detailansicht aus S239-termin-detail.py, die Terminliste samt Rahmenlayout aus S239-terminliste.py; der
Bestätigungsdialog folgt S12-team-loeschen.py (Gefahr-Button, gestapelte Aktionen auf Mobil).

Aufruf: python3 -I designs/wireframes/generator/S143-termin-loeschen.py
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


s15 = load("S15-termin-aendern-absagen.py")
sd = s15.sd
tl = s15.tl
s9 = s15.s9
s105 = s15.s105
T = s105.T

DANGER = s105.BUTTON_VARIANTS[2]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_CANCEL = s15.BTN_CANCEL
BTN_CLOSE = s15.BTN_CLOSE
BTN_DELETE_SUBMIT = dict(DANGER, key="appointment-delete-submit", sample="Termin löschen")

PLANNED = sd.DETAIL_MEETING
CANCELLED = sd.DETAIL_CANCELLED

MENU_PLANNED = [dict(s15.MENU_ITEMS[0]), dict(s15.MENU_ITEMS[1], live=True)]
MENU_CANCELLED = [dict(s15.CANCELLED_MENU_ITEMS[0]), dict(s15.CANCELLED_MENU_ITEMS[1], live=True)]

NOTICE_DELETED = "Termin gelöscht"
GONE_TEXT = s15.GONE_TEXT
RESTORE_HINT = "Gelöschte Termine lassen sich 30 Tage lang wiederherstellen."
DELETE_ERROR_TEXT = "Der Termin konnte nicht gelöscht werden. Bitte erneut versuchen."
INSTEAD_CANCEL = "Stattdessen entfallen lassen"

DELETE_ACTIONS = [(BTN_CANCEL, "Fokus"), (BTN_DELETE_SUBMIT, "normal")]


# --- Seiten -------------------------------------------------------------------

LIST_AFTER = [(heading, [i for i in items if i["title"] != PLANNED["title"]]) for heading, items in tl.UPCOMING]


def list_after_delete(width, bp):
    def notice(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, NOTICE_DELETED, True)[1]
    next_item = [i for i in LIST_AFTER[0][1]][0]

    def next_card(pen, x, y):
        return s105.draw_next_card(width, "termin", next_item, tl.draw_answers)(pen, x, y)[1]
    return [tl.head(width, bp), notice, next_card, tl.section_head(width)] + tl.groups(LIST_AFTER[1:], width, bp)


def list_after_delete_last(width, bp):
    def notice(pen, x, y):
        return s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, NOTICE_DELETED, True)[1]
    return [tl.head(width, bp), notice] + tl.page_empty_member(width, bp)[1:]


# --- Bestätigungsdialog ---------------------------------------------------------

def title_of(item):
    return "Termin „%s“ löschen?" % item["title"]


def facts(item):
    """Titel steht im Dialogtitel, hier Datum und Zeit, damit zwei gleich benannte Termine unterscheidbar sind."""
    text = "%s · %s" % (item["date"], item["time"])

    def draw(pen, x, y, w):
        return pen.text(x, y, text, "body-m-semibold", "text.primary", width=w)[1]
    return draw


def instead_cancel(pen, x, y, w):
    return tl.draw_link(pen, x, y, INSTEAD_CANCEL, "ban", icon_first=True)[1]


def body_planned(restore_hint=False):
    parts = [facts(PLANNED),
             s15.paragraph("Der Termin wird aus allen Listen entfernt und ist für niemanden mehr zu sehen."),
             s15.paragraph("Soll der Termin sichtbar bleiben, lass ihn stattdessen entfallen: Er steht dann als „Entfällt“"
                           " in der Liste.", "body-s-regular", "text.secondary"),
             instead_cancel]
    if restore_hint:
        parts.append(s15.paragraph(RESTORE_HINT, "body-s-regular", "text.secondary"))
    return s15.stack_body(parts)


def body_cancelled():
    return s15.stack_body([
        facts(CANCELLED),
        s15.paragraph("Dieser Termin entfällt bereits. Löschen entfernt ihn auch aus der Liste: Danach ist er"
                      " nirgends mehr zu sehen."),
    ])


def delete_dialog(item, body, buttons=None, busy=False):
    return s15.dialog(title_of(item), body, buttons or DELETE_ACTIONS, busy=busy, stacked=True)


# --- Anmerkungen ----------------------------------------------------------------

DIALOG_NOTE = s15.DIALOG_NOTE
STACK_NOTE = s15.STACK_NOTE
DISTINCTION_NOTE = ("Löschen und Entfallen lassen unterscheiden sich in vier Stellen (Vorschlag, PO prüft im PR): Menü: zwei"
                    " Einträge mit eigener Erklärung („Bleibt sichtbar …“ gegen „Entfernt den Termin aus allen"
                    " Listen.“). Dialogtitel: „entfallen lassen?“ gegen „löschen?“. Gefahr-Button: „Termin entfallen lassen“ gegen"
                    " „Termin löschen“. Text: Der Löschen-Dialog sagt, dass der Termin aus allen Listen verschwindet,"
                    " und nennt den Weg „Stattdessen entfallen lassen“; der Dialog zum Entfallen sagt umgekehrt, dass Gelöschtes"
                    " verschwindet (S15).")

SCREENS = [
    dict(caption="Termin-Detail · Zustand Normal: Menü „Weitere Aktionen“ geöffnet, Termin geplant", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(s15.detail_factory(PLANNED, menu=MENU_PLANNED)), notes=[
        "Das Menü aus S15 (Task 247); der Eintrag „Löschen“ ist jetzt aktiv: appointment-menu-delete „Löschen“ mit"
        " trash-2 und der Erklärung „Entfernt den Termin aus allen Listen.“ ({typography.style.body-s-regular},"
        " {text.secondary}); in S15 war er ein gestrichelter Platzhalter. Er löst den Dialog in Zeile 3 aus, nicht"
        " das Löschen selbst.",
        "Entfallen lassen steht zuerst und trägt beim Öffnen den Fokus ({focus.ring}), Löschen folgt darunter: das"
        " harmlosere zuerst, Löschen nicht als Standardweg. Beide Einträge sind für jedes Mitglied des Teams da"
        " (M-002: alle gleichberechtigt).",
        DISTINCTION_NOTE,
    ]),
    dict(caption="Termin-Detail · Zustand Normal: Menü „Weitere Aktionen“ geöffnet, Termin entfällt", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(s15.detail_factory(CANCELLED, edit=False, cancelled_notice=True,
                                                                      menu=MENU_CANCELLED)), notes=[
        "Bei einem entfallenden Termin ist „Löschen“ aktiv; „Entfallen lassen“ bleibt deaktiviert (wie in S15, Zeile"
        " 21): {text.muted}, aria-disabled, Erklärung „Der Termin entfällt bereits.“ Ein entfallender Termin lässt"
        " sich also löschen; was mit ihm danach passiert, ist dasselbe wie bei einem geplanten Termin.",
        "Beide Menüs zeigen immer beide Einträge, damit sich das Menü nicht von Termin zu Termin verändert.",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Normal: Bestätigung, Termin geplant", draw=delete_dialog(
        PLANNED, body_planned()), notes=[
        DIALOG_NOTE, STACK_NOTE,
        "Titel appointment-delete-title „Termin „Leiterrunde Dezember“ löschen?“ ({typography.style.heading-h2})"
        " nennt den Termin; darunter Datum und Zeit appointment-delete-when ({typography.style.body-m-semibold}),"
        " damit auch zwei Termine mit gleichem Titel unterscheidbar sind.",
        "Text appointment-delete-text: Der Termin wird aus allen Listen entfernt und ist für niemanden mehr zu"
        " sehen. appointment-delete-instead ({typography.style.body-s-regular}, {text.secondary}) nennt die"
        " Alternative, darunter der Textlink appointment-delete-cancel „Stattdessen entfallen lassen“ mit ban"
        " ({text.brand}); er schließt diesen Dialog und öffnet den Dialog „Termin entfallen lassen“ (S15, Zeile 13).",
        "Auf 320 px: Der Textlink „Stattdessen entfallen lassen“ ist länger als vorher, passt aber mit Symbol in eine"
        " Zeile der Dialogbreite; ein Umbruch ist nicht nötig.",
        "Gefahr-Button appointment-delete-submit „Termin löschen“ ({bg.danger}, {text.on-brand}), daneben"
        " Abbrechen (button.cancel, sekundär). Fokus beim Öffnen auf „Abbrechen“, nicht auf dem Gefahr-Button;"
        " Enter bestätigt nicht von selbst. Kein Tippen des Namens, keine Checkbox (wie Team löschen, S12, und"
        " „Termin entfallen lassen“, S15).",
        "Beim Löschen wird niemand benachrichtigt (PO 2026-12-17); der Dialog erwähnt keine Benachrichtigung und keine"
        " Zahl der Eingeladenen. Beim Entfallenlassen ist es anders (S15).",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Normal: Bestätigung, Termin entfällt", draw=delete_dialog(
        CANCELLED, body_cancelled()), notes=[
        DIALOG_NOTE,
        "Bei einem entfallenden Termin gibt es „Stattdessen entfallen lassen“ nicht (er entfällt schon); der Text sagt das und"
        " erklärt, was Löschen zusätzlich bewirkt (appointment-delete-text-cancelled). Titel, Datum, Aktionen wie in"
        " Zeile 3.",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Normal: Variante mit Hinweis zur Wiederherstellbarkeit (erst mit Ticket 35)",
         draw=delete_dialog(PLANNED, body_planned(restore_hint=True)), notes=[
        DIALOG_NOTE,
        "Erst mit Ticket 35, nicht Teil der ersten Umsetzung (PO 2026-12-17): Der Hinweis erscheint nicht, bevor"
        " „Gelöschtes wiederherstellen“ (Ticket 35) umgesetzt ist. Variante dann: letzter Absatz"
        " appointment-delete-restore „Gelöschte Termine lassen sich 30 Tage lang wiederherstellen.“"
        " ({typography.style.body-s-regular}, {text.secondary}), wie in S12 beim Team. Der Text darf nicht vor"
        " Ticket 35 erscheinen, sonst verspricht er etwas, das es nicht gibt. Die Umsetzung baut ihn nicht.",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Laden: Löschen läuft", draw=delete_dialog(
        PLANNED, body_planned(), [(BTN_CANCEL, "deaktiviert"), (BTN_DELETE_SUBMIT, "laden")], busy=True), notes=[
        DIALOG_NOTE,
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy), „Abbrechen“, der Schließen-Knopf und der Link"
        " „Stattdessen entfallen lassen“ sind deaktiviert ({bg.muted}, {text.muted}); Escape und Wischen wirken nicht."
        " Ein zweites Absenden ist so ausgeschlossen. Endet das Löschen, schließt der Dialog (Zeile 9).",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Fehler: Löschen fehlgeschlagen", draw=delete_dialog(
        PLANNED, s15.stack_body([body_planned(), s15.alert_block(ALERT_ERROR, DELETE_ERROR_TEXT)])), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen appointment-delete-error im Dialog über den Aktionen, Abstand {space.4}; alle"
        " Bedienelemente sind wieder aktiv, der Dialog bleibt offen. „Termin löschen“ versucht es erneut. Gilt für"
        " Netz- und Serverfehler.",
        "War der Termin inzwischen schon gelöscht (jemand anderes war schneller), ist das kein Fehler: Der Dialog"
        " schließt und die Seite zeigt die Meldung aus Zeile 9 (Operation ist wiederholbar, Task 289).",
    ]),
    dict(caption="Dialog Termin löschen · Zustand Ohne Berechtigung: Termin nicht mehr verfügbar", draw=delete_dialog(
        PLANNED, s15.stack_body([s15.alert_block(ALERT_WARNING, GONE_TEXT)]), [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE, s15.GONE_NOTE,
        "Existiert der Termin nicht mehr oder ist die Mitgliedschaft weg, zeigt der Dialog Alert Warnung"
        " appointment-gone „Dieser Termin ist nicht mehr verfügbar.“ (wie S15, Zeile 12) und nur „Schließen“, Fokus"
        " darauf; die Frage und der Gefahr-Button entfallen. Danach lädt die Liste neu (Zeile 9).",
    ]),
    dict(caption="Terminliste · Zustand Normal: nach dem Löschen mit Statusmeldung", draw=tl.centered_screen(
        list_after_delete), page=True, notes=[
        "Statusmeldung appointment-deleted „Termin gelöscht“ (Alert Erfolg mit Schließen, S105, role=status) über der"
        " Liste, Abstand {space.4}; der Fokus liegt auf der Meldung. Die Liste (S239, Task 269) zeigt den Termin"
        " „Leiterrunde Dezember“ nicht mehr, „Als Nächstes“ springt auf den folgenden Termin.",
        "Zum Vergleich mit dem Entfallenlassen: dort bleibt der Termin sichtbar (Badge „Entfällt“, S15, Zeile 19), hier"
        " fehlt er ganz. Die Meldung nennt den Titel nicht, denn der Termin ist weg.",
    ]),
    dict(caption="Terminliste · Zustand Leer: letzter Termin gelöscht", draw=tl.centered_screen(
        list_after_delete_last), page=True, notes=[
        "War es der letzte kommende Termin, zeigt die Liste den Leerzustand aus S239 („Als Nächstes“ leer, Link zu"
        " den vergangenen Terminen) mit der Statusmeldung darüber. Der Weg zum Anlegen bleibt der Button „Termin"
        " anlegen“ im Seitenkopf.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung: gelöschter Termin per Link aufgerufen", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(sd.page_not_found), notes=[
        "Wer den gelöschten Termin per Link aufruft, sieht „Termin nicht gefunden“ wie in S239 (Task 270): h1"
        " appointment-not-found-title und der Weg zurück „Termine“. Die Meldung ist für gelöscht, unbekannt und"
        " fremd gleich (not_found, M-002), ohne Hinweis darauf, dass es den Termin einmal gab.",
    ]),
]

NOT_APPLICABLE = [
    "Leer: nicht zutreffend im Dialog. Er hat keine Liste, nur eine Frage mit Titel und Datum des Termins. Der"
    " Leerzustand der Terminliste nach dem Löschen des letzten Termins steht in Zeile 10.",
    "Laden und Fehler der Detailseite oder Liste selbst (Termin wird geladen, Laden fehlgeschlagen): wie in S239 und"
    " S15; hier gezeichnet sind Laden und Fehler des Löschens im Dialog (Zeilen 6 und 7).",
    "Ohne Berechtigung: Termin nicht mehr verfügbar im Dialog (Zeile 8) und nicht gefunden auf der Seite"
    " (Zeile 11); sonst gibt es keine Berechtigungsstufen (M-002).",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button (sekundär, Gefahr), Alert (Erfolg, Warnung, Fehler),"
    " Dialog und Bottom Sheet mit gestapelten Aktionen, Datumskachel und „Als Nächstes“-Karte, App-Rahmen; aus S15"
    " Menü „Weitere Aktionen“ und Dialograhmen, aus S239 Detail und Liste.",
    "Im Wireframe gezeichnet, keine Komponenten (Regeln in designs/README.md, „Fehlende Komponenten“):",
    "· Menü „Weitere Aktionen“ mit aktivem Löschen: wie in S15; mit einem zweiten Wireframe, der es nutzt, lohnt"
    " sich eine Komponente „Aktionsmenü“ jetzt eher (Vorschlag an den PO, nicht in diesem Task).",
    "· Textlink mit Symbol „Stattdessen entfallen lassen“ (ban, {text.brand}): das Linkmuster aus S239 mit vorangestelltem"
    " Symbol.",
    "Fehlende Tokens und Symbole: keine neuen. Offen wie in S15: border.warning und Spinner, Menübreite ohne Token.",
])

CANVAS_NOTES = [
    "Story 143 „Termin löschen“ (Ticket 143, Task 288). Zu sehen: Menü „Weitere Aktionen“ mit aktivem Eintrag"
    " „Löschen“ bei einem geplanten und bei einem entfallenden Termin, Bestätigungsdialog (Normal, Variante mit"
    " Hinweis zur Wiederherstellbarkeit, Laden, Fehler, nicht mehr verfügbar), Terminliste nach dem Löschen (auch"
    " als Leerzustand) und der gelöschte Termin per Link. Nicht Teil: Frontend-Umsetzung, Wiederherstellen"
    " (Ticket 35). Beim Löschen wird niemand benachrichtigt (PO 2026-12-17).",
    "Vorlage: S15 (Menü, Dialog „Termin entfallen lassen“), S12 (Bestätigungsdialog mit Gefahr-Button), S239 (Detail, Liste und"
    " Leerzustand). Eigener Vorschlag dieses Wireframes (PO prüft im PR): Löschen und Entfallen lassen unterscheiden sich in"
    " Menü, Dialogtitel, Button und Text; der Löschen-Dialog nennt „Stattdessen entfallen lassen“ als Ausweg. Der Hinweis"
    " zur Wiederherstellbarkeit (30 Tage) kommt erst mit Ticket 35 und ist nicht Teil der ersten Umsetzung (PO"
    " 2026-12-17).",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    REUSE,
]


def main():
    tl.write_wireframe("S143-termin-loeschen", "S143 Termin löschen: Wireframe zu Ticket 143 (Task 288)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

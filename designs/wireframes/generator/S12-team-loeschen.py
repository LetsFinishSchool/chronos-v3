"""Wireframe zu Story 12 „Team löschen“ (Task 185, Termine ergänzt mit Task 335).

Dieses Skript ist die Quelle von S12-team-loeschen.excalidraw und S12-team-loeschen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Baumzeilen kommen aus S10-unter-teams-baum.py, Dialog, Gefahr-Button, Alert und Bottom Sheet aus
S105-basiskomponenten.py (über S10 geladen).

Aufruf: python3 -I designs/wireframes/generator/S12-team-loeschen.py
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


s10 = load("S10-unter-teams-baum.py")
s9 = s10.s9
s105 = s10.s105

T = s105.T
Pen = s105.Pen
BREAKPOINTS = s9.BREAKPOINTS

DANGER = s105.BUTTON_VARIANTS[2]
SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_DELETE = dict(SECONDARY, key="team.delete", sample="Löschen", icon="trash-2", icon_only=True)
BTN_CANCEL = SECONDARY
BTN_CLOSE = s10.BTN_CLOSE
BTN_RETRY = dict(s9.BTN_RETRY, key="team.delete.count-retry")


def confirm_button(label):
    return dict(DANGER, key="team.delete.submit", sample=label)


CONFIRM_PLAIN = confirm_button("Team löschen")
CONFIRM_CHILDREN = confirm_button("Team und 3 Unter-Teams löschen")
CONFIRM_ONE_APPOINTMENT = confirm_button("Team und 1 Termin löschen")
CONFIRM_APPOINTMENTS = confirm_button("Team und 5 Termine löschen")
CONFIRM_CHILDREN_APPOINTMENTS = confirm_button("Team, 3 Unter-Teams und 5 Termine löschen")

# (Ebene, Name, Mitglied): Tiefensuche-Reihenfolge wie in S10. „Jugendkreis“ hat drei Unter-Teams, eines davon ohne
# Mitgliedschaft der Person; „Technik“ hat keine.
TREE = [
    (1, "Verband Mitte", True),
    (2, "Bezirk Nord", True),
    (3, "Jugendkreis", True),
    (4, "Gruppe Füchse", False),
    (4, "Gruppe Wölfe", True),
    (5, "Zeltlager-Team", True),
    (3, "Technik", True),
    (2, "Bezirk Süd", False),
]
DELETED = "Jugendkreis"
DELETED_CHILDREN = 3
DELETED_APPOINTMENTS = 5
TREE_AFTER = [row for i, row in enumerate(TREE) if not 2 <= i <= 2 + DELETED_CHILDREN]
PLAIN_TEAM = "Technik"

# S10 zeichnet die Baumzeile samt Aktionen; hier kommt „Löschen“ als dritte Aktion hinzu und der freie Platz entfällt.
s10.ACTIONS = [s10.BTN_RENAME, s10.BTN_CHILD, BTN_DELETE]
s10.RESERVED_ACTIONS = 0


def draw_actions(pen, x, y, right):
    bw = s9.button_width(s10.BTN_RENAME)
    left = right - s10.action_width()
    for i, variant in enumerate(s10.ACTIONS):
        s9.button(pen, variant, "normal", left + i * (bw + T.px("space.2")), y)


s10.draw_actions = draw_actions

ROW_GAP = s9.ROW_GAP
CAPTION_HEIGHT = s105.CAPTION_HEIGHT
ANNOTATION_GAP = s105.ANNOTATION_GAP
ANNOTATION_WIDTH = s105.ANNOTATION_WIDTH
FRAME_GAP = s105.FRAME_GAP
FRAME_PADDING = s105.FRAME_PADDING
NOTE_SIZE = s105.NOTE_SIZE
NOTE_LINE = s105.NOTE_LINE
NOTE_PADDING = s105.NOTE_PADDING
CANVAS_WIDTH = s105.CANVAS_WIDTH


# --- Seiten -----------------------------------------------------------

def header(width, bp):
    return lambda pen, x, y: s9.draw_header(pen, x, y, width, bp)


def tree(rows, width, bp):
    return lambda pen, x, y: s10.draw_tree(pen, x, y, width, bp, rows)[1]


def notice(text, width):
    return lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_SUCCESS, text, True)[1]


def page_tree(width, bp):
    return [header(width, bp), tree(TREE, width, bp)]


def page_deleted(width, bp):
    return [header(width, bp), notice(DELETED_TEXT, width), tree(TREE_AFTER, width, bp)]


def page_deleted_last(width, bp):
    return [header(width, bp), notice(DELETED_TEXT, width),
            lambda pen, x, y: s9.draw_empty(pen, x, y, width)[1]]


DELETED_TEXT = "Team gelöscht"


# --- Bestätigungsdialog -----------------------------------------------

RESTORE_HINT = "Gelöschte Teams lassen sich 30 Tage lang wiederherstellen."


def title_of(name):
    return "Team „%s“ löschen?" % name


def paragraph(text, style="body-m-regular", color="text.primary"):
    return lambda pen, x, y, w: pen.text(x, y, text, style, color, width=w)[1]


def count_row(label, count):
    """Zeile „Bezeichnung  Zahl“ im Dialog (Rahmen, Zahl rechtsbündig)."""
    def draw(pen, x, y, w):
        row_h = 2 * T.px("space.2") + s105.BODY_M_LINE
        pen.rect(x, y, w, row_h, stroke=T.color("border.default"), radius=T.px("radius.md"))
        pad = T.px("space.3")
        pen.text(x + pad, y + T.px("space.2"), label, "body-m-regular", "text.secondary")
        vw, _ = Pen().text(0, 0, str(count), "body-m-semibold", "text.primary")
        pen.text(x + w - pad - vw, y + T.px("space.2"), str(count), "body-m-semibold", "text.primary")
        return row_h
    return draw


def stack_body(parts):
    """Teile des Dialoginhalts untereinander, Abstand space.3; gibt die Höhe zurück."""
    def draw(pen, x, y, w):
        top = y
        for i, part in enumerate(parts):
            if i:
                y += T.px("space.3")
            y += part(pen, x, y, w)
        return y - top
    return draw


def body_text(name, children, appointments):
    """Satz über dem Zählblock; Einzahl und Mehrzahl wählt Fluent (Parameter $children und $appointments)."""
    if not children:
        if not appointments:
            return "Das Team „%s“ hat keine Unter-Teams und wird gelöscht." % name
        own = "seinem Termin" if appointments == 1 else "seinen %d Terminen" % appointments
        return "Das Team „%s“ hat keine Unter-Teams und wird mit %s gelöscht." % (name, own)
    scope = "seine %d Unter-Teams" % children
    if appointments:
        scope = "%s und %d Termine" % (scope, appointments)
        subject = "Das Team „%s“, %s" % (name, scope)
    else:
        subject = "Das Team „%s“ und %s" % (name, scope)
    return "%s werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist." % subject


def body_for(name, children=0, appointments=0, restore_hint=False):
    """Dialoginhalt: Satz, dann je eine Zeile für Unter-Teams und Termine; eine Zahl 0 hat keine Zeile."""
    parts = [paragraph(body_text(name, children, appointments))]
    if children:
        parts.append(count_row("Unter-Teams", children))
    if appointments:
        parts.append(count_row("Termine", appointments))
    if restore_hint:
        parts.append(paragraph(RESTORE_HINT, "body-s-regular", "text.secondary"))
    return stack_body(parts)


def delete_dialog(title, body, buttons, busy=False, alert=None):
    """Bestätigungsdialog; auf Mobil ein Bottom Sheet mit gestapelten Aktionen, sonst ein Dialog in der Mitte."""
    def draw(pen, x, y, bp):
        mobile = s9.is_mobile(bp)
        width = bp["width"] if mobile else s9.content_width(bp)
        left = x if mobile else x + (bp["width"] - width) / 2

        def content(p, bx, by, bw):
            h = body(p, bx, by, bw)
            if alert:
                h += T.px("space.4") + alert(p, bx, by + h + T.px("space.4"), bw)
            return h
        top = T.px("space.12") if mobile else T.px(bp["top"])
        inner = width - 2 * T.px("space.6")
        needed = sum(s9.button_width(variant) for variant, _ in buttons) + (len(buttons) - 1) * T.px("space.2")
        stacked = len(buttons) > 1 and (mobile or needed > inner)
        _, h = s105.draw_overlay(pen, left, y + top, width, title, content, buttons, sheet=mobile, busy=busy,
                                 stacked=stacked)
        return top + h + (0 if mobile else top)
    return s9.framed_dialog(draw)


def alert_of(variant, text):
    return lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, variant, text, False)[1]


def counting(pen, x, y, w):
    """Zählung lädt: Statustext und zwei Platzhalterbalken (wie die Liste im Zustand Laden, S105)."""
    h = pen.text(x, y, "Betroffene Teams und Termine werden gezählt …", "body-s-regular", "text.muted", width=w)[1]
    bar_h = 2 * T.px("space.4")
    for i, share in enumerate((0.7, 0.45)):
        top = y + h + T.px("space.2") + i * (bar_h + T.px("space.3"))
        pen.rect(x, top, w * share, bar_h, fill=T.color("bg.muted"), stroke=T.color("bg.muted"),
                 radius=T.px("radius.md"))
    return h + T.px("space.2") + 2 * bar_h + T.px("space.3")


def count_error(pen, x, y, w):
    """Zählung nicht ladbar: Alert Fehler und darunter „Erneut versuchen“."""
    ah = s9.draw_alert(pen, x, y, w, ALERT_ERROR, COUNT_ERROR_TEXT, False)[1]
    bh = s9.button(pen, BTN_RETRY, "normal", x, y + ah + T.px("space.4"))[1]
    return ah + T.px("space.4") + bh


COUNT_ERROR_TEXT = "Die betroffenen Teams und Termine konnten nicht gezählt werden."
DELETE_ERROR_TEXT = "Das Team konnte nicht gelöscht werden. Bitte erneut versuchen."
DENIED_TEXT = s10.DENIED_TEXT
ACTIONS_CHILDREN = [(BTN_CANCEL, "Fokus"), (CONFIRM_CHILDREN, "normal")]
ACTIONS_PLAIN = [(BTN_CANCEL, "Fokus"), (CONFIRM_PLAIN, "normal")]


# --- Zustände (Zeilen im Rahmen) --------------------------------------

HEADER_NOTE = ("Seitenkopf wie in S9 und S10: h1 teams.title „Meine Teams“ mit Button primär teams.create"
               " „Team anlegen“ (Mobil nur Plus).")

DIALOG_NOTE = ("Mobil: Bottom Sheet mit gestapelten Aktionen (neue Komponente in S105, Ticket 185), ab Tablet Dialog"
               " höchstens {size.text-max} breit in der Mitte (S105, Overlay).")

SCREENS = [
    dict(caption="Team-Baum · Zustand Normal (Aktion Löschen in Zeilen mit Mitgliedschaft)",
         draw=s10.centered_screen(page_tree), page=True, notes=[
             HEADER_NOTE,
             "Baum und Baumzeile unverändert aus S10 (Ticket 129). Neu: dritte Aktion Icon-Button sekundär"
             " team.delete „Löschen“ (40 × 40 px) ganz rechts, genau auf dem in S10 freigehaltenen Platz; Reihenfolge"
             " „Umbenennen“, „Unter-Team anlegen“, „Löschen“. Auf Mobil stehen die Buttons unter dem Namen.",
             "Nur Zeilen mit Mitgliedschaft haben die Aktion; Zeilen „Nicht Mitglied“ („Gruppe Füchse“, „Bezirk Süd“)"
             " nicht. Die Aktion ist sekundär und nicht rot: Gefährlich wird sie erst im Bestätigungsdialog.",
             "aria-label aus team.delete mit Teamname: „Team „Jugendkreis“ löschen“, damit Screenreader die Zeilen"
             " unterscheiden. Symbol: Papierkorb (Lucide trash-2, neu im Symbolsatz auf Wunsch des Product Owners,"
             " {size.icon-lg}, 24 px, Farbe des Icon-Buttons). Ein Klick öffnet den Bestätigungsdialog.",
         ]),
    dict(caption="Team-Baum · Zustand Normal (nach Löschen: Statusmeldung, Baum ohne das Team)",
         draw=s10.centered_screen(page_deleted), page=True, notes=[
             HEADER_NOTE,
             "Statusmeldung team.deleted „Team gelöscht“: Alert Erfolg mit Schließen (S105), role=status, Abstand"
             " {space.6}, wie „Team umbenannt“ in S9. Der Dialog ist geschlossen, der Baum lädt neu.",
             "Der Baum zeigt „Jugendkreis“ und seine drei Unter-Teams nicht mehr. Der Fokus geht auf die Überschrift"
             " der Seite, weil das Team (und damit sein Löschen-Button) nicht mehr existiert. Niemand wird"
             " benachrichtigt (Festlegung PO 2026-12-11).",
         ]),
    dict(caption="Team-Baum · Zustand Leer (nach Löschen des letzten Teams)",
         draw=s10.centered_screen(page_deleted_last), page=True, notes=[
             HEADER_NOTE,
             "War es das letzte Team der Person, steht unter der Statusmeldung der Leerzustand aus S10: Text"
             " teams.empty.text „Du bist noch in keinem Team.“ und Button primär teams.empty.create"
             " „Erstes Team anlegen“.",
         ]),
]

DIALOG_SCREENS = [
    dict(caption="Dialog Team löschen · Zustand Normal (Team ohne Unter-Teams)", draw=delete_dialog(
        title_of(PLAIN_TEAM), body_for(PLAIN_TEAM), ACTIONS_PLAIN), notes=[
        DIALOG_NOTE,
        "Kurze Variante. Titel team.delete.title „Team „Technik“ löschen?“ ({typography.style.heading-h2}) mit"
        " Teamname, Text team.delete.text „Das Team „Technik“ hat keine Unter-Teams und wird gelöscht.“."
        " Die Bestätigung bleibt trotzdem ausdrücklich, auch wenn nichts mitgelöscht wird.",
        "So sieht „ausdrücklich“ aus (Vorschlag, der Product Owner prüft ihn im PR): eigener Dialog, nie ein"
        " Klick direkt in der Zeile; Gefahr-Button team.delete.submit „Team löschen“ ({bg.danger},"
        " {text.on-brand}), dessen Beschriftung das Ergebnis nennt; Fokus beim Öffnen auf „Abbrechen“"
        " ({focus.ring}), nicht auf dem Gefahr-Button; Enter bestätigt nicht von selbst. Kein Tippen des Namens"
        " und keine Checkbox: das ist auf Mobil mühsam und schützt nicht besser, weil die Beschriftung das Ergebnis"
        " schon nennt.",
        "Hat das Team keine Termine, entfällt die Zeile „Termine“ (Vorschlag, der Wireframe entscheidet; kein"
        " „Keine Termine“), wie es auch keine Zeile „Unter-Teams: 0“ gibt: Der Dialog nennt nur, was mitgelöscht"
        " wird.",
    ]),
    dict(caption="Dialog Team löschen · Zustand Normal (Team mit Unter-Teams)", draw=delete_dialog(
        title_of(DELETED), body_for(DELETED, DELETED_CHILDREN), ACTIONS_CHILDREN), notes=[
        DIALOG_NOTE,
        "Titel team.delete.title „Team „Jugendkreis“ löschen?“. Text team.delete.text.children nennt Team und"
        " Zahl der Unter-Teams (Fluent-Mehrzahl, Parameter $name und $children) und, dass auch Unter-Teams ohne"
        " eigene Mitgliedschaft der Person mitgelöscht werden (Vorschlag; der Product Owner prüft, ob das so"
        " gewollt ist).",
        "Darunter die Zahl als Zeile team.delete.children „Unter-Teams  3“ (Rahmen {border.default},"
        " {radius.md}): gezählt werden alle Unter-Teams, nicht nur die direkten (wie in S10). Keine Zeile „Termine“,"
        " weil weder „Jugendkreis“ noch seine Unter-Teams Termine haben.",
        "Gefahr-Button „Team und 3 Unter-Teams löschen“ (team.delete.submit.children, Parameter $children): Die"
        " Beschriftung nennt die Zählung (Story 12, Kriterium 1). Mobil: die Aktionen stehen untereinander in"
        " voller Breite, die Beschriftung bricht um; ab Tablet nebeneinander.",
    ]),
    dict(caption="Dialog Team löschen · Zustand Normal (Team ohne Unter-Teams, mit einem Termin)",
         draw=delete_dialog(title_of(PLAIN_TEAM), body_for(PLAIN_TEAM, 0, 1),
                            [(BTN_CANCEL, "Fokus"), (CONFIRM_ONE_APPOINTMENT, "normal")]), notes=[
             DIALOG_NOTE,
             "Zeile team.delete.appointments „Termine  1“ (Rahmen {border.default}, {radius.md}) unter dem Satz"
             " team.delete.text.appointments „… wird mit seinem Termin gelöscht.“ (Fluent-Einzahl, Parameter"
             " $appointments). Gezählt werden die Termine des Teams und aller seiner Unter-Teams (Task 197);"
             " es gibt keine Zeile „Unter-Teams“.",
             "Gefahr-Button „Team und 1 Termin löschen“ (team.delete.submit, Parameter $children und"
             " $appointments, Fluent-Auswahl): Einzahl „1 Termin“, Mehrzahl „5 Termine“. Der Text ist ein Vorschlag;"
             " der Product Owner bestätigt ihn im PR.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Normal (Team ohne Unter-Teams, mit mehreren Terminen)",
         draw=delete_dialog(title_of(PLAIN_TEAM), body_for(PLAIN_TEAM, 0, DELETED_APPOINTMENTS),
                            [(BTN_CANCEL, "Fokus"), (CONFIRM_APPOINTMENTS, "normal")]), notes=[
             DIALOG_NOTE,
             "Wie oben, Mehrzahl: Satz „… wird mit seinen 5 Terminen gelöscht.“, Zeile „Termine  5“, Gefahr-Button"
             " „Team und 5 Termine löschen“.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Normal (Team mit Unter-Teams und Terminen)", draw=delete_dialog(
        title_of(DELETED), body_for(DELETED, DELETED_CHILDREN, DELETED_APPOINTMENTS),
        [(BTN_CANCEL, "Fokus"), (CONFIRM_CHILDREN_APPOINTMENTS, "normal")]), notes=[
        DIALOG_NOTE,
        "Beide Zeilen untereinander: „Unter-Teams  3“, dann „Termine  5“. Der Satz nennt beide Zahlen („… seine 3"
        " Unter-Teams und 5 Termine werden gelöscht. …“).",
        "Gefahr-Button „Team, 3 Unter-Teams und 5 Termine löschen“ (Vorschlag, der Product Owner bestätigt ihn"
        " im PR): Die Beschriftung nennt beide Zählungen, damit das Ergebnis ohne den Satz davor klar bleibt. Sie"
        " ist die längste und passt auch im Dialog ab Tablet nicht neben „Abbrechen“: Dort stehen die Aktionen"
        " wie im Bottom Sheet untereinander (Hauptaktion oben); die übrigen Varianten stehen nebeneinander.",
    ]),
    dict(caption="Dialog Team löschen · Zustand Normal (Variante mit Hinweis zur Wiederherstellbarkeit)",
         draw=delete_dialog(title_of(DELETED), body_for(DELETED, DELETED_CHILDREN, restore_hint=True), ACTIONS_CHILDREN), notes=[
             DIALOG_NOTE,
             "Variante, über die der Product Owner im PR entscheidet: zusätzlicher Satz team.delete.restorable"
             " „Gelöschte Teams lassen sich 30 Tage lang wiederherstellen.“ ({typography.style.body-s-regular},"
             " {text.secondary}) unter der Zählung. Er stimmt erst, wenn „Gelöschtes wiederherstellen“"
             " (Ticket 35) umgesetzt ist; vorher wäre er ein Versprechen ohne Oberfläche.",
             "Ohne diese Entscheidung zeigen alle anderen Bildschirme den Dialog ohne den Satz.",
         ]),
]

DIALOG_SCREENS += [
    dict(caption="Dialog Team löschen · Zustand Laden (Zählung lädt)", draw=delete_dialog(
        title_of(DELETED), stack_body([counting]), [(BTN_CANCEL, "Fokus"), (CONFIRM_PLAIN, "deaktiviert")]),
         notes=[
             DIALOG_NOTE,
             "Die Zählung kommt vom Server (team.delete_preview, Ticket 194), bevor der Dialog Zahlen nennen kann:"
             " Statustext team.delete.counting „Betroffene Teams und Termine werden gezählt …“ (role=status,"
             " {typography.style.body-s-regular}, {text.muted}) und Platzhalterbalken in {bg.muted}, kein Spinner.",
             "Der Gefahr-Button ist deaktiviert ({bg.muted}, {text.muted}, {border.default}) und trägt noch die"
             " allgemeine Beschriftung „Team löschen“, weil die Zahl fehlt. „Abbrechen“ und Schließen sind"
             " bedienbar, Fokus auf „Abbrechen“.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Laden (Löschen läuft)", draw=delete_dialog(
        title_of(DELETED), body_for(DELETED, DELETED_CHILDREN), [(BTN_CANCEL, "deaktiviert"), (CONFIRM_CHILDREN, "laden")], busy=True),
         notes=[
             DIALOG_NOTE,
             "Gefahr-Button zeigt button.loading „Lädt …“ (aria-busy) ohne Symbol; „Abbrechen“ und der"
             " Schließen-Knopf sind deaktiviert ({bg.muted}, {text.muted}, {border.default}); Escape und Wischen"
             " wirken nicht. Die Seite dahinter ist inaktiv, die Buttons der Zeilen sind damit ebenfalls nicht"
             " bedienbar.",
             "Der Dialog zeigt weiter Team und Zahl, damit klar bleibt, was gerade gelöscht wird.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Fehler (Zählung nicht ladbar)", draw=delete_dialog(
        title_of(DELETED), stack_body([count_error]), [(BTN_CANCEL, "normal"), (CONFIRM_PLAIN, "deaktiviert")]),
         notes=[
             DIALOG_NOTE,
             "Alert Fehler ohne Schließen (S105) team.delete.count-error „Die betroffenen Teams und Termine konnten"
             " nicht gezählt werden.“ ({bg.danger-subtle}, {border.danger}, {text.danger}), darunter Button sekundär"
             " team.delete.count-retry „Erneut versuchen“ mit Symbol, der die Zählung neu lädt (Zustand Laden).",
             "Der Gefahr-Button bleibt deaktiviert: Ohne die Zahl gäbe es keine ausdrückliche Bestätigung"
             " (Story 12, Kriterium 1). Abbrechen und Schließen funktionieren.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Fehler (Löschen fehlgeschlagen)", draw=delete_dialog(
        title_of(DELETED), body_for(DELETED, DELETED_CHILDREN), ACTIONS_CHILDREN, alert=alert_of(ALERT_ERROR, DELETE_ERROR_TEXT)),
         notes=[
             DIALOG_NOTE,
             "Alert Fehler ohne Schließen team.delete.error „Das Team konnte nicht gelöscht werden. Bitte erneut"
             " versuchen.“ im Dialog über den Aktionen, Abstand {space.4}; alle Bedienelemente sind wieder aktiv.",
             "Der Dialog bleibt offen, Zählung und Titel bleiben stehen; „Team und 3 Unter-Teams löschen“ versucht"
             " es erneut. Es wurde nichts gelöscht, der Baum dahinter ist unverändert.",
         ]),
    dict(caption="Dialog Team löschen · Zustand Ohne Berechtigung", draw=delete_dialog(
        title_of(DELETED), stack_body([lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, ALERT_WARNING, DENIED_TEXT,
                                                                           False)[1]]),
        [(BTN_CLOSE, "normal")]), notes=[
            DIALOG_NOTE,
            "Das Team existiert nicht mehr (zum Beispiel von jemand anderem gelöscht) oder die Mitgliedschaft ist"
            " weg; der Server antwortet in beiden Fällen gleich, die Meldung unterscheidet sie nicht. Alert Warnung"
            " ohne Schließen (S105) team.delete.denied „Das Team gibt es nicht mehr, oder du bist nicht mehr"
            " Mitglied. Die Teams werden neu geladen.“ ({bg.warning-subtle}, {text.warning}); Text wie in S10.",
            "Der Dialog zeigt weder Zählung noch Gefahr-Button, nur Button sekundär dialog.close „Schließen“."
            " Im Hintergrund lädt der Baum neu (Zustand Laden aus S10); nach „Schließen“ steht der aktuelle Baum da,"
            " ohne das Team, falls es weg ist. Das gilt auch, wenn die Berechtigung während der Zählung wegfällt.",
        ]),
]

SCREENS += DIALOG_SCREENS

NOT_APPLICABLE = [
    "Leer im Dialog: nicht zutreffend. Der Bestätigungsdialog hat keine Liste. Der Leerzustand des Baums nach dem"
    " Löschen des letzten Teams steht oben.",
]

MISSING = "\n".join([
    "Aus S10 und S105 wiederverwendet: Baumzeile mit Aktionen, Seitenkopf, Leerzustand, Alert, Button (Gefahr,"
    " sekundär), Dialog und Bottom Sheet. Neu in S105 (Task 185): Bottom Sheet mit gestapelten Aktionen und"
    " Button fester Breite (siehe PR, Abschnitt „Neue Komponenten“). Fehlt im Design-System (Meldung für einen"
    " eigenen Design-System-Task, nichts erfunden):",
    "· Symbol „trash-2“ (Papierkorb) für „Löschen“ ist auf Wunsch des Product Owners in den Symbolsatz"
    " aufgenommen (S105, Abschnitt Symbole); K-012 nennt es noch nicht (Vorschlag im Wiki). Der Gefahr-Button"
    " im Dialog hat kein Symbol, die Beschriftung trägt die Bedeutung.",
])

CANVAS_NOTES = [
    "Story 12 „Team löschen“ (Ticket 12). Zu sehen: Löschen-Aktion im Team-Baum, Bestätigungsdialog (mit und"
    " ohne Unter-Teams und Termine, Variante mit Hinweis zur Wiederherstellbarkeit), Statusmeldung und Baum nach dem Löschen."
    " Nicht Teil: Wiederherstellen (Ticket 35), Benachrichtigung beim Löschen (entfällt).",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}."
    " Der App-Rahmen mit Navigation ist ein Platzhalter aus S105 (Angleichung an die Richtung „Lagerfeuer“, Task 265).",
    MISSING,
]


def caption_height(screen, bp):
    lines = len(wrap(screen["caption"], bp["width"] - 2 * FRAME_PADDING, 16))
    return CAPTION_HEIGHT + (lines - 1) * 20


def screen_height(screen, bp):
    return screen["draw"](Pen(), 0, 0, bp)


def layout_line(screen, bp):
    return s9.frame_line(bp, not screen.get("page"))


def notes_text(screen, bp):
    return "\n".join("· " + n for n in [layout_line(screen, bp)] + screen["notes"])


def notes_height(screen, bp):
    return measure_text(notes_text(screen, bp), NOTE_SIZE, NOTE_LINE, ANNOTATION_WIDTH)[2]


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
    for screen, height in zip(SCREENS, heights):
        wf.text(x + FRAME_PADDING, row_y, screen["caption"], 16, 20, CHROME_TEXT, width=bp["width"] - 2 * FRAME_PADDING,
                frame=frame)
        top = row_y + caption_height(screen, bp)
        wf.rect(x, top, bp["width"], height, fill=T.color("bg.page"), stroke=CHROME_STROKE, frame=frame)
        screen["draw"](pen, x, top, bp)
        text = notes_text(screen, bp)
        wf.text(x + bp["width"] + ANNOTATION_GAP, top, text, NOTE_SIZE, NOTE_LINE, ANNOTATION_TEXT,
                width=ANNOTATION_WIDTH)
        row_y = top + max(height, notes_height(screen, bp)) + ROW_GAP
    wf.rect(x + FRAME_PADDING / 2, row_y, bp["width"] - FRAME_PADDING, na_height, dashed=True, frame=frame)
    wf.text(x + FRAME_PADDING, row_y + NOTE_PADDING, na_text, NOTE_SIZE, NOTE_LINE, CHROME_TEXT,
            width=bp["width"] - 2 * FRAME_PADDING, frame=frame)


def main():
    wf = Wireframe("S12-team-loeschen", "chronos-v3/designs/wireframes/generator/S12-team-loeschen.py")
    wf.text(0, 0, "S12 Team löschen: Wireframe zu Ticket 12 (Task 185, 335)", 28, 36, CHROME_TEXT)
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

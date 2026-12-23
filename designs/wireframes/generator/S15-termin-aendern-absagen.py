"""Wireframe zu Story 15 „Termin ändern, verschieben und entfallen lassen“ (Task 247), ergänzt um Story 354
„Termin wieder stattfinden lassen“ (Task 356); Wortwahl „entfällt“ seit Task 392 (Story 391).

Dieses Skript ist die Quelle von S15-termin-aendern-absagen.excalidraw und S15-termin-aendern-absagen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Das Formular kommt aus S14-termin-anlegen.py (Felder, Datum und Uhrzeit), die Detailansicht aus
S239-termin-detail.py, die Terminliste und das Rahmenlayout aus S239-terminliste.py, der Dialog mit
gestapelten Aktionen aus S105-basiskomponenten.py (im Muster von S12-team-loeschen.py).

Aufruf: python3 -I designs/wireframes/generator/S15-termin-aendern-absagen.py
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


s14 = load("S14-termin-anlegen.py")
sd = load("S239-termin-detail.py")
tl = sd.tl
s9 = sd.s9
s105 = sd.s105

T = s105.T
Pen = s105.Pen
CONTROL = s105.CONTROL
ICON_MD = s105.ICON_MD
ICON_LG = s105.ICON_LG
FOCUS_RING_WIDTH = s105.FOCUS_RING_WIDTH

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

MEETING, DEADLINE = tl.MEETING, tl.DEADLINE
KIND_LABELS = {MEETING: "Mit Ende", DEADLINE: "Nur Zeitpunkt"}

BTN_EDIT = sd.BTN_EDIT
BTN_MORE = sd.BTN_MORE
BTN_SAVE = dict(PRIMARY, key="appointment-edit-submit", sample="Speichern", icon="check")
BTN_CANCEL = SECONDARY
BTN_CLOSE = s14.BTN_CLOSE
BTN_KEEP = dict(SECONDARY, key="appointment-cancel-keep", sample="Termin behalten")
BTN_CANCEL_SUBMIT = dict(DANGER, key="appointment-cancel-submit", sample="Termin entfallen lassen")
BTN_REINSTATE_SUBMIT = dict(PRIMARY, key="appointment-reinstate-submit", sample="Wieder stattfinden lassen")

MENU_WIDTH = 280  # Maß ohne Token, wie das Konto-Menü in S105 (240) eine eigene Breite
MENU_ITEMS = [
    dict(icon="ban", label="Entfallen lassen", hint="Bleibt sichtbar, Eingeladene werden benachrichtigt.", live=True),
    dict(icon="trash-2", label="Löschen", hint="Entfernt den Termin aus allen Listen.", live=False),
]

CANCELLED_MENU_ITEMS = [
    dict(MENU_ITEMS[0], hint="Der Termin entfällt bereits.", live=False, dashed=False),
    MENU_ITEMS[1],
]

# S143 liest MENU_ITEMS, CANCELLED_MENU_ITEMS und CANCELLED_NOTICE; diese Werte bleiben deshalb unverändert, die
# Ergänzungen von Task 356 stehen daneben.
REINSTATE_ITEM = dict(icon="refresh-cw", label="Wieder stattfinden lassen",
                      hint="Der Termin gilt wieder als geplant, die Informierten erfahren es.", live=True)
REINSTATE_MENU_ITEMS = [REINSTATE_ITEM, dict(MENU_ITEMS[1], live=True)]
PLANNED_MENU_ITEMS = [MENU_ITEMS[0], dict(MENU_ITEMS[1], live=True)]
REINSTATE_NOTICE = "Dieser Termin entfällt. Du kannst ihn wieder stattfinden lassen."

READONLY_HINT = "Lässt sich nicht ändern."
SKELETON_BARS = (0.7, 0.45, 0.6)

MEETING_NAME = "Leiterrunde Dezember"
NOTICE_SAVED = "Termin „Leiterrunde Dezember“ gespeichert."
NOTICE_CANCELLED = "Termin „Kassenprüfung“ entfällt."
NOTICE_REINSTATED = "Termin „Kassenprüfung“ findet wieder statt."
CANCELLED_NOTICE = "Dieser Termin entfällt. Ein entfallender Termin wird nicht geändert."
GONE_TEXT = "Dieser Termin ist nicht mehr verfügbar."
ALREADY_PLANNED_TEXT = "Dieser Termin ist inzwischen wieder geplant. Die Seite wurde neu geladen."
ALREADY_CANCELLED_TEXT = "Dieser Termin entfällt inzwischen und lässt sich nicht mehr ändern."

DETAIL_MEETING = sd.DETAIL_MEETING
DETAIL_CANCELLED = sd.DETAIL_CANCELLED
DETAIL_REINSTATED = sd.appt("Kassenprüfung", "Vorstand", MEETING, ("Mi", "23", "Dez"), "18:00 – 19:00 Uhr", "Büro",
                            date="Mittwoch, 23. Dezember", description="Prüfung der Jahreskasse mit den Kassenprüfern.")
DETAIL_DEADLINE = sd.DETAIL_DEADLINE


# --- Detailseite mit Aktionen -----------------------------------------------

def action_variants(bp, edit):
    mobile_edit = dict(BTN_EDIT, icon_only=True) if s9.is_mobile(bp) else BTN_EDIT
    return ([mobile_edit] if edit else []) + [BTN_MORE]


def top_row(pen, x, y, width, bp, edit, anchor):
    """Rücklink links, rechts Bearbeiten (fehlt bei einem Termin, der entfällt) und das Menü „Weitere Aktionen“."""
    link_h = tl.draw_back(Pen(), 0, 0)
    tl.draw_back(pen, x, y + (CONTROL - link_h) / 2)
    right = x + width
    anchor["menu"] = (right, y + CONTROL + T.px("space.1"))
    for variant in reversed(action_variants(bp, edit)):
        bw, _ = s9.button(pen, variant, "normal", right - s105.button_size(
            None if variant.get("icon_only") else variant["sample"], variant["icon"])[0], y)
        right -= bw + T.px("space.2")
    return CONTROL


def menu_layout(width, items):
    """Textbreite und Zeilenhöhe je Eintrag; die Erklärung bricht um, wenn das Menü schmal ist."""
    pad = T.px("space.2")
    text_w = width - 2 * pad - T.px("space.2") - ICON_LG - T.px("space.3") - pad
    rows = [2 * pad + Pen().text(0, 0, item["label"], "nav", "text.primary", width=text_w)[1]
            + Pen().text(0, 0, item["hint"], "body-s-regular", "text.secondary", width=text_w)[1] for item in items]
    return text_w, rows


def draw_menu(pen, right, y, items):
    """Menü „Weitere Aktionen“ im Stil des Konto-Menüs; Fokus beim Öffnen auf dem ersten Eintrag."""
    width = min(MENU_WIDTH, right)
    x = right - width
    pad = T.px("space.2")
    text_w, rows = menu_layout(width, items)
    pen.rect(x, y, width, 2 * pad + sum(rows), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    text_x = x + pad + T.px("space.2") + ICON_LG + T.px("space.3")
    top = y + pad
    for n, (item, row) in enumerate(zip(items, rows)):
        muted = not item["live"]
        if item.get("dashed", muted):
            pen.rect(x + pad, top, width - 2 * pad, row, stroke=T.color("border.default"),
                     radius=T.px("radius.lg"), dashed=True)
        elif n == 0:
            pen.rect(x + pad, top, width - 2 * pad, row, stroke=T.color("focus.ring"), radius=T.px("radius.lg"),
                     stroke_width=FOCUS_RING_WIDTH)
        pen.icon(item["icon"], x + pad + T.px("space.2"), top + (row - ICON_LG) / 2, ICON_LG,
                 "text.muted" if muted else "text.brand")
        cy = top + pad
        cy += pen.text(text_x, cy, item["label"], "nav", "text.muted" if muted else "text.primary", width=text_w)[1]
        pen.text(text_x, cy, item["hint"], "body-s-regular", "text.muted" if muted else "text.secondary",
                 width=text_w)
        top += row


def detail_factory(item, edit=True, menu=None, notice=None, cancelled_notice=False):
    def factory(width, bp):
        anchor = {}

        def head(pen, x, y):
            h = top_row(pen, x, y, width, bp, edit, anchor) + T.px("space.2")
            if notice:
                h += s9.draw_alert(pen, x, y + h, width, ALERT_SUCCESS, notice, True)[1] + T.px("space.4")
            return h + sd.draw_head(pen, x, y + h, width, bp, item)

        def body(pen, x, y):
            h = sd.body_part(width, bp, item)(pen, x, y)
            if menu:
                draw_menu(pen, anchor["menu"][0], anchor["menu"][1], menu)
            return h

        parts = [head]
        if cancelled_notice:
            text = cancelled_notice if isinstance(cancelled_notice, str) else CANCELLED_NOTICE
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_WARNING, text, False)[1])
        return parts + [body]
    return factory


def list_factory(width, bp):
    return [tl.head(width, bp)] + tl.groups([("Nächste Woche", tl.UPCOMING[1][1])], width, bp)


def reinstated_list_factory(width, bp):
    week = [tl.UPCOMING[1][1][0], tl.appt(DETAIL_REINSTATED["title"], DETAIL_REINSTATED["team"], MEETING,
                                           DETAIL_REINSTATED["when"], DETAIL_REINSTATED["time"],
                                           DETAIL_REINSTATED["place"])]
    return [tl.head(width, bp)] + tl.groups([("Nächste Woche", week)], width, bp)


# --- Dialoge ----------------------------------------------------------------

def dialog(title, body, buttons, busy=False, stacked=False):
    """Mobil ein Bottom Sheet (mit gestapelten Aktionen, wenn gewünscht), sonst ein Dialog in der Mitte."""
    def draw(pen, x, y, bp):
        mobile = s9.is_mobile(bp)
        width = bp["width"] if mobile else s9.content_width(bp)
        left = x if mobile else x + (bp["width"] - width) / 2
        top = T.px("space.12") if mobile else T.px(bp["top"])
        _, h = s105.draw_overlay(pen, left, y + top, width, title, body, buttons, sheet=mobile, busy=busy,
                                 stacked=stacked and mobile and len(buttons) > 1)
        return top + h + (0 if mobile else top)
    return s9.framed_dialog(draw, "termine")


def paragraph(text, style="body-m-regular", color="text.primary"):
    return lambda pen, x, y, w: pen.text(x, y, text, style, color, width=w)[1]


def alert_block(variant, text):
    return lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, variant, text, False)[1]


def stack_body(parts):
    """Teile des Dialoginhalts untereinander, Abstand space.4; gibt die Höhe zurück."""
    def draw(pen, x, y, w):
        top = y
        for n, part in enumerate(parts):
            if n:
                y += T.px("space.4")
            y += part(pen, x, y, w)
        return y - top
    return draw


def loading_block(text):
    """Statustext und Platzhalterbalken in {bg.muted}, wie das Skelett der Detailseite."""
    def draw(pen, x, y, w):
        h = pen.text(x, y, text, "body-s-regular", "text.muted", width=w)[1]
        bar_h = 2 * T.px("space.4")
        for n, share in enumerate(SKELETON_BARS):
            top = y + h + T.px("space.2") + n * (bar_h + T.px("space.3"))
            pen.rect(x, top, w * share, bar_h, fill=T.color("bg.muted"), stroke=T.color("bg.muted"),
                     radius=T.px("radius.md"))
        return h + T.px("space.2") + len(SKELETON_BARS) * (bar_h + T.px("space.3")) - T.px("space.3")
    return draw


# --- Formular Bearbeiten ----------------------------------------------------

def edit_values(**overrides):
    values = dict(kind=MEETING, title=MEETING_NAME, team="Leitungsteam", start=("14.12.2026", "19:00"),
                  end=("14.12.2026", "21:00"), location="Gemeindehaus St. Markus",
                  description="Rückblick auf die Waldweihnacht und Planung der Winterfahrt.",
                  state={}, errors={}, disabled=False)
    values.update(overrides)
    return values


def draw_edit_form(pen, x, y, width, f):
    """Felder wie in S14; Art und Team sind nur zu lesen (deaktiviert, mit Hinweis)."""
    st, er = f["state"], f["errors"]
    off = "deaktiviert" if f["disabled"] else None
    meeting = f["kind"] == MEETING
    gap = s14.BLOCK_GAP
    cy = y
    cy += s14.field(pen, x, cy, width, "Art", KIND_LABELS[f["kind"]], "deaktiviert", hint=READONLY_HINT) + gap
    cy += s14.field(pen, x, cy, width, "Team", f["team"], "deaktiviert", hint=READONLY_HINT, kind="select") + gap
    cy += s14.field(pen, x, cy, width, "Titel", f["title"], off or st.get("title", "normal"),
                    hint=s14.TITLE_HINT, error=er.get("title")) + gap
    cy += s14.date_time(pen, x, cy, width, "Beginn" if meeting else "Zeitpunkt", f["start"],
                        (off or st.get("start", "normal"),) * 2, er.get("start")) + gap
    if meeting:
        cy += s14.date_time(pen, x, cy, width, "Ende", f["end"], (off or st.get("end", "normal"),) * 2,
                            er.get("end")) + gap
    cy += pen.text(x, cy, s14.TIMEZONE_HINT, "body-s-regular", "text.secondary", width=width)[1] + gap
    cy += s14.field(pen, x, cy, width, "Ort (optional)", f["location"], off or st.get("location", "normal"),
                    hint=s14.LOCATION_HINT, error=er.get("location")) + gap
    cy += s14.field(pen, x, cy, width, "Beschreibung (optional)", f["description"],
                    off or st.get("description", "normal"), hint=s14.DESCRIPTION_HINT,
                    error=er.get("description"), kind="textarea")
    return cy - y


def edit_body(f, alert=None, alert_variant=ALERT_ERROR):
    def body(pen, x, y, width):
        h = draw_edit_form(pen, x, y, width, f)
        if alert:
            h += s14.BLOCK_GAP + s9.draw_alert(pen, x, y + h + s14.BLOCK_GAP, width, alert_variant, alert,
                                                False)[1]
        return h
    return body


def edit_dialog(body, buttons=None, busy=False):
    return dialog("Termin bearbeiten", body, buttons or [(BTN_CANCEL, "normal"), (BTN_SAVE, "normal")], busy=busy)


def cancel_title(name):
    return "Termin „%s“ entfallen lassen?" % name


def cancel_body():
    return stack_body([
        paragraph("Der Termin „Kassenprüfung“ bleibt in der Liste sichtbar und steht dort als „Entfällt“."
                  " Alle Eingeladenen werden benachrichtigt."),
        paragraph("Du kannst den Termin später wieder stattfinden lassen. Das ist etwas anderes als Löschen:"
                  " Gelöschte Termine verschwinden aus allen Listen.", "body-s-regular", "text.secondary"),
    ])


def cancel_dialog(body, buttons, busy=False):
    return dialog(cancel_title("Kassenprüfung"), body, buttons, busy=busy, stacked=True)


CANCEL_ACTIONS = [(BTN_KEEP, "Fokus"), (BTN_CANCEL_SUBMIT, "normal")]


def reinstate_title(name):
    return "Soll „%s“ wieder stattfinden?" % name


def reinstate_body():
    return stack_body([
        paragraph("Der Termin „Kassenprüfung“ gilt danach wieder als geplant und lässt sich wieder bearbeiten,"
                  " verschieben, entfallen lassen und löschen. Alle, die über das Entfallen informiert wurden,"
                  " werden benachrichtigt."),
        paragraph("Das ist etwas anderes als Entfallen lassen und Löschen: Entfallen lassen zeigt den Termin als"
                  " „Entfällt“ in der Liste, Löschen entfernt ihn aus allen Listen. Wieder stattfinden lassen"
                  " macht nur das Entfallen rückgängig.", "body-s-regular", "text.secondary"),
    ])


def reinstate_dialog(body, buttons, busy=False):
    return dialog(reinstate_title("Kassenprüfung"), body, buttons, busy=busy, stacked=True)


REINSTATE_ACTIONS = [(BTN_CANCEL, "normal"), (BTN_REINSTATE_SUBMIT, "Fokus")]

# --- Anmerkungen --------------------------------------------------------------

DIALOG_NOTE = ("Mobil: Bottom Sheet am unteren Rand, ab Tablet Dialog höchstens {size.text-max} breit in der Mitte"
               " (S105, Overlay); höchstens Fensterhöhe, der Inhalt scrollt, Titel und Aktionen bleiben stehen.")
STACK_NOTE = ("Aktionen auf Mobil untereinander in voller Breite, die Haupt-Aktion oben (S105, Bottom Sheet mit"
              " gestapelten Aktionen, Ticket 185); ab Tablet nebeneinander, rechtsbündig.")
FORM_NOTE = ("Formular wie in S14 (Ticket 130): Felder aus S105, Abstand {space.4}, auf allen Breiten eine Spalte;"
             " vorbelegt mit den gespeicherten Werten. Titel appointment-edit-title „Termin bearbeiten“"
             " ({typography.style.heading-h2}); Fokus beim Öffnen auf dem Feld Titel ({focus.ring}).")
READONLY_NOTE = ("Art und Team sind nur zu lesen (Planungsannahme der Story): gezeichnet als deaktivierte Felder"
                 " ({bg.muted}, {text.muted}, {border.default}) mit Hinweis appointment-edit-readonly „Lässt sich"
                 " nicht ändern.“ ({typography.style.body-s-regular}, {text.secondary}); sie bleiben in der"
                 " Tab-Reihenfolge lesbar (aria-readonly). Die Zeitzone steht wie in S14 als Hinweis.")
MOVE_NOTE = ("Verschieben ist das Ändern von Beginn und Ende; es gibt keinen eigenen Dialog und keinen eigenen"
             " Button. Das Ende übernimmt den Abstand zum Beginn nicht selbst (Vorschlag, PO prüft): wer einen"
             " Termin um eine Woche verschiebt, ändert beide Datumsfelder.")
SAVE_NOTE = ("Aktionen rechtsbündig: Button sekundär button.cancel „Abbrechen“ und Button primär"
             " appointment-edit-submit „Speichern“ mit check (wie „Umbenennen“ in S9). Danach schließt der Dialog,"
             " die Detailseite lädt neu und die Statusmeldung appointment-updated bestätigt (Zeile 3).")
GONE_NOTE = ("Der Server antwortet für einen unbekannten Termin, einen Termin ohne Mitgliedschaft und den Termin"
             " eines gelöschten Teams gleich (not_found, M-002); die Oberfläche zeigt in allen Fällen dieselbe"
             " Meldung, ohne Hinweis auf die Existenz.")

SCREENS = [
    dict(caption="Termin-Detail · Zustand Normal: Aktionen Bearbeiten und Weitere Aktionen", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(detail_factory(DETAIL_MEETING)), notes=[
        "Die Detailseite aus S239 (Task 270) mit den beiden Aktionen, die dort als gestrichelte Plätze standen:"
        " Button sekundär appointment-edit „Bearbeiten“ mit pencil (Mobil nur das Symbol, aria-label) öffnet den"
        " Dialog Termin bearbeiten (Zeile 4), daneben der Icon-Button appointment-more „Weitere Aktionen“ mit"
        " ellipsis (aria-haspopup=menu) öffnet das Menü (Zeile 2). Beide sitzen rechts neben dem Rücklink.",
        "Die Aktionen sind in jedem Mitglied des Teams sichtbar (M-002: alle Mitglieder gleichberechtigt)."
        " Sieht die Person den Termin nicht, gibt es die Seite nicht (Zeile 20).",
        "Antworten und Nachrichten (F-005) bleiben gestrichelte Plätze wie in S239.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: Menü „Weitere Aktionen“ geöffnet", page=True, column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_MEETING, menu=MENU_ITEMS)), notes=[
        "Das Menü hängt rechtsbündig unter dem Icon-Button, Breite %d px (Maß ohne Token, wie das Konto-Menü in"
        " S105 eine eigene Breite), Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}; Fokus beim"
        " Öffnen auf dem ersten Eintrag ({focus.ring}), Escape schließt und der Fokus kehrt zum Icon-Button"
        " zurück." % MENU_WIDTH,
        "Entfallen lassen und Löschen sind zwei Einträge mit unterschiedlicher Beschriftung und Erklärung (je eine"
        " Zeile {typography.style.body-s-regular} unter dem Namen): appointment-menu-cancel „Entfallen lassen“ mit"
        " ban und „Bleibt sichtbar, Eingeladene werden benachrichtigt.“, appointment-menu-delete „Löschen“ mit"
        " trash-2 und „Entfernt den Termin aus allen Listen.“ Entfallen lassen öffnet den Dialog in Zeile 13.",
        "Auf 320 px: Die Beschriftung „Entfallen lassen“ (und in Zeile 21 „Wieder stattfinden lassen“) bricht im"
        " Menü bei Bedarf um; die Zeile wächst mit, die Erklärung steht darunter (siehe Zeile 21).",
        "Löschen (Ticket 143) bleibt ein gestrichelter Platzhalter in {text.muted}: Er wird dort entworfen und ist"
        " bis dahin in der Oberfläche nicht vorhanden. Das Menü ist keine neue Komponente (siehe unten).",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: nach dem Speichern mit Statusmeldung", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(detail_factory(DETAIL_MEETING, notice=NOTICE_SAVED)), notes=[
        "Statusmeldung appointment-updated „Termin „Leiterrunde Dezember“ gespeichert.“ (Alert Erfolg mit"
        " Schließen, S105, role=status) über dem Kopf, Abstand {space.4}. Die Seite zeigt die neuen Werte; der"
        " Fokus kehrt auf „Bearbeiten“ zurück.",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Normal: Mit Ende, vorbelegt", draw=edit_dialog(edit_body(
        edit_values(state={"title": "Fokus"}))), notes=[
        DIALOG_NOTE, FORM_NOTE, READONLY_NOTE, SAVE_NOTE,
        "Hat sich nichts geändert, ist „Speichern“ trotzdem bedienbar und schließt den Dialog ohne Anfrage"
        " (Vorschlag, PO prüft).",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Normal: Mit Ende, verschoben (Beginn und Ende geändert)",
         draw=edit_dialog(edit_body(edit_values(start=("21.12.2026", "19:00"), end=("21.12.2026", "21:00"),
                                                state={"start": "Fokus"}))), notes=[
        DIALOG_NOTE, MOVE_NOTE,
        "Die beiden Datumsfelder zeigen den neuen Tag, die Uhrzeiten bleiben. Die Gruppen Beginn und Ende heißen"
        " wie in S14 appointment.start.label und appointment.end.label; Felder, Hinweise und Fehlermeldungen"
        " gelten unverändert (Zeile 7).",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Normal: Nur Zeitpunkt, verschoben",
         draw=edit_dialog(edit_body(edit_values(kind=DEADLINE, title="Anmeldeschluss Winterfahrt",
                                                team="Jugendkreis", start=("18.12.2026", "23:59"),
                                                state={"start": "Fokus"}))), notes=[
        DIALOG_NOTE,
        "„Nur Zeitpunkt“ hat nur einen Zeitpunkt: Die Gruppe heißt appointment.point.label „Zeitpunkt“, „Ende“"
        " entfällt. Verschieben ist hier das Ändern dieses einen Zeitpunkts.",
        "Die Art ist nur zu lesen (hier „Nur Zeitpunkt“): Ein Termin wechselt seine Art nicht; die Felder"
        " ändern sich nie von selbst.",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Fehler: Eingaben ungültig", draw=edit_dialog(edit_body(
        edit_values(title="", end=("14.12.2026", "18:00"), state={"title": "Fehler", "end": "Fehler"},
                    errors={"title": "Bitte einen Titel eingeben.",
                            "end": "Das Ende muss nach dem Beginn liegen."}))), notes=[
        DIALOG_NOTE,
        "Geprüft wird beim Absenden; der Dialog bleibt offen, alle Eingaben bleiben stehen, der Fokus springt auf"
        " das erste Feld mit Fehler. Feldfehler wie in S14: Rahmen {border.danger} 2 px, darunter circle-x und"
        " Meldung in {text.danger}, per aria-describedby.",
        "Schlüssel appointment.title.error.required, appointment.end.error.before-start; die Regeln der Länge"
        " (Titel und Ort höchstens 100, Beschreibung höchstens 2000 Zeichen) und alle weiteren Fehler sind die"
        " aus S14 und hier nicht noch einmal gezeichnet.",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Laden: Termin wird geladen",
         draw=edit_dialog(stack_body([loading_block("Der Termin wird geladen …")]),
                          [(BTN_CANCEL, "normal"), (BTN_SAVE, "deaktiviert")]), notes=[
        DIALOG_NOTE,
        "Beim Öffnen holt der Dialog den aktuellen Stand des Termins (appointment.get), damit er nicht eine"
        " veraltete Liste zeigt: Statustext appointment-edit-loading „Der Termin wird geladen …“ (role=status,"
        " {typography.style.body-s-regular}, {text.muted}) und Platzhalterbalken in {bg.muted}, kein Spinner.",
        "„Speichern“ ist deaktiviert, bis die Werte da sind; „Abbrechen“ und Schließen bleiben aktiv.",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Laden: Speichern läuft",
         draw=edit_dialog(edit_body(edit_values(disabled=True)),
                          [(BTN_CANCEL, "deaktiviert"), (BTN_SAVE, "laden")], busy=True), notes=[
        DIALOG_NOTE,
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy) ohne Symbol; Abbrechen, alle Felder und der"
        " Schließen-Knopf sind deaktiviert ({bg.muted}, {text.muted}, {border.default}); Escape und Wischen"
        " wirken nicht. Ein zweites Absenden ist so ausgeschlossen.",
        "Endet das Speichern, schließt der Dialog (Zeile 3) oder zeigt einen Fehler (Zeilen 10 bis 12).",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Fehler: Speichern fehlgeschlagen", draw=edit_dialog(edit_body(
        edit_values(), alert="Der Termin konnte nicht gespeichert werden. Bitte erneut versuchen.")), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen appointment-edit-error im Dialog über den Aktionen, Abstand {space.4}; alle"
        " Bedienelemente sind wieder aktiv, der Dialog bleibt offen, alle Werte bleiben stehen. Gilt für Netz-"
        " und Serverfehler; Fehler der Eingabe stehen am Feld (Zeile 7).",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Fehler: Termin entfällt inzwischen",
         draw=edit_dialog(stack_body([alert_block(ALERT_WARNING, ALREADY_CANCELLED_TEXT)]),
                          [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE,
        "Entfiel der Termin, während der Dialog offen war (oder vor dem Öffnen), lehnt der Server das"
        " Ändern ab (M-003: ein Termin, der entfällt, ist nicht änderbar, Fehlercode state_conflict als Vorschlag"
        " für Task 248). Alert Warnung (S105, ohne Schließen) appointment-edit-cancelled; die Felder entfallen,"
        " weil nichts mehr zu ändern ist, nur „Schließen“ bleibt, Fokus darauf.",
        "Nach dem Schließen lädt die Detailseite neu und zeigt den entfallenden Termin (Zeile 17).",
    ]),
    dict(caption="Dialog Termin bearbeiten · Zustand Ohne Berechtigung: Termin nicht mehr verfügbar",
         draw=edit_dialog(stack_body([alert_block(ALERT_WARNING, GONE_TEXT)]), [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE,
        "Verliert die Person die Mitgliedschaft oder wird das Team gelöscht, bevor sie speichert (oder schon"
        " beim Laden), ist der Termin für sie nicht mehr verfügbar: " + GONE_NOTE,
        "Alert Warnung appointment-gone „Dieser Termin ist nicht mehr verfügbar.“ (S105, ohne Schließen, Fläche"
        " {bg.warning-subtle}, Symbol {text.warning}; es gibt kein border.warning, Ersatz {border.default}),"
        " nur „Schließen“, Fokus darauf. Danach führt die Seite zu „Termine“.",
    ]),
    dict(caption="Dialog Termin entfallen lassen · Zustand Normal: Bestätigung", draw=cancel_dialog(
        cancel_body(), CANCEL_ACTIONS), notes=[
        DIALOG_NOTE, STACK_NOTE,
        "Titel appointment-cancel-title „Termin „Kassenprüfung“ entfallen lassen?“ ({typography.style.heading-h2})"
        " mit Titel des Termins; Text appointment-cancel-text: Der Termin bleibt sichtbar und steht dort als"
        " „Entfällt“, alle Eingeladenen werden benachrichtigt (Zustellung: Task 251, Feature F-008).",
        "Entfallen lassen heißt ausdrücklich nicht Löschen: Der zweite Absatz appointment-cancel-note ({typography"
        ".style.body-s-regular}, {text.secondary}) sagt, dass sich der Termin später wieder stattfinden lassen"
        " lässt und dass Gelöschtes aus allen Listen verschwindet. Die Beschriftungen unterscheiden sich im Menü,"
        " im Dialogtitel und im Button („Termin entfallen lassen“ gegen „Löschen“).",
        "Gefahr-Button appointment-cancel-submit „Termin entfallen lassen“ ({bg.danger}, {text.on-brand}); Fokus"
        " beim Öffnen auf „Termin behalten“ (appointment-cancel-keep, sekundär), nicht auf dem Gefahr-Button; Enter"
        " bestätigt nicht von selbst. Kein Tippen des Namens, keine Checkbox (wie Team löschen, S12).",
        "Auf 320 px: Der Titel bricht auf mehrere Zeilen um, der Button „Termin entfallen lassen“ passt in voller"
        " Breite in eine Zeile. Die Aktionen stehen auf Mobil untereinander, der längere Text braucht deshalb kein"
        " Umstapeln. Ab Tablet stehen „Termin behalten“ und „Termin entfallen lassen“ nebeneinander im Dialog.",
        "Keine Zahl der Eingeladenen im Text: Die Zählung hängt an der Benachrichtigung (Task 251) und ist hier"
        " nicht entworfen.",
    ]),
    dict(caption="Dialog Termin entfallen lassen · Zustand Laden: Speichern läuft", draw=cancel_dialog(
        cancel_body(), [(BTN_KEEP, "deaktiviert"), (BTN_CANCEL_SUBMIT, "laden")], busy=True), notes=[
        DIALOG_NOTE,
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy), „Termin behalten“ und der Schließen-Knopf sind"
        " deaktiviert; Escape wirkt nicht. Endet das Speichern, schließt der Dialog und die Detailseite zeigt den"
        " entfallenden Termin mit Statusmeldung (Zeile 18).",
    ]),
    dict(caption="Dialog Termin entfallen lassen · Zustand Fehler: Speichern fehlgeschlagen", draw=cancel_dialog(
        stack_body([cancel_body(), alert_block(ALERT_ERROR,
                                               "Das Entfallen des Termins konnte nicht gespeichert werden. Bitte erneut"
                                               " versuchen.")]),
        CANCEL_ACTIONS), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen appointment-cancel-error über den Aktionen; der Dialog bleibt offen, alle"
        " Bedienelemente sind wieder aktiv; „Termin entfallen lassen“ versucht es erneut.",
        "Entfiel der Termin inzwischen schon (jemand anderes war schneller), ist das kein Fehler: Der"
        " Dialog schließt und die Seite zeigt den entfallenden Termin; die Benachrichtigung geht nur einmal raus"
        " (Task 249).",
    ]),
    dict(caption="Dialog Termin entfallen lassen · Zustand Ohne Berechtigung: Termin nicht mehr verfügbar",
         draw=cancel_dialog(stack_body([alert_block(ALERT_WARNING, GONE_TEXT)]), [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE, GONE_NOTE,
        "Gleiche Meldung und Aktionen wie beim Bearbeiten (Zeile 12): Alert Warnung appointment-gone, nur"
        " „Schließen“.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: Termin entfällt", page=True, column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_CANCELLED, edit=False, cancelled_notice=REINSTATE_NOTICE)),
         notes=[
        "Ein entfallender Termin ist als solcher erkennbar (Story 15, Kriterium 3): Titel durchgestrichen und"
        " {text.secondary} (wie in S239), darunter Alert Warnung appointment-cancelled-notice mit dem Satz"
        " „Dieser Termin entfällt. Du kannst ihn wieder stattfinden lassen.“ Die Kennzeichnung ist Text,"
        " nicht nur Farbe, alle Angaben bleiben lesbar. Seit Task 356 steht dort der Weg zurück statt des Satzes"
        " „wird nicht geändert“.",
        "Es gibt keine Bearbeiten-Aktion: Der Platz entfällt, nur der Icon-Button „Weitere Aktionen“ bleibt;"
        " sein Menü mit „Wieder stattfinden lassen“ zeigt Zeile 21. Die Aktion steht im Menü (Story 354), nicht als"
        " Button im Alert; „Wiederherstellen“ gelöschter Termine (Ticket 35) ist etwas anderes und nicht gezeichnet.",
        "Rückmeldungen bei einem entfallenden Termin (Entwurf: „geschlossen“) legt F-005 fest; die Plätze bleiben stehen.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: nach dem Entfallenlassen mit Statusmeldung", page=True,
         column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_CANCELLED, edit=False, cancelled_notice=REINSTATE_NOTICE,
                                              notice=NOTICE_CANCELLED)), notes=[
        "Statusmeldung appointment-cancel-done „Termin „Kassenprüfung“ entfällt.“ (Alert Erfolg mit Schließen,"
        " role=status) über dem Kopf. Der Fokus kehrt auf den Icon-Button „Weitere Aktionen“ zurück, denn"
        " „Bearbeiten“ gibt es nicht mehr.",
    ]),
    dict(caption="Terminliste · Zustand Normal: Termin entfällt", draw=tl.centered_screen(list_factory), notes=[
        "Die Liste aus S239 (Task 269), Ausschnitt „Nächste Woche“: Der entfallende Termin bleibt in der Liste, Titel"
        " durchgestrichen in {text.secondary} und das Abzeichen appointment-cancelled „Entfällt“ mit ban"
        " (S105, neutral). Zeit, Ort und Team bleiben lesbar; die Zeile führt weiter zum Detail.",
        "„Entfällt“ steht als Text im Abzeichen, nicht nur in der Farbe. Es gibt keinen Platz für die Antwort"
        " (F-005) in dieser Zeile.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung: nicht gefunden (Aktionen fehlen)", page=True,
         column=sd.COLUMN, draw=sd.detail_screen(sd.page_not_found), notes=[
        GONE_NOTE,
        "Hier fehlen „Bearbeiten“ und „Weitere Aktionen“, weil die Person den Termin nicht sehen darf und es ihn"
        " für sie nicht gibt (nicht erst eine abgelehnte Aktion). Meldung wie in S239: h1 appointment-not-found-"
        "title „Termin nicht gefunden“, Weg zurück „Termine“. Das deckt Ohne Berechtigung und „Termin nicht mehr"
        " verfügbar“ auf der Seite ab.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: Termin entfällt, Menü „Weitere Aktionen“ geöffnet", page=True,
         column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_CANCELLED, edit=False, cancelled_notice=REINSTATE_NOTICE,
                                              menu=REINSTATE_MENU_ITEMS)), notes=[
        "Bei einem entfallenden Termin steht an der Stelle von „Entfallen lassen“ der Eintrag"
        " appointment-menu-reinstate „Wieder stattfinden lassen“ mit refresh-cw (Ersatz, siehe unten) und der Erklärung „Der Termin gilt wieder als"
        " geplant, die Informierten erfahren es.“ ({typography.style.body-s-regular}, {text.secondary}); Fokus beim"
        " Öffnen auf diesem ersten Eintrag ({focus.ring}). Er öffnet den Dialog in Zeile 22. Entfallen lassen und Wieder"
        " stattfinden lassen sind Gegenstücke und stehen nie zugleich im Menü: Ein geplanter Termin zeigt"
        " „Entfallen lassen“ (Zeile 2, 28), ein entfallender „Wieder stattfinden lassen“.",
        "Auf 320 px: „Wieder stattfinden lassen“ ist die längste Beschriftung des Menüs und bricht bei der"
        " Menübreite %d px nach „stattfinden“ um; die Zeile wächst mit, das Symbol bleibt mittig, die Erklärung steht darunter. Das Menü"
        " ist nie breiter als der Bildschirm abzüglich Rand." % MENU_WIDTH,
        "„Löschen“ ist darunter aktiv (Ticket 143, S143) und entfernt den Termin aus allen Listen, auch den"
        " entfallenden. Die drei Beschriftungen unterscheiden sich in Wort, Symbol und Erklärung: „Entfallen"
        " lassen“ (ban): bleibt sichtbar; „Wieder stattfinden lassen“ (refresh-cw): wieder geplant; „Löschen“"
        " (trash-2): weg. Damit löst sich der frühere Vorschlag, „Entfallen lassen“ beim entfallenden Termin zu"
        " verbergen, so auf, dass kein"
        " deaktivierter Eintrag mehr nötig ist.",
        "Das Menü zeigt die Einträge für jedes Mitglied des Teams (M-002); wer den Termin nicht sehen darf, bekommt"
        " nur die Seite „nicht gefunden“ (Zeile 20).",
    ]),
    dict(caption="Dialog Termin wieder stattfinden lassen · Zustand Normal: Bestätigung (Vorschlag)", draw=reinstate_dialog(
        reinstate_body(), REINSTATE_ACTIONS), notes=[
        DIALOG_NOTE, STACK_NOTE,
        "Titel appointment-reinstate-title „Soll „Kassenprüfung“ wieder stattfinden?“ ({typography.style"
        ".heading-h2}) mit Titel des Termins; Text appointment-reinstate-text: Der Termin gilt wieder als geplant"
        " und lässt sich wieder bearbeiten, verschieben, entfallen lassen und löschen; alle, die über das Entfallen"
        " informiert wurden, werden benachrichtigt (Ereignis appointment.reinstated, M-004 „Objekt wiederhergestellt“;"
        " Zustellung: Task 251, Feature F-008). Keine Zahl der Benachrichtigten im Text, denn die Zählung gehört"
        " zu Task 251.",
        "Abgrenzung in zwei Sätzen appointment-reinstate-note ({typography.style.body-s-regular},"
        " {text.secondary}): Entfallen lassen zeigt den Termin als „Entfällt“, Löschen entfernt ihn aus allen"
        " Listen, Wieder stattfinden lassen macht nur das Entfallen rückgängig. Im Menü und im Button heißt es"
        " durchgehend „Wieder stattfinden lassen“, im Dialog zum Entfallen „Termin entfallen lassen“ (Gefahr), im"
        " Löschen-Dialog „Termin löschen“ (Gefahr).",
        "Haupt-Aktion appointment-reinstate-submit „Wieder stattfinden lassen“ als Button primär ({brand.primary}), nicht"
        " Gefahr, weil nichts verloren geht; Fokus beim Öffnen darauf, darunter „Abbrechen“ (button.cancel,"
        " sekundär). Kein Tippen des Namens, keine Checkbox.",
        "Auf 320 px: Der Titel „Soll „Kassenprüfung“ wieder stattfinden?“ bricht auf mehrere Zeilen um; der Button"
        " „Wieder stattfinden lassen“ steht in voller Breite oben (gestapelte Aktionen) und bricht nach"
        " „stattfinden“ auf zwei Zeilen um, der Button wächst in der Höhe mit, bleibt aber voll breit und"
        " mittig beschriftet. Ab Tablet stehen „Abbrechen“ und „Wieder stattfinden lassen“ nebeneinander.",
        "VORSCHLAG ZUR ENTSCHEIDUNG DES PO: Bestätigungsdialog (diese Zeile) oder Sofortaktion. Bestätigungsdialog:"
        " + die Person sieht vorab, dass Informierte benachrichtigt werden; + ein Fehltipp im Menü verschickt"
        " nichts; + gleiches Muster wie Entfallen lassen und Löschen; − ein Schritt mehr für eine harmlose Aktion."
        " Sofortaktion (Menüeintrag löst direkt aus, Statusmeldung wie Zeile 27): + schnell, ein Tippen;"
        " − die Benachrichtigung geht ohne Rückfrage raus und ist nicht zurückzuholen (Entfallen lassen ist umkehrbar,"
        " verschickt aber eine zweite Nachricht); − Laden und Fehler müssten im Menü oder in der Seite"
        " untergebracht werden. EMPFEHLUNG: Bestätigungsdialog, weil die Aktion Dritte benachrichtigt. Bei"
        " Sofortaktion entfallen nur die Zeilen 22 bis 26; die Zeilen 27 bis 29 gelten unverändert.",
    ]),
    dict(caption="Dialog Termin wieder stattfinden lassen · Zustand Laden: Speichern läuft", draw=reinstate_dialog(
        reinstate_body(), [(BTN_CANCEL, "deaktiviert"), (BTN_REINSTATE_SUBMIT, "laden")], busy=True), notes=[
        DIALOG_NOTE,
        "Haupt-Button zeigt button.loading „Lädt …“ (aria-busy), „Abbrechen“ und der Schließen-Knopf sind"
        " deaktiviert; Escape wirkt nicht. Endet das Speichern, schließt der Dialog und die Detailseite zeigt"
        " den geplanten Termin mit Statusmeldung (Zeile 27).",
    ]),
    dict(caption="Dialog Termin wieder stattfinden lassen · Zustand Fehler: Speichern fehlgeschlagen", draw=reinstate_dialog(
        stack_body([reinstate_body(), alert_block(ALERT_ERROR,
                                                  "Die Änderung konnte nicht gespeichert werden. Bitte erneut"
                                                  " versuchen.")]), REINSTATE_ACTIONS), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen appointment-reinstate-error über den Aktionen, Abstand {space.4}; der Dialog"
        " bleibt offen, alle Bedienelemente sind wieder aktiv; „Wieder stattfinden lassen“ versucht es erneut. Gilt für"
        " Netz- und Serverfehler.",
    ]),
    dict(caption="Dialog Termin wieder stattfinden lassen · Zustand Ohne Berechtigung: Termin nicht mehr verfügbar",
         draw=reinstate_dialog(stack_body([alert_block(ALERT_WARNING, GONE_TEXT)]), [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE, GONE_NOTE,
        "Gleiche Meldung und Aktionen wie beim Bearbeiten und Entfallenlassen (Zeilen 12 und 16): Alert Warnung"
        " appointment-gone, nur „Schließen“, danach führt die Seite zu „Termine“. Das gilt auch für Nichtmitglieder,"
        " Gäste und gelöschte Teams (not_found).",
    ]),
    dict(caption="Dialog Termin wieder stattfinden lassen · Zustand Fehler: Termin inzwischen schon geplant",
         draw=reinstate_dialog(stack_body([alert_block(ALERT_INFO, ALREADY_PLANNED_TEXT)]),
                               [(BTN_CLOSE, "Fokus")]), notes=[
        DIALOG_NOTE,
        "Fand der Termin inzwischen schon wieder statt (jemand anderes war schneller, die Seite zeigte noch den"
        " alten Stand), ist das kein Fehler und der Termin bleibt unverändert (idempotent, Story 354). Die"
        " Benachrichtigung geht nur einmal raus. Alert Info appointment-reinstate-already (S105, ohne Schließen,"
        " Fläche {bg.brand-subtle}, Symbol {text.info}) mit dem Hinweis, dass die Seite neu geladen wurde; nur"
        " „Schließen“, Fokus darauf.",
        "Nach dem Schließen zeigt die Detailseite den geplanten Termin (Zeile 27, ohne Statusmeldung), die Liste"
        " lädt neu (Zeile 29). Ob der Server das als Erfolg mit Kennzeichen (Vorschlag für Task 357: Antwort"
        " nennt, ob sich etwas geändert hat) oder als eigenen Fehlercode meldet, legt Task 357 fest.",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: findet wieder statt, mit Statusmeldung", page=True,
         column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_REINSTATED, notice=NOTICE_REINSTATED)), notes=[
        "Nachdem der Termin wieder stattfindet (Dialog Zeile 22 oder Sofortaktion), ist er wieder geplant: Titel"
        " nicht mehr durchgestrichen ({text.primary}), der Alert „Dieser Termin entfällt“ ist weg, „Bearbeiten“ ist"
        " wieder da. Es bleibt keine Kennzeichnung „Entfällt“ und keine Spur im Kopf; der Verlauf mit Akteur und Zeitpunkt steht im"
        " Änderungsverlauf (Story 354), nicht auf dieser Seite.",
        "Statusmeldung appointment-reinstated „Termin „Kassenprüfung“ findet wieder statt.“ (Alert Erfolg mit Schließen, S105, role=status) über dem Kopf, Abstand {space.4}. Der Fokus"
        " kehrt auf „Bearbeiten“ zurück (bei einer Sofortaktion auf den Icon-Button „Weitere Aktionen“).",
    ]),
    dict(caption="Termin-Detail · Zustand Normal: findet wieder statt, Menü „Weitere Aktionen“ geöffnet", page=True,
         column=sd.COLUMN,
         draw=sd.detail_screen(detail_factory(DETAIL_REINSTATED, menu=PLANNED_MENU_ITEMS)), notes=[
        "Der Termin, der wieder stattfindet, hat wieder alle Aktionen eines geplanten Termins: „Bearbeiten“ (Zeile 4),"
        " „Entfallen lassen“ (Dialog Zeile 13) und „Löschen“ (S143). „Wieder stattfinden lassen“ ist aus dem Menü"
        " verschwunden, Entfallen lassen und Wieder stattfinden lassen stehen nie zugleich da (Zeile 21). Beschriftungen und Erklärungen wie in"
        " Zeile 2; Löschen ist seit Ticket 143 aktiv (kein gestrichelter Platz mehr).",
    ]),
    dict(caption="Terminliste · Zustand Normal: Termin findet wieder statt", draw=tl.centered_screen(
        reinstated_list_factory), notes=[
        "Die Liste aus Zeile 19, nachdem der Termin wieder stattfindet: „Kassenprüfung“ steht an derselben"
        " Stelle (Sortierung nach Beginn) ohne Abzeichen und ohne Durchstreichung, Zeit, Ort und Team unverändert."
        " Die Liste lädt danach neu; in der Zeile gibt es keine Aktion.",
        "Auch „Als Nächstes“ (S105) zählt den Termin wieder mit, sofern er der erste kommende Termin ist, der nicht entfällt"
        " (S239).",
    ]),
]

NOT_APPLICABLE = [
    "Leer: nicht zutreffend. Ein Termin hat immer Titel, Team und Beginn; beim Bearbeiten und Entfallenlassen gibt es"
    " keine leere Liste und kein leeres Formular. Die Terminliste ohne Termine zeichnet S239.",
    "Laden und Fehler der Detailseite selbst (Termin wird geladen, Laden fehlgeschlagen): wie in S239 (Task 270);"
    " hier gezeichnet sind das Laden und Speichern in den Dialogen (Zeilen 8, 9, 14 und 15).",
    "Ohne Berechtigung: Nicht gefunden auf der Seite (Zeile 20) und „Termin nicht mehr verfügbar“ in den Dialogen"
    " Bearbeiten, Entfallen lassen und Wieder stattfinden lassen (Zeilen 12, 16 und 25); sonst gibt es keine"
    " Berechtigungsstufen (M-002). Wer den Termin nicht sehen darf, sieht „Wieder stattfinden lassen“ nie: Die Aktion fehlt, weil die Seite"
    " fehlt (Zeile 20).",
    "Laden der Aktion „Wieder stattfinden lassen“: Zeile 23; Leerzustand der Dialoge nicht zutreffend, weil der Termin"
    " feststeht.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button (primär, sekundär, Gefahr, Icon-Button), Alert, Abzeichen,"
    " Textfeld, Textbereich, Auswahl (deaktiviert), Dialog und Bottom Sheet mit gestapelten Aktionen, App-Rahmen;"
    " aus S14 die Formularfelder, aus S239 Detail und Liste.",
    "Im Wireframe gezeichnet, keine Komponenten (Regeln in designs/README.md, „Fehlende Komponenten“):",
    "· Menü „Weitere Aktionen“ (zwei Einträge mit Symbol, Name und Erklärung): im Stil des Konto-Menüs aus S105,"
    " das aber fest zwei Konto-Einträge zeichnet. Bisher nur hier; ob eine Komponente „Aktionsmenü“ lohnt, zeigt"
    " sich mit Löschen (Ticket 143) und Terminlisten-Aktionen. Alternative: Konto-Menü parametrisieren, wäre"
    " zu früh.",
    "· Nur zu lesende Felder (Art, Team): deaktivierte Felder aus S105 mit Hinweis; eine eigene Variante „nur"
    " lesbar“ wäre Optik.",
    "· Symbol für „Wieder stattfinden lassen“: refresh-cw als Ersatz, weil der Symbolsatz kein Rückgängig-Symbol hat;"
    " passender wäre rotate-ccw oder undo-2 (Lucide). Neue Symbole nur über ein Design-System-Ticket (K-012),"
    " deshalb als Vorschlag, nicht gezeichnet.",
    "· Offen fehlend: border.warning und Spinner (wie in S9 und S14), Menübreite %d px ohne Token." % MENU_WIDTH,
])

CANVAS_NOTES = [
    "Story 15 „Termin ändern, verschieben und entfallen lassen“ (Ticket 15). Zu sehen: Detailseite mit den Aktionen"
    " und dem Menü, Dialog Bearbeiten (Mit Ende, verschoben, Nur Zeitpunkt, Feld- und Speicherfehler, Laden), Dialog"
    " Entfallen lassen (Bestätigung mit Hinweis auf die Benachrichtigung, Laden, Fehler), der entfallende Termin in"
    " Detail und Liste."
    " Nicht Teil: Löschen (Ticket 143), Wiederherstellen (Ticket 35), Zustellung der Benachrichtigungen (Task 251),"
    " Art, Team und Zeitzone ändern.",
    "Ergänzt für Story 354 (Task 356): Wieder stattfinden lassen im Menü des entfallenden Termins (Zeile 21), Dialog mit"
    " Normal, Laden, Serverfehler, nicht mehr verfügbar und schon geplant (Zeilen 22 bis 26), danach Detail mit"
    " Statusmeldung, Menü des geplanten Termins und Terminliste ohne Kennzeichnung (Zeilen 27 bis 29). Vorschlag zur"
    " Entscheidung des PO in Zeile 22: Bestätigungsdialog (empfohlen) oder Sofortaktion.",
    "Wortwahl seit Task 392 (Story 391): „entfällt“ für den Zustand des Termins, „entfallen lassen“ für die Aktion,"
    " „wieder stattfinden lassen“ für die Rücknahme; „Zugesagt“ und „Abgesagt“ bleiben der Antwort einer Person"
    " vorbehalten (S18, S19). Fluent-Schlüssel (appointment-cancel-*, appointment-reinstate-*) bleiben.",
    "Vorlage: S14 (Formular), S239 (Detail und Liste, Task 270 und 269), S12 (Bestätigungsdialog mit gestapelten"
    " Aktionen). Planungsannahmen der Story: Art und Team sind nicht änderbar, ein entfallender Termin ist nicht"
    " änderbar. Eigene Entscheidungen dieses Wireframes (PO prüft): Verschieben ist das Ändern von Beginn und Ende"
    " ohne eigenen Dialog; Entfallen lassen als Eintrag im Menü „…“ mit Erklärung; Button in Gefahr-Farbe mit"
    " „Termin behalten“ als erster Aktion; entfallende Termine ohne Bearbeiten, nur mit Hinweis.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    REUSE,
]


def main():
    tl.write_wireframe("S15-termin-aendern-absagen", "S15 Termin ändern und entfallen lassen: Wireframe zu Ticket 15 (Task 247)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

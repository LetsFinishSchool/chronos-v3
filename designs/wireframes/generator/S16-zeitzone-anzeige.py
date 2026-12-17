"""Wireframe zu Story 16 „Zeitzone je Team und Termin“, Teil Anzeige in der Zeitzone der Person (Task 284).

Dieses Skript ist die Quelle von S16-zeitzone-anzeige.excalidraw und S16-zeitzone-anzeige.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Zeigt dieselben Seiten wie S239-terminliste.py, S239-termin-detail.py und S14-termin-anlegen.py (von dort kommen
Beispieldaten, Rahmenlayout, Dialog und Formular), jeweils in vier Zuständen der Zeitzone. Die Zeilen und Karten
der Seiten sind Ausschnitte; Laden, Fehler und Leer bleiben in den Wireframes der Seiten.

Aufruf: python3 -I designs/wireframes/generator/S16-zeitzone-anzeige.py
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
d = load("S239-termin-detail.py")
s14 = load("S14-termin-anlegen.py")
s105 = tl.s105
s9 = tl.s9

T = s105.T
Pen = s105.Pen
ICON_MD = s105.ICON_MD
ALERT_INFO = tl.ALERT_INFO

TERMIN_ZONE = "Europe/Berlin"
DEVICE_ZONE = "Europe/London"  # Beispielzone des Geräts: im Dezember eine Stunde hinter Berlin
NOTE_STYLE = "caption"
UNKNOWN_NOTICE = "Die Zeitzone deines Geräts ist nicht bekannt. Alle Zeiten stehen in der Zeitzone der Termine."

# Zustände je Seite: gleich, abweichend, Tagwechsel, unbekannt
SAME, DIFFERENT, SHIFT, UNKNOWN = "gleich", "abweichend", "Tagwechsel", "unbekannt"


def in_zone(time, zone=TERMIN_ZONE):
    """Text appointment-time-in-zone: Zeit, dahinter in Klammern die Zone."""
    return "%s (%s)" % (time, zone)


# --- Beispieldaten (erfunden; „heute“ ist Montag, der 14. Dezember 2026) -------------------------------------------

def item(title, team, kind, when, time, place="", note=None, **detail):
    """time: was die Person sieht; note: Zusatzzeile mit der Zeit in der Zone des Termins (nur bei Abweichung)."""
    return tl.appt(title, team, kind, when, time, place, note=note, **detail)


M, DL = tl.MEETING, tl.DEADLINE

LIST_SAME = [("Diese Woche", [
    item("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", M, ("Mi", "16", "Dez"), "17:00 – 19:00 Uhr", "Waldparkplatz"),
    item("Anmeldeschluss Winterfahrt", "Jugendkreis", DL, ("Do", "17", "Dez"), "23:59 Uhr"),
    item("Winterfahrt", "Jugendkreis", M, ("Fr", "18", "Dez"), "18:00 Uhr – So, 20.12., 14:00 Uhr",
         "Jugendherberge Hohenfels"),
])]

LIST_DIFFERENT = [("Diese Woche", [
    item("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", M, ("Mi", "16", "Dez"), "16:00 – 18:00 Uhr", "Waldparkplatz",
         note=in_zone("17:00 – 19:00 Uhr")),
    item("Anmeldeschluss Winterfahrt", "Jugendkreis", DL, ("Do", "17", "Dez"), "22:59 Uhr",
         note=in_zone("23:59 Uhr")),
    item("Winterfahrt", "Jugendkreis", M, ("Fr", "18", "Dez"), "17:00 Uhr – So, 20.12., 13:00 Uhr",
         "Jugendherberge Hohenfels", note=in_zone("18:00 Uhr – So, 20.12., 14:00 Uhr")),
])]

LIST_SHIFT = [("Diese Woche", [
    item("Nachtwanderung", "Gruppe Wölfe", M, ("Mo", "14", "Dez"), "23:30 Uhr – Di, 15.12., 01:00 Uhr",
         "Waldparkplatz", note=in_zone("Di, 15.12., 00:30 – 02:00 Uhr")),
    item("Sternwanderung", "Jugendkreis", M, ("So", "20", "Dez"), "23:30 Uhr – Mo, 21.12., 01:00 Uhr",
         "Hohenfels", note=in_zone("Mo, 21.12., 00:30 – 02:00 Uhr")),
])]

LIST_UNKNOWN = [("Diese Woche", [
    item("Gruppenstunde: Waldweihnacht", "Gruppe Wölfe", M, ("Mi", "16", "Dez"), in_zone("17:00 – 19:00 Uhr"),
         "Waldparkplatz"),
    item("Anmeldeschluss Winterfahrt", "Jugendkreis", DL, ("Do", "17", "Dez"), in_zone("23:59 Uhr")),
    item("Winterfahrt", "Jugendkreis", M, ("Fr", "18", "Dez"), in_zone("18:00 Uhr – So, 20.12., 14:00 Uhr"),
         "Jugendherberge Hohenfels"),
])]

DETAIL_SAME = tl.appt("Leiterrunde Dezember", "Leitungsteam", M, ("Mo", "14", "Dez"), "19:00 – 21:00 Uhr",
                      "Gemeindehaus St. Markus", date="Montag, 14. Dezember")
DETAIL_DIFFERENT = tl.appt("Leiterrunde Dezember", "Leitungsteam", M, ("Mo", "14", "Dez"), "18:00 – 20:00 Uhr",
                           "Gemeindehaus St. Markus", date="Montag, 14. Dezember", note=in_zone("19:00 – 21:00 Uhr"))
DETAIL_SHIFT = tl.appt("Nachtwanderung", "Gruppe Wölfe", M, ("Mo", "14", "Dez"), "Mo 23:30 – Di 01:00 Uhr",
                       "Waldparkplatz", date="Montag, 14. – Dienstag, 15. Dezember",
                       note=in_zone("Dienstag, 15. Dezember, 00:30 – 02:00 Uhr"))
DETAIL_UNKNOWN = tl.appt("Leiterrunde Dezember", "Leitungsteam", M, ("Mo", "14", "Dez"),
                         in_zone("19:00 – 21:00 Uhr"), "Gemeindehaus St. Markus", date="Montag, 14. Dezember")

FORM_BASE = dict(title="Leitungsrunde Dezember", team="Leitungsteam", location="Gemeindehaus St. Markus")
FORM_SAME = s14.form(start=("14.12.2026", "19:00"), end=("14.12.2026", "21:00"), **FORM_BASE)
FORM_DIFFERENT = s14.form(start=("14.12.2026", "19:00"), end=("14.12.2026", "21:00"),
                          zone_preview="Bei dir: Mo, 14.12., " + in_zone("18:00 – 20:00 Uhr", DEVICE_ZONE), **FORM_BASE)
FORM_SHIFT = s14.form(start=("15.12.2026", "00:30"), end=("15.12.2026", "02:00"),
                      zone_preview="Bei dir: Mo, 14.12., " + in_zone("23:30 Uhr – Di, 15.12., 01:00 Uhr", DEVICE_ZONE),
                      **dict(FORM_BASE, title="Nachtwanderung"))
FORM_UNKNOWN = FORM_SAME


# --- Terminliste ------------------------------------------------------------

def draw_row(pen, x, y, width, entry, bp, separator=False):
    """Terminzeile wie in S239 (tl.draw_row); unter Zeit und Ort steht bei Abweichung die Zusatzzeile."""
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.2")
    left = x + pad + tl.DATE_TILE + T.px("space.3")
    mobile = s9.is_mobile(bp)
    tw, th = tl.trailing_size(entry)
    side = tw + T.px("space.3") if tw and not mobile else 0
    text_w = x + width - pad - side - left

    cy = y + pad_y
    cy += tl.draw_title(pen, left, cy, text_w, entry)
    cy += s105.draw_time_place(pen, left, cy, text_w, entry["time"], entry["place"])
    if entry.get("note"):
        cy += pen.text(left, cy, entry.get("note"), NOTE_STYLE, "text.secondary", width=text_w)[1]
    cy += pen.text(left, cy, entry["team"], "caption", "text.secondary", width=text_w)[1]
    if mobile and tw:
        tl.draw_trailing(pen, left, cy + gap, entry)
        cy += gap + th
    height = max(cy, y + pad_y + tl.DATE_TILE) + pad_y - y
    if separator:
        pen.line(x, y, x + width, y, T.color("border.default"))
    s105.draw_date_tile(pen, x + pad, y + pad_y, entry["when"])
    if tw and not mobile:
        tl.draw_trailing(pen, x + width - pad - tw, y + (height - th) / 2, entry)
    return height


def draw_group(pen, x, y, width, heading, entries, bp):
    head_h = tl.draw_group_head(pen, x, y, width, heading)
    top = y + head_h + T.px("space.2")
    heights = [draw_row(Pen(), x, 0, width, e, bp) for e in entries]
    pen.rect(x, top, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    for n, (e, h) in enumerate(zip(entries, heights)):
        draw_row(pen, x, top, width, e, bp, separator=n > 0)
        top += h
    return head_h + T.px("space.2") + sum(heights)


def notice(width, text=UNKNOWN_NOTICE):
    return lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_INFO, text, False)[1]


def list_page(data, unknown=False):
    def factory(width, bp):
        parts = [tl.head(width, bp)]
        if unknown:
            parts.append(notice(width))
        parts.append(tl.section_head(width))
        return parts + [lambda pen, x, y, h=h, e=e: draw_group(pen, x, y, width, h, e, bp) for h, e in data]
    return factory


# --- Termin-Detail ------------------------------------------------------------

def draw_facts_card(pen, x, y, width, entry):
    """Karte „Wann und wo“ wie im Detail (d.draw_facts_card, ohne Beschreibung); die Zusatzzeile steht unter der Zeit."""
    pad, gap = T.px("space.5"), T.px("space.3")
    text_x, text_w = x + pad + ICON_MD + gap, width - 2 * pad - ICON_MD - gap
    line = T.type_style(d.FACT_STYLE)["line"]

    def body(pen_, top):
        cy = top
        for n, (icon, value) in enumerate(d.facts(entry)):
            if n:
                cy += gap
            pen_.icon(icon, x + pad, cy + (line - ICON_MD) / 2, ICON_MD, "text.brand")
            cy += pen_.text(text_x, cy, value, d.FACT_STYLE, "text.primary", width=text_w)[1]
            if icon == "clock" and entry.get("note"):
                cy += pen_.text(text_x, cy, entry.get("note"), "body-s-regular", "text.secondary", width=text_w)[1]
        return cy - top

    h = 2 * pad + body(Pen(), 0)
    pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"), radius=T.px("radius.2xl"))
    body(pen, y + pad)
    return h


def detail_page(entry, unknown=False):
    def factory(width, bp):
        parts = [d.head_part(width, bp, entry)]
        if unknown:
            parts.append(notice(width))
        card_w = d.main_width(width, bp)
        return parts + [lambda pen, x, y: draw_facts_card(pen, x, y, card_w, entry)]
    return factory


# --- Zustände (Zeilen im Rahmen) -----------------------------------------------

ZONE_KEYS = ("Textschlüssel (ADR-010): appointment-time-in-zone „{ $time } ({ $zone })“, etwa „19:00 – 21:00 Uhr"
             " (Europe/Berlin)“; die Zeit formatiert Intl.DateTimeFormat in der Zone des Termins und der Sprache der"
             " Oberfläche, die Zone steht als IANA-Kennung (wie im Hinweis aus S14), nicht als Kürzel wie „MEZ“.")

LIST_NOTES = {
    SAME: [
        "Zone des Geräts gleich der des Termins (beide Europe/Berlin): keine Zusatzangabe, die Zeile ist die aus"
        " S239. Die Zone wird nirgends genannt (PO 2026-12-17: Zone nicht anzeigen, wenn nichts abweicht).",
        "Maßgebend ist die Zone des Browsers (Intl.DateTimeFormat().resolvedOptions().timeZone), keine Einstellung"
        " im Profil. Gleich heißt: gleiche Kennung oder gleicher Versatz zur Zeit des Termins; zwei Zonen mit"
        " gleichem Versatz an diesem Tag (etwa Europe/Berlin und Europe/Paris) zeigen ebenfalls nichts.",
    ],
    DIFFERENT: [
        "Zone weicht ab (Beispiel: Gerät in " + DEVICE_ZONE + ", Termin in " + TERMIN_ZONE + "): Die Zeile zeigt die"
        " Zeit der Person („16:00 – 18:00 Uhr“, Datumskachel und Gruppe nach ihrem Tag). Darunter steht die Zeit in"
        " der Zone des Termins als Zusatzzeile appointment-time-in-zone „17:00 – 19:00 Uhr (Europe/Berlin)“"
        " ({typography.style.caption}, {text.secondary}), zwischen Zeit/Ort und Team. Ohne Symbol: Die Klammer mit"
        " der Zone sagt, was gemeint ist.",
        ZONE_KEYS,
        "Vorschlag zur Bestätigung durch den PO: Zeit der Person vorn, Zone des Termins als Zusatz. Gewählt, weil die"
        " Person nach „wann bin ich dran“ fragt und die Zone des Termins nur zur Einordnung braucht. Verworfen:"
        " beide Zeiten in einer Zeile („19:00 – 21:00 Uhr · 18:00 – 20:00 Uhr deiner Zeit“): zu lang für 320 px und"
        " mit zwei gleich gewichteten Zeiten. Verworfen: nur der Zonenname als Hinweis ohne zweite Zeit: Die"
        " Person müsste selbst rechnen.",
        "Art „Nur Zeitpunkt“: dasselbe mit einem Zeitpunkt (Anmeldeschluss „22:59 Uhr“, Zusatz „23:59 Uhr (Europe/Berlin)“)."
        " Für Hilfstechnik liest die Zeile Zeit und Zusatz als Text vor; die Zone ist kein aria-hidden.",
        "„Als Nächstes“ (S105) bekommt dieselbe Zusatzzeile unter Zeit und Ort, gleicher Stil; die Umsetzung legt"
        " sie in der Karte an, hier nicht noch einmal gezeichnet.",
    ],
    SHIFT: [
        "Tagwechsel: Die Zeit der Person liegt an einem anderen Tag als die im Termin. Nachtwanderung (Termin"
        " Di 15.12. 00:30 – 02:00 Uhr in Berlin) steht für die Person am Montag, 14.12. (Kachel „Mo 14“, Zeit"
        " „23:30 Uhr – Di, 15.12., 01:00 Uhr“ nach der Regel für Termine über Mitternacht aus S239).",
        "Gruppierung und Kachel folgen immer der Zone der Person: Die Sternwanderung (Termin Mo 21.12. in Berlin,"
        " also „Nächste Woche“) liegt für die Person am Sonntag, 20.12., und steht in „Diese Woche“ (Woche"
        " Montag bis Sonntag in der Zone der Person). Sortiert wird nach dem Zeitpunkt, nicht nach der Anzeige.",
        "Zusatzzeile bei Tagwechsel: Sie nennt das Datum der Zone des Termins („Di, 15.12., 00:30 – 02:00 Uhr"
        " (Europe/Berlin)“), damit der Tag erkennbar bleibt, an dem der Termin dort stattfindet. Ohne Tagwechsel"
        " entfällt das Datum in der Zusatzzeile (Zeile 2).",
    ],
    UNKNOWN: [
        "Zone des Geräts unbekannt (der Browser liefert keine oder keine gültige Kennung): Rückfall auf die Zone"
        " des Termins. Die Seite zeigt einmal oben den Alert Info (S105, ohne Schließen, role=status)"
        " timezone-unknown-notice „Die Zeitzone deines Geräts ist nicht bekannt. Alle Zeiten stehen in der Zeitzone"
        " der Termine.“ unter dem Seitenkopf.",
        "Jede Zeit trägt in diesem Zustand die Zone des Termins: appointment-time-in-zone „17:00 – 19:00 Uhr"
        " (Europe/Berlin)“ statt der Zeit der Person; keine Zusatzzeile. Datumskachel und Gruppen stehen in der"
        " Zone des Termins. Der Alert allein reicht nicht, weil die Zeile ohne Zone wie die Zeit der Person"
        " aussähe (zum Beispiel beim Teilen eines Screenshots).",
        "Nicht dasselbe: „UTC“ vom Browser (etwa bei Schutz vor Fingerabdrücken) ist eine gültige Zone und wird"
        " als Zone der Person behandelt, nicht als unbekannt.",
    ],
}

DETAIL_NOTES = {
    SAME: [
        "Zone gleich: Karte „Wann und wo“ aus S239-termin-detail ohne Zusatzangabe; die Zone steht nicht da"
        " (Entscheidung PO 2026-12-17 aus Task 270 bleibt).",
    ],
    DIFFERENT: [
        "Zone weicht ab: Datum und Zeit in der Zone der Person („18:00 – 20:00 Uhr“, {typography.style.body-m-semibold},"
        " {text.primary}); unter der Zeit, eingerückt wie der Wert, die Zusatzzeile appointment-time-in-zone"
        " „19:00 – 21:00 Uhr (Europe/Berlin)“ ({typography.style.body-s-regular}, {text.secondary}). Sie gehört zur"
        " Zeitzeile der Beschreibungsliste (dd), kein eigener Eintrag. Aufbau und Wortlaut wie in der Terminliste.",
        ZONE_KEYS,
    ],
    SHIFT: [
        "Tagwechsel: Die Karte zeigt Datum und Zeit der Person als Bereich über zwei Tage („Montag, 14. – Dienstag,"
        " 15. Dezember“, „Mo 23:30 – Di 01:00 Uhr“, Form wie bei mehrtägigen Terminen). Die Zusatzzeile nennt"
        " Datum und Zeit der Zone des Termins („Dienstag, 15. Dezember, 00:30 – 02:00 Uhr (Europe/Berlin)“); bei"
        " gleichem Tag entfällt das Datum (Zeile davor). Die Kachel im Kopf zeigt den ersten Tag der Person.",
    ],
    UNKNOWN: [
        "Zone des Geräts unbekannt: Alert Info timezone-unknown-notice wie in der Liste, zwischen Kopf und Karte"
        " (Abstand {space.6}). Datum und Zeit stehen in der Zone des Termins, die Zeit mit Zone"
        " („19:00 – 21:00 Uhr (Europe/Berlin)“), keine Zusatzzeile.",
    ],
}

DIALOG_NOTES = {
    SAME: [
        "Eingabe bleibt in der Zone des Termins (Story 14): Datum und Uhrzeit sind Zeiten in Europe/Berlin, der"
        " Hinweis appointment.timezone.hint „Alle Zeiten gelten in Europe/Berlin.“ bleibt unter den Zeiten stehen."
        " Ist die Zone des Geräts dieselbe, kommt nichts dazu.",
        "Der Dialog ist der aus S14 mit ausgefüllten Feldern; neu ist nur die Zeile unter dem Hinweis (nächste"
        " Zeilen).",
    ],
    DIFFERENT: [
        "Zone weicht ab: Unter dem Hinweis steht die Umrechnung vorab als Zeile appointment-zone-preview „Bei dir:"
        " Mo, 14.12., 18:00 – 20:00 Uhr (Europe/London)“ ({typography.style.body-s-semibold}, {text.primary}, Abstand"
        " {space.1} zum Hinweis). Sie zeigt Datum, Zeit und Zone des Geräts, also was die Liste später anzeigt.",
        "Die Zeile ist eine Statusmeldung (role=status, aria-live=polite) und aktualisiert sich beim Ändern von"
        " Datum, Uhrzeit oder Ende; sie nennt Beginn und Ende, bei „Nur Zeitpunkt“ nur den Zeitpunkt („Bei dir:"
        " Mo, 14.12., 22:59 Uhr (Europe/London)“). Sie ist keine Eingabe und kein Feld; die Zone ist nicht wählbar"
        " (Auswahl der Zone des Termins ist nicht Teil dieser Story). Fehlt eine gültige Eingabe, entfällt die Zeile.",
    ],
    SHIFT: [
        "Tagwechsel: Wer 00:30 – 02:00 Uhr am 15.12. in Berlin einträgt, sieht vorab „Bei dir: Mo, 14.12.,"
        " 23:30 Uhr – Di, 15.12., 01:00 Uhr (Europe/London)“. Die Zeile nennt immer das Datum der Person, damit der"
        " Tag erkennbar ist; die Eingabefelder bleiben unverändert bei 15.12.",
    ],
    UNKNOWN: [
        "Zone des Geräts unbekannt: keine Umrechnung möglich, die Zeile appointment-zone-preview entfällt."
        " Der Hinweis „Alle Zeiten gelten in Europe/Berlin.“ nennt die Zone bereits und genügt; kein Alert, die"
        " Eingabe ist davon nicht berührt (anders als Liste und Detail, die Zeiten anzeigen).",
    ],
}

LABELS = {SAME: "Zone gleich (keine Zusatzangabe)", DIFFERENT: "Zone weicht ab", SHIFT: "Tagwechsel",
          UNKNOWN: "Zone des Geräts unbekannt"}


def screens():
    result = []
    lists = {SAME: list_page(LIST_SAME), DIFFERENT: list_page(LIST_DIFFERENT), SHIFT: list_page(LIST_SHIFT),
             UNKNOWN: list_page(LIST_UNKNOWN, unknown=True)}
    details = {SAME: detail_page(DETAIL_SAME), DIFFERENT: detail_page(DETAIL_DIFFERENT),
               SHIFT: detail_page(DETAIL_SHIFT), UNKNOWN: detail_page(DETAIL_UNKNOWN, unknown=True)}
    forms = {SAME: FORM_SAME, DIFFERENT: FORM_DIFFERENT, SHIFT: FORM_SHIFT, UNKNOWN: FORM_UNKNOWN}
    for state in (SAME, DIFFERENT, SHIFT, UNKNOWN):
        result.append(dict(caption="Terminliste (Ausschnitt) · " + LABELS[state], draw=tl.centered_screen(lists[state]),
                           page=True, notes=LIST_NOTES[state]))
    for state in (SAME, DIFFERENT, SHIFT, UNKNOWN):
        result.append(dict(caption="Termin-Detail (Ausschnitt) · " + LABELS[state],
                           draw=d.detail_screen(details[state]), page=True, column=d.COLUMN,
                           notes=DETAIL_NOTES[state]))
    for state in (SAME, DIFFERENT, SHIFT, UNKNOWN):
        result.append(dict(caption="Dialog Termin anlegen · " + LABELS[state],
                           draw=s14.dialog_screen(s14.form_body(forms[state]), s14.actions()),
                           notes=[s14.DIALOG_NOTE] + DIALOG_NOTES[state]))
    return result


NOT_APPLICABLE = [
    "Normal: gezeichnet in je vier Zuständen der Zone (Zeilen 1 bis 12): gleich, weicht ab, Tagwechsel, Gerät"
    " unbekannt.",
    "Laden, Fehler, Leer: nicht zutreffend. Die Zone ändert nichts an diesen Zuständen; sie stehen in"
    " S239-terminliste, S239-termin-detail und S14-termin-anlegen. Zonenangaben erscheinen nur dort, wo eine Zeit"
    " angezeigt wird, also nicht im Skelett und nicht im Fehlerblock.",
    "Ohne Berechtigung: nicht zutreffend, ebenso. „Termin nicht gefunden“ zeigt keine Zeit.",
    "Zone des Termins unbekannt oder ungültig: nicht zutreffend. Der Server lässt nur Kennungen der eingebetteten"
    " Zonendatenbank zu (Operation appointment.create), die Anzeige bekommt immer eine gültige Zone.",
    "Zeitzone im Profil und Zone des Teams: nicht Teil dieser Story (Story 30 und 283); Zone der Person ist die des"
    " Browsers, es gibt keine Einstellung.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Gezeichnet im Story-Wireframe: Zusatzzeile (Text in {typography.style.caption}"
    " bzw. {typography.style.body-s-regular}, {text.secondary}) und Umrechnungszeile im Dialog (Text"
    " {typography.style.body-s-semibold}); beide sind Text ohne eigenes Verhalten. Genutzt aus S105: Alert Info,"
    " Datumskachel, App-Rahmen, Dialog, Felder. Fehlende Tokens und Symbole: keine; kein neues Symbol (die"
    " Zone steht in Klammern statt mit Symbol).",
])

CANVAS_NOTES = [
    "Story 16 „Zeitzone je Team und Termin“ (Ticket 16), Teil Anzeige in der Zeitzone der Person (Task 284). Zu"
    " sehen sind Terminliste, Termin-Detail und der Dialog „Termin anlegen“ (S14) jeweils mit gleicher Zeit in vier"
    " Zuständen: Zone des Geräts gleich der des Termins, Zone weicht ab, Termin über Mitternacht in der anderen"
    " Zone (Tagwechsel), Zone des Geräts unbekannt. Alle Seiten sind Ausschnitte der Wireframes S239 und S14.",
    "Entscheidung des Product Owners (2026-12-17): Zone der Person ist die Zone des Browsers (Gerät), keine Einstellung im"
    " Profil, keine Team-Zeitzone in dieser Story. Beispiel in allen Zeilen: Gerät in " + DEVICE_ZONE + ", Termin in "
    + TERMIN_ZONE + " (Differenz eine Stunde im Dezember). Beispieldaten sind erfunden; „heute“ ist Montag, der 14."
    " Dezember 2026.",
    "Vorschlag zur Bestätigung durch den PO: Die Anzeige zeigt die Zeit der Person und dahinter, nur bei"
    " Abweichung, die Zeit in der Zone des Termins als „19:00 – 21:00 Uhr (Europe/Berlin)“. Nur bei Tagwechsel"
    " kommt das Datum dazu. Bei unbekannter Zone des Geräts steht überall die Zone des Termins in Klammern und ein"
    " Hinweis ganz oben. Im Dialog bleibt die Eingabe in der Zone des Termins; eine Zeile „Bei dir: …“ zeigt die"
    " Umrechnung vorab.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}.",
    REUSE,
]


def main():
    tl.write_wireframe("S16-zeitzone-anzeige", "S16 Zeiten in der Zeitzone der Person: Wireframe zu Ticket 16 (Task 284)",
                       CANVAS_NOTES, screens(), NOT_APPLICABLE)


if __name__ == "__main__":
    main()

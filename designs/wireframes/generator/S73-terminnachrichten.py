"""Wireframe zu Story 73 „Nachrichten schreiben und lesen“ (Task 425), gemeinsam für die Stories 74, 419 und 420.

Dieses Skript ist die Quelle von S73-terminnachrichten.excalidraw und S73-terminnachrichten.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Der Bereich „Nachrichten“ ersetzt den gestrichelten Platz aus S239-termin-detail.py (Task 270). Seite, Kopf,
Angabenkarte und die übrigen Plätze kommen von dort, Dialograhmen, Alert-Block und Absatz aus
S15-termin-aendern-absagen.py, Fehlerblock und Rahmenlayout aus S239-terminliste.py. Nachrichtenblase und
Textbereich mit Zähler sind neue Komponenten in S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S73-terminnachrichten.py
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
Pen = s105.Pen
CONTROL = s105.CONTROL
ICON_SM = s105.ICON_SM
ICON_MD = s105.ICON_MD
ICON_LG = s105.ICON_LG

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

TITLE = "Nachrichten"
TITLE_STYLE = "heading-h3"
MESSAGE_LIMIT = 2000
REASON_LIMIT = 500
PAGE_SIZE = 50
LOADING = "Lädt …"
EMPTY_TEXT = "Noch keine Nachrichten"
LOCKED_TEXT = "Zu diesem Termin kann nichts mehr geschrieben werden"
LOAD_ERROR_TEXT = "Die Nachrichten konnten nicht geladen werden."
OLDER_ERROR_TEXT = "Ältere Nachrichten konnten nicht geladen werden."
SEND_ERROR_TEXT = "Die Nachricht konnte nicht gesendet werden. Dein Text bleibt erhalten."
DELETE_ERROR_TEXT = "Die Nachricht konnte nicht gelöscht werden. Bitte erneut versuchen."
REPORT_ERROR_TEXT = "Die Nachricht konnte nicht gemeldet werden. Dein Text bleibt erhalten."
GONE_TEXT = "Diese Nachricht ist nicht mehr verfügbar."
NOTICE_DELETED = "Nachricht gelöscht"
NOTICE_REPORTED = "Danke, die Nachricht wurde gemeldet."
SKELETON_SHARES = (0.55, 0.4, 0.5)

BTN_OLDER = dict(SECONDARY, key="messages-older", sample="Ältere laden")
BTN_SEND = dict(PRIMARY, key="message-send", sample="Senden")
BTN_RETRY = dict(tl.BTN_RETRY, key="messages-retry")
BTN_CANCEL = SECONDARY
BTN_CLOSE = s15.BTN_CLOSE
BTN_DELETE_SUBMIT = dict(DANGER, key="message-delete-submit", sample="Löschen")
BTN_REPORT_SUBMIT = dict(PRIMARY, key="message-report-submit", sample="Melden")

# Nachrichten, älteste zuerst; „heute“ ist Montag, der 14. Dezember 2026.
M_OTHER = dict(kind="other", name="Emma Brandt", time="Fr 11. Dez, 18:12",
               text="Ich bringe Kuchen mit.\nKann jemand die Getränke übernehmen?")
M_MOVED = dict(kind="system", icon="clock", time="Fr 11. Dez, 18:42",
               text="Termin verschoben: Mo, 14. Dez, 19:00 → Di, 15. Dez, 19:30 Uhr (Europe/Berlin)")
M_OWN = dict(kind="own", time="Fr 11. Dez, 19:03", text="Getränke übernehme ich.")
M_DELETED = dict(kind="deleted")
M_UNKNOWN = dict(kind="other", name=None, time="Sa 12. Dez, 10:02", text="Bin etwas später da.")
M_PLACE = dict(kind="system", icon="map-pin", time="Sa 12. Dez, 11:44",
               text="Ort geändert: Gemeindehaus St. Markus → Pfarrsaal")
M_LAST = dict(kind="other", name="Jonas Keller", time="08:40", text="Kann mich jemand mitnehmen?")
M_CANCELLED = dict(kind="system", icon="ban", time="Sa 12. Dez, 08:05", text="Termin entfällt")
M_REINSTATED = dict(kind="system", icon="refresh-cw", time="Sa 12. Dez, 10:20", text="Termin findet wieder statt")
MIXED = [M_OTHER, M_MOVED, M_OWN, M_DELETED, M_UNKNOWN, M_PLACE, M_LAST]
SYSTEM_ALL = [M_MOVED, M_PLACE, M_CANCELLED, M_REINSTATED]

MENU_DELETE = dict(icon="trash-2", label="Löschen", key="message-menu-delete")
MENU_REPORT = dict(icon="triangle-alert", label="Melden", key="message-menu-report")
MENU_WIDTH = 200  # Maß ohne Token, wie das Menü „Weitere Aktionen“ in S15 eine eigene Breite
CARD_PAD = T.px("space.4")


# --- Bausteine ------------------------------------------------------------------

def draw_menu(pen, anchor, item, disabled=False):
    """Menü mit einem Eintrag am Button einer Nachricht; Fokus beim Öffnen auf dem Eintrag.

    anchor: (Button-x, Unterkante, eigene Nachricht). Bei eigenen Nachrichten steht der Button links der Blase und das
    Menü wächst nach rechts, sonst nach links.
    """
    mx, my, own = anchor
    pad = T.px("space.2")
    x = mx if own else mx + CONTROL - MENU_WIDTH
    pen.rect(x, my, MENU_WIDTH, 2 * pad + CONTROL, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    if disabled:
        pen.rect(x + pad, my + pad, MENU_WIDTH - 2 * pad, CONTROL, fill=T.color("bg.muted"),
                 stroke=T.color("border.default"), radius=T.px("radius.lg"))
    else:
        pen.rect(x + pad, my + pad, MENU_WIDTH - 2 * pad, CONTROL, stroke=T.color("focus.ring"),
                 radius=T.px("radius.lg"), stroke_width=s105.FOCUS_RING_WIDTH)
    color = "text.muted" if disabled else "text.primary"
    pen.icon(item["icon"], x + pad + T.px("space.2"), my + pad + (CONTROL - ICON_LG) / 2, ICON_LG,
             "text.muted" if disabled else "text.brand")
    line = T.type_style("nav")["line"]
    pen.text(x + pad + T.px("space.2") + ICON_LG + T.px("space.3"), my + pad + (CONTROL - line) / 2, item["label"],
             "nav", color)


def draw_messages(pen, x, y, width, messages, menu_on=None, menu_disabled=False):
    """Nachrichten untereinander (Abstand space.3); menu_on: (Index, Eintrag) öffnet das Menü an dieser Nachricht.

    Das Menü wird nach allen Zeilen gezeichnet, damit spätere Blasen es nicht überdecken.
    """
    top, overlays = y, []
    for n, msg in enumerate(messages):
        if n:
            y += T.px("space.3")
        h, anchor = s105.draw_chat_message(pen, x, y, width, msg)
        if menu_on and menu_on[0] == n and anchor:
            overlays.append((anchor, menu_on[1]))
        y += h
    for anchor, item in overlays:
        draw_menu(pen, anchor, item, menu_disabled)
    return y - top


def messages_block(messages, **kw):
    return lambda pen, x, y, w: draw_messages(pen, x, y, w, messages, **kw)


def older_block(state="normal"):
    """Button „Ältere laden“ mittig über der Liste (Seiten zu 50)."""
    def draw(pen, x, y, w):
        bw, bh = s9.button(Pen(), BTN_OLDER, state, 0, 0)
        s9.button(pen, BTN_OLDER, state, x + (w - bw) / 2, y)
        return bh
    return draw


def alert_block(variant, text, closable=False):
    return lambda pen, x, y, w: s9.draw_alert(pen, x, y, w, variant, text, closable)[1]


def empty_block(pen, x, y, w):
    h = pen.text(x, y, EMPTY_TEXT, "body-m-semibold", "text.primary", width=w)[1]
    return h + pen.text(x, y + h, "Schreibe die erste Nachricht an dein Team.", "body-s-regular", "text.secondary",
                        width=w)[1]


def skeleton_block(pen, x, y, w):
    """Drei Blasen als Flächen in {bg.muted}, abwechselnd links und rechts, darunter „Lädt …“."""
    muted = T.color("bg.muted")
    cy = y
    bubble_h = 2 * T.px("space.3") + 2 * T.type_style("body-m-regular")["line"]
    for n, share in enumerate(SKELETON_SHARES):
        bw = s105.bubble_width(w) * share + T.px("space.10")
        bx = x if n % 2 == 0 else x + w - bw
        pen.rect(bx, cy, bw, bubble_h, fill=muted, stroke=muted, radius=T.px("radius.xl"))
        cy += bubble_h + T.px("space.3")
    return cy - y + pen.text(x, cy, LOADING, "body-s-regular", "text.muted")[1]


def error_block(text, button=BTN_RETRY):
    return lambda pen, x, y, w: tl.error_block(w, text, button)(pen, x, y)


def input_block(spec, send_state="normal", alert=None):
    """Eingabe: Textbereich mit Zähler, darunter rechtsbündig „Senden“; optional Alert Fehler darüber."""
    def draw(pen, x, y, w):
        top = y
        if alert:
            y += s9.draw_alert(pen, x, y, w, ALERT_ERROR, alert, False)[1] + T.px("space.3")
        _, h = s105.draw_counter_field("Nachricht", "Nachricht schreiben …", MESSAGE_LIMIT, spec, w)(pen, x, y)
        y += h + T.px("space.3")
        bw, bh = s9.button(Pen(), BTN_SEND, send_state, 0, 0)
        s9.button(pen, BTN_SEND, send_state, x + w - bw, y)
        return y + bh - top
    return draw


def locked_block(pen, x, y, w):
    """Hinweis statt Eingabefeld: Fläche {bg.muted}, Symbol info, Text {text.secondary}."""
    pad = T.px("space.4")
    _, th = Pen().text(0, 0, LOCKED_TEXT, "body-m-regular", "text.secondary", width=w - 2 * pad - ICON_MD -
                       T.px("space.3"))
    h = th + 2 * pad
    pen.rect(x, y, w, h, fill=T.color("bg.muted"), stroke=T.color("border.default"), radius=T.px("radius.lg"))
    pen.icon("info", x + pad, y + pad + (T.type_style("body-m-regular")["line"] - ICON_MD) / 2, ICON_MD,
             "text.secondary")
    pen.text(x + pad + ICON_MD + T.px("space.3"), y + pad, LOCKED_TEXT, "body-m-regular", "text.secondary",
             width=w - 2 * pad - ICON_MD - T.px("space.3"))
    return h


def stack(blocks, gap="space.4"):
    def draw(pen, x, y, w):
        top = y
        for n, block in enumerate(blocks):
            if n:
                y += T.px(gap)
            y += block(pen, x, y, w)
        return y - top
    return draw


def card(blocks):
    """Karte „Nachrichten“ (card-soft wie in S19): Titel h3, darunter die Blöcke; Innenabstand space.4."""
    body = stack(blocks, "space.3")

    def draw(pen, x, y, width):
        inner = width - 2 * CARD_PAD

        def content(pen_, left, top):
            cy = top + pen_.text(left, top, TITLE, TITLE_STYLE, "text.primary", width=inner)[1] + T.px("space.3")
            return cy + body(pen_, left, cy, inner) - top

        h = 2 * CARD_PAD + content(Pen(), 0, 0)
        pen.rect(x, y, width, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.2xl"))
        content(pen, x + CARD_PAD, y + CARD_PAD)
        return h
    return draw


# --- Seiten ---------------------------------------------------------------------

def full_page(blocks, item=sd.DETAIL_MEETING):
    """Termin-Detail wie S19: Nachrichten unter der Antwortübersicht, auf Desktop als eigene Zone unter beiden Spalten."""
    messages = card(blocks)

    def factory(width, bp):
        def facts_block(pen, x, y, w):
            return sd.draw_facts_card(pen, x, y, w, item)

        def body(pen, x, y):
            slots = [sd.feedback_slot(sd.SLOT_ANSWER), sd.feedback_slot(sd.SLOT_OVERVIEW)]
            if not sd.is_desktop(bp):
                return sd.draw_column(pen, x, y, width, [facts_block] + slots + [messages])
            gap = T.px("space.4")
            main_w = sd.main_width(width, bp)
            top = max(sd.draw_column(pen, x, y, main_w, [facts_block, slots[0]]),
                      sd.draw_column(pen, x + main_w + gap, y, width - gap - main_w, [slots[1]]))
            return top + gap + messages(pen, x, y + top + gap, width)

        parts = [sd.head_part(width, bp, item)]
        if item["cancelled"]:
            parts.append(lambda pen, x, y: s9.draw_alert(pen, x, y, width, ALERT_WARNING,
                                                         "Dieser Termin entfällt.", False)[1])
        return parts + [body]
    return factory


def excerpt(blocks):
    """Ausschnitt: Rücklink und die Karte „Nachrichten“; Kopf und Angaben stehen wie in der Seite oben."""
    messages = card(blocks)

    def factory(width, bp):
        return [sd.top_row(width, bp, actions=False), lambda pen, x, y: messages(pen, x, y, width)]
    return factory


def screen(factory):
    return sd.detail_screen(factory)


EMPTY_INPUT = dict(state="normal", value=None, count=0)
TYPED_INPUT = dict(state="Fokus", value="Ich bringe Kuchen mit.", count=22)
NORMAL_BLOCKS = [older_block(), messages_block(MIXED), input_block(EMPTY_INPUT)]

# --- Anmerkungen ----------------------------------------------------------------

AREA_NOTE = (
    "Bereich messages im Termin-Detail eines Treffens, er ersetzt den gestrichelten Platz „Nachrichten (Story 73)“"
    " aus S239-termin-detail (Task 270). Karte wie „Antworten“ in S19 (card-soft: {bg.surface}, Rahmen"
    " {border.default}, Ecken {radius.2xl}); Innenabstand {space.4} statt {space.5}, damit die Blasen auf 320 px"
    " Platz haben. Titel h2 messages-title „Nachrichten“ ({typography.style.heading-h3}, {text.primary}).")
ORDER_NOTE = (
    "Reihenfolge: ältere Nachrichten oben, die neueste unten, das Eingabefeld unter der Liste. Beim Öffnen lädt"
    " die Seite die neuesten 50 Nachrichten und steht am unteren Ende. Button sekundär messages-older „Ältere"
    " laden“ (S105) mittig über der ersten Nachricht lädt die nächsten 50 davor und lässt den Lesepunkt stehen."
    " Hat der Termin höchstens 50 Nachrichten, fehlt der Button.")
NO_LIVE_NOTE = (
    "Festlegung des PO (2026-12-23): keine Ungelesen-Anzeige und kein automatisches Nachladen. Die Liste lädt beim"
    " Öffnen des Termins und nach dem Senden einer eigenen Nachricht; wer neue Nachrichten sehen will, öffnet den"
    " Termin neu. Es gibt weder Zähler am Termin noch Hinweis „Neue Nachrichten“.")
PLACEMENT_NOTE = (
    "Platz (Vorschlag, PO prüft im PR): Mobil und Tablet unter der Antwortübersicht, Desktop als eigene Zone über"
    " die volle Breite unter beiden Spalten. Begründung: Der Verlauf wächst nach unten und trägt ein Eingabefeld;"
    " in der rechten Spalte würde er die Antwortübersicht (S19) nach oben schieben oder umgekehrt, und in der"
    " linken verschwände „Deine Antwort“ aus dem Blick. Unter beiden Spalten bleiben Angaben, Antwort und"
    " Übersicht ohne Scrollen erreichbar, und der Verlauf ist am Seitenende, wo man ihn erwartet. Die Blasen sind"
    " höchstens {size.text-max} breit, damit Zeilen auf Desktop lesbar bleiben.")
TIME_NOTE = (
    "Zeit je Nachricht in der Zeitzone der Person ohne Zonenname (wie S16, K-007): heute nur die Uhrzeit"
    " („08:40“), früher Wochentag, Datum und Uhrzeit („Fr 11. Dez, 18:12“). Systemnachrichten zu Terminzeiten"
    " nennen die Zone des Termins im Text.")

REUSE_NOTE = "Komponenten: Nachrichtenblase und Textbereich mit Zähler (S105), Button, Alert, App-Rahmen."

SCREENS_AREA = [
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (gemischt: Nutzer-, System- und gelöschte Nachricht)",
         draw=screen(full_page(NORMAL_BLOCKS)), page=True, column=sd.COLUMN, notes=[
        AREA_NOTE, PLACEMENT_NOTE, ORDER_NOTE, NO_LIVE_NOTE, TIME_NOTE,
        "Nutzernachricht und ihre Teile sind die Komponente Nachrichtenblase (S105): Name (Rückfall message.unknown"
        " „Unbekannt“, wenn die Person keinen Anzeigenamen hat), Zeit, Text mit Zeilenumbrüchen (kein Markdown, keine"
        " Links). Eigene Nachrichten stehen rechts in {bg.brand-subtle} mit dem Namen „Du“, fremde links in"
        " {bg.surface}: Ausrichtung und Beschriftung, nicht nur Farbe (K-012 Regel 2).",
        "Wer sieht und schreibt: Mitglieder des Teams (auch über Unter-Teams, M-002), ohne Rollen. Der Bereich"
        " erscheint nur bei Treffen („Mit Ende“); bei „Nur Zeitpunkt“ entfällt er wie die übrigen Plätze.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (Menü an eigener Nachricht: Löschen)",
         draw=screen(excerpt([older_block(), messages_block(MIXED, menu_on=(2, MENU_DELETE)),
                              input_block(EMPTY_INPUT)])), page=True, column=sd.COLUMN, notes=[
        "Ausschnitt des Bereichs (Kopf und Angaben wie in Zeile 1). Der Icon-Button message.more „Weitere Aktionen“"
        " mit ellipsis (aria-label, aria-haspopup=menu) öffnet ein Menü am Button: Rahmen {border.default}, Fläche"
        " {bg.surface}, Ecken {radius.xl}, Eintrag {size.control} hoch ({typography.style.nav}), Fokus beim Öffnen"
        " auf dem Eintrag ({focus.ring}). Breite 200 px (Maß ohne Token). Bei eigenen Nachrichten steht der Button"
        " links der Blase und das Menü wächst nach rechts.",
        "Eigene Nachricht: ein Eintrag message-menu-delete „Löschen“ mit trash-2 ({text.brand}). Er öffnet den Dialog"
        " „Nachricht löschen“ (Zeile 22); das Löschen geschieht erst dort. „Melden“ gibt es bei eigenen Nachrichten"
        " nicht (PO 2026-12-23). Bearbeiten gibt es nicht.",
        "Menü schließt mit Escape (Fokus zurück auf den Button) und bei Klick daneben. Eigene und fremde Nachrichten"
        " verändern sich nach dem Absenden nie.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (Menü an fremder Nachricht: Melden)",
         draw=screen(excerpt([older_block(), messages_block(MIXED, menu_on=(0, MENU_REPORT)),
                              input_block(EMPTY_INPUT)])), page=True, column=sd.COLUMN, notes=[
        "Fremde Nachricht: ein Eintrag message-menu-report „Melden“ mit triangle-alert ({text.brand}); im Symbolsatz"
        " fehlt flag, daher ersatzweise triangle-alert (nichts erfunden). Er öffnet den Dialog „Nachricht melden“"
        " (Zeile 25). „Löschen“ gibt es bei fremden Nachrichten nicht (nur eigene, PO 2026-12-23). Der Button steht"
        " rechts der Blase, das Menü wächst nach links, damit es im Rahmen bleibt.",
        "Gemeldet werden nur fremde Nutzernachrichten, nicht Systemnachrichten und nicht den Platzhalter „Nachricht"
        " gelöscht“; sie haben keinen Button.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (Systemnachrichten, vier Varianten)",
         draw=screen(excerpt([messages_block(SYSTEM_ALL + [M_LAST]), input_block(EMPTY_INPUT)])), page=True,
         column=sd.COLUMN, notes=[
        "Systemnachrichten (Story 74) sind deutlich anders als Nutzernachrichten (S105, Nachrichtenblase, Art"
        " System): zentrierte, dezente Zeile ohne Blase, mit Symbol ({size.icon-sm}, {text.muted}) und Text in"
        " {typography.style.body-s-regular}, {text.secondary}, die Zeit darunter in {typography.style.caption};"
        " ohne Name und ohne Menü. Sie stehen in der Reihenfolge der Zeit zwischen den Nutzernachrichten.",
        "Vier Varianten (Begriffe nach Story 391): messages-system-moved „Termin verschoben: alt → neu“ mit clock,"
        " Zeiten in der Zone des Termins mit Zonenname; messages-system-place „Ort geändert: alt → neu“ mit map-pin;"
        " messages-system-cancelled „Termin entfällt“ mit ban; messages-system-reinstated „Termin findet wieder"
        " statt“ mit refresh-cw. War der Ort vorher leer, steht „Ort geändert: neu“ ohne Pfeil.",
        "Sie entstehen auf dem Server bei der Änderung des Termins und lassen sich weder löschen noch melden.",
    ]),
]


SCREENS_STATES = [
    dict(caption="Termin-Detail · Nachrichten · Zustand Leer (noch keine Nachrichten)",
         draw=screen(excerpt([empty_block, input_block(EMPTY_INPUT)])), page=True, column=sd.COLUMN, notes=[
        "Leer: messages-empty „Noch keine Nachrichten“ ({typography.style.body-m-semibold}, {text.primary}) und"
        " messages-empty-hint „Schreibe die erste Nachricht an dein Team.“ ({typography.style.body-s-regular},"
        " {text.secondary}). Das Eingabefeld bleibt stehen, es ist der Weg aus dem Leerzustand. Kein Button"
        " „Ältere laden“.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Laden (Liste wird geladen)",
         draw=screen(excerpt([skeleton_block, input_block(EMPTY_INPUT)])), page=True, column=sd.COLUMN, notes=[
        "Laden als Skelett wie im Rest des Details (PO 2026-12-15): drei Blasen als Flächen in {bg.muted}, Ecken"
        " {radius.xl}, abwechselnd links und rechts, darunter list-loading „Lädt …“ ({typography.style.body-s-regular},"
        " {text.muted}, role=status). Kein Spinner. Der Titel „Nachrichten“ und das Eingabefeld stehen sofort; der"
        " Rest der Seite ist bedienbar.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Laden (Ältere laden läuft)",
         draw=screen(excerpt([older_block("laden"), messages_block(MIXED[:3]), input_block(EMPTY_INPUT)])),
         page=True, column=sd.COLUMN, notes=[
        "Der Button „Ältere laden“ zeigt button.loading „Lädt …“ (aria-busy), die vorhandenen Nachrichten bleiben"
        " stehen. Danach erscheinen die älteren 50 oberhalb, der Button nur, wenn noch mehr da sind.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Fehler (Laden fehlgeschlagen)",
         draw=screen(excerpt([error_block(LOAD_ERROR_TEXT), input_block(EMPTY_INPUT)])), page=True,
         column=sd.COLUMN, notes=[
        "Fehler nur im Bereich: Alert Fehler messages-error „Die Nachrichten konnten nicht geladen werden.“ ohne"
        " Schließen (S105, role=alert) und Button sekundär messages-retry „Erneut versuchen“ mit refresh-cw. Er lädt"
        " nur die Nachrichten neu; Angaben, Antwort und Eingabefeld bleiben. Gilt für Netz- und Serverfehler.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Fehler (Ältere laden fehlgeschlagen)",
         draw=screen(excerpt([alert_block(ALERT_ERROR, OLDER_ERROR_TEXT), older_block(),
                              messages_block(MIXED[:3]), input_block(EMPTY_INPUT)])), page=True,
         column=sd.COLUMN, notes=[
        "Alert Fehler messages-older-error „Ältere Nachrichten konnten nicht geladen werden.“ ohne Schließen über"
        " der Liste; der Button „Ältere laden“ bleibt und versucht es erneut. Die schon geladenen Nachrichten"
        " bleiben stehen.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (Eingabe mit Text, Fokus)",
         draw=screen(excerpt([messages_block(MIXED[-2:]), input_block(TYPED_INPUT)])), page=True,
         column=sd.COLUMN, notes=[
        "Eingabe: mehrzeiliges Feld (Textbereich mit Zähler, S105) message-input mit sichtbarer Beschriftung"
        " message-input-label „Nachricht“, Platzhalter „Nachricht schreiben …“, Zähler „22 / 2000“ rechts"
        " darunter. Fokusrahmen {focus.ring} 2 px im Abstand 2 px.",
        "Button primär message-send „Senden“ (Pillen-Button, S105) rechtsbündig unter dem Feld. Enter setzt einen"
        " Zeilenumbruch, gesendet wird mit dem Button (Strg+Enter als Tastenkürzel ist Sache der Umsetzung). Nach"
        " dem Senden leert sich das Feld, die Liste lädt neu und steht unten (Zeile 1).",
        "Zeichenlimit 2000 (Unicode-Zeichen); Leerraum am Anfang und Ende zählt für die Prüfung „leer“ nicht.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Fehler (Eingabe zu lang)",
         draw=screen(excerpt([messages_block(MIXED[-2:]), input_block(
             dict(state="Fehler", value="… und noch ein langer Absatz.", count=2037,
                  error="Die Nachricht darf höchstens 2000 Zeichen lang sein."))])), page=True,
         column=sd.COLUMN, notes=[
        "Über 2000 Zeichen: Zähler „2037 / 2000“ in {text.danger}, Rahmen {border.danger} 2 px, Fehlermeldung"
        " message-input-error-too-long mit circle-x. „Senden“ bleibt aktiv; ein Klick sendet nicht und setzt den Fokus"
        " auf das Feld. Der Text bleibt vollständig erhalten, nichts wird gekürzt.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Fehler (Eingabe leer)",
         draw=screen(excerpt([messages_block(MIXED[-2:]), input_block(
             dict(state="Fehler", value=None, count=0, error="Bitte eine Nachricht eingeben."))])), page=True,
         column=sd.COLUMN, notes=[
        "Leer oder nur Leerraum beim Senden: Fehlermeldung message-input-error-empty „Bitte eine Nachricht"
        " eingeben.“ (Rahmen {border.danger}, Symbol circle-x), Fokus auf dem Feld. Die Meldung erscheint erst beim"
        " Absenden, nicht schon beim Anzeigen des leeren Felds; „Senden“ ist nicht deaktiviert.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Laden (Senden läuft)",
         draw=screen(excerpt([messages_block(MIXED[-2:]), input_block(
             dict(state="deaktiviert", value="Ich bringe Kuchen mit.", count=22), send_state="laden")])),
         page=True, column=sd.COLUMN, notes=[
        "Senden läuft: Button zeigt button.loading „Lädt …“ (aria-busy), das Feld ist deaktiviert ({bg.muted},"
        " {border.default}); ein zweites Absenden ist so ausgeschlossen. Der Text bleibt im Feld stehen, bis das"
        " Senden gelingt.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Fehler (Senden fehlgeschlagen, Netzwerk)",
         draw=screen(excerpt([messages_block(MIXED[-2:]), input_block(
             TYPED_INPUT, alert=SEND_ERROR_TEXT)])), page=True, column=sd.COLUMN, notes=[
        "Alert Fehler message-send-error „Die Nachricht konnte nicht gesendet werden. Dein Text bleibt erhalten.“"
        " ohne Schließen (role=alert) über dem Feld, Abstand {space.3}. Alle Bedienelemente sind wieder aktiv; „Senden“"
        " versucht es erneut. Gilt für Netz- und Serverfehler. Ist der Termin inzwischen entfallen oder vorbei, gilt"
        " der gesperrte Zustand (nächste Zeilen).",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (gesperrt: Termin ist vorbei)",
         draw=screen(excerpt([messages_block(MIXED[-3:]), locked_block])), page=True, column=sd.COLUMN, notes=[
        "Gesperrt (PO 2026-12-23: Schreiben nur bei geplanten, noch nicht vorbeigegangenen Terminen): Statt des"
        " Eingabefelds steht messages-locked „Zu diesem Termin kann nichts mehr geschrieben werden“ ({bg.muted},"
        " {border.default}, Ecken {radius.lg}, Symbol info {text.secondary}, {typography.style.body-m-regular})."
        " Kein Button „Senden“. Lesen sowie Löschen eigener und Melden fremder Nachrichten bleiben möglich, die"
        " Menüs sind also weiter da.",
        "Vorbei heißt: das Ende des Termins ist erreicht (Treffen „Mit Ende“). Der Server prüft das beim Senden und"
        " antwortet sonst mit Fehler; die Seite wechselt dann in diesen Zustand.",
    ]),
    dict(caption="Termin-Detail · Nachrichten · Zustand Normal (gesperrt: Termin entfällt)",
         draw=screen(full_page([messages_block([M_OWN, M_CANCELLED]), locked_block], sd.DETAIL_CANCELLED)),
         page=True, column=sd.COLUMN, notes=[
        "Gesperrt, weil der Termin entfällt: derselbe Hinweis wie bei einem vorbeigegangenen Termin, über dem"
        " Bereich der Alert „Dieser Termin entfällt.“ aus S239. Die Systemnachricht „Termin entfällt“ steht im"
        " Verlauf. Findet der Termin wieder statt (Story 391), erscheint die Systemnachricht „Termin findet wieder"
        " statt“ und das Eingabefeld ist wieder da.",
    ]),
    dict(caption="Zustand Ohne Berechtigung: Termin-Detail, Termin nicht mehr verfügbar",
         draw=screen(sd.page_not_found), page=True, column=sd.COLUMN, notes=[
        "Ohne Berechtigung: Wer den Termin nicht sehen darf (Team verlassen, Termin oder Team gelöscht), sieht"
        " „Termin nicht gefunden“ aus S239, ohne Bereich Nachrichten und ohne Hinweis auf die Existenz (not_found,"
        " M-002). Nachrichten haben keine eigene Berechtigung: Wer den Termin sieht, liest und schreibt (im"
        " erlaubten Zeitraum).",
    ]),
]

SCREENS = SCREENS_AREA + SCREENS_STATES


NOT_APPLICABLE = ["Entwurf: weitere Zustände folgen."]
CANVAS_NOTES = ["Entwurf."]


def main():
    tl.write_wireframe("S73-terminnachrichten", "S73 Terminnachrichten: Wireframe zu Ticket 73 (Task 425)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

"""Wireframe zu Story 50 „Termin-Gastlink erzeugen und widerrufen“ (Task 445).

Dieses Skript ist die Quelle von S50-termin-link-teilen.excalidraw und S50-termin-link-teilen.svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Das Termin-Detail mit dem Menü „Weitere Aktionen“ kommt aus S15-termin-aendern-absagen.py (und damit aus
S239-termin-detail.py), Dialog und Bottom Sheet, Button, Alert und Abzeichen aus S105-basiskomponenten.py.

Aufruf: python3 -I designs/wireframes/generator/S50-termin-link-teilen.py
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

PRIMARY = s105.BUTTON_VARIANTS[0]
SECONDARY = s105.BUTTON_VARIANTS[1]
DANGER = s105.BUTTON_VARIANTS[2]
ALERT_INFO = s105.ALERT_VARIANTS[0]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BADGE_ACTIVE = dict(s105.BADGE_VARIANTS[2], key="invite-link-state-active", sample="Aktiv", icon="circle-check")
BADGE_EXPIRED = dict(s105.BADGE_VARIANTS[0], key="invite-link-state-expired", sample="Abgelaufen", icon="clock")
BADGE_REVOKED = dict(s105.BADGE_VARIANTS[4], key="invite-link-state-revoked", sample="Widerrufen", icon="ban")

BTN_CLOSE = dict(SECONDARY, key="dialog.close", sample="Schließen")
BTN_CREATE = dict(PRIMARY, key="invite-link-create", sample="Neuen Link erzeugen")
BTN_REVOKE = dict(SECONDARY, key="invite-link-revoke", sample="Widerrufen")
BTN_RETRY = dict(SECONDARY, key="invite-link-retry", sample="Erneut versuchen", icon="refresh-cw")
BTN_COPY = dict(PRIMARY, key="invite-link-copy", sample="Kopieren", icon="copy")
BTN_COPIED = dict(PRIMARY, key="invite-link-copied", sample="Kopiert", icon="check")
BTN_SHARE = dict(SECONDARY, key="invite-link-share", sample="Teilen", icon="share-2")
BTN_DONE = dict(SECONDARY, key="invite-link-done", sample="Fertig")
BTN_KEEP = dict(SECONDARY, key="invite-link-revoke-keep", sample="Link behalten")
BTN_REVOKE_SUBMIT = dict(DANGER, key="invite-link-revoke-submit", sample="Link widerrufen")

MENU_LINK = dict(icon="link", label="Link teilen", live=True,
                 hint="Gäste ohne Konto können den Termin sehen und antworten.")
MENU_ITEMS = [s15.MENU_ITEMS[0], MENU_LINK, dict(s15.MENU_ITEMS[1], live=True)]

TITLE = "Link teilen"
SCOPE_TEXT = ("Wer den Link hat, sieht die Terminseite und kann antworten, ohne Mitglied zu sein. Der Link gilt bis"
              " 30 Tage nach dem Ende des Termins; vorher lässt er sich widerrufen.")

# Beispieldaten: „heute“ ist Montag, der 14. Dezember 2026; das Treffen „Leiterrunde Dezember“ endet am 14. Dezember
# um 21:00 Uhr, die Links gelten also bis zum 13. Januar 2027.
LINKS = [
    dict(by="Mara Weber", created="10. Dez. 2026", note="Gültig bis 13. Jan. 2027", badge=BADGE_ACTIVE),
    dict(by="Jonas Keller", created="8. Dez. 2026", note="Gültig bis 13. Jan. 2027", badge=BADGE_ACTIVE),
    dict(by="Mara Weber", created="2. Dez. 2026", note="Widerrufen am 9. Dez. 2026", badge=BADGE_REVOKED),
]
CREATE_ERROR_TEXT = "Der Link konnte nicht erzeugt werden. Bitte erneut versuchen."
LIST_ERROR_TEXT = "Die Links konnten nicht geladen werden."
LINK_TEXT = "https://chronos.example/g#7Hk2xQpL9mWc4TvRn8Zs"
STATE_LABEL = {BADGE_ACTIVE["key"]: "aktiv", BADGE_EXPIRED["key"]: "abgelaufen", BADGE_REVOKED["key"]: "widerrufen"}


# --- Bausteine im Dialog ----------------------------------------------------

def dialog(body, buttons, busy=False, title=TITLE):
    """Mobil Bottom Sheet mit gestapelten Aktionen, ab Tablet Dialog in der Mitte (S15, S105)."""
    return s15.dialog(title, body, buttons, busy=busy, stacked=True)


def paragraph(text, style="body-m-regular", color="text.secondary"):
    return lambda pen, x, y, w: pen.text(x, y, text, style, color, width=w)[1]


def alert_block(variant, text):
    return s15.alert_block(variant, text)


def stack_body(parts):
    return s15.stack_body(parts)


def link_row(link, revoke_state="normal"):
    """Eine Zeile der Liste: Erzeuger, Erzeugt am, Gültig bis, darunter Abzeichen und (nur bei aktiv) „Widerrufen“.

    Der Link selbst steht nicht da; er ist nur beim Erzeugen sichtbar.
    """
    pad = T.px("space.4")

    def draw(pen, x, y, w):
        inner = w - 2 * pad

        def content(p, top):
            cy = top
            cy += p.text(x + pad, cy, link["by"], "body-m-semibold", "text.primary", width=inner)[1]
            cy += p.text(x + pad, cy, "Erzeugt am %s" % link["created"], "body-s-regular", "text.secondary",
                         width=inner)[1]
            cy += p.text(x + pad, cy, link["note"], "body-s-regular", "text.secondary", width=inner)[1]
            cy += T.px("space.3")
            _, bh = s105.draw_badge(link["badge"])(Pen(), 0, 0)
            row_h = bh
            if link["badge"] is BADGE_ACTIVE:
                bw, row_h = s9.button(Pen(), BTN_REVOKE, "normal", 0, 0)
                s9.button(p, BTN_REVOKE, revoke_state,
                          x + w - pad - bw, cy)
            s105.draw_badge(link["badge"])(p, x + pad, cy + (row_h - bh) / 2)
            return cy + row_h - top

        h = 2 * pad + content(Pen(), 0)
        pen.rect(x, y, w, h, fill=T.color("bg.surface"), stroke=T.color("border.default"),
                 radius=T.px("radius.xl"))
        content(pen, y + pad)
        return h
    return draw


def link_list(links, revoke_state="normal"):
    def draw(pen, x, y, w):
        top = y
        for n, link in enumerate(links):
            if n:
                y += T.px("space.3")
            y += link_row(link, revoke_state)(pen, x, y, w)
        return y - top
    return draw


def empty_block(pen, x, y, w):
    """Noch kein Link: Text im gestrichelten Rahmen, wie ein leerer Platz."""
    pad = T.px("space.4")
    text = "Noch kein Link erzeugt."
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.muted", width=w - 2 * pad)
    pen.rect(x, y, w, th + 2 * pad, stroke=T.color("border.default"), radius=T.px("radius.xl"), dashed=True)
    pen.text(x + pad, y + pad, text, "body-m-regular", "text.muted", width=w - 2 * pad)
    return th + 2 * pad


def retry_block(pen, x, y, w):
    ah = s9.draw_alert(pen, x, y, w, ALERT_ERROR, LIST_ERROR_TEXT, False)[1]
    bh = s9.button(pen, BTN_RETRY, "normal", x, y + ah + T.px("space.4"))[1]
    return ah + T.px("space.4") + bh


LIST_ACTIONS = [(BTN_CLOSE, "Fokus"), (BTN_CREATE, "normal")]


def list_dialog(links, actions=None, busy=False, extra=None, revoke_state="normal"):
    """Dialog mit Reichweitentext, Liste der Links und den Aktionen Schließen und „Neuen Link erzeugen“."""
    parts = [paragraph(SCOPE_TEXT)]
    if extra:
        parts.append(extra)
    parts.append(link_list(links, revoke_state) if links else empty_block)
    return dialog(stack_body(parts), actions or LIST_ACTIONS, busy=busy)


# --- Link erzeugt und Widerrufen ----------------------------------------------

SHOWN_ONCE_TEXT = "Dieser Link wird nur jetzt angezeigt. Kopiere ihn, bevor du den Dialog schließt."
COPIED_TEXT = "Link kopiert."
REVOKE_TITLE = "Link widerrufen?"
REVOKE_ERROR_TEXT = "Der Link konnte nicht widerrufen werden. Bitte erneut versuchen."
REVOKE_TEXT = ("Der Link von Mara Weber (erzeugt am 10. Dez. 2026) funktioniert danach nicht mehr: Wer ihn öffnet,"
               " sieht nichts und kann nicht antworten. Antworten, die schon gegeben wurden, bleiben.")


def break_anywhere(text, width):
    """Bricht Text ohne Leerzeichen an beliebiger Stelle um (im Browser overflow-wrap: anywhere)."""
    lines, line = [], ""
    for ch in text:
        if line and Pen().text(0, 0, line + ch, "body-m-regular", "text.primary")[0] > width:
            lines.append(line)
            line = ""
        line += ch
    return "\n".join(lines + [line])


def link_box(pen, x, y, w):
    """Der neue Link, vollständig und umbrechend, zum Markieren (kein Eingabefeld, nur Text)."""
    pad = T.px("space.4")
    text = break_anywhere(LINK_TEXT, (w - 2 * pad) * 0.95)
    _, th = Pen().text(0, 0, text, "body-m-regular", "text.primary", width=w - 2 * pad)
    pen.rect(x, y, w, th + 2 * pad, fill=T.color("bg.muted"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    pen.text(x + pad, y + pad, text, "body-m-regular", "text.primary", width=w - 2 * pad)
    return th + 2 * pad


def share_buttons(variants):
    """Buttons nebeneinander, wenn sie in die Breite passen, sonst untereinander in voller Breite."""
    def draw(pen, x, y, w):
        widths = [s9.button(Pen(), v, "normal", 0, 0)[0] for v in variants]
        if sum(widths) + (len(widths) - 1) * T.px("space.2") <= w:
            for v, bw in zip(variants, widths):
                s9.button(pen, v, "normal", x, y)
                x += bw + T.px("space.2")
            return s9.button(Pen(), variants[0], "normal", 0, 0)[1]
        top = y
        for n, v in enumerate(variants):
            if n:
                y += T.px("space.2")
            y += s9.button(pen, v, "normal", x, y)[1]
        return y - top
    return draw


def created_dialog(variants, status=None):
    parts = [paragraph("Neuer Link für diesen Termin:", "body-m-regular", "text.primary"), link_box,
             alert_block(ALERT_WARNING, SHOWN_ONCE_TEXT), share_buttons(variants)]
    if status:
        parts.append(alert_block(ALERT_SUCCESS, status))
    return dialog(stack_body(parts), [(BTN_DONE, "Fokus")])


def revoke_dialog(state="normal", alert=None):
    parts = [paragraph(REVOKE_TEXT, "body-m-regular", "text.primary")]
    if alert:
        parts.append(alert_block(ALERT_ERROR, alert))
    busy = state == "laden"
    actions = [(BTN_KEEP, "deaktiviert" if busy else "Fokus"), (BTN_REVOKE_SUBMIT, state)]
    return dialog(stack_body(parts), actions, busy=busy, title=REVOKE_TITLE)


# --- Seite mit Menü -----------------------------------------------------------

DETAIL = sd.DETAIL_MEETING


def detail_with_menu(item=DETAIL, items=MENU_ITEMS):
    return sd.detail_screen(s15.detail_factory(item, menu=items))


# --- Anmerkungen --------------------------------------------------------------

DIALOG_NOTE = ("Mobil: Bottom Sheet am unteren Rand mit gestapelten Aktionen (Hauptaktion oben), ab Tablet Dialog"
               " höchstens {size.text-max} breit in der Mitte (S105, Overlay); höchstens Fensterhöhe, der Inhalt"
               " scrollt, Titel und Aktionen bleiben stehen.")
ROW_NOTE = ("Eine Zeile je Link ({bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Innenabstand {space.4}):"
            " Erzeuger ({typography.style.body-m-semibold}, {text.primary}), „Erzeugt am“ und „Gültig bis“ bzw."
            " „Widerrufen am“ ({typography.style.body-s-regular}, {text.secondary}), darunter links das Abzeichen"
            " (Aktiv {bg.success-subtle}, Abgelaufen {bg.muted}, Widerrufen {bg.danger-subtle}; der Zustand steht"
            " immer als Text, nie nur als Farbe) und rechts bei „Aktiv“ der Button sekundär"
            " invite-link-revoke „Widerrufen“. Der Link selbst steht nicht da: Er ist nur beim Erzeugen sichtbar.")

SCREENS = [
    dict(caption="Termin-Detail · Zustand Normal: Menü „Weitere Aktionen“ mit „Link teilen“", page=True,
         column=sd.COLUMN, draw=detail_with_menu(), notes=[
        "Das Menü aus S15 und S143, jetzt mit drei Einträgen: „Entfallen lassen“, „Link teilen“, „Löschen“. Der neue"
        " Eintrag appointment-menu-share „Link teilen“ mit link und der Erklärung „Gäste ohne Konto können den Termin"
        " sehen und antworten.“ steht in der Mitte, weil er weder entfallen lässt noch löscht. Er erscheint für"
        " jedes Mitglied des Teams (Story 50); wer den Termin nicht sehen darf, sieht die Seite nicht (Zeile 20 in"
        " S239).",
        "Der Eintrag öffnet den Dialog „Link teilen“ (nächste Zeilen). Auf Mobil und Tablet bricht die Erklärung bei"
        " der Menübreite 280 px um; die Zeile wächst mit.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Normal (Liste mit aktiven und widerrufenem Link)",
         draw=list_dialog(LINKS), notes=[
        DIALOG_NOTE,
        "Titel invite-link-title „Link teilen“ ({typography.style.heading-h2}), darunter der Reichweitentext"
        " invite-link-scope (PO 2026-12-24): wer den Link hat, sieht die Terminseite und kann antworten, ohne Mitglied"
        " zu sein; gültig bis Terminende + 30 Tage; vorher widerrufbar ({typography.style.body-m-regular},"
        " {text.secondary}).",
        ROW_NOTE,
        "Aktionen: Button sekundär dialog.close „Schließen“ (Fokus beim Öffnen) und Button primär"
        " invite-link-create „Neuen Link erzeugen“ (ohne Symbol, weil gestapelte Aktionen in S105 keines tragen). Mehrere Links je Termin sind möglich, die Liste"
        " ist nach Erzeugungsdatum sortiert, der neueste oben.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Leer (noch kein Link)", draw=list_dialog([]), notes=[
        DIALOG_NOTE,
        "Statt der Liste der Text invite-link-empty „Noch kein Link erzeugt.“ ({typography.style.body-m-regular},"
        " {text.muted}) in einem gestrichelten Rahmen ({border.default}, {radius.xl}). Der Reichweitentext bleibt:"
        " Er erklärt, was ein Link bewirkt, bevor man einen erzeugt.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Laden (Liste lädt)",
         draw=dialog(stack_body([paragraph(SCOPE_TEXT), s15.loading_block("Lädt …")]),
                     [(BTN_CLOSE, "Fokus"), (BTN_CREATE, "deaktiviert")]), notes=[
        DIALOG_NOTE,
        "Statustext list-loading „Lädt …“ ({typography.style.body-s-regular}, {text.muted}, role=status) und drei"
        " Platzhalterbalken in {bg.muted}, wie im Skelett von S239 und S15; kein Spinner.",
        "„Neuen Link erzeugen“ ist deaktiviert ({bg.muted}, {text.muted}, {border.default}), bis die Liste da ist."
        " „Schließen“ ist bedienbar.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Fehler (Links nicht ladbar)",
         draw=dialog(stack_body([paragraph(SCOPE_TEXT), retry_block]),
                     [(BTN_CLOSE, "Fokus"), (BTN_CREATE, "deaktiviert")]), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen (S105, role=alert) invite-link-list-error „Die Links konnten nicht geladen"
        " werden.“ ({bg.danger-subtle}, {border.danger}, {text.danger}) und darunter Button sekundär"
        " invite-link-retry „Erneut versuchen“ mit refresh-cw, der die Liste neu lädt (Zustand Laden).",
        "„Neuen Link erzeugen“ bleibt deaktiviert: Ohne Liste wüsste die Person nicht, welche Links es schon gibt.",
    ]),
]

SCREENS += [
    dict(caption="Dialog Link teilen · Zustand Laden (Link wird erzeugt)",
         draw=list_dialog(LINKS, [(BTN_CLOSE, "deaktiviert"), (BTN_CREATE, "laden")], busy=True, revoke_state="deaktiviert"), notes=[
        DIALOG_NOTE,
        "Der Button zeigt button.loading „Lädt …“ (aria-busy); „Schließen“ und der Schließen-Knopf sind deaktiviert,"
        " Escape und Wischen wirken nicht, damit der Link nicht verloren geht, der nur einmal erscheint. Die"
        " „Widerrufen“-Buttons der Zeilen sind ebenfalls nicht bedienbar.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Fehler (Erzeugen fehlgeschlagen)",
         draw=list_dialog(LINKS, extra=alert_block(ALERT_ERROR, CREATE_ERROR_TEXT)), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen (role=alert) invite-link-create-error „Der Link konnte nicht erzeugt werden."
        " Bitte erneut versuchen.“ über der Liste ({bg.danger-subtle}, {border.danger}, {text.danger}); alle"
        " Bedienelemente sind wieder aktiv, „Neuen Link erzeugen“ versucht es erneut. Es wurde kein Link angelegt,"
        " die Liste ist unverändert.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Normal (Link erzeugt, mit Teilen)",
         draw=created_dialog([BTN_COPY, BTN_SHARE]), notes=[
        DIALOG_NOTE,
        "Nach dem Erzeugen ersetzt diese Ansicht die Liste. Text invite-link-created „Neuer Link für diesen Termin:“,"
        " darunter der Link vollständig und umbrechend in einer Fläche {bg.muted} (Rahmen {border.default}, Ecken"
        " {radius.xl}), markierbar; das Token steht im Fragment (ADR-007), die Adresse sonst im Klartext.",
        "Alert Warnung (role=status) invite-link-shown-once „Dieser Link wird nur jetzt angezeigt. Kopiere ihn, bevor"
        " du den Dialog schließt.“: In der Datenbank steht nur der Hash, der Link lässt sich später nicht erneut"
        " anzeigen.",
        "Button primär invite-link-copy „Kopieren“ mit copy (Zwischenablage) und Button sekundär invite-link-share"
        " „Teilen“ mit share-2, der das Teilen-Fenster des Geräts öffnet (Web Share, wo vorhanden). Auf Mobil stehen"
        " sie untereinander, wenn sie nicht nebeneinander passen. Aktion unten: Button"
        " sekundär invite-link-done „Fertig“ (Fokus beim Öffnen), danach steht der Link als „Aktiv“ in der Liste.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Normal (kopiert, ohne Web Share)",
         draw=created_dialog([BTN_COPIED], COPIED_TEXT), notes=[
        DIALOG_NOTE,
        "Nach „Kopieren“ wechselt der Button zu invite-link-copied „Kopiert“ mit check, und eine Statusmeldung"
        " invite-link-copied-status „Link kopiert.“ (Alert Erfolg, role=status) bestätigt es auch für Hilfstechnik.",
        "Wo das Gerät Web Share nicht kennt (viele Desktop-Browser), fehlt „Teilen“; es bleibt „Kopieren“. Schlägt"
        " das Kopieren fehl (keine Berechtigung für die Zwischenablage), bleibt der Link markierbar und die Meldung"
        " lautet invite-link-copy-failed „Kopieren nicht möglich. Markiere den Link und kopiere ihn von Hand.“.",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Normal (Bestätigung)", draw=revoke_dialog(), notes=[
        DIALOG_NOTE,
        "„Widerrufen“ in einer Zeile ersetzt den Inhalt des Dialogs durch die Bestätigung (kein zweiter Dialog über"
        " dem ersten): Titel invite-link-revoke-title „Link widerrufen?“, Text invite-link-revoke-text mit"
        " Erzeuger und Erzeugungsdatum, damit klar ist, welcher Link gemeint ist (er selbst ist nicht sichtbar).",
        "Aktionen: Button sekundär invite-link-revoke-keep „Link behalten“ (Fokus beim Öffnen, nicht auf der"
        " Gefahr-Aktion) und Button Gefahr invite-link-revoke-submit „Link widerrufen“ ({bg.danger},"
        " {text.on-brand}). Nach dem Widerrufen kehrt der Dialog zur Liste zurück; die Zeile zeigt „Widerrufen“, der"
        " Fokus liegt auf dem Titel. Widerrufen steht im Änderungsverlauf (Story 50).",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Laden (Widerrufen läuft)", draw=revoke_dialog("laden"), notes=[
        DIALOG_NOTE,
        "Gefahr-Button zeigt button.loading „Lädt …“ (aria-busy), „Link behalten“ und der Schließen-Knopf sind"
        " deaktiviert; Escape und Wischen wirken nicht.",
    ]),
    dict(caption="Dialog Link widerrufen · Zustand Fehler (Widerrufen fehlgeschlagen)",
         draw=revoke_dialog(alert=REVOKE_ERROR_TEXT), notes=[
        DIALOG_NOTE,
        "Alert Fehler ohne Schließen (role=alert) invite-link-revoke-error „Der Link konnte nicht widerrufen werden."
        " Bitte erneut versuchen.“ unter dem Text; der Dialog bleibt offen, alle Bedienelemente sind aktiv, „Link"
        " widerrufen“ versucht es erneut. Der Link gilt weiter, bis es gelingt.",
    ]),
]

PAST = sd.appt("Leiterrunde November", "Leitungsteam", s15.MEETING, ("Mo", "2", "Nov"), "19:00 – 21:00 Uhr",
               "Gemeindehaus St. Markus", date="Montag, 2. November")
EXPIRED_LINK = dict(by="Mara Weber", created="28. Okt. 2026", note="Abgelaufen am 2. Dez. 2026", badge=BADGE_EXPIRED)
NO_LINK_ACTIONS = [(BTN_CLOSE, "Fokus"), (BTN_CREATE, "deaktiviert")]
DEADLINE_TEXT = "Für diesen Termin gibt es keinen Link. Links gibt es nur für Termine mit Ende."
CANCELLED_TEXT = "Dieser Termin entfällt. Neue Links sind nicht möglich, bestehende lassen sich widerrufen."
PAST_TEXT = "Der Termin ist mehr als 30 Tage her. Ein neuer Link wäre sofort abgelaufen."
DENIED_TEXT = "Du bist nicht mehr Mitglied dieses Teams, oder den Termin gibt es nicht mehr. Die Seite wird neu geladen."

SCREENS += [
    dict(caption="Dialog Link teilen · Zustand Normal (Termin „Nur Zeitpunkt“: kein Link möglich)",
         draw=dialog(stack_body([alert_block(ALERT_INFO, DEADLINE_TEXT)]), NO_LINK_ACTIONS), notes=[
        DIALOG_NOTE,
        "Fristen und Marken (Art „Nur Zeitpunkt“) haben kein Ende und bekommen keinen Gastlink (PO 2026-12-24). Das"
        " Menü zeigt „Link teilen“ trotzdem; ein ausgeblendeter oder deaktivierter Eintrag verriete nicht, warum."
        " Der Dialog erklärt es: Alert Info (role=status) invite-link-deadline „Für diesen Termin gibt es keinen"
        " Link. Links gibt es nur für Termine mit Ende.“ ({bg.brand-subtle}, {border.brand}, {text.info}).",
        "Weder Reichweitentext noch Liste noch „Neuen Link erzeugen“ erscheinen; nur „Schließen“ (Fokus).",
    ]),
    dict(caption="Dialog Link teilen · Zustand Normal (Termin entfällt)",
         draw=dialog(stack_body([alert_block(ALERT_WARNING, CANCELLED_TEXT), link_list(LINKS[:2])]),
                     NO_LINK_ACTIONS), notes=[
        DIALOG_NOTE,
        "Für einen abgesagten Termin entsteht kein neuer Link (PO 2026-12-24): Alert Warnung (role=status)"
        " invite-link-cancelled „Dieser Termin entfällt. Neue Links sind nicht möglich, bestehende lassen sich"
        " widerrufen.“, „Neuen Link erzeugen“ ist deaktiviert.",
        "Vorschlag, der PO prüft ihn im PR: Bereits erzeugte Links bleiben sichtbar und widerrufbar, damit niemand"
        " einen offenen Link nicht mehr schließen kann; ob sie bis dahin weiter funktionieren, legt Task 444"
        " fest. Gibt es keine Links, steht nur der Alert.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Normal (Termin vorbei, Link abgelaufen)",
         draw=dialog(stack_body([alert_block(ALERT_INFO, PAST_TEXT), link_list([EXPIRED_LINK])]),
                     NO_LINK_ACTIONS), notes=[
        DIALOG_NOTE,
        "Ein Link gilt bis Terminende + 30 Tage. Ist das vorbei („Leiterrunde November“, Ende 2. November, Ablauf"
        " 2. Dezember), zeigt die Zeile das Abzeichen „Abgelaufen“ ({bg.muted}, mit clock) und „Abgelaufen am“; es"
        " gibt keine Aktion, weil nichts mehr zu widerrufen ist.",
        "Vorschlag, der PO prüft ihn im PR: Neue Links sind dann ebenfalls nicht möglich (Button deaktiviert,"
        " Alert Info invite-link-past „Der Termin ist mehr als 30 Tage her. Ein neuer Link wäre sofort"
        " abgelaufen.“), weil sie beim Erzeugen schon abgelaufen wären.",
    ]),
    dict(caption="Dialog Link teilen · Zustand Ohne Berechtigung (Mitgliedschaft weggefallen)",
         draw=dialog(stack_body([alert_block(ALERT_WARNING, DENIED_TEXT)]), [(BTN_CLOSE, "normal")]), notes=[
        DIALOG_NOTE,
        "Erzeugen und Widerrufen darf jedes Mitglied des Teams, Gäste und Nichtmitglieder nicht (PO 2026-12-24)."
        " Fällt die Mitgliedschaft weg, während der Dialog offen ist (oder ist der Termin gelöscht), antwortet der"
        " Server gleich für beides: Alert Warnung (role=status) invite-link-denied „Du bist nicht mehr Mitglied dieses"
        " Teams, oder den Termin gibt es nicht mehr. Die Seite wird neu geladen.“ ({bg.warning-subtle},"
        " {text.warning}); nur „Schließen“.",
    ]),
    dict(caption="Termin-Detail · Zustand Ohne Berechtigung (Nichtmitglied)", page=True, column=sd.COLUMN,
         draw=sd.detail_screen(sd.page_not_found), notes=[
        "Nichtmitglieder und Gäste mit einem Link sehen den Menüeintrag nie, weil sie kein Menü haben: Für Nichtmitglieder"
        " ist die Seite „Termin nicht gefunden“ (wie S239, ohne Hinweis auf die Existenz). Ein Gast sieht die Seite"
        " über den Link, aber ohne Aktionen („Bearbeiten“, „…“); seine Oberfläche gehört zu den Gast-Stories"
        " von Feature 49.",
    ]),
]

NOT_APPLICABLE = [
    "Alle Zustände sind gezeichnet. Nicht zutreffend: Leer im Termin-Detail (ein Termin hat immer Titel, Team und"
    " Beginn); Laden und Fehler der Detailseite selbst wie in S239 (Task 270).",
]

REUSE = "\n".join([
    "Neue Komponenten: keine (neu nur die Symbole link, copy und share-2, Vorschlag in wiki/proposals). Genutzt aus S105: Button (primär, sekundär, Gefahr), Alert, Abzeichen, Dialog und Bottom"
    " Sheet mit gestapelten Aktionen, App-Rahmen; aus S15 das Menü „Weitere Aktionen“ und Skelett, aus S239 das Detail.",
    "Im Wireframe gezeichnet, keine Komponenten: Zeile eines Links (Erzeuger, Daten, Abzeichen, Aktion) und Fläche für"
    " den neuen Link; beide kommen nur in diesem Dialog vor. Menü „Weitere Aktionen“ jetzt mit drei Einträgen (S15,"
    " S143, S50). Gestapelte Aktionen im Bottom Sheet tragen in S105 kein Symbol, daher hat „Neuen Link erzeugen“"
    " keines.",
])

CANVAS_NOTES = [
    "Story 50 „Termin-Gastlink erzeugen und widerrufen“ (Ticket 50, Task 445). Zu sehen: Menüeintrag „Link teilen“,"
    " Dialog mit Liste der Links (Aktiv, Abgelaufen, Widerrufen), Leer, Laden, Fehler, Erzeugen (mit Kopieren und"
    " Teilen, Hinweis „nur jetzt angezeigt“), Widerrufen mit Bestätigung, Frist, abgesagter und vergangener Termin,"
    " ohne Berechtigung. Nicht Teil: Umsetzung der Oberfläche (Task 446), Team-Links, Gast-Oberfläche.",
    "Festlegungen des PO (2026-12-23/24): mehrere Links je Termin, nur beim Erzeugen sichtbar (Datenbank: Hash),"
    " gültig bis Terminende + 30 Tage, nur für Treffen, nicht für Fristen und abgesagte Termine, Erzeugen und"
    " Widerrufen für jedes Mitglied des Teams. Eigene Vorschläge dieses Wireframes (PO prüft im PR): Widerrufen als"
    " Bestätigung im selben Dialog; Menüeintrag auch bei Fristen und abgesagten Terminen mit Erklärung im Dialog;"
    " bestehende Links eines abgesagten Termins bleiben widerrufbar; bei vergangenem Termin kein neuer Link.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    REUSE,
]


def main():
    tl.write_wireframe("S50-termin-link-teilen", "S50 Termin-Gastlink teilen und widerrufen: Wireframe zu Ticket 50 (Task 445)",
                       CANVAS_NOTES, SCREENS, NOT_APPLICABLE)


if __name__ == "__main__":
    main()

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

def dialog(body, buttons, busy=False):
    """Mobil Bottom Sheet mit gestapelten Aktionen, ab Tablet Dialog in der Mitte (S15, S105)."""
    return s15.dialog(TITLE, body, buttons, busy=busy, stacked=True)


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

NOT_APPLICABLE = [
    "Ohne Berechtigung: siehe unten.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: Button (primär, sekundär, Gefahr), Alert, Abzeichen, Dialog und Bottom"
    " Sheet mit gestapelten Aktionen, App-Rahmen; aus S15 das Menü „Weitere Aktionen“ und Skelett, aus S239 das Detail.",
])

CANVAS_NOTES = [
    "Story 50 „Termin-Gastlink erzeugen und widerrufen“ (Ticket 50, Task 445).",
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

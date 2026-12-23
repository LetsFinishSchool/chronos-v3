"""Wireframe zu Story 35 „Gelöschtes wiederherstellen“ (Task 409).

Dieses Skript ist die Quelle von S35-geloeschtes-wiederherstellen.excalidraw und .svg.
Wird die Excalidraw-Datei im Editor von Hand bearbeitet, dieses Skript danach nicht mehr ausführen:
Es überschreibt beide Dateien und die Handarbeit geht verloren.

Die Seite „Gelöscht“ steht im App-Rahmen aus S105 (über S9). Teamliste, Baum und Löschdialog kommen aus
S12-team-loeschen.py, Terminliste und Löschdialog des Termins aus S143-termin-loeschen.py, das Rahmenlayout aus
S239-terminliste.py, die Abmelde-Weiterleitung aus S30-profil.py.

Aufruf: python3 -I designs/wireframes/generator/S35-geloeschtes-wiederherstellen.py
"""
import importlib.util
import os
import sys

# -I nimmt das Skriptverzeichnis nicht in sys.path auf.
GENERATOR_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, GENERATOR_DIR)

from wirelib import wrap  # noqa: E402


def load(filename):
    """Lädt ein Nachbarskript; die Dateinamen haben einen Bindestrich und sind nicht importierbar."""
    spec = importlib.util.spec_from_file_location(filename, os.path.join(GENERATOR_DIR, filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


s12 = load("S12-team-loeschen.py")
s143 = load("S143-termin-loeschen.py")
s30 = load("S30-profil.py")
tl = s143.tl
tl.BADGE_CANCELLED = dict(tl.BADGE_CANCELLED, sample="Entfällt")  # Wortwahl nach Ticket 391
s9 = tl.s9
s105 = tl.s105
T = s105.T
Pen = s105.Pen

SECONDARY = s105.BUTTON_VARIANTS[1]
ALERT_SUCCESS = s105.ALERT_VARIANTS[1]
ALERT_WARNING = s105.ALERT_VARIANTS[2]
ALERT_ERROR = s105.ALERT_VARIANTS[3]

BTN_RESTORE = dict(SECONDARY, key="deleted-restore", sample="Wiederherstellen")
BTN_RETRY = dict(SECONDARY, key="deleted-retry", sample="Erneut versuchen", icon="refresh-cw")

NAME = "Maria Becker"
ACCOUNT = dict(name=NAME, items=[dict(label="Profil", icon="circle-user"),
                                 dict(label="Gelöscht", icon="trash-2"), s105.ACCOUNT_ITEMS[0]])

TEAM, SUBTEAM, APPT = "team", "subteam", "appointment"
INDENT = T.px("space.6")
LEAD = max(s105.AVATAR_SIZE, s105.DATE_TILE)
ICON_SM = s105.ICON_SM
SKELETON_ROWS = 3

# Beispieldaten, erfunden. „Heute“ ist Montag, der 14. Dezember 2026 (wie in S143 und S239). Die 30 Tage
# zählt ab dem Löschen: Löschdatum plus 30 Tage minus heute ergibt die Restzeit.
TITLE = "Gelöscht"
INTRO = "Gelöschte Teams und Termine kannst du 30 Tage lang wiederherstellen. Danach sind sie endgültig weg."
EMPTY_TEXT = "Nichts gelöscht in den letzten 30 Tagen."
LOAD_ERROR = "Die gelöschten Einträge konnten nicht geladen werden."


def sub(title, parent):
    return dict(kind=SUBTEAM, title=title, meta="Unter-Team von %s" % parent)


def appt(title, team, when, date, time):
    """when: (Wochentag, Tag, Monat) für die Datumskachel; date: Datum der Zeile, z. B. 07.01.2027."""
    return dict(kind=APPT, title=title, when=when, team=team, meta="%s · %s, %s, %s" % (team, when[0], date, time))


GROUP_CHILDREN = [
    sub("Gruppe Füchse", "Jugendkreis"),
    sub("Gruppe Wölfe", "Jugendkreis"),
    sub("Zeltlager-Team", "Gruppe Wölfe"),
    appt("Planungstreffen Zeltlager", "Zeltlager-Team", ("Do", "7", "Jan"), "07.01.2027", "19:00 Uhr"),
    appt("Gruppenstunde", "Gruppe Wölfe", ("Mi", "13", "Jan"), "13.01.2027", "17:00 Uhr"),
    appt("Gruppenstunde", "Gruppe Füchse", ("Do", "14", "Jan"), "14.01.2027", "17:00 Uhr"),
    appt("Jahresplanung Jugendkreis", "Jugendkreis", ("Sa", "16", "Jan"), "16.01.2027", "10:00 Uhr"),
    appt("Winterfahrt", "Jugendkreis", ("Fr", "22", "Jan"), "22.01.2027", "18:00 Uhr"),
]

LEITERRUNDE = dict(kind=APPT, id="leiterrunde", title="Leiterrunde Dezember", when=("Mo", "14", "Dez"),
                   team="Leitungsteam", meta="Leitungsteam · Mo, 14.12.2026, 19:00 Uhr", by=NAME, on="14.12.2026",
                   rest=30)
BIBER = dict(kind=SUBTEAM, id="biber", title="Gruppe Biber", meta="Unter-Team von Bezirk Nord", by="Jonas Weber",
             on="10.12.2026", rest=26)
JUGENDKREIS = dict(kind=TEAM, id="jugendkreis", title="Jugendkreis", by=NAME, on="26.11.2026", rest=12,
                   meta="Team · kommt mit 3 Unter-Teams und 5 Terminen zurück", children=GROUP_CHILDREN)
ELTERNABEND = dict(kind=APPT, id="elternabend", title="Elternabend Zeltlager 2027", when=("Di", "12", "Jan"),
                   team="Jugendkreis", meta="Jugendkreis · Di, 12.01.2027, 18:00 Uhr", by="Jonas Weber",
                   on="24.11.2026", rest=10)
BLOCKED = "Zuerst Team „Jugendkreis“ wiederherstellen"
ELTERNABEND_BLOCKED = dict(ELTERNABEND, blocked=BLOCKED)

ITEMS = [LEITERRUNDE, BIBER, JUGENDKREIS, ELTERNABEND_BLOCKED]
ITEMS_AFTER_TEAM = [LEITERRUNDE, BIBER, ELTERNABEND]


# --- Bausteine ------------------------------------------------------------------

def link_text(pen, x, y, text, width=None, style="nav", color="text.brand"):
    """Text als Link in {text.brand}, jede Zeile unterstrichen; gibt die Höhe zurück."""
    h = pen.text(x, y, text, style, color, width=width)[1]
    size, line = T.type_style(style)["size"], T.type_style(style)["line"]
    for n, part in enumerate(wrap(text, width, size) if width else [text]):
        lw = Pen().text(0, 0, part.rstrip(), style, color)[0]
        base = y + n * line + line - 3
        pen.line(x, base, x + lw, base, T.color(color), width=1)
    return h


def draw_disclosure(pen, x, y, expanded, count, width, disabled=False):
    """Link „Enthaltene anzeigen (8)“ mit Winkel, bricht bei Platzmangel um; aria-expanded."""
    label = "%s (%d)" % ("Enthaltene ausblenden" if expanded else "Enthaltene anzeigen", count)
    color = "text.muted" if disabled else "text.brand"
    shift = ICON_SM + T.px("space.1")
    lh = Pen().text(0, 0, label, "nav", color)[1]
    pen.icon("chevron-down" if expanded else "chevron-right", x, y + (lh - ICON_SM) / 2, ICON_SM, color)
    return pen.text(x + shift, y, label, "nav", color, width=width - shift)[1]


def draw_lead(pen, x, y, item):
    if item["kind"] == APPT:
        s105.draw_date_tile(pen, x, y, item["when"])
    else:
        s105.draw_avatar(pen, x, y, item["title"])


def draw_entry(pen, x, y, width, bp, item, ctx, child=False, separator=False):
    """Eine Zeile der Liste: Kennzeichen, Titel, Angaben, rechts „Wiederherstellen“; gibt die Höhe zurück.

    Eine Zeile mit Hinweis „Zuerst Team … wiederherstellen“ hat keinen Button. Auf Mobil steht der Button unter dem Text.
    """
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.3")
    mobile = s9.is_mobile(bp)
    lead_x = x + pad + (INDENT if child else 0)
    text_x = lead_x + LEAD + gap
    right = x + width - pad
    blocked = item.get("blocked")
    busy = ctx.get("busy")
    state = "laden" if busy == item.get("id") else ("deaktiviert" if busy else "normal")
    bw, bh = s9.button(Pen(), BTN_RESTORE, "normal", 0, 0)
    side = (bw + gap) if not blocked and not mobile else 0
    text_w = right - text_x - side

    cy = y + pad_y
    cy += pen.text(text_x, cy, item["title"], "body-m-semibold", "text.primary", width=text_w)[1]
    cy += pen.text(text_x, cy, item["meta"], "body-s-regular", "text.secondary", width=text_w)[1]
    if not child:
        line = "Gelöscht von %s am %s · noch %d Tage" % (item["by"], item["on"], item["rest"])
        cy += pen.text(text_x, cy, line, "body-s-regular", "text.secondary", width=text_w)[1]
    if item.get("children") and not child:
        expanded = item["id"] in ctx.get("expanded", ())
        cy += T.px("space.1") + draw_disclosure(pen, text_x, cy + T.px("space.1"), expanded, len(item["children"]),
                                                 text_w, busy == item["id"])
    if blocked:
        cy += T.px("space.1") + link_text(pen, text_x, cy + T.px("space.1"), blocked, text_w)
    content_bottom = cy
    if mobile and not blocked:
        content_bottom += T.px("space.2") + bh
    height = max(content_bottom, y + pad_y + LEAD) + pad_y - y

    if separator:
        pen.line(lead_x if child else x, y, x + width, y, T.color("border.default"))
    if child:
        gx = x + pad + INDENT / 2
        pen.line(gx, y, gx, y + height, T.color("border.default"))
    draw_lead(pen, lead_x, y + pad_y, item)
    if not blocked:
        if mobile:
            s9.button(pen, dict(BTN_RESTORE), state, text_x, content_bottom - bh)
        else:
            s9.button(pen, BTN_RESTORE, state, right - bw, y + (height - bh) / 2)
    return height


def flatten(items, ctx):
    rows = []
    for item in items:
        rows.append((item, False))
        if item.get("children") and item["id"] in ctx.get("expanded", ()):
            rows += [(dict(child, blocked=BLOCKED, id="%s-%d" % (item["id"], n)), True)
                     for n, child in enumerate(item["children"])]
    return rows


def draw_list(pen, x, y, width, bp, items, ctx):
    """Liste der wiederherstellbaren Einträge, neueste Löschung zuerst; die Unter-Teams und Termine einer Löschung
    stehen eingerückt unter ihrem Team (Einrückung wie S10)."""
    rows = flatten(items, ctx)
    heights = [draw_entry(Pen(), x, 0, width, bp, item, ctx, child) for item, child in rows]
    pen.rect(x, y, width, sum(heights), fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    top = y
    for n, ((item, child), h) in enumerate(zip(rows, heights)):
        draw_entry(pen, x, top, width, bp, item, ctx, child, separator=n > 0)
        top += h
    return sum(heights)


def draw_skeleton(pen, x, y, width, bp):
    """Skelett der Liste: Kachel, zwei Balken und der Button als Balken in {bg.muted}."""
    muted = T.color("bg.muted")
    pad, pad_y, gap = T.px("space.4"), T.px("space.3"), T.px("space.3")
    row_h = LEAD + 2 * pad_y
    pen.rect(x, y, width, row_h * SKELETON_ROWS, fill=T.color("bg.surface"), stroke=T.color("border.default"),
             radius=T.px("radius.xl"))
    text_x = x + pad + LEAD + gap
    for n in range(SKELETON_ROWS):
        top = y + n * row_h
        if n:
            pen.line(x, top, x + width, top, T.color("border.default"))
        pen.rect(x + pad, top + pad_y, LEAD, LEAD, fill=muted, stroke=muted, radius=T.px("radius.lg"))
        bar_w = (x + width - pad - text_x) * (0.45 if s9.is_mobile(bp) else 0.35)
        pen.rect(text_x, top + pad_y + 6, bar_w, T.px("space.4"), fill=muted, stroke=muted, radius=T.px("radius.md"))
        pen.rect(text_x, top + pad_y + 32, bar_w * 1.4, T.px("space.3"), fill=muted, stroke=muted,
                 radius=T.px("radius.md"))
        if not s9.is_mobile(bp):
            bw = s9.button_width(BTN_RESTORE)
            pen.rect(x + width - pad - bw, top + (row_h - s105.CONTROL) / 2, bw, s105.CONTROL, fill=muted,
                     stroke=muted, radius=s105.CONTROL / 2)
    return row_h * SKELETON_ROWS


def action_rows(actions, width):
    """Verteilt die Textlinks auf Zeilen; was nicht neben den vorigen passt, steht darunter."""
    rows = [[]]
    used = 0
    for label in actions:
        lw = Pen().text(0, 0, label, "nav", "text.brand")[0]
        if rows[-1] and used + T.px("space.6") + lw > width:
            rows.append([])
            used = 0
        used += (T.px("space.6") if rows[-1] else 0) + lw
        rows[-1].append((label, lw))
    return rows


def draw_notice(pen, x, y, width, variant, text, closable, actions=(), busy_text=None):
    """Meldung wie Alert aus S105 mit Aktionszeile unter dem Text; die Aktionen sind Textlinks in {text.brand}.

    busy_text ersetzt die Aktionen, solange eine läuft. Gibt (Breite, Höhe) zurück.
    """
    pad, gap = T.px("space.4"), T.px("space.3")
    close = s105.CONTROL
    text_w = width - 2 * pad - s105.ICON_LG - gap - ((close + gap) if closable else 0)
    text_h = Pen().text(0, 0, text, "body-m-regular", "text.primary", width=text_w)[1]
    action_h = 0
    if busy_text:
        action_h = T.px("space.2") + Pen().text(0, 0, busy_text, "body-s-regular", "text.muted", width=text_w)[1]
    elif actions:
        action_h = T.px("space.2") + len(action_rows(actions, text_w)) * T.type_style("nav")["line"]
    h = max(text_h + action_h + 2 * pad, close + 2 * T.px("space.2") if closable else 0)
    pen.rect(x, y, width, h, fill=T.color(variant["fill"]), stroke=T.color(variant["border"]),
             radius=T.px("radius.lg"))
    left = x + pad + s105.ICON_LG + gap
    pen.icon(variant["symbol"], x + pad, y + pad, s105.ICON_LG, variant["text"])
    pen.text(left, y + pad, text, "body-m-regular", "text.primary", width=text_w)
    top = y + pad + text_h + T.px("space.2")
    if busy_text:
        pen.text(left, top, busy_text, "body-s-regular", "text.muted", width=text_w)
    else:
        for row in action_rows(actions, text_w):
            cx = left
            for label, lw in row:
                link_text(pen, cx, top, label)
                cx += lw + T.px("space.6")
            top += T.type_style("nav")["line"]
    if closable:
        bx, by = x + width - T.px("space.2") - close, y + T.px("space.2")
        pen.rect(bx, by, close, close, stroke=T.color("border.control"), radius=close / 2)
        s105.draw_close_icon(pen, bx, by, close, "text.secondary")
    return width, h


def notice(width, variant, text, closable=True, actions=(), busy_text=None):
    return lambda pen, x, y: draw_notice(pen, x, y, width, variant, text, closable, actions, busy_text)[1]


# --- Seite „Gelöscht“ -----------------------------------------------------------

def head(width):
    def draw(pen, x, y):
        h = pen.text(x, y, TITLE, "heading-h1", "text.primary", width=width)[1] + T.px("space.2")
        return h + pen.text(x, y + h, INTRO, "body-m-regular", "text.secondary", width=width)[1]
    return draw


def listing(width, bp, items, ctx=None):
    return lambda pen, x, y: draw_list(pen, x, y, width, bp, items, ctx or {})


def page(items, ctx=None, before=()):
    """Seite mit Kopf, optionalen Meldungen (before: Funktionen von width) und Liste."""
    def factory(width, bp):
        return [head(width)] + [part(width) for part in before] + [listing(width, bp, items, ctx)]
    return factory


def framed(parts_factory, active="geloescht"):
    return s9.framed_screen(parts_factory, active)


def menu_screen(parts_factory, active="teams"):
    """Seite im App-Rahmen mit geöffnetem Konto-Menü (Eintrag „Gelöscht“), sonst wie s9.framed_screen."""
    def draw(pen, x, y, bp):
        _, (ax, ay, aw, _) = s105.draw_app_frame(bp["width"], 1000, "in", active)
        column = min(aw - 2 * T.px(bp["side"]), T.px("size.content-max"))
        parts = parts_factory(column, bp)
        top = ay + T.px(s9.FRAME_TOP)
        height = s9.frame_height(bp, top + s9.stack(Pen(), 0, 0, parts))
        draw_frame, _ = s105.draw_app_frame(bp["width"], height, "in", active, True, account=ACCOUNT)
        draw_frame(pen, x, y, "frame")
        s9.stack(pen, x + ax + (aw - column) / 2, y + top, parts)
        draw_frame(pen, x, y, "menu")
        return height
    return draw


def page_loading(width, bp):
    return [head(width), lambda pen, x, y: draw_skeleton(pen, x, y, width, bp)]


def page_empty(width, bp):
    return [head(width), lambda pen, x, y: tl.draw_empty(pen, x, y, width, EMPTY_TEXT)]


def page_error(width, bp):
    return [head(width), tl.error_block(width, LOAD_ERROR, BTN_RETRY)]


RESTORED_TEAM = "Team „Jugendkreis“ wiederhergestellt"
RESTORED_APPT = "Termin „Leiterrunde Dezember“ wiederhergestellt"
RESTORE_ERROR = "„Jugendkreis“ konnte nicht wiederhergestellt werden. Bitte erneut versuchen."
RESTORE_GONE = ("„Jugendkreis“ lässt sich nicht mehr wiederherstellen: Es ist schon zurückgeholt worden, oder die 30"
                " Tage sind vorbei. Die Liste wurde neu geladen.")
LINK_TEAM, LINK_APPT = "Zum Team", "Zum Termin"
LIST_NOTE = ("Liste: Fläche {bg.surface}, Rahmen {border.default}, Ecken {radius.xl}, Trenner {border.default}, wie die"
             " Gruppen der Terminliste (S239). Sortiert nach Löschzeit, neueste zuerst; nur gelöschte Teams und"
             " Termine eigener Teams (M-002, auch über ein gelöschtes Unter-Team).")

SCREENS = [
    dict(caption="Seite „Gelöscht“ · Zustand Normal: Gruppe eingeklappt", draw=framed(page(ITEMS)), page=True, notes=[
        "Seitenkopf: h1 deleted-title „Gelöscht“ ({typography.style.heading-h1}, {text.primary}), darunter"
        " deleted-intro ({typography.style.body-m-regular}, {text.secondary}) nennt die 30 Tage; kein Hinweis auf"
        " Benachrichtigung (Wiederherstellen benachrichtigt niemanden).",
        LIST_NOTE,
        "Zeile: links Kennzeichen (Team: Initiale wie in S9, Termin: Datumskachel wie in S239), Titel"
        " ({typography.style.body-m-semibold}); darunter Art und Zugehörigkeit (deleted-meta, {typography.style.body-s-regular},"
        " {text.secondary}): bei Terminen Team und Datum, bei Unter-Teams das Oberteam; darunter deleted-by"
        " „Gelöscht von Maria Becker am 26.11.2026 · noch 12 Tage“ (Fluent-Mehrzahl für die Restzeit, Parameter $name,"
        " $date, $days). Art steht als Text, nicht nur als Form.",
        "Rechts (Mobil unter dem Text) der Button sekundär deleted-restore „Wiederherstellen“ (S105), ohne Symbol;"
        " aria-label mit Titel („Jugendkreis wiederherstellen“), damit die Zeilen unterscheidbar sind.",
        "Team mit Unter-Teams und Terminen: deleted-includes „Team · kommt mit 3 Unter-Teams und 5 Terminen zurück“"
        " (Zählung, Fluent-Mehrzahl) und der Link deleted-expand „Enthaltene anzeigen (8)“ mit chevron-right"
        " ({typography.style.nav}, {text.brand}), aria-expanded. Vorschlag: eingeklappt beim Laden.",
        "Gesperrte Zeile (Elternabend): statt des Buttons der Link deleted-blocked „Zuerst Team „Jugendkreis“"
        " wiederherstellen“ ({text.brand}, unterstrichen), er springt zur Zeile des Teams und setzt den Fokus darauf."
        " Kein deaktivierter Button: Die Erklärung ist der Text selbst (WCAG), und der Weg steht daneben. Der Termin"
        " wurde früher einzeln gelöscht und kommt beim Wiederherstellen des Teams nicht mit; danach ist er frei.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Normal: Gruppe ausgeklappt",
         draw=framed(page(ITEMS, dict(expanded={"jugendkreis"}))), page=True, notes=[
        "Ausgeklappt (Link deleted-collapse „Enthaltene ausblenden (8)“, chevron-down): die Unter-Teams und Termine"
        " derselben Löschung stehen unter dem Team, eingerückt {space.6} mit Führungslinie ({border.default}) wie"
        " der Baum in S10; zuerst Unter-Teams, dann Termine nach Datum. Alle drei Unter-Teams stehen auf einer Ebene"
        " mit Angabe ihres Oberteams, damit die Einrückung auch auf Mobil flach bleibt.",
        "Jede enthaltene Zeile ist gesperrt (deleted-blocked, Verweis auf das Team): Sie kommt mit dem Team zurück"
        " und lässt sich vorher nicht einzeln holen, denn das Team darüber ist gelöscht. Sie trägt kein eigenes"
        " „Gelöscht von …“, weil es dem des Teams entspricht (Vorschlag, der PO prüft ihn im PR).",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Normal: Team wiederhergestellt", draw=framed(page(
        ITEMS_AFTER_TEAM, before=[lambda w: notice(w, ALERT_SUCCESS, RESTORED_TEAM, True, [LINK_TEAM])])), page=True,
         notes=[
        "Meldung deleted-restored-team „Team „Jugendkreis“ wiederhergestellt“: Alert Erfolg mit Schließen (S105),"
        " role=status, Abstand {space.6}, darunter der Link deleted-restored-team-link „Zum Team“ ({text.brand}) zum"
        " Team in der Teamliste. Der Fokus geht auf die Meldung (die Zeile mit dem Button ist weg). Kein Hinweis auf"
        " Benachrichtigung.",
        "Die Liste lädt neu: Das Team, seine Unter-Teams und seine Termine fehlen darin. Der Elternabend ist jetzt"
        " frei (Button statt Hinweis); er blieb gelöscht, denn früher einzeln Gelöschtes kommt nicht mit.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Normal: Termin wiederhergestellt", draw=framed(page(
        [BIBER, JUGENDKREIS, ELTERNABEND_BLOCKED], before=[lambda w: notice(
            w, ALERT_SUCCESS, RESTORED_APPT, True, [LINK_APPT])])), page=True, notes=[
        "Meldung deleted-restored-appointment „Termin „Leiterrunde Dezember“ wiederhergestellt“ mit Link"
        " deleted-restored-appointment-link „Zum Termin“ zur Detailseite des Termins (S239). Aufbau und Fokus wie bei"
        " Teams. Ein entfallener Termin bleibt nach dem Wiederherstellen entfallen (Badge „Entfällt“ nach Ticket 391),"
        " Rückmeldungen kommen unverändert zurück.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Laden", draw=framed(page_loading), page=True, notes=[
        "Skelett wie die Terminliste (S239): Kachel, zwei Textbalken und der Button als Balken in {bg.muted}, Ecken"
        " {radius.lg} bzw. {radius.md}, kein Spinner. Der Seitenkopf steht sofort. Statustext deleted-loading"
        " „Lädt …“ (role=status) für Hilfstechnik.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Leer", draw=framed(page_empty), page=True, notes=[
        "Karte mit deleted-empty „Nichts gelöscht in den letzten 30 Tagen.“ ({typography.style.body-m-regular},"
        " {text.muted}), ohne Button. Dieser Zustand gilt auch, wenn die letzte Zeile wiederhergestellt wurde (dann"
        " steht die Erfolgsmeldung darüber).",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Fehler: Laden fehlgeschlagen", draw=framed(page_error), page=True,
         notes=[
        "Alert Fehler ohne Schließen deleted-error „Die gelöschten Einträge konnten nicht geladen werden.“"
        " (role=alert) und Button sekundär deleted-retry „Erneut versuchen“ mit refresh-cw. Seitenkopf bleibt.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Laden: Wiederherstellen läuft", draw=framed(page(
        ITEMS, dict(busy="jugendkreis"))), page=True, notes=[
        "Der Button der Zeile zeigt button.loading „Lädt …“ (aria-busy) und ihr Link „Enthaltene anzeigen“ ist"
        " deaktiviert ({text.muted}); die Buttons der übrigen Zeilen sind ebenfalls deaktiviert ({bg.muted},"
        " {text.muted}, {border.default}), damit nicht zwei Wiederherstellungen gleichzeitig laufen. Statustext"
        " deleted-restoring „Wird wiederhergestellt …“ (role=status, nur für Hilfstechnik). Keine Schließen-Aktion."
        " Endet der Vorgang, folgt Erfolg, Fehler oder „nicht mehr verfügbar“.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Fehler: Wiederherstellen fehlgeschlagen", draw=framed(page(
        ITEMS, before=[lambda w: notice(w, ALERT_ERROR, RESTORE_ERROR, False)])), page=True, notes=[
        "Alert Fehler ohne Schließen deleted-restore-error „„Jugendkreis“ konnte nicht wiederhergestellt werden."
        " Bitte erneut versuchen.“ (role=alert) über der Liste; alle Bedienelemente sind wieder aktiv, der Button"
        " der Zeile „Wiederherstellen“ versucht es erneut. Gilt für Netz- und Serverfehler. Vorschlag: Meldung statt"
        " Fehler in der Zeile, weil die Zeile bei Mobil sonst stark wächst.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Fehler: nicht mehr verfügbar", draw=framed(page(
        ITEMS_AFTER_TEAM[:2] + [ELTERNABEND_BLOCKED], before=[lambda w: notice(w, ALERT_WARNING, RESTORE_GONE,
                                                                               True)])), page=True, notes=[
        "Der Eintrag ist nicht mehr wiederherstellbar (die 30 Tage sind vorbei oder eine andere Person war schneller;"
        " der Server antwortet in beiden Fällen gleich). Kein Fehler, sondern Alert Warnung deleted-restore-gone"
        " (S105, role=status) mit Schließen; die Liste lädt neu und zeigt den Eintrag nicht mehr. Der Text nennt beide"
        " Möglichkeiten, ohne sie zu unterscheiden. Warnung statt Fehler: Es gibt nichts zu wiederholen.",
    ]),
    dict(caption="Seite „Gelöscht“ · Zustand Ohne Anmeldung", draw=s30.signed_out, notes=[
        "Wie die übrigen Seiten (S30): Ohne Sitzung zeigt der App-Rahmen nur die Kopfzeile mit „Anmelden“, die Seite"
        " leitet zur Anmeldung weiter (Weiterleitung zur Anmeldung …) und danach zurück nach /geloescht.",
    ]),
]


# --- „Rückgängig“ in der Löschmeldung -------------------------------------------

UNDO, VIEW = "Rückgängig", "Gelöscht ansehen"
TEAM_DELETED = "Team „Jugendkreis“ gelöscht"
APPT_DELETED = "Termin „Leiterrunde Dezember“ gelöscht"
UNDO_BUSY = "Wird rückgängig gemacht …"
UNDO_ERROR = "Das Rückgängigmachen hat nicht geklappt. Bitte erneut versuchen."
UNDO_GONE_TEAM = ("„Jugendkreis“ lässt sich nicht mehr rückgängig machen: Es ist schon zurückgeholt worden, oder die 30"
                  " Tage sind vorbei.")
UNDO_GONE_APPT = ("„Leiterrunde Dezember“ lässt sich nicht mehr rückgängig machen: Er ist schon zurückgeholt worden,"
                  " oder die 30 Tage sind vorbei.")
HINT_TEAM = "Du kannst es 30 Tage lang wiederherstellen."
HINT_APPT = "Du kannst ihn 30 Tage lang wiederherstellen."


def team_page(rows, *messages):
    def factory(width, bp):
        return [s12.header(width, bp)] + [m(width) for m in messages] + [s12.tree(rows, width, bp)]
    return factory


def appt_page(after_delete, *messages):
    """Terminliste (S239, nur die erste Gruppe) mit Meldungen; nach dem Löschen fehlt „Leiterrunde Dezember“."""
    def factory(width, bp):
        if after_delete:
            first = s143.LIST_AFTER[0][1][0]
            groups = tl.groups(s143.LIST_AFTER[1:2], width, bp)
        else:
            first = tl.NEXT
            groups = tl.groups(tl.UPCOMING[:1], width, bp)
        card = lambda pen, x, y: s105.draw_next_card(width, "termin", first, tl.draw_answers)(pen, x, y)[1]
        return [tl.head(width, bp)] + [m(width) for m in messages] + [card, tl.section_head(width)] + groups
    return factory


def undo_message(text, busy=False):
    return lambda w: notice(w, ALERT_SUCCESS, text, True, [] if busy else [UNDO, VIEW],
                            UNDO_BUSY if busy else None)


def message(variant, text, closable=True, actions=()):
    return lambda w: notice(w, variant, text, closable, actions)


def team_screen(rows, *messages):
    return s12.s10.centered_screen(team_page(rows, *messages))


def appt_screen(after_delete, *messages):
    return tl.centered_screen(appt_page(after_delete, *messages))


CLOSE_NOTE = ("Die Meldung verschwindet nicht von selbst: kein Zeitgeber (WCAG 2.2.1), sie bleibt, bis sie"
              " geschlossen wird oder die Person die Seite wechselt. Das ist strenger als nötig und ein Vorschlag.")


def undo_notes(what, key, page_note):
    return [
        page_note,
        "Meldung %s.deleted „%s“ (Alert Erfolg mit Schließen, S105, role=status) mit zwei Textlinks unter dem Text (nebeneinander, auf Mobil bei Platzmangel untereinander)"
        "  ({typography.style.nav}, {text.brand}): %s.undo „Rückgängig“ (Aktion) und"
        " %s.deleted.view „Gelöscht ansehen“ (Link zur Seite „Gelöscht“, /geloescht). Der Fokus liegt nach dem"
        " Löschen auf der Meldung." % (key, what, key, key),
        CLOSE_NOTE,
    ]


def undo_state_notes(key, kind):
    return {
        "busy": [
            "„Rückgängig“ läuft: Statustext %s.undo.busy „Wird rückgängig gemacht …“ (aria-busy, role=status,"
            " {typography.style.body-s-regular}, {text.muted}) ersetzt die beiden Links; sie sind nicht bedienbar,"
            " ein zweiter Klick ist ausgeschlossen. Schließen bleibt möglich, die Meldung bleibt dann bis zum"
            " Ergebnis im Hintergrund." % key,
        ],
        "ok": [
            "Erfolg: Die Meldung wird zu %s.restored „%s wiederhergestellt“ mit Link %s.restored.link „%s“ und"
            " Schließen; die Liste lädt neu und enthält den Eintrag wieder. Der Fokus geht auf die Meldung, weil"
            " „Rückgängig“ verschwunden ist. Niemand wird benachrichtigt." % (
                key, kind[0], key, kind[1]),
        ],
        "error": [
            "Fehler: Die Meldung „gelöscht“ bleibt mit ihren Links stehen, darunter Alert Fehler ohne Schließen"
            " %s.undo.error (role=alert); „Rückgängig“ ist wieder bedienbar und versucht es erneut. Gilt für Netz-"
            " und Serverfehler." % key,
        ],
        "gone": [
            "Nicht mehr verfügbar (zum Beispiel inzwischen von einer anderen Person wiederhergestellt oder die 30"
            " Tage sind abgelaufen; der Server antwortet gleich): Alert Warnung %s.undo.gone (role=status) mit dem"
            " Link „Gelöscht ansehen“ ersetzt die Meldung; „Rückgängig“ entfällt. Die Liste lädt neu." % key,
        ],
    }


TEAM_ROWS_NOW = s12.TREE_AFTER
TEAM_NOTES = undo_state_notes("team", ("Team „Jugendkreis“", "Zum Team"))
APPT_NOTES = undo_state_notes("appointment", ("Termin „Leiterrunde Dezember“", "Zum Termin"))
TEAM_PAGE_NOTE = ("Teamliste nach dem Löschen (S12): Der Baum zeigt „Jugendkreis“ und seine Unter-Teams nicht mehr. Die"
                  " Meldung ersetzt „Team gelöscht“ aus S12 um die Aktionszeile.")
APPT_PAGE_NOTE = ("Terminliste nach dem Löschen (S143): „Leiterrunde Dezember“ fehlt, „Als Nächstes“ springt auf den"
                  " folgenden Termin. Die Meldung ersetzt „Termin gelöscht“ aus S143 um den Titel und die"
                  " Aktionszeile.")

SCREENS_UNDO = [
    dict(caption="Teamliste · Zustand Normal: Meldung „Team gelöscht“ mit „Rückgängig“", page=True,
         draw=team_screen(TEAM_ROWS_NOW, undo_message(TEAM_DELETED)),
         notes=undo_notes("Team „Jugendkreis“ gelöscht", "team", TEAM_PAGE_NOTE)),
    dict(caption="Teamliste · Zustand Laden: „Rückgängig“ läuft", page=True,
         draw=team_screen(TEAM_ROWS_NOW, undo_message(TEAM_DELETED, busy=True)), notes=TEAM_NOTES["busy"]),
    dict(caption="Teamliste · Zustand Normal: „Rückgängig“ erfolgreich", page=True,
         draw=team_screen(s12.TREE, message(ALERT_SUCCESS, RESTORED_TEAM, True, [LINK_TEAM])),
         notes=TEAM_NOTES["ok"] + ["Der Baum enthält „Jugendkreis“ samt Unter-Teams wieder (Teilbaum-Regel)."]),
    dict(caption="Teamliste · Zustand Fehler: „Rückgängig“ fehlgeschlagen", page=True,
         draw=team_screen(TEAM_ROWS_NOW, undo_message(TEAM_DELETED), message(ALERT_ERROR, UNDO_ERROR, False)),
         notes=TEAM_NOTES["error"]),
    dict(caption="Teamliste · Zustand Fehler: „Rückgängig“ nicht mehr verfügbar", page=True,
         draw=team_screen(TEAM_ROWS_NOW, message(ALERT_WARNING, UNDO_GONE_TEAM, True, [VIEW])),
         notes=TEAM_NOTES["gone"]),
    dict(caption="Terminliste · Zustand Normal: Meldung „Termin gelöscht“ mit „Rückgängig“", page=True,
         draw=appt_screen(True, undo_message(APPT_DELETED)),
         notes=undo_notes("Termin „Leiterrunde Dezember“ gelöscht", "appointment", APPT_PAGE_NOTE)),
    dict(caption="Terminliste · Zustand Laden: „Rückgängig“ läuft", page=True,
         draw=appt_screen(True, undo_message(APPT_DELETED, busy=True)),
         notes=APPT_NOTES["busy"] + ["Aufbau wie bei Teams (Teamliste, Zeilen davor)."]),
    dict(caption="Terminliste · Zustand Normal: „Rückgängig“ erfolgreich", page=True,
         draw=appt_screen(False, message(ALERT_SUCCESS, RESTORED_APPT, True, [LINK_APPT])),
         notes=APPT_NOTES["ok"] + ["Die Liste enthält „Leiterrunde Dezember“ wieder, „Als Nächstes“ zeigt ihn erneut."]),
    dict(caption="Terminliste · Zustand Fehler: „Rückgängig“ fehlgeschlagen", page=True,
         draw=appt_screen(True, undo_message(APPT_DELETED), message(ALERT_ERROR, UNDO_ERROR, False)),
         notes=APPT_NOTES["error"]),
    dict(caption="Terminliste · Zustand Fehler: „Rückgängig“ nicht mehr verfügbar", page=True,
         draw=appt_screen(True, message(ALERT_WARNING, UNDO_GONE_APPT, True, [VIEW])), notes=APPT_NOTES["gone"]),
]

TEAM_DIALOG_BODY = s12.stack_body([s12.body_for(s12.DELETED, s12.DELETED_CHILDREN, s12.DELETED_APPOINTMENTS),
                                   s12.paragraph(HINT_TEAM, "body-s-regular", "text.secondary")])
APPT_DIALOG_BODY = s143.s15.stack_body([
    s143.facts(s143.PLANNED),
    s143.s15.paragraph("Der Termin wird aus allen Listen entfernt und ist für niemanden mehr zu sehen."),
    s143.s15.paragraph("Soll der Termin sichtbar bleiben, lass ihn stattdessen entfallen: Er steht dann als"
                       " „Entfällt“ in der Liste.", "body-s-regular", "text.secondary"),
    lambda pen, x, y, w: tl.draw_link(pen, x, y, "Stattdessen entfallen lassen", "ban", icon_first=True)[1],
    s143.s15.paragraph(HINT_APPT, "body-s-regular", "text.secondary")])
DIALOG_NOTE = ("Der Hinweis ist die Variante aus S12 und S143, die für Ticket 35 vorgesehen war (PO 2026-12-17) und"
               " jetzt gilt: letzter Absatz {typography.style.body-s-regular}, {text.secondary}, unter allem anderen."
               " Alles übrige unverändert aus dem jeweiligen Wireframe, beim Termin mit der Wortwahl aus Ticket 391"
               " („entfallen lassen“).")

SCREENS_DIALOGS = [
    dict(caption="Dialog Team löschen · Zustand Normal: mit Hinweis auf die 30 Tage", dialog=True, active="teams",
         draw=s12.delete_dialog(s12.title_of(s12.DELETED), TEAM_DIALOG_BODY,
                                [(s12.BTN_CANCEL, "Fokus"), (s12.CONFIRM_CHILDREN_APPOINTMENTS, "normal")]),
         notes=[DIALOG_NOTE,
                "Text team.delete.restorable „Du kannst es 30 Tage lang wiederherstellen.“ (Parameter keiner, steht"
                " in allen Varianten des Dialogs, auch ohne Unter-Teams und Termine). „es“ bezieht sich auf das Team"
                " samt Unter-Teams und Terminen; sie kommen zusammen zurück. Der Hinweis nennt weder Seite noch"
                " Meldung."]),
    dict(caption="Dialog Termin löschen · Zustand Normal: mit Hinweis auf die 30 Tage", dialog=True,
         active="termine", draw=s143.delete_dialog(s143.PLANNED, APPT_DIALOG_BODY),
         notes=[DIALOG_NOTE,
                "Text appointment-delete-restore „Du kannst ihn 30 Tage lang wiederherstellen.“ Abweichung vom Wortlaut"
                " „es“ im Ticket (Vorschlag, der PO prüft ihn im PR): „Termin“ ist männlich, „ihn“ ist"
                " grammatisch richtig; „es“ bleibt beim Team. Der Hinweis ersetzt „Gelöschte Termine lassen sich 30 Tage"
                " lang wiederherstellen.“ aus S143. Der Link heißt hier appointment-delete-cancel „Stattdessen entfallen lassen“"
                " (Ticket 391)."]),
]

SCREENS += SCREENS_UNDO + SCREENS_DIALOGS + [
    dict(caption="Teamliste · Zustand Normal: Konto-Menü mit Eintrag „Gelöscht“", draw=menu_screen(s9.page_list),
         page=True, active="teams", notes=[
        "Zugang zur Seite (Vorschlag, der PO prüft ihn im PR): Eintrag „Gelöscht“ mit trash-2 im Konto-Menü, zwischen"
        " „Profil“ (S30) und „Abmelden“ ({typography.style.nav}, Symbol {text.brand}, {size.icon-lg}), Ziel /geloescht."
        " Das Menü ist die Komponente aus S105 mit einem weiteren Eintrag; es braucht nichts Neues.",
        "Warum das Konto-Menü: Es gilt für Teams und Termine gleichermaßen und steht auf jeder Seite, auf Mobil im"
        " Konto-Knopf der Kopfzeile, ab Tablet unten in Rail und Seitenleiste. Der Weg ist selten gebraucht und"
        " gehört deshalb nicht in die Hauptnavigation (die Leiste auf Mobil hat Platz für zwei Ziele).",
        "Verworfen: Link auf der Teamliste. Er fände nur, wer dort ist; gelöschte Termine fehlten an der Terminliste,"
        " dort bräuchte es einen zweiten Link, und beide Seiten bekämen Sondermuster. Dazu kommt der Weg aus der"
        " Löschmeldung („Gelöscht ansehen“) genau dann, wenn man ihn braucht.",
        "Der Eintrag steht immer da, auch wenn nichts gelöscht ist (Leerzustand der Seite erklärt es); die Seite"
        " selbst hat in der Hauptnavigation keinen aktiven Punkt. Symbol: trash-2 ist im Symbolsatz (S105); ein"
        " eigenes Symbol für „Wiederherstellen“ wäre ein Vorschlag, wird hier nicht gebraucht.",
    ]),
]

NOT_APPLICABLE = [
    "Ohne Berechtigung: nicht zutreffend. Die Liste zeigt nur gelöschte Teams und Termine eigener Teams, fremde"
    " fehlen ohne Hinweis; es gibt keine Berechtigungsstufen (M-002), die Seite steht jeder angemeldeten Person offen."
    " Wer nicht angemeldet ist, sieht „Ohne Anmeldung“.",
    "Leer in den Löschmeldungen und Dialogen: nicht zutreffend, sie haben keine Liste; den Leerzustand der Seite zeigt"
    " „Seite Gelöscht · Zustand Leer“, Laden und Fehler der Meldung stehen unter „Rückgängig läuft“ und"
    " „fehlgeschlagen“.",
]

REUSE = "\n".join([
    "Neue Komponenten: keine. Genutzt aus S105: App-Rahmen mit Konto-Menü, Button (sekundär, Gefahr, Laden),"
    " Alert (Erfolg, Warnung, Fehler), Datumskachel, Initialen-Kachel, Dialog und Bottom Sheet; aus S9, S12, S143,"
    " S239: Seitenkopf, Baum, Terminliste, Löschdialoge, Leerzustand, Fehlerblock. Zugang: Konto-Menü aus S105 mit"
    " einem Eintrag mehr.",
    "Im Wireframe gezeichnet, keine Komponenten (Regeln in designs/README.md, „Fehlende Komponenten“):",
    "· Alert mit Aktionszeile (Meldung plus Textlinks „Rückgängig“, „Gelöscht ansehen“, „Zum Team“): Der Alert aus"
    " S105 trägt nur Text und Schließen. Betrachtet: Alert unverändert und Link im Fließtext (Linktext mitten im Satz"
    " bricht um und ist auf Mobil schwer zu treffen); Button statt Textlink (zu schwer für eine Nebenaktion). Gebraucht"
    " an zwei Stellen mit je vier Zuständen (Team, Termin) und auf der Seite „Gelöscht“. Vorschlag an den PO: bei"
    " einem dritten Verwender als Variante des Alerts in S105 aufnehmen.",
    "· Zeile mit Kennzeichen, Angaben und Aktion samt ausklappbarer Gruppe: kehrt absehbar bei Änderungsverlauf"
    " (Ticket 38) wieder; dort entscheidet der Wireframe neu.",
    "Fehlende Tokens und Symbole: keine. Alle Farben, Abstände und Schriftstile sind vorhanden, trash-2 ist im Symbolsatz.",
])

CANVAS_NOTES = [
    "Story 35 „Gelöschtes wiederherstellen“ (Ticket 35, Task 409). Zu sehen: die Seite „Gelöscht“ (/geloescht) in allen"
    " Zuständen, der Zugang über das Konto-Menü, „Rückgängig“ in der Löschmeldung von Team und Termin (Normal, läuft,"
    " Erfolg, Fehler, nicht mehr verfügbar) und die beiden Löschdialoge mit dem Hinweis auf die 30 Tage. Nicht Teil:"
    " Frontend (Tickets 415, 416), Änderungsverlauf (Ticket 38), Serien, Labels und Nachrichten.",
    "Festlegungen des PO (2026-12-23): eigene Seite plus „Rückgängig“ in der Löschmeldung; Teilbaum-Regel (ein Team"
    " kommt mit Unter-Teams und Terminen derselben Löschung zurück, ein Unter-Team oder Termin lässt sich einzeln"
    " holen, aber nur, wenn das Team darüber lebt); Wiederherstellen benachrichtigt niemanden. Früher einzeln"
    " Gelöschtes bleibt gelöscht, bis es selbst wiederhergestellt wird. Terminwortwahl nach Ticket 391 („Entfällt“).",
    "Eigene Vorschläge dieses Wireframes (der PO prüft sie im PR): Zugang über das Konto-Menü; Gruppen eingeklappt"
    " beim Laden; enthaltene Zeilen ohne eigenes „Gelöscht von“; Meldung ohne Zeitgeber; „ihn“ statt „es“ beim Termin.",
    "Farben, Abstände, Radien und Schriftstile als Token-Namen aus designs/tokens/tokens.json in geschweiften"
    " Klammern. Texte als Fluent-Schlüssel mit Beispieltext (ADR-010). Füllfarben zeigen den hellen Modus."
    " Layoutstufen: Mobil ab 320 px, Tablet ab {breakpoint.tablet}, Desktop ab {breakpoint.desktop}. Beispieldaten"
    " sind erfunden; „heute“ ist Montag, der 14. Dezember 2026.",
    REUSE,
]


def layout_line(screen, bp):
    """Erste Anmerkung je Rahmen; die Seite „Gelöscht“ liegt im Konto-Menü und hat keinen Navigationspunkt."""
    active = screen.get("active", "geloescht")
    if active in s9.NAV_LABELS or screen.get("dialog"):
        return s9.frame_line(bp, not screen.get("page"), active, screen.get("column", "{size.content-max}"))
    return ("%s: Seite {bg.page} mit App-Rahmen (Platzhalter, Komponente aus S105; kein Navigationspunkt aktiv, die"
            " Seite erreicht man über das Konto-Menü), Inhalt mittig in höchstens {size.content-max}; Rand oben"
            " {%s}, seitlich {%s}" % (bp["range"], s9.FRAME_TOP, bp["side"]))


tl.layout_line = layout_line


def main():
    tl.write_wireframe("S35-geloeschtes-wiederherstellen",
                       "S35 Gelöschtes wiederherstellen: Wireframe zu Ticket 35 (Task 409)", CANVAS_NOTES, SCREENS,
                       NOT_APPLICABLE)


if __name__ == "__main__":
    main()

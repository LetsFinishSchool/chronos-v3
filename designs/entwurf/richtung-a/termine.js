// Ausblick: So könnten Termine in Richtung A aussehen (Wunsch des Product Owners nach Ticket 210).
// Grundlage sind die Stories zu Terminen (14, 15), Rückmeldungen (18, 19, „zeitweise“ 55) und Terminnachrichten (73).
// Nicht Teil von Ticket 210; der Platzhalter „Noch keine Termine“ bleibt der Standard, der Ausblick wird zugeschaltet:
// #/termine?ausblick=termine, Detail #/termin?id=leiterrunde, Dialog #/termine?ausblick=termine&termin=anlegen
(function () {
  "use strict";

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const esc = (text) => String(text).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

  const ANSWERS = {
    zugesagt: { icon: "circle-check", badge: "Zugesagt", button: "Zusagen", group: "Zugesagt" },
    zeitweise: { icon: "contrast", badge: "Zeitweise", button: "Zeitweise", group: "Zeitweise" },
    abgesagt: { icon: "circle-x", badge: "Abgesagt", button: "Absagen", group: "Abgesagt" },
    offen: { icon: "hourglass", badge: "Antwort offen", group: "Offen" },
  };
  const ORDER = ["zugesagt", "zeitweise", "abgesagt", "offen"];
  const ME = "Du";

  // Erfundene Beispieldaten. Wochentag und Datum sind fest, damit Screenshots gleich bleiben.
  const events = [
    {
      id: "leiterrunde",
      title: "Leiterrunde Dezember",
      team: "Leitungsteam Ortsgruppe Nord",
      kind: "treffen",
      weekday: "Mo",
      day: "14",
      month: "Dez",
      date: "Montag, 14. Dezember",
      iso: "2026-12-14",
      start: "19:00",
      end: "21:00",
      place: "Gemeindehaus St. Markus",
      description: "Rückblick auf die Waldweihnacht, Planung der Winterfahrt und Verteilung der Gruppenstunden im Januar. Bitte Kalender mitbringen.",
      answer: "offen",
      note: "",
      answers: {
        zugesagt: ["Lena", "Jonas", "Mia", "Paul", "Emma"],
        zeitweise: [["Noah", "ab 20 Uhr"]],
        abgesagt: ["Sophie"],
        offen: [ME, "Ben", "Finn"],
      },
      messages: [
        ["Lena", "Ich bringe Kekse mit. Kann jemand den Beamer organisieren?", "Sa, 10:12"],
        ["Jonas", "Beamer hole ich am Montag nach der Schule ab.", "Sa, 11:40"],
      ],
    },
    {
      id: "waldweihnacht",
      title: "Gruppenstunde: Waldweihnacht",
      team: "Gruppenstunde Wölflinge",
      kind: "treffen",
      weekday: "Mi",
      day: "16",
      month: "Dez",
      date: "Mittwoch, 16. Dezember",
      iso: "2026-12-16",
      start: "17:00",
      end: "19:00",
      place: "Treffpunkt Waldparkplatz",
      description: "Mit Laternen, Punsch und einer Geschichte am Feuer. Warme Kleidung!",
      answer: "zugesagt",
      note: "",
      answers: { zugesagt: [ME, "Lena", "Mia"], zeitweise: [], abgesagt: [], offen: ["Paul"] },
      messages: [],
    },
    {
      id: "anmeldeschluss",
      title: "Anmeldeschluss Winterfahrt",
      team: "Zeltlager 2027",
      kind: "frist",
      weekday: "Fr",
      day: "18",
      month: "Dez",
      date: "Freitag, 18. Dezember",
      iso: "2026-12-18",
      start: "23:59",
      end: "",
      place: "",
      description: "Bis hier müssen alle Anmeldungen der Kinder im Büro liegen.",
    },
    {
      id: "inventur",
      title: "Materialinventur",
      team: "Vorstand",
      kind: "treffen",
      weekday: "Sa",
      day: "19",
      month: "Dez",
      date: "Samstag, 19. Dezember",
      iso: "2026-12-19",
      start: "10:00",
      end: "16:00",
      place: "Materiallager, Hofstraße 4",
      description: "Zelte zählen, Kochkisten prüfen, Liste für Neuanschaffungen.",
      answer: "zeitweise",
      note: "ab 13 Uhr",
      answers: { zugesagt: ["Jonas", "Paul"], zeitweise: [[ME, "ab 13 Uhr"]], abgesagt: [], offen: ["Emma"] },
      messages: [],
    },
    {
      id: "weihnachtsfeier",
      title: "Weihnachtsfeier Bezirk",
      team: "Bezirksleitung Rhein-Neckar-Süd",
      kind: "treffen",
      weekday: "Di",
      day: "22",
      month: "Dez",
      date: "Dienstag, 22. Dezember",
      iso: "2026-12-22",
      start: "19:30",
      end: "22:00",
      place: "Jugendhaus Mitte",
      description: "",
      answer: "abgesagt",
      note: "",
      answers: { zugesagt: ["Lena", "Finn", "Sophie", "Ben"], zeitweise: [], abgesagt: [ME], offen: ["Mia", "Noah"] },
      messages: [],
    },
    {
      id: "kassenpruefung",
      title: "Kassenprüfung",
      team: "Vorstand",
      kind: "treffen",
      weekday: "Mi",
      day: "23",
      month: "Dez",
      date: "Mittwoch, 23. Dezember",
      iso: "2026-12-23",
      start: "18:00",
      end: "19:00",
      place: "Büro",
      description: "",
      cancelled: true,
      answer: "offen",
      note: "",
      answers: { zugesagt: ["Jonas"], zeitweise: [], abgesagt: [], offen: [ME, "Emma"] },
      messages: [["Jonas", "Verschoben auf Januar, neuer Termin folgt.", "Fr, 18:05"]],
    },
    {
      id: "planung-zeltlager",
      title: "Planungstreffen Zeltlager",
      team: "Zeltlager 2027",
      kind: "treffen",
      weekday: "Do",
      day: "7",
      month: "Jan",
      date: "Donnerstag, 7. Januar",
      iso: "2027-01-07",
      start: "19:00",
      end: "21:30",
      place: "Online",
      description: "Platzwahl, Programmteam, Küchenplan.",
      answer: "offen",
      note: "",
      answers: { zugesagt: ["Mia"], zeitweise: [], abgesagt: [], offen: [ME, "Lena", "Jonas", "Paul", "Finn"] },
      messages: [],
    },
  ];

  const state = { on: false, created: 0 };
  const timeText = (e) => (e.kind === "frist" ? `bis ${e.start}` : e.end ? `${e.start} – ${e.end}` : `ab ${e.start}`);
  const byId = (id) => events.find((e) => e.id === id);
  // „Heute“ ist im Prototyp fest Sonntag, 13. Dezember 2026, damit Gruppen und Screenshots gleich bleiben.
  const TODAY = "2026-12-13";
  const groupOf = (iso) => (iso < TODAY ? "Vergangen" : iso <= "2026-12-20" ? "Diese Woche" : iso <= "2026-12-27" ? "Nächste Woche" : new Intl.DateTimeFormat("de-DE", { month: "long", year: iso.startsWith("2026") ? undefined : "numeric" }).format(new Date(`${iso}T12:00`)));
  const sorted = () => [...events].sort((a, b) => (a.iso + a.start).localeCompare(b.iso + b.start));
  const next = () => sorted().find((e) => e.kind === "treffen" && !e.cancelled && e.iso >= TODAY);
  const hydrate = (root) => window.ChronosPrototyp.hydrateIcons(root);

  function dateTile(e, large) {
    return `<span class="date-tile${large ? " date-tile-large" : ""}" aria-hidden="true"><span class="date-weekday">${esc(e.weekday)}</span><span class="date-day">${esc(e.day)}</span><span class="date-month">${esc(e.month)}</span></span>`;
  }

  function badge(e) {
    if (e.cancelled) return `<span class="badge badge-cancelled"><svg class="icon icon-sm" data-icon="ban"></svg>Termin abgesagt</span>`;
    if (e.kind === "frist") return `<span class="badge badge-frist"><svg class="icon icon-sm" data-icon="flag"></svg>Frist</span>`;
    const a = ANSWERS[e.answer];
    const note = e.answer === "zeitweise" && e.note ? `: ${esc(e.note)}` : "";
    return `<span class="badge badge-${e.answer}"><svg class="icon icon-sm" data-icon="${a.icon}"></svg>${a.badge}${note}</span>`;
  }

  function meta(e) {
    const parts = [`<span class="sr-only">${esc(e.date)},</span><span><svg class="icon icon-sm" data-icon="clock"></svg>${esc(timeText(e))}</span>`];
    if (e.place) parts.push(`<span><svg class="icon icon-sm" data-icon="map-pin"></svg>${esc(e.place)}</span>`);
    return `<span class="event-meta">${parts.join("")}</span>`;
  }

  // ctx trennt die Antwort auf der Startseite von der im Detail; beide stehen gleichzeitig im DOM.
  function answerButtons(e, ctx) {
    const disabled = e.cancelled ? " disabled" : "";
    const buttons = ["zugesagt", "zeitweise", "abgesagt"]
      .map((key) => {
        const a = ANSWERS[key];
        return `<button type="button" class="answer-btn answer-${key}" data-answer="${key}" aria-pressed="${e.answer === key}"${disabled}><svg class="icon" data-icon="${a.icon}"></svg><span>${a.button}</span></button>`;
      })
      .join("");
    const note =
      e.answer === "zeitweise"
        ? `<div class="field answer-note"><label for="note-${ctx}-${e.id}">Wann bist du dabei?</label><input id="note-${ctx}-${e.id}" data-answer-note value="${esc(e.note)}" placeholder="zum Beispiel ab 20 Uhr" autocomplete="off"${disabled}></div>`
        : "";
    return `<div class="answer" data-answer-for="${e.id}" data-answer-ctx="${ctx}"><p class="answer-label" id="antwort-${ctx}-${e.id}">Deine Antwort</p><div class="answer-buttons" role="group" aria-labelledby="antwort-${ctx}-${e.id}">${buttons}</div>${note}</div>`;
  }

  function renderHome() {
    renderHero();
    renderAgenda();
  }

  function renderHero() {
    const hero = $("[data-termin-next]");
    const e = next();
    if (!e) {
      hero.innerHTML = `
      <div class="next-card">
        <span class="next-icon" aria-hidden="true"><svg class="icon icon-lg" data-icon="calendar"></svg></span>
        <div><p class="next-title">Noch keine Termine</p><p class="next-text">Sobald dein Team Termine plant, siehst du hier, was als Nächstes ansteht.</p></div>
      </div>`;
      hydrate(hero);
      return;
    }
    hero.innerHTML = `
      <article class="next-card next-event">
        ${dateTile(e, true)}
        <div class="next-event-body">
          <a class="event-title" href="#/termin?id=${e.id}">${esc(e.title)}</a>
          ${meta(e)}
          <span class="team-chip"><svg class="icon icon-sm" data-icon="users"></svg>${esc(e.team)}</span>
        </div>
        ${answerButtons(e, "start")}
      </article>`;

    hydrate(hero);
  }

  function renderAgenda() {
    const open = events.filter((x) => x.kind === "treffen" && !x.cancelled && x.answer === "offen").length;
    $("[data-slot='open-count']").textContent = open === 1 ? "1 Rückmeldung offen" : `${open} Rückmeldungen offen`;

    const list = sorted();
    const groups = [...new Set(list.map((x) => groupOf(x.iso)))];
    $("[data-termin-agenda]").innerHTML = groups
      .map(
        (g) => `
        <section class="agenda-group" aria-label="${esc(g)}">
          <h3 class="agenda-heading">${esc(g)}</h3>
          <ul class="agenda-list">
            ${list
              .filter((x) => groupOf(x.iso) === g)
              .map(
                (x) => `
              <li data-event="${x.id}" class="event${x.cancelled ? " event-cancelled" : ""}${x.kind === "frist" ? " event-frist" : ""}">
                ${dateTile(x, false)}
                <span class="event-body">
                  <a class="event-title" href="#/termin?id=${x.id}">${esc(x.title)}</a>
                  ${meta(x)}
                  <span class="event-team">${esc(x.team)}</span>
                </span>
                ${badge(x)}
              </li>`,
              )
              .join("")}
          </ul>
        </section>`,
      )
      .join("");
    hydrate($("[data-termin-agenda]"));
  }

  function updateAgendaBadge(e) {
    const row = $$("[data-termin-agenda] [data-event]").find((li) => li.dataset.event === e.id);
    if (!row) return;
    $(".badge", row).outerHTML = badge(e);
    hydrate(row);
  }

  function people(list) {
    if (!list.length) return `<p class="people-empty">Niemand</p>`;
    return `<ul class="people">${list
      .map((p) => {
        const [name, note] = Array.isArray(p) ? p : [p, ""];
        return `<li><span class="avatar avatar-small" aria-hidden="true">${esc(name.charAt(0))}</span><span>${esc(name)}${note ? `<span class="people-note"> · ${esc(note)}</span>` : ""}</span></li>`;
      })
      .join("")}</ul>`;
  }

  function overviewHtml(e) {
    const counts = `<ul class="stats">${ORDER.map((k) => `<li class="stat stat-${k}"><svg class="icon" data-icon="${ANSWERS[k].icon}"></svg><span class="stat-count">${e.answers[k].length}</span><span class="stat-label">${ANSWERS[k].group}</span></li>`).join("")}</ul>`;
    return `<section class="card-soft" aria-labelledby="antworten-titel" data-overview>
          <h2 class="card-title" id="antworten-titel">Antworten</h2>
          ${counts}
          ${ORDER.map((k) => `<h3 class="people-heading">${ANSWERS[k].group} (${e.answers[k].length})</h3>${people(e.answers[k])}`).join("")}
        </section>`;
  }

  function renderDetail(id) {
    const e = byId(id) ?? events[0];
    const view = $("[data-view='termin']");
    const isMeeting = e.kind === "treffen";
    const overview = isMeeting ? overviewHtml(e) : "";
    const messages = isMeeting
      ? `<section class="card-soft" aria-labelledby="nachrichten-titel">
          <h2 class="card-title" id="nachrichten-titel">Nachrichten</h2>
          ${
            e.messages.length
              ? `<ul class="messages">${e.messages.map(([who, text, time]) => `<li class="message${who === ME ? " message-own" : ""}"><span class="avatar avatar-small" aria-hidden="true">${esc(who.charAt(0))}</span><div class="message-bubble"><p class="message-head"><span>${esc(who)}</span><span class="message-time">${esc(time)}</span></p><p>${esc(text)}</p></div></li>`).join("")}</ul>`
              : `<p class="people-empty">Noch keine Nachrichten. Rückfragen zum Termin bleiben hier beim Termin.</p>`
          }
          <form class="message-form" data-message-form>
            <label class="sr-only" for="nachricht-${e.id}">Nachricht</label>
            <input id="nachricht-${e.id}" data-message-input placeholder="Nachricht schreiben" autocomplete="off"${e.cancelled ? " disabled" : ""}>
            <button class="btn-icon btn-send" type="submit"${e.cancelled ? " disabled" : ""}><svg class="icon icon-lg" data-icon="send"></svg><span class="sr-only">Senden</span></button>
          </form>
        </section>`
      : "";
    const cancelled = e.cancelled
      ? `<div class="alert alert-warning" role="status"><svg class="icon icon-lg" data-icon="triangle-alert"></svg><p>Dieser Termin wurde abgesagt. Rückmeldungen sind geschlossen.</p><button class="btn btn-secondary btn-small" type="button" data-termin-restore>Wiederherstellen</button></div>`
      : "";

    view.innerHTML = `
      <div class="column column-wide">
        <a class="back-link" href="#/termine"><svg class="icon" data-icon="chevron-left"></svg>Termine</a>
        <header class="detail-head">
          ${dateTile(e, true)}
          <div class="detail-head-text">
            <p class="detail-kind">${isMeeting ? "Treffen" : "Frist"} · ${esc(e.team)}</p>
            <h1${e.cancelled ? ' class="is-cancelled"' : ""}>${esc(e.title)}</h1>
          </div>
        </header>
        ${cancelled}
        <div class="detail-grid">
          <div class="detail-main">
            <section class="card-soft detail-facts" aria-label="Wann und wo">
              <p><svg class="icon" data-icon="calendar"></svg>${esc(e.date)}</p>
              <p><svg class="icon" data-icon="clock"></svg>${esc(timeText(e))}</p>
              ${e.place ? `<p><svg class="icon" data-icon="map-pin"></svg>${esc(e.place)}</p>` : ""}
              ${e.description ? `<p class="detail-description">${esc(e.description)}</p>` : ""}
              ${isMeeting ? "" : `<p class="detail-hint">Fristen und Marken sammeln keine Rückmeldungen ein.</p>`}
            </section>
            ${isMeeting ? `<section class="card-soft" aria-label="Deine Antwort">${answerButtons(e, "detail")}</section>` : ""}
            ${messages}
          </div>
          <aside class="detail-side">
            ${overview}
            <div class="detail-actions">
              <button class="btn btn-secondary" type="button" data-termin-edit><svg class="icon" data-icon="pencil"></svg><span>Bearbeiten</span></button>
              ${e.cancelled ? "" : `<button class="btn btn-danger-outline" type="button" data-termin-cancel><svg class="icon" data-icon="ban"></svg><span>Termin absagen</span></button>`}
            </div>
          </aside>
        </div>
      </div>`;
    view.dataset.termin = e.id;
    hydrate(view);
    document.title = `${e.title} · Chronos`;
  }

  function dialog() {
    return $("dialog[data-termin-dialog]");
  }

  function setKind(kind) {
    const d = dialog();
    for (const input of $$("input[name='art']", d)) input.checked = input.value === kind;
    $("[data-ende]", d).hidden = kind === "frist";
  }

  function showErrors(errors) {
    const d = dialog();
    for (const field of ["titel", "datum"]) {
      const input = $(`[data-termin-field='${field}']`, d);
      const error = $(`[data-termin-error='${field}']`, d);
      error.hidden = !errors[field];
      input.setAttribute("aria-invalid", String(Boolean(errors[field])));
      if (errors[field]) $("[data-slot='text']", error).textContent = errors[field];
    }
  }

  function openDialog(editing) {
    const d = dialog();
    d.dataset.editing = editing ? editing.id : "";
    $("[data-slot='termin-dialog-title']", d).textContent = editing ? "Termin bearbeiten" : "Termin anlegen";
    $("[data-submit] [data-slot='label']", d).textContent = editing ? "Speichern" : "Anlegen";
    $("[data-termin-field='titel']", d).value = editing ? editing.title : "";
    $("[data-termin-field='ort']", d).value = editing ? editing.place : "";
    $("[data-termin-field='beschreibung']", d).value = editing ? editing.description : "";
    $("[data-termin-field='datum']", d).value = editing ? editing.iso : "";
    $("[data-termin-field='beginn']", d).value = editing ? editing.start : "19:00";
    $("[data-termin-field='ende']", d).value = editing ? editing.end || "21:00" : "21:00";
    const select = $("[data-termin-field='team']", d);
    const teams = window.ChronosPrototyp.state.teams;
    const names = editing && !teams.includes(editing.team) ? [editing.team, ...teams] : teams;
    select.replaceChildren(...names.map((name) => new Option(name, name, false, editing ? name === editing.team : false)));
    setKind(editing ? editing.kind : "treffen");
    showErrors({});
    if (!d.open) d.showModal();
    $("[data-termin-field='titel']", d).focus();
  }

  function submitDialog() {
    const d = dialog();
    const value = (f) => $(`[data-termin-field='${f}']`, d).value.trim();
    const errors = {};
    if (!value("titel")) errors.titel = "Bitte einen Titel eingeben.";
    if (!value("datum")) errors.datum = "Bitte ein Datum wählen.";
    showErrors(errors);
    if (Object.keys(errors).length) {
      $(`[data-termin-field='${errors.titel ? "titel" : "datum"}']`, d).focus();
      return;
    }
    const kind = $("input[name='art']:checked", d).value;
    const date = new Date(`${value("datum")}T12:00`);
    const fmt = (opts) => new Intl.DateTimeFormat("de-DE", opts).format(date).replace(".", "");
    const start = value("beginn") || "19:00";
    const end = kind === "frist" ? "" : value("ende");
    const fields = {
      title: value("titel"),
      team: value("team"),
      kind,
      weekday: fmt({ weekday: "short" }),
      day: String(date.getDate()),
      month: fmt({ month: "short" }),
      date: new Intl.DateTimeFormat("de-DE", { weekday: "long", day: "numeric", month: "long" }).format(date),
      iso: value("datum"),
      start,
      end,
      place: value("ort"),
      description: value("beschreibung"),
    };
    const editing = byId(d.dataset.editing);
    let target;
    if (editing) {
      target = Object.assign(editing, fields);
      // Eine Frist hatte keine Rückmeldungen; als Treffen braucht sie welche.
      if (kind === "treffen" && !target.answers) {
        Object.assign(target, { answer: "offen", note: "", answers: { zugesagt: [], zeitweise: [], abgesagt: [], offen: [ME] }, messages: [] });
      }
    } else {
      state.created += 1;
      target = { id: `neu-${state.created}`, answer: "zugesagt", note: "", answers: { zugesagt: [ME], zeitweise: [], abgesagt: [], offen: ["Lena", "Jonas", "Mia"] }, messages: [], ...fields };
      events.unshift(target);
    }
    d.close();
    renderHome();
    const next = `#/termin?id=${target.id}`;
    if (location.hash === next) apply();
    else location.hash = next;
  }

  function apply() {
    const { route, params } = window.ChronosPrototyp.parseHash();
    if (params.has("ausblick")) state.on = params.get("ausblick") === "termine";
    if (route === "termin") state.on = true;
    document.documentElement.dataset.ausblickModus = state.on ? "an" : "aus";
    for (const el of $$("[data-ausblick]")) el.hidden = (el.dataset.ausblick === "an") !== state.on;
    const proto = $("[data-proto='ausblick']");
    if (proto) proto.checked = state.on;

    if (route === "termine" && state.on) renderHome();
    if (route === "termin") {
      renderDetail(params.get("id"));
      for (const link of $$("[data-nav='termine']")) link.setAttribute("aria-current", "page");
      if (params.get("antwort") === "zeitweise") setAnswer(byId(params.get("id")) ?? events[0], "zeitweise");
    }
    if (state.on && params.get("termin") === "anlegen") {
      openDialog(null);
      if (params.get("fall") === "feldfehler") {
        showErrors({ titel: "Bitte einen Titel eingeben.", datum: "Bitte ein Datum wählen." });
        $("[data-termin-field='titel']", dialog()).blur();
      }
      if (params.get("art") === "frist") setKind("frist");
    }
  }

  function setAnswer(e, answer) {
    for (const key of ORDER) e.answers[key] = e.answers[key].filter((p) => (Array.isArray(p) ? p[0] : p) !== ME);
    e.answer = answer;
    if (answer !== "zeitweise") e.note = "";
    e.answers[answer].unshift(answer === "zeitweise" ? [ME, e.note] : ME);
    renderHome();
    if (!$("[data-view='termin']").hidden) renderDetail(e.id);
  }

  document.addEventListener("click", (event) => {
    const answer = event.target.closest("[data-answer]");
    if (answer) {
      const box = answer.closest("[data-answer-for]");
      const e = byId(box.dataset.answerFor);
      const scope = `[data-answer-for='${e.id}'][data-answer-ctx='${box.dataset.answerCtx}']`;
      setAnswer(e, answer.dataset.answer);
      $(answer.dataset.answer === "zeitweise" ? `${scope} [data-answer-note]` : `${scope} [data-answer='${answer.dataset.answer}']`)?.focus();
      return;
    }
    if (event.target.closest("[data-action='termin-anlegen']")) openDialog(null);
    const id = $("[data-view='termin']")?.dataset.termin;
    if (event.target.closest("[data-termin-edit]")) openDialog(byId(id));
    if (event.target.closest("[data-termin-cancel]") || event.target.closest("[data-termin-restore]")) {
      byId(id).cancelled = !byId(id).cancelled;
      renderHome();
      renderDetail(id);
      $("h1", $("[data-view='termin']")).setAttribute("tabindex", "-1");
      $("h1", $("[data-view='termin']")).focus();
    }
  });

  document.addEventListener("change", (event) => {
    if (event.target.matches("input[name='art']")) setKind(event.target.value);
    if (event.target.matches("[data-answer-note]")) {
      const e = byId(event.target.closest("[data-answer-for]").dataset.answerFor);
      e.note = event.target.value.trim();
      e.answers.zeitweise = e.answers.zeitweise.map((p) => (p[0] === ME ? [ME, e.note] : p));
      // Nur Teile ohne das Feld und ohne das nächste Tab-Ziel neu zeichnen, sonst verliert der Fokus sein Ziel.
      updateAgendaBadge(e);
      const ownBox = event.target.closest("[data-answer-ctx]").dataset.answerCtx;
      if (ownBox !== "start") renderHero();
      const overview = $("[data-view='termin'] [data-overview]");
      if (overview && $("[data-view='termin']").dataset.termin === e.id) {
        overview.outerHTML = overviewHtml(e);
        hydrate($("[data-view='termin'] [data-overview]"));
      }
    }
    if (event.target.matches("[data-proto='ausblick']")) location.hash = event.target.checked ? "#/termine?ausblick=termine" : "#/termine?ausblick=aus";
  });

  document.addEventListener("submit", (event) => {
    if (event.target.closest("dialog[data-termin-dialog]")) {
      event.preventDefault();
      submitDialog();
    }
    const form = event.target.closest("[data-message-form]");
    if (form) {
      event.preventDefault();
      const input = $("[data-message-input]", form);
      if (!input.value.trim()) return;
      const e = byId($("[data-view='termin']").dataset.termin);
      e.messages.push([ME, input.value.trim(), "gerade eben"]);
      renderDetail(e.id);
      $("[data-message-input]", $("[data-view='termin']")).focus();
    }
  });

  window.addEventListener("hashchange", apply);

  document.addEventListener("DOMContentLoaded", () => {
    const panel = $(".proto-panel");
    if (panel) {
      panel.insertAdjacentHTML(
        "afterbegin",
        `<h2>Ausblick</h2><label><input type="checkbox" data-proto="ausblick"> Termine (Ausblick)</label><a href="#/termin?id=leiterrunde">Termin-Detail</a><a href="#/termin?id=kassenpruefung">Abgesagter Termin</a><a href="#/termin?id=anmeldeschluss">Frist</a><a href="#/termine?ausblick=termine&amp;termin=anlegen">Termin anlegen</a>`,
      );
    }
    renderHome();
    apply();
  });
})();

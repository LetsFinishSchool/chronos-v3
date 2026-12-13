// Gemeinsames Verhalten beider Prototypen. Das Markup legt die Richtung fest, dieses Skript nur Zustände und Abläufe.
// Zustände kommen aus der Adresse: #/<ansicht>?teams=leer&dialog=anlegen&fall=feldfehler-leer&menu=mehr&env=staging&steuerung=aus
// Klassisches Skript ohne Module und ohne Netzwerk, damit es auch über file:// läuft.
(function () {
  "use strict";

  // Texte aus i18n/de/ui.ftl (gleiche Schlüssel); neue Texte stehen im Markup und im README.
  const MAX = 32;
  const T = {
    "team-name-error-required": "Bitte einen Namen eingeben.",
    "team-name-error-too-long": `Der Name darf höchstens ${MAX} Zeichen lang sein.`,
    "team-create-error": "Das Team konnte nicht angelegt werden. Bitte versuche es erneut.",
    "team-rename-error": "Das Team konnte nicht gespeichert werden. Bitte versuche es erneut.",
    "team-rename-not-permitted": "Du bist nicht Mitglied dieses Teams oder das Team gibt es nicht mehr. Du kannst es nicht umbenennen.",
    "team-rename-action": (name) => `Team ${name} umbenennen`,
    "button-loading": "Lädt …",
  };

  const ROUTES = ["start", "termine", "termin", "teams", "terminfindungen", "veranstaltungen", "nachrichten", "einstellungen"];
  const LOAD_MS = 700;
  const BUSY_DEMO_MS = 3000;

  const state = {
    teams: ["Leitungsteam Ortsgruppe Nord", "Zeltlager 2027", "Gruppenstunde Wölflinge", "Vorstand", "Bezirksleitung Rhein-Neckar-Süd"],
    env: "produktion",
    saveFails: false,
    notPermitted: false,
    renaming: null,
    trigger: null,
    menuTrigger: null,
  };

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const collator = new Intl.Collator("de");
  const sortTeams = () => state.teams.sort(collator.compare);

  // Symbole: <svg class="icon" data-icon="name"> wird mit den Lucide-Pfaden gefüllt.
  function hydrateIcons(root = document) {
    const ns = "http://www.w3.org/2000/svg";
    for (const svg of $$("svg[data-icon]", root)) {
      if (svg.childElementCount) continue;
      const nodes = window.CHRONOS_ICONS[svg.dataset.icon];
      if (!nodes) throw new Error(`Unbekanntes Symbol: ${svg.dataset.icon}`);
      svg.setAttribute("viewBox", "0 0 24 24");
      svg.setAttribute("aria-hidden", "true");
      svg.setAttribute("focusable", "false");
      for (const [tag, attrs] of nodes) {
        const el = document.createElementNS(ns, tag);
        for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
        svg.appendChild(el);
      }
    }
  }

  function parseHash() {
    const raw = location.hash.replace(/^#\/?/, "");
    const [path, query = ""] = raw.split("?");
    // Nur Ansichten, die diese Richtung hat (das Termin-Detail gibt es nur in A).
    const known = ROUTES.includes(path) && document.querySelector(`[data-view='${path}'], [data-view][data-for~='${path}']`);
    const route = known ? path : "start";
    return { route, params: new URLSearchParams(query) };
  }

  function renderTeams() {
    sortTeams();
    const list = $("[data-team-list]");
    const template = $("template[data-template='team']");
    if (list && template) {
      list.replaceChildren(
        ...state.teams.map((name) => {
          const row = template.content.firstElementChild.cloneNode(true);
          $("[data-slot='name']", row).textContent = name;
          const initial = $("[data-slot='initial']", row);
          if (initial) initial.textContent = name.trim().charAt(0).toUpperCase();
          const action = $("[data-action='umbenennen']", row);
          if (action) {
            action.dataset.team = name;
            action.setAttribute("aria-label", T["team-rename-action"](name));
          }
          return row;
        }),
      );
      hydrateIcons(list);
    }
    const tiles = $("[data-home-teams]");
    const tileTemplate = $("template[data-template='team-kachel']");
    if (tiles && tileTemplate) {
      tiles.replaceChildren(
        ...state.teams.slice(0, 4).map((name) => {
          const tile = tileTemplate.content.firstElementChild.cloneNode(true);
          $("[data-slot='name']", tile).textContent = name;
          const initial = $("[data-slot='initial']", tile);
          if (initial) initial.textContent = name.trim().charAt(0).toUpperCase();
          return tile;
        }),
      );
      hydrateIcons(tiles);
    }
    for (const count of $$("[data-slot='team-count']")) count.textContent = String(state.teams.length);
  }

  function showTeamsState(kind) {
    const effective = kind === "gefuellt" && state.teams.length === 0 ? "leer" : kind;
    for (const block of $$("[data-teams-state]")) block.hidden = block.dataset.teamsState !== effective;
    for (const el of $$("[data-disable-loading]")) el.disabled = effective === "laden";
    const teamsView = $("[data-view='teams']");
    if (teamsView) teamsView.setAttribute("aria-busy", String(effective === "laden"));
  }

  function showNotice(name, visible) {
    for (const el of $$(`[data-meldung='${name}']`)) el.hidden = !visible;
  }

  function dialogParts(dialog) {
    return {
      form: $("form", dialog),
      input: $("[data-field='name']", dialog),
      fieldError: $("[data-field-error]", dialog),
      alert: $("[data-dialog-alert]", dialog),
      submit: $("[data-submit]", dialog),
      submitLabel: $("[data-submit] [data-slot='label']", dialog),
      disable: $$("input, [data-action='schliessen'], [data-submit]", dialog),
    };
  }

  function setFieldError(dialog, key) {
    const p = dialogParts(dialog);
    p.fieldError.hidden = !key;
    p.input.setAttribute("aria-invalid", String(Boolean(key)));
    if (key) $("[data-slot='text']", p.fieldError).textContent = T[key];
  }

  function setAlert(dialog, key) {
    const p = dialogParts(dialog);
    p.alert.hidden = !key;
    if (key) $("[data-slot='text']", p.alert).textContent = T[key];
  }

  function setBusy(dialog, busy) {
    const p = dialogParts(dialog);
    for (const el of p.disable) el.disabled = busy;
    p.submitLabel.textContent = busy ? T["button-loading"] : p.submit.dataset.label;
    p.submit.toggleAttribute("data-busy", busy);
    // Chrome lässt nach mehrfachem Escape den cancel-Abbruch nicht mehr zu; closedby sperrt das Schließen ganz.
    dialog.setAttribute("closedby", busy ? "none" : "closerequest");
    dialog.setAttribute("aria-busy", String(busy));
  }

  function openDialog(kind, teamName) {
    const dialog = $$("dialog[data-dialog]").find((d) => d.dataset.dialog === kind);
    if (!dialog) return null;
    const p = dialogParts(dialog);
    if (!p.submit.dataset.label) p.submit.dataset.label = p.submitLabel.textContent;
    setBusy(dialog, false);
    setFieldError(dialog, null);
    setAlert(dialog, null);
    state.renaming = kind === "umbenennen" ? teamName : null;
    p.input.value = kind === "umbenennen" ? teamName : "";
    if (!dialog.open) dialog.showModal();
    p.input.focus();
    return dialog;
  }

  function validate(raw) {
    const length = [...raw.trim()].length;
    if (length === 0) return "team-name-error-required";
    if (length > MAX) return "team-name-error-too-long";
    return null;
  }

  function submitDialog(dialog) {
    const kind = dialog.dataset.dialog;
    const p = dialogParts(dialog);
    const error = validate(p.input.value);
    setAlert(dialog, null);
    setFieldError(dialog, error);
    if (error) {
      p.input.focus();
      return;
    }
    setBusy(dialog, true);
    setTimeout(() => {
      setBusy(dialog, false);
      const failure = kind === "umbenennen" && state.notPermitted ? "team-rename-not-permitted" : state.saveFails ? (kind === "anlegen" ? "team-create-error" : "team-rename-error") : null;
      if (failure) {
        setAlert(dialog, failure);
        p.input.focus();
        return;
      }
      const name = p.input.value.trim();
      if (kind === "anlegen") state.teams.push(name);
      else state.teams[state.teams.indexOf(state.renaming)] = name;
      renderTeams();
      showTeamsState("gefuellt");
      showNotice("umbenannt", kind === "umbenennen");
      dialog.close();
      const back = kind === "umbenennen" ? $(`[data-action='umbenennen'][data-team="${CSS.escape(name)}"]`) : state.trigger;
      (back && back.isConnected ? back : $("[data-action='anlegen']"))?.focus();
    }, LOAD_MS);
  }

  // Für Screenshots: Dialog direkt in einem Zustand öffnen.
  function applyDialogCase(kind, fall) {
    const dialog = openDialog(kind, state.teams[0]);
    if (!dialog) return;
    const p = dialogParts(dialog);
    if (fall === "feldfehler-leer") {
      p.input.value = "";
      setFieldError(dialog, "team-name-error-required");
    } else if (fall === "feldfehler-lang") {
      p.input.value = "Arbeitskreis Öffentlichkeitsarbeit und Presse";
      setFieldError(dialog, "team-name-error-too-long");
    } else if (fall === "fehler") {
      if (kind === "anlegen") p.input.value = "Sommerfest";
      setAlert(dialog, kind === "anlegen" ? "team-create-error" : "team-rename-error");
    } else if (fall === "nicht-berechtigt") {
      setAlert(dialog, "team-rename-not-permitted");
    } else if (fall === "laden") {
      if (kind === "anlegen") p.input.value = "Sommerfest";
      setBusy(dialog, true);
      // Ohne Screenshot-Modus endet das Speichern, sonst säße man beim Durchklicken im gesperrten Dialog fest.
      if (document.documentElement.dataset.steuerung !== "aus") setTimeout(() => dialog.open && setBusy(dialog, false), BUSY_DEMO_MS);
    }
    if (fall) p.input.blur();
  }

  function setMenu(name, open) {
    for (const menu of $$("[data-menu]")) {
      const isTarget = menu.dataset.menu === name;
      const shouldOpen = isTarget && open;
      menu.hidden = !shouldOpen;
      for (const trigger of $$(`[data-menu-trigger='${menu.dataset.menu}']`)) trigger.setAttribute("aria-expanded", String(shouldOpen));
    }
    document.documentElement.dataset.openMenu = open ? name : "";
  }

  // Mehrere Auslöser je Menü, je Breite ist nur einer sichtbar.
  const isVisible = (el) => el.getClientRects().length > 0;

  function closeMenus(returnFocus) {
    const open = document.documentElement.dataset.openMenu;
    setMenu(null, false);
    if (!returnFocus || !open) return;
    const used = state.menuTrigger && isVisible(state.menuTrigger) ? state.menuTrigger : null;
    (used ?? $$(`[data-menu-trigger='${open}']`).find(isVisible))?.focus();
  }

  let firstRender = true;

  function render() {
    const { route, params } = parseHash();
    if (params.has("env")) state.env = params.get("env") === "staging" ? "staging" : "produktion";
    const root = document.documentElement;
    root.dataset.env = state.env;
    root.dataset.auth = route === "start" ? "out" : "in";
    for (const brand of $$("a.brand")) brand.setAttribute("href", route === "start" ? "#/start" : "#/termine");
    root.dataset.route = route;

    for (const view of $$("[data-view]")) {
      const match = view.dataset.view === route || (view.dataset.view === "platzhalter" && view.dataset.for?.split(" ").includes(route));
      view.hidden = !match;
    }
    const placeholder = $("[data-view='platzhalter']");
    if (placeholder && !placeholder.hidden) {
      const link = $(`[data-nav='${route}']`);
      $("[data-slot='title']", placeholder).textContent = link?.dataset.label ?? "";
      const icon = $("[data-slot='icon']", placeholder);
      if (icon && link) {
        icon.replaceChildren();
        icon.dataset.icon = $("svg[data-icon]", link)?.dataset.icon ?? "sparkles";
        hydrateIcons(placeholder);
      }
    }

    for (const link of $$("[data-nav]")) {
      if (link.dataset.nav === route) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    }
    for (const group of $$("[data-nav-group]")) {
      group.toggleAttribute("data-contains-current", group.dataset.navGroup.split(" ").includes(route));
    }

    const heading = $(`[data-view]:not([hidden]) h1`);
    document.title = heading ? `${heading.textContent.trim()} · Chronos` : "Chronos";

    showTeamsState(params.get("teams") ?? "gefuellt");
    showNotice("umbenannt", params.get("meldung") === "umbenannt");
    showNotice("abgemeldet", params.get("meldung") === "abgemeldet");
    for (const el of $$("[data-login]")) el.hidden = el.dataset.login !== params.get("login");
    for (const el of $$("[data-login-default]")) el.hidden = params.has("login");

    for (const dialog of $$("dialog[open]")) dialog.close();
    const menu = params.get("menu");
    const menuExists = $$("[data-menu]").some((m) => m.dataset.menu === menu);
    setMenu(menuExists ? menu : null, menuExists);
    $(".proto")?.toggleAttribute("data-off", params.get("steuerung") === "aus");
    root.dataset.steuerung = params.get("steuerung") === "aus" ? "aus" : "an";
    if (params.has("dialog")) applyDialogCase(params.get("dialog"), params.get("fall"));
    syncProtoPanel();

    if (!firstRender && !params.has("dialog")) {
      root.toggleAttribute("data-view-changed", false);
      void root.offsetWidth;
      root.toggleAttribute("data-view-changed", true);
      $("main")?.focus({ preventScroll: true });
    }
    firstRender = false;
    window.scrollTo(0, 0);
  }

  const PROTO_LINKS = [
    ["Ansichten", [["Start (abgemeldet)", "#/start"], ["Start (angemeldet)", "#/termine"], ["Teams", "#/teams"], ["Terminfindungen (Platzhalter)", "#/terminfindungen"], ["Veranstaltungen (Platzhalter)", "#/veranstaltungen"], ["Nachrichten (Platzhalter)", "#/nachrichten"], ["Einstellungen (Platzhalter)", "#/einstellungen"]]],
    ["Menüs", [["Menü „Mehr“ offen", "#/termine?menu=mehr"], ["Konto-Menü offen", "#/termine?menu=konto"]]],
    ["Teamliste", [["Gefüllt mit Statusmeldung", "#/teams?meldung=umbenannt"], ["Leer", "#/teams?teams=leer"], ["Laden", "#/teams?teams=laden"], ["Fehler", "#/teams?teams=fehler"]]],
    ["Team anlegen", [["Normal", "#/teams?dialog=anlegen"], ["Feldfehler", "#/teams?dialog=anlegen&fall=feldfehler-leer"], ["Speichert", "#/teams?dialog=anlegen&fall=laden"], ["Fehlgeschlagen", "#/teams?dialog=anlegen&fall=fehler"]]],
    ["Team umbenennen", [["Normal", "#/teams?dialog=umbenennen"], ["Feldfehler", "#/teams?dialog=umbenennen&fall=feldfehler-lang"], ["Fehlgeschlagen", "#/teams?dialog=umbenennen&fall=fehler"], ["Nicht berechtigt", "#/teams?dialog=umbenennen&fall=nicht-berechtigt"]]],
    ["Anmeldung", [["Fehlgeschlagen", "#/start?login=fehlgeschlagen"], ["Abgelehnt", "#/start?login=abgelehnt"], ["Abgemeldet", "#/start?meldung=abgemeldet"]]],
  ];

  function buildProtoPanel() {
    const wrap = document.createElement("div");
    wrap.className = "proto";
    wrap.innerHTML = `
      <button type="button" class="proto-toggle" aria-expanded="false" aria-controls="proto-panel">Prototyp</button>
      <div class="proto-panel" id="proto-panel" hidden>
        <h2>Umgebung</h2>
        <label><input type="checkbox" data-proto="env"> Staging (Band über dem Logo)</label>
        <h2>Simulieren</h2>
        <label><input type="checkbox" data-proto="fails"> Speichern schlägt fehl</label>
        <label><input type="checkbox" data-proto="denied"> Umbenennen nicht berechtigt</label>
        ${PROTO_LINKS.map(([title, links]) => `<h2>${title}</h2>${links.map(([label, href]) => `<a href="${href}">${label}</a>`).join("")}`).join("")}
      </div>`;
    document.body.appendChild(wrap);
    const toggle = $(".proto-toggle", wrap);
    const panel = $(".proto-panel", wrap);
    toggle.addEventListener("click", () => {
      panel.hidden = !panel.hidden;
      toggle.setAttribute("aria-expanded", String(!panel.hidden));
    });
    $("[data-proto='env']", wrap).addEventListener("change", (e) => {
      state.env = e.target.checked ? "staging" : "produktion";
      document.documentElement.dataset.env = state.env;
    });
    $("[data-proto='fails']", wrap).addEventListener("change", (e) => (state.saveFails = e.target.checked));
    $("[data-proto='denied']", wrap).addEventListener("change", (e) => (state.notPermitted = e.target.checked));
  }

  function syncProtoPanel() {
    const env = $("[data-proto='env']");
    if (env) env.checked = state.env === "staging";
  }

  document.addEventListener("click", (event) => {
    // Der Sprunglink darf den Hash-Router nicht auslösen.
    if (event.target.closest("a.skip")) {
      event.preventDefault();
      $("main").focus();
      return;
    }
    const target = event.target.closest("[data-action], [data-menu-trigger]");
    const openMenu = document.documentElement.dataset.openMenu;
    if (openMenu && (!event.target.closest(`[data-menu='${openMenu}'], [data-menu-trigger]`) || event.target.closest("[data-menu] a"))) closeMenus(false);
    if (!target) return;

    if (target.dataset.menuTrigger) {
      const name = target.dataset.menuTrigger;
      const opening = document.documentElement.dataset.openMenu !== name;
      setMenu(name, opening);
      if (opening) {
        state.menuTrigger = target;
        $$(`[data-menu='${name}']`).filter(isVisible).map((menu) => $("a, button", menu))[0]?.focus();
      }
      return;
    }

    const action = target.dataset.action;
    if (action === "anlegen") {
      state.trigger = target;
      openDialog("anlegen");
    } else if (action === "umbenennen") {
      state.trigger = target;
      showNotice("umbenannt", false);
      openDialog("umbenennen", target.dataset.team);
    } else if (action === "schliessen") {
      target.closest("dialog")?.close();
      if (state.trigger?.isConnected) state.trigger.focus();
    } else if (action === "meldung-schliessen") {
      target.closest("[data-meldung]").hidden = true;
      $("[data-action='anlegen']")?.focus();
    } else if (action === "erneut") {
      showTeamsState("laden");
      setTimeout(() => {
        showTeamsState("gefuellt");
        const h1 = $("[data-view='teams'] h1");
        h1.setAttribute("tabindex", "-1");
        h1.focus();
      }, LOAD_MS);
    } else if (action === "anmelden") {
      event.preventDefault();
      location.hash = "#/termine";
    } else if (action === "abmelden") {
      event.preventDefault();
      location.hash = "#/start?meldung=abgemeldet";
    }
  });

  document.addEventListener("submit", (event) => {
    const dialog = event.target.closest("dialog[data-dialog]");
    if (!dialog) return;
    event.preventDefault();
    submitDialog(dialog);
  });

  // Verlässt der Fokus ein offenes Menü, schließt es; sonst landet er hinter Sheet und Abdunklung.
  document.addEventListener("focusin", (event) => {
    const open = document.documentElement.dataset.openMenu;
    if (open && !event.target.closest(`[data-menu='${open}'], [data-menu-trigger='${open}']`)) closeMenus(false);
  });

  // Während des Speicherns sind Abbrechen und Schließen gesperrt; Escape darf den Dialog dann auch nicht schließen.
  document.addEventListener(
    "cancel",
    (event) => {
      if (event.target.getAttribute("aria-busy") === "true") event.preventDefault();
    },
    true,
  );

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && document.documentElement.dataset.openMenu) closeMenus(true);
  });

  // Für richtungseigene Skripte wie richtung-a/termine.js.
  window.ChronosPrototyp = { hydrateIcons, parseHash, state };

  window.addEventListener("hashchange", render);

  document.addEventListener("DOMContentLoaded", () => {
    hydrateIcons();
    buildProtoPanel();
    renderTeams();
    render();
  });
})();

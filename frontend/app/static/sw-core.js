// Reine Funktionen des Service Workers. Eigene Datei, damit Vitest sie ohne Worker-Umgebung prüft
// und sw.js sie per importScripts lädt (kein Bundler, siehe ADR-008 Abschnitt 5).
(function (scope) {
  var MAX_TITLE = 100;
  var MAX_BODY = 300;

  var GENERIC = {
    de: { title: "Chronos", body: "Es gibt Neuigkeiten in Chronos." },
    en: { title: "Chronos", body: "There is news in Chronos." },
  };

  function pickLanguage(languages) {
    var list = languages || [];
    for (var i = 0; i < list.length; i++) {
      var primary = String(list[i]).toLowerCase().split("-")[0];
      if (primary === "de" || primary === "en") return primary;
    }
    return "de";
  }

  function text(value, max) {
    if (typeof value !== "string") return "";
    var trimmed = value.trim();
    return trimmed.length > max ? trimmed.slice(0, max) : trimmed;
  }

  // Gleiche Herkunft oder `/`: eine fremde Adresse in der Nutzlast darf keine Seite öffnen.
  function safeUrl(raw, origin) {
    if (typeof raw !== "string" || raw === "") return "/";
    try {
      var url = new URL(raw, origin);
      if (url.origin !== origin) return "/";
      // `/.//host` normalisiert zu `//host`, was beim Auflösen als fremder Host gilt.
      return (url.pathname.replace(/^\/{2,}/, "/") + url.search + url.hash);
    } catch (error) {
      return "/";
    }
  }

  // Leere oder kaputte Nutzlast ergibt den generischen Text, nie einen Fehler.
  function parsePush(raw, origin, languages) {
    var generic = GENERIC[pickLanguage(languages)];
    var data = null;
    try {
      data = raw ? JSON.parse(raw) : null;
    } catch (error) {
      data = null;
    }
    if (data === null || typeof data !== "object" || Array.isArray(data)) data = {};
    var title = text(data.title, MAX_TITLE);
    var body = text(data.body, MAX_BODY);
    if (title === "" && body === "") {
      title = generic.title;
      body = generic.body;
    } else if (title === "") {
      title = generic.title;
    }
    return { title: title, options: { body: body, data: { url: safeUrl(data.url, origin) } } };
  }

  scope.chronosSw = { parsePush: parsePush, safeUrl: safeUrl, pickLanguage: pickLanguage };
})(self);

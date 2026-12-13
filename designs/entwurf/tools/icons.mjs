// Schreibt gemeinsam/icons.js mit den Lucide-Symbolen der Prototypen, gelesen aus frontend/node_modules/@lucide/svelte.
//   (cd frontend && npm ci) && node designs/entwurf/tools/icons.mjs
// Ein klassisches Skript statt eines Moduls, weil Chrome Module über file:// nicht lädt.

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ENTWURF = join(dirname(fileURLToPath(import.meta.url)), "..");
const LUCIDE = join(ENTWURF, "..", "..", "frontend", "node_modules", "@lucide", "svelte");

// Die erste Gruppe steht in K-012 Abschnitt 5, die zweite (Navigation) und dritte (Ausblick Termine) sind neu und im README begründet.
const ICONS = [
  ["info", "circle-check", "triangle-alert", "circle-x", "x", "circle-user", "plus", "check", "pencil", "refresh-cw"],
  ["calendar", "vote", "tent", "users", "message-circle", "settings", "ellipsis", "layout-grid", "log-out", "log-in", "chevron-right", "arrow-right", "sparkles"],
  ["map-pin", "clock", "flag", "contrast", "hourglass", "send", "chevron-left", "calendar-plus", "ban"],
].flat();

// Lucide 1.x führt einige Namen nur noch als Alias; K-012 nennt den alten Namen.
const FILES = { "triangle-alert": "triangle-exclamation-point" };

const version = JSON.parse(readFileSync(join(LUCIDE, "package.json"), "utf8")).version;
const data = {};
for (const name of ICONS) {
  const source = readFileSync(join(LUCIDE, "dist", "icons", `${FILES[name] ?? name}.svelte`), "utf8");
  const match = /__iconData = (\{.*?\});\n/.exec(source);
  if (!match) throw new Error(`No icon data in ${name}.svelte`);
  data[name] = JSON.parse(match[1]).node;
}

writeFileSync(
  join(ENTWURF, "gemeinsam", "icons.js"),
  [
    `// Erzeugt von designs/entwurf/tools/icons.mjs aus @lucide/svelte ${version} (ISC, Lizenz in LICENSE-lucide.txt). Nicht von Hand ändern.`,
    `window.CHRONOS_ICONS = ${JSON.stringify(data)};`,
    "",
  ].join("\n"),
);
console.log(`${ICONS.length} Symbole aus Lucide ${version}`);

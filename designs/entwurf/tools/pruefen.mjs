// Prüft beide Prototypen in 320, 768 und 1280 px, hell und dunkel, und legt Screenshots in screens/ ab.
//
//   (cd frontend && npm ci && npx playwright install chromium)
//   node designs/entwurf/tools/pruefen.mjs                 Prüfung und Screenshots
//   node designs/entwurf/tools/pruefen.mjs --ohne-screens  nur Prüfung
//   node designs/entwurf/tools/pruefen.mjs --nur richtung-a --ansicht teams-leer
//
// Geprüft wird je Ansicht: kein horizontales Scrollen (scrollWidth <= clientWidth), keine Anfrage außerhalb des
// lokalen Servers, keine Konsolenfehler; dazu einmal je Richtung das Öffnen über file:// und ein Durchklicken
// (Anmelden, Navigation, Menü mit Escape, Dialog mit Feldfehler und Anlegen, in A die Antwort im Ausblick Termine,
// Sprunglink) in 320 und 1280 px.

import { createServer } from "node:http";
import { createRequire } from "node:module";
import { readFileSync, writeFileSync, mkdirSync, existsSync, rmSync, statSync } from "node:fs";
import { dirname, extname, join, normalize } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ENTWURF = join(dirname(fileURLToPath(import.meta.url)), "..");
const require = createRequire(join(ENTWURF, "..", "..", "frontend", "package.json"));
const { chromium } = require("@playwright/test");

const args = process.argv.slice(2);
const option = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const withScreens = !args.includes("--ohne-screens");

const DIRECTIONS = (option("--nur") ?? "richtung-a,richtung-b").split(",");
const WIDTHS = [
  { width: 320, height: 640 },
  { width: 768, height: 1024 },
  { width: 1280, height: 800 },
];
const MODES = ["hell", "dunkel"];

// Name, Adresse, Beschreibung, nur bis zu dieser Breite (Menüs, die es auf dem Desktop nicht gibt), nur für diese Richtung.
const VIEWS = [
  ["start-abgemeldet", "#/start", "Startseite für Abgemeldete mit Claim"],
  ["start-anmeldung-fehlgeschlagen", "#/start?login=fehlgeschlagen", "Startseite nach fehlgeschlagener Anmeldung"],
  ["start-angemeldet", "#/termine", "Startseite für Angemeldete (Bereich Termine), ohne Claim"],
  ["navigation-mehr", "#/termine?menu=mehr", "Menü „Mehr“ geöffnet", 768],
  ["navigation-konto", "#/termine?menu=konto", "Konto-Menü geöffnet"],
  ["platzhalter", "#/veranstaltungen", "Kommender Bereich als Platzhalter"],
  ["teams-gefuellt", "#/teams?meldung=umbenannt", "Teamliste gefüllt, mit Statusmeldung"],
  ["teams-leer", "#/teams?teams=leer", "Teamliste leer"],
  ["teams-laden", "#/teams?teams=laden", "Teamliste lädt"],
  ["teams-fehler", "#/teams?teams=fehler", "Teamliste mit Ladefehler"],
  ["dialog-anlegen", "#/teams?dialog=anlegen", "Dialog „Team anlegen“"],
  ["dialog-anlegen-feldfehler", "#/teams?dialog=anlegen&fall=feldfehler-leer", "„Team anlegen“ mit Feldfehler"],
  ["dialog-anlegen-fehler", "#/teams?dialog=anlegen&fall=fehler", "„Team anlegen“, Speichern fehlgeschlagen"],
  ["dialog-umbenennen-feldfehler", "#/teams?dialog=umbenennen&fall=feldfehler-lang", "„Team umbenennen“ mit Feldfehler"],
  ["dialog-umbenennen-nicht-berechtigt", "#/teams?dialog=umbenennen&fall=nicht-berechtigt", "„Team umbenennen“, nicht berechtigt"],
  ["staging-angemeldet", "#/termine?env=staging", "Logo mit Staging-Band, angemeldet"],
  ["staging-abgemeldet", "#/start?env=staging", "Logo mit Staging-Band, abgemeldet"],
  ["ausblick-termine", "#/termine?ausblick=termine", "Ausblick: Termine mit „Als Nächstes“ und Agenda", null, "richtung-a"],
  ["ausblick-termin", "#/termin?id=leiterrunde", "Ausblick: Termin-Detail mit Antwort, Antworten und Nachrichten", null, "richtung-a"],
  ["ausblick-termin-zeitweise", "#/termin?id=inventur", "Ausblick: Antwort „zeitweise“ mit Angabe", null, "richtung-a"],
  ["ausblick-termin-abgesagt", "#/termin?id=kassenpruefung", "Ausblick: abgesagter Termin", null, "richtung-a"],
  ["ausblick-frist", "#/termin?id=anmeldeschluss", "Ausblick: Frist ohne Rückmeldung", null, "richtung-a"],
  ["ausblick-anlegen", "#/termine?ausblick=termine&termin=anlegen", "Ausblick: Termin anlegen", null, "richtung-a"],
  ["ausblick-anlegen-feldfehler", "#/termine?ausblick=termine&termin=anlegen&fall=feldfehler", "Ausblick: Termin anlegen mit Feldfehlern", null, "richtung-a"],
].filter(([name]) => !option("--ansicht") || name === option("--ansicht"));

const TYPES = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".json": "application/json" };

function serve() {
  const server = createServer((req, res) => {
    let path;
    try {
      path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^(\.\.[/\\])+/, "");
    } catch {
      res.writeHead(400).end();
      return;
    }
    const file = join(ENTWURF, path);
    if (!file.startsWith(ENTWURF) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" });
    res.end(readFileSync(file));
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

function watch(page, origin, problems, label) {
  page.on("console", (msg) => {
    if (msg.type() === "error") problems.push(`${label}: Konsolenfehler: ${msg.text()}`);
  });
  page.on("pageerror", (err) => problems.push(`${label}: Skriptfehler: ${err.message}`));
  page.on("request", (req) => {
    const url = req.url();
    if (!url.startsWith(origin) && !url.startsWith("data:") && !url.startsWith("file:")) problems.push(`${label}: Anfrage nach außen: ${url}`);
  });
}

async function clickThrough(page, problems, label) {
  const fail = (what) => problems.push(`${label}: ${what}`);
  const visible = (selector) => page.locator(selector).locator("visible=true").first();
  const pageShown = () => page.evaluate(() => !document.documentElement.hidden && document.body.offsetHeight > 0);

  await visible("main [data-action='anmelden']").click();
  await page.locator("[data-view='termine']").waitFor({ state: "visible", timeout: 2000 }).catch(() => {});
  if (!(await page.evaluate(() => location.hash)).startsWith("#/termine")) fail("Anmelden führt nicht zu #/termine");
  if (!(await pageShown())) fail("Seite nach Anmelden leer");

  await visible("[data-nav='teams']").click();
  await page.locator("[data-view='teams']").waitFor({ state: "visible", timeout: 2000 }).catch(() => fail("Navigation zu Teams zeigt die Teamliste nicht"));

  await visible("[data-menu-trigger='konto']").click();
  if ((await page.locator("[data-menu='konto']").locator("visible=true").count()) !== 1) fail("Konto-Menü öffnet nicht");
  if (!(await page.evaluate(() => document.activeElement?.closest("[data-menu]") !== null))) fail("Fokus nicht im geöffneten Menü");
  await page.keyboard.press("Escape");
  if ((await page.locator("[data-menu='konto']").locator("visible=true").count()) !== 0) fail("Escape schließt das Menü nicht");
  if (!(await page.evaluate(() => document.activeElement?.matches("[data-menu-trigger='konto']")))) fail("Escape gibt den Fokus nicht an den Auslöser zurück");
  if (!(await pageShown())) fail("Seite nach Menü leer");

  await visible("[data-action='anlegen']").click();
  const dialog = page.locator("dialog[data-dialog='anlegen']");
  await dialog.locator("[data-submit]").click();
  if (!(await dialog.locator("[data-field-error]").isVisible())) fail("Feldfehler bei leerem Namen fehlt");
  await dialog.locator("[data-field='name']").fill("Testteam Prüfung");
  await dialog.locator("[data-submit]").click();
  await page.waitForTimeout(900);
  if (await dialog.evaluate((d) => d.open)) fail("Dialog schließt nach dem Anlegen nicht");
  if (!(await page.locator("[data-team-list]").innerText()).includes("Testteam Prüfung")) fail("Neues Team fehlt in der Liste");

  if (await page.locator("[data-termin-next]").count()) {
    await page.evaluate(() => (location.hash = "#/termine?ausblick=termine"));
    await page.locator("[data-termin-next] [data-answer='zugesagt']").click();
    if ((await page.locator("[data-termin-next] [data-answer='zugesagt']").getAttribute("aria-pressed")) !== "true") fail("Ausblick: Zusagen wird nicht gewählt");
    if (!(await page.locator("[data-termin-agenda] .event").first().innerText()).includes("Zugesagt")) fail("Ausblick: Agenda zeigt die neue Antwort nicht");

    await page.evaluate(() => (location.hash = "#/termin?id=leiterrunde"));
    const detailAnswer = page.locator("[data-view='termin'] [data-answer='abgesagt']");
    await detailAnswer.click();
    if (!(await page.evaluate(() => document.activeElement?.closest("[data-view='termin']") && document.activeElement.dataset.answer === "abgesagt"))) fail("Ausblick: Fokus bleibt nach der Antwort im Detail nicht auf dem Knopf");

    await page.evaluate(() => (location.hash = "#/termin?id=anmeldeschluss"));
    await page.locator("[data-termin-edit]").click();
    await page.locator("dialog[data-termin-dialog] .kind-tile").first().click();
    await page.locator("dialog[data-termin-dialog] [data-termin-field='titel']").fill("Anmeldeschluss verlängert");
    await page.locator("dialog[data-termin-dialog] [data-submit]").click();
    await page.waitForTimeout(100);
    if ((await page.locator("[data-view='termin'] h1").innerText()) !== "Anmeldeschluss verlängert") fail("Ausblick: Bearbeiten zeigt den neuen Titel nicht");
    if (!(await page.locator("[data-view='termin'] [data-answer='zugesagt']").count())) fail("Ausblick: Frist als Treffen hat keine Antwortknöpfe");
    if (!(await page.locator("[data-view='termin']").innerText()).includes("Freitag, 18. Dezember")) fail("Ausblick: Bearbeiten verändert das Datum");
  }

  const before = await page.evaluate(() => location.hash);
  await page.locator("a.skip").focus();
  await page.keyboard.press("Enter");
  if ((await page.evaluate(() => location.hash)) !== before) fail("Sprunglink wechselt die Ansicht");
  if (!(await page.evaluate(() => document.activeElement?.id === "inhalt"))) fail("Sprunglink setzt den Fokus nicht auf den Inhalt");
}

async function settle(page) {
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(60);
}

const server = await serve();
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch();
const problems = [];
const shots = [];

for (const direction of DIRECTIONS) {
  const outDir = join(ENTWURF, "screens", direction);
  if (withScreens && !option("--ansicht")) rmSync(outDir, { recursive: true, force: true });
  mkdirSync(outDir, { recursive: true });

  {
    const context = await browser.newContext({ viewport: WIDTHS[0] });
    const page = await context.newPage();
    watch(page, "file://", problems, `${direction} file://`);
    await page.goto(`${pathToFileURL(join(ENTWURF, direction, "index.html")).href}#/teams`);
    await settle(page);
    const ok = await page.evaluate(() => document.querySelectorAll("svg[data-icon] > *").length > 0 && document.querySelectorAll("[data-team-list] li").length > 0);
    if (!ok) problems.push(`${direction} file://: Symbole oder Teamliste fehlen`);
    await context.close();
  }

  for (const size of [WIDTHS[0], WIDTHS[2]]) {
    const context = await browser.newContext({ viewport: size, reducedMotion: "reduce" });
    const page = await context.newPage();
    page.setDefaultTimeout(3000);
    const label = `${direction} ${size.width} Durchklicken`;
    watch(page, origin, problems, label);
    await page.goto(`${origin}/${direction}/index.html#/start?steuerung=aus`);
    await settle(page);
    await clickThrough(page, problems, label).catch((err) => problems.push(`${label}: abgebrochen: ${err.message.split("\n")[0]}`));
    await context.close();
  }

  for (const size of WIDTHS) {
    for (const mode of MODES) {
      const context = await browser.newContext({ viewport: size, colorScheme: mode === "hell" ? "light" : "dark", reducedMotion: "reduce" });
      for (const [name, hash, , maxWidth, onlyDirection] of VIEWS) {
        if (maxWidth && size.width > maxWidth) continue;
        if (onlyDirection && onlyDirection !== direction) continue;
        const label = `${direction} ${size.width} ${mode} ${name}`;
        const page = await context.newPage();
        watch(page, origin, problems, label);
        const sep = hash.includes("?") ? "&" : "?";
        await page.goto(`${origin}/${direction}/index.html${hash}${sep}steuerung=aus`);
        await settle(page);
        const overflow = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, client: document.documentElement.clientWidth }));
        if (overflow.scroll > overflow.client) problems.push(`${label}: horizontales Scrollen (${overflow.scroll} > ${overflow.client})`);
        if (withScreens) {
          const file = `${name}-${size.width}-${mode}.png`;
          // Ganze Seite, aber mit Fenster in voller Höhe statt fullPage: so stehen fest positionierte Leisten unten.
          const height = await page.evaluate(() => document.documentElement.scrollHeight);
          if (height > size.height) {
            await page.setViewportSize({ width: size.width, height });
            await settle(page);
          }
          await page.screenshot({ path: join(outDir, file) });
          shots.push({ direction, name, width: size.width, mode, file });
        }
        await page.close();
      }
      await context.close();
    }
  }
}

await browser.close();
server.close();

if (withScreens && !option("--ansicht") && !option("--nur")) {
  const rows = VIEWS.map(([name, , description]) => {
    const cells = DIRECTIONS.filter((direction) => shots.some((s) => s.direction === direction && s.name === name)).map((direction) => {
      const images = shots
        .filter((s) => s.direction === direction && s.name === name)
        .map((s) => `<figure><a href="${direction}/${s.file}"><img src="${direction}/${s.file}" alt="${description}, ${s.width} px, ${s.mode}" loading="lazy"></a><figcaption>${s.width} px, ${s.mode}</figcaption></figure>`)
        .join("");
      return `<div class="cell"><h3>${direction === "richtung-a" ? "A „Lagerfeuer“" : "B „Kompass“"}</h3>${images}</div>`;
    });
    return `<section><h2>${description}</h2><p><code>${name}</code></p>${cells.join("")}</section>`;
  });
  writeFileSync(
    join(ENTWURF, "screens", "index.html"),
    `<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Screenshots des Designentwurfs</title>
<style>
  body { margin: 0; padding: 16px; font-family: system-ui, sans-serif; background: Canvas; color: CanvasText; }
  section { margin-bottom: 48px; }
  .cell { display: flex; flex-wrap: wrap; gap: 12px; align-items: flex-start; margin-bottom: 16px; }
  .cell h3 { flex-basis: 100%; margin: 8px 0 0; }
  figure { margin: 0; }
  img { display: block; max-height: 360px; max-width: 100%; border: 1px solid GrayText; }
  figcaption { font-size: 12px; }
</style>
</head>
<body>
<h1>Screenshots des Designentwurfs</h1>
<p>Erzeugt von <code>designs/entwurf/tools/pruefen.mjs</code>. Breiten 320, 768 und 1280 px, hell und dunkel; Bewegung reduziert, Prototyp-Steuerung ausgeblendet.</p>
${rows.join("\n")}
</body>
</html>
`,
  );
}

if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`OK: ${DIRECTIONS.join(", ")}; ${VIEWS.length} Ansichten (davon ${VIEWS.filter((v) => v[4]).length} nur für eine Richtung), 3 Breiten, 2 Modi${withScreens ? `, ${shots.length} Screenshots` : ""}`);

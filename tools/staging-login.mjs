#!/usr/bin/env node
// Meldet einen Testbenutzer über Keycloak an staging an und schreibt den Browserzustand (Cookies)
// in eine Datei, die Playwright als `storageState` lädt. Das Passwort liest nur dieses Skript;
// Aufrufer und Agenten bekommen den Pfad der Zustandsdatei, nie das Passwort.
//
// Aufruf: node tools/staging-login.mjs <benutzer> [Zielpfad]
// Zugangsdaten: Datei $CHRONOS_STAGING_CREDENTIALS (Standard ~/.config/chronos/staging-credentials.json,
// Rechte 0600, außerhalb des Repositorys): {"url":"https://…","users":{"user_a":"…","user_b":"…"}}
import { createRequire } from "node:module";
import { chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const user = process.argv[2];
if (!user) fail("Aufruf: node tools/staging-login.mjs <benutzer> [Zielpfad]");

const credentialsPath =
  process.env.CHRONOS_STAGING_CREDENTIALS ?? join(homedir(), ".config", "chronos", "staging-credentials.json");
const stateDir = join(process.env.XDG_CACHE_HOME ?? join(homedir(), ".cache"), "chronos");
const target = process.argv[3] ?? join(stateDir, `staging-${user}.json`);

if (!existsSync(credentialsPath)) fail(`Zugangsdatei fehlt: ${credentialsPath}`);
if ((statSync(credentialsPath).mode & 0o077) !== 0) {
  fail(`Rechte der Zugangsdatei zu offen, bitte: chmod 600 ${credentialsPath}`);
}
const { url, users } = JSON.parse(readFileSync(credentialsPath, "utf8"));
const password = users?.[user];
if (!url || typeof password !== "string") fail(`Kein Eintrag für Benutzer "${user}" (oder url) in der Zugangsdatei`);
const base = new URL(url).origin;

let chromium;
try {
  const require = createRequire(new URL("../frontend/package.json", import.meta.url));
  ({ chromium } = require("@playwright/test"));
} catch {
  fail("Playwright fehlt: im Ordner frontend/ `npm ci` und `npx playwright install chromium` ausführen");
}

const browser = await chromium.launch();
try {
  const context = await browser.newContext({ baseURL: base });
  const page = await context.newPage();
  await page.goto("/auth/login?return_to=/");
  await page.locator("#username, input[name='username']").first().fill(user);
  await page.locator("#password, input[name='password']").first().fill(password);
  await page.locator("#kc-login, button[type='submit'], input[type='submit']").first().click();
  await page.waitForURL((current) => current.origin === base, { timeout: 30_000 });
  const response = await context.request.get("/api/v1/session");
  const body = response.ok() ? await response.json() : null;
  if (body?.authenticated !== true) fail(`Anmeldung als ${user} gescheitert (Sitzung nicht angemeldet, Status ${response.status()})`);
  mkdirSync(dirname(target), { recursive: true, mode: 0o700 });
  await context.storageState({ path: target });
  chmodSync(target, 0o600);
} catch (error) {
  // Keine Seiteninhalte oder Eingaben ausgeben, nur die Art des Fehlers.
  fail(`Anmeldung als ${user} gescheitert: ${error?.name ?? "Fehler"}`);
} finally {
  await browser.close();
}
console.log(target);

function fail(message) {
  console.error(message);
  process.exit(1);
}

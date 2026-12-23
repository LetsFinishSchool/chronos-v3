import { expect, test } from "@playwright/test";
import { mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";

test.use({ serviceWorkers: "allow" });

async function registered(page: import("@playwright/test").Page) {
  await page.goto("/");
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  // Erst wenn der Worker die Seite steuert, greift der fetch-Handler.
  await page.reload();
  await expect.poll(() => page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);
}

test("sw.js wird mit no-cache und Service-Worker-Allowed ausgeliefert", async ({ request }) => {
  const response = await request.get("/sw.js");
  expect(response.status()).toBe(200);
  expect(response.headers()["cache-control"]).toBe("no-cache");
  expect(response.headers()["service-worker-allowed"]).toBe("/");
  expect(response.headers()["content-type"]).toContain("javascript");
});

test("die Seite registriert den Service Worker, im Cache liegt nur offline.html", async ({ page }) => {
  await mockSession(page, { authenticated: false });
  await registered(page);
  const scope = await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.scope);
  expect(new URL(scope!).pathname).toBe("/");
  const cached = await page.evaluate(async () => {
    const entries: string[] = [];
    for (const name of await caches.keys()) {
      for (const request of await (await caches.open(name)).keys()) entries.push(new URL(request.url).pathname);
    }
    return entries;
  });
  expect(cached).toEqual(["/offline.html"]);
});

for (const [locale, title, retry] of [
  ["de-DE", "Keine Verbindung", "Erneut versuchen"],
  ["en-GB", "No connection", "Try again"],
] as const) {
  test.describe(`Offline-Navigation (${locale})`, () => {
    test.use({ locale });

    test("zeigt offline.html, barrierefrei", async ({ page, context }) => {
      await mockSession(page, { authenticated: false });
      await registered(page);
      await context.setOffline(true);
      await page.goto("/termine");
      await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
      await expect(page.getByRole("button", { name: retry })).toBeVisible();
      await expectNoA11yViolations(page);
      await context.setOffline(false);
    });
  });
}

test("offline.html ist auch direkt ohne Worker barrierefrei", async ({ page }) => {
  await page.goto("/offline.html");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expectNoA11yViolations(page);
});

test("das Manifest ist verlinkt, erreichbar und seine Symbole sind vorhanden", async ({ page, request }) => {
  await page.goto("/");
  const href = await page.locator('link[rel="manifest"]').getAttribute("href");
  const response = await request.get(new URL(href!, page.url()).href);
  expect(response.status()).toBe(200);
  const manifest = await response.json();
  expect(manifest).toMatchObject({ name: "Chronos", short_name: "Chronos", display: "standalone" });
  for (const icon of manifest.icons as { src: string; type: string }[]) {
    const image = await request.get(icon.src);
    expect(image.status()).toBe(200);
    expect(image.headers()["content-type"]).toBe(icon.type);
  }
});

test("der Browser meldet am Manifest keine Fehler und keine Installationshindernisse", async ({ page, context }) => {
  await mockSession(page, { authenticated: false });
  await page.goto("/");
  const client = await context.newCDPSession(page);
  const manifest = await client.send("Page.getAppManifest");
  expect(manifest.errors).toEqual([]);
  expect(manifest.url).toMatch(/\/manifest\.webmanifest$/);
  // Auf http://127.0.0.1 gilt die Seite als sicherer Kontext; sonst fehlte die Installierbarkeit schon deshalb.
  const { installabilityErrors } = await client.send("Page.getInstallabilityErrors");
  expect(installabilityErrors.map((error) => error.errorId)).toEqual([]);
});

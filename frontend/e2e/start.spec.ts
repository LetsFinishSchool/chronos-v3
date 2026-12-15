import { expect, test, type Page } from "@playwright/test";
import { mockSession, TEXTS, type Locale } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";

const CLAIMS = {
  "de-DE": "Termine im Leitungsteam planen und Rückmeldungen einholen.",
  "en-GB": "Plan appointments with your leadership team and collect responses.",
} as const;

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

test("Startseite zeigt die Überschrift", async ({ page }) => {
  await mockSession(page, { authenticated: false });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Chronos" })).toBeVisible();
});

test("das Favicon ist gesetzt und wird ausgeliefert", async ({ page, request }) => {
  await page.goto("/");
  const href = await page.locator('link[rel="icon"]').getAttribute("href");
  // Der Browser meldet je nach Zeitpunkt die Adresse relativ oder bereits aufgelöst.
  expect(new URL(href!, page.url()).pathname).toBe("/favicon.svg");
  const response = await request.get(href!);
  expect(response.status()).toBe(200);
  expect(response.headers()["content-type"]).toContain("image/svg+xml");
});

test.describe("Startseite für Abgemeldete", () => {
  test("der Claim steht nur hier: abgemeldet auf /, nicht angemeldet und nicht auf anderen Seiten", async ({ page }) => {
    const claim = page.getByText(CLAIMS["de-DE"]);

    await mockSession(page, { authenticated: false });
    await page.goto("/");
    await expect(claim).toBeVisible();

    await page.unroute("**/api/v1/session");
    await mockSession(page, { authenticated: true });
    await page.goto("/");
    await expect(page.getByRole("navigation", { name: "Hauptnavigation" })).toBeVisible();
    await expect(claim).toHaveCount(0);

    await page.goto("/teams");
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(claim).toHaveCount(0);
  });

  test("Anmelden ist ein Link mit Rückkehrpfad und steht nur einmal da", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/");
    const login = page.getByRole("link", { name: "Anmelden" });
    await expect(login).toHaveCount(1);
    await expect(login).toHaveAttribute("href", "/auth/login?return_to=%2F");
  });

  test("die drei Karten sind dekorativ und für Hilfstechnik unsichtbar", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/");
    const art = page.locator(".art");
    await expect(art).toHaveAttribute("aria-hidden", "true");
    await expect(art.locator(".card")).toHaveCount(3);
    await expect(page.locator(".glow")).toHaveAttribute("aria-hidden", "true");
  });

  test("die Karten schweben ohne Einstellung, bei reduzierter Bewegung stehen sie still", async ({ page }) => {
    const animationNames = () =>
      page.locator(".card").evaluateAll((cards) => cards.map((card) => getComputedStyle(card).animationName));

    await mockSession(page, { authenticated: false });
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await page.goto("/");
    await expect(page.locator(".card")).toHaveCount(3);
    for (const name of await animationNames()) expect(name).not.toBe("none");

    await page.emulateMedia({ reducedMotion: "reduce" });
    for (const name of await animationNames()) expect(name).toBe("none");
  });

  test.describe("mit reduzierter Bewegung von Anfang an", () => {
    test.use({ reducedMotion: "reduce" });

    test("keine Animation läuft", async ({ page }) => {
      await mockSession(page, { authenticated: false });
      await page.goto("/");
      await expect(page.locator(".card")).toHaveCount(3);
      expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
    });
  });

  for (const width of [320, 768, 1280]) {
    test(`kein horizontales Scrollen bei ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await mockSession(page, { authenticated: false });
      await page.goto("/?login=failed");
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      await noHorizontalScroll(page);
    });
  }

  test("der Inhalt ist auf breiten Bildschirmen begrenzt und mittig", async ({ page }) => {
    await page.setViewportSize({ width: 1800, height: 900 });
    await mockSession(page, { authenticated: false });
    await page.goto("/");
    const box = (await page.locator(".inner").boundingBox())!;
    expect(box.width).toBeLessThanOrEqual(1040);
    expect(Math.abs(box.x - (1800 - box.x - box.width))).toBeLessThanOrEqual(1);
  });

  test("die Überschrift ist unter 768 px kompakt, darüber groß", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    // Die Ladehülle aus app.html hat ebenfalls eine h1; erst die der Seite im `main` zählt.
    const size = () => page.locator("main h1").evaluate((h) => getComputedStyle(h).fontSize);
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto("/");
    await expect.poll(size).toBe("40px");
    await page.setViewportSize({ width: 1024, height: 800 });
    await expect.poll(size).toBe("48px");
  });

  for (const locale of ["de-DE", "en-GB"] as Locale[]) {
    test.describe(locale, () => {
      test.use({ locale });
      const text = TEXTS[locale];

      for (const scheme of ["light", "dark"] as const) {
        test(`axe ohne Verstöße (${scheme}), Claim und Hinweise`, async ({ page }) => {
          await page.emulateMedia({ colorScheme: scheme });
          await mockSession(page, { authenticated: false });
          await page.goto("/");
          await expect(page.getByText(CLAIMS[locale])).toBeVisible();
          await expectNoA11yViolations(page);

          await page.goto("/?login=failed");
          await expect(page.getByRole("alert")).toHaveText(text.failed);
          await expect(page.getByRole("link", { name: text.relogin })).toBeVisible();
          await expectNoA11yViolations(page);

          await page.goto("/?login=denied");
          await expect(page.getByRole("alert")).toHaveText(text.denied);
          await expectNoA11yViolations(page);
        });
      }
    });
  }
});

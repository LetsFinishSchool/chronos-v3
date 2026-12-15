import { expect, test } from "@playwright/test";
import { expectNoA11yViolations } from "../support/axe";
import { mockInstance, mockSession } from "../support/auth";

const PAGE = "/session.html";
const BAND = { "de-DE": "Staging", "en-GB": "Staging" } as const;

// Die Kopfzeile mit dem Logo gibt es für Angemeldete nur unter 768 px.
test.use({ viewport: { width: 390, height: 800 } });

for (const locale of ["de-DE", "en-GB"] as const) {
  test.describe(`Logo und Staging-Band, ${locale}`, () => {
    test.use({ locale });

    test("mit label staging erscheint das Band über dem Logo", async ({ page }) => {
      await mockSession(page, { authenticated: true });
      await mockInstance(page, "staging");
      await page.goto(PAGE);

      const header = page.getByRole("banner");
      await expect(header.getByText(BAND[locale], { exact: true })).toBeVisible();
      await expect(header.getByRole("img", { name: "Chronos" })).toBeVisible();
      const band = await header.getByText(BAND[locale], { exact: true }).boundingBox();
      const logo = await header.getByRole("img", { name: "Chronos" }).boundingBox();
      expect(band!.y + band!.height).toBeLessThanOrEqual(logo!.y);
      await expectNoA11yViolations(page);
    });

    test("mit label null erscheint kein Band", async ({ page }) => {
      await mockSession(page, { authenticated: true });
      await mockInstance(page, null);
      await page.goto(PAGE);

      await expect(page.getByRole("banner").getByRole("img", { name: "Chronos" })).toBeVisible();
      await expect(page.getByText(BAND[locale], { exact: true })).toHaveCount(0);
    });
  });
}

test("ein Fehler beim Laden der Kennzeichnung heißt kein Band", async ({ page }) => {
  await mockSession(page, { authenticated: true });
  await page.route("**/api/v1/instance", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {}, correlation_id: "t" } }));
  await page.goto(PAGE);

  await expect(page.getByRole("banner").getByRole("img", { name: "Chronos" })).toBeVisible();
  await expect(page.getByText("Staging", { exact: true })).toHaveCount(0);
});

for (const [scheme, file] of [
  ["light", "logo-hell.svg"],
  ["dark", "logo-dunkel.svg"],
] as const) {
  test(`im ${scheme === "light" ? "hellen" : "dunklen"} Modus lädt das Logo ${file}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await mockSession(page, { authenticated: true });
    await mockInstance(page, null);
    await page.goto(PAGE);

    const logo = page.getByRole("banner").getByRole("img", { name: "Chronos" });
    await expect(logo).toBeVisible();
    await expect.poll(() => logo.evaluate((img: HTMLImageElement) => img.currentSrc)).toContain(`/${file}`);
    await expect.poll(() => logo.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
  });
}

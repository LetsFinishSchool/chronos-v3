import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { baseURL, createFixture } from "./support/appointment-detail";
import { expectNoA11yViolations } from "./support/axe";

const LANGUAGES = [
  { locale: "de-DE", more: /^Weitere Aktionen/, item: /^Löschen/, dialog: /löschen\?$/, submit: "Termin löschen", notice: "Termin gelöscht", gone: "Termin nicht gefunden" },
  { locale: "en-GB", more: /^More actions/, item: /^Delete/, dialog: /^Delete appointment/, submit: "Delete appointment", notice: "Appointment deleted", gone: "Appointment not found" },
] as const;

for (const language of LANGUAGES) {
  test.describe(`Barrierefreiheit von Termin löschen, ${language.locale}`, () => {
    test.use({ locale: language.locale });

    test("Menü, Dialog (geplant, entfallend, 320 px), Liste mit Meldung und gelöschter Termin: axe ohne Verstöße", async ({ page, request }) => {
      const fixture = await createFixture(request);
      const done = await createFixture(request);
      try {
        await cancelAppointmentViaApi(request, baseURL, done.id);
        await page.goto(`/termine/${done.id}`);
        await page.getByRole("button", { name: language.more }).click();
        await page.getByRole("menuitem", { name: language.item }).click();
        await expect(page.getByRole("dialog", { name: language.dialog })).toBeVisible();
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");

        await page.goto(`/termine/${fixture.id}`);
        await page.getByRole("button", { name: language.more }).click();
        await expectNoA11yViolations(page);
        await page.getByRole("menuitem", { name: language.item }).click();
        await expect(page.getByRole("dialog", { name: language.dialog })).toBeVisible();
        await expectNoA11yViolations(page);
        await page.setViewportSize({ width: 320, height: 568 });
        await expectNoA11yViolations(page);

        await page.getByRole("dialog").getByRole("button", { name: language.submit }).click();
        await expect(page.getByRole("status").filter({ hasText: language.notice })).toBeVisible();
        await expectNoA11yViolations(page);

        await page.goto(`/termine/${fixture.id}`);
        await expect(page.getByRole("heading", { level: 1, name: language.gone })).toBeVisible();
        await expectNoA11yViolations(page);
      } finally {
        fixture.cleanup();
        done.cleanup();
      }
    });
  });
}


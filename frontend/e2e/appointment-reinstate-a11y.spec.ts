import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { baseURL, createFixture } from "./support/appointment-detail";
import { expectNoA11yViolations } from "./support/axe";

const LANGUAGES = [
  { locale: "de-DE", more: /^Weitere Aktionen/, item: /^Wieder stattfinden lassen/, dialog: /wieder stattfinden\?$/, submit: "Wieder stattfinden lassen", notice: "findet wieder statt" },
  { locale: "en-GB", more: /^More actions/, item: /^Take back cancellation/, dialog: /^Take back the cancellation/, submit: "Take back cancellation", notice: "taken back" },
] as const;

for (const language of LANGUAGES) {
  test.describe(`Barrierefreiheit von Wieder stattfinden lassen, ${language.locale}`, () => {
    test.use({ locale: language.locale });

    test("entfallendes Detail, Menü, Dialog (auch 320 px) und Detail danach: axe ohne Verstöße", async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        await cancelAppointmentViaApi(request, baseURL, fixture.id);
        await page.goto(`/termine/${fixture.id}`);
        await expect(page.getByRole("button", { name: language.more })).toBeVisible();
        await expectNoA11yViolations(page);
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
      } finally {
        fixture.cleanup();
      }
    });
  });
}

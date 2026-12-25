import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi, personOf } from "./support/appointments";
import { baseURL, createFixture, moreButton, openDetail, openReinstate } from "./support/appointment-detail";
import { queryRows } from "./support/db";

// Story #354 „Wieder stattfinden lassen“: Verlauf und Ereignis prüft der Test per psql (wie in #98).

test.describe("Story #354: Wieder stattfinden lassen", () => {
  test("Verlaufseintrag appointment.reinstate mit Akteur und Ereignis appointment.reinstated in der outbox", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const person = personOf(fixture.team.id);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      await (await openReinstate(page, fixture.title)).getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(moreButton(page, fixture.title)).toBeFocused();

      expect(queryRows("SELECT action, object_kind, actor FROM history WHERE object_id = :'id' ORDER BY occurred_at, id", { id: fixture.id })).toEqual([
        ["appointment.create", "appointment", person],
        ["appointment.cancel", "appointment", person],
        ["appointment.reinstate", "appointment", person],
      ]);
      expect(queryRows("SELECT event, actor, payload->>'team_id' FROM outbox WHERE payload->>'id' = :'id' ORDER BY id", { id: fixture.id })).toEqual([
        ["appointment.created", person, fixture.team.id],
        ["appointment.cancelled", person, fixture.team.id],
        ["appointment.reinstated", person, fixture.team.id],
      ]);
    } finally {
      fixture.cleanup();
    }
  });

  test("auf 320 px bedienbar: nichts läuft über, Wiederstattfindenlassen gelingt", async ({ page, request }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openReinstate(page, fixture.title);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(page.getByRole("status").filter({ hasText: "findet wieder statt" })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    } finally {
      fixture.cleanup();
    }
  });
});

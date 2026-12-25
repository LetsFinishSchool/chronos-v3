import { expect, test } from "@playwright/test";
import { insertAppointment, insertTeam, personOf } from "./support/appointments";
import { createFixture, openDelete, openDetail } from "./support/appointment-detail";
import { queryRows } from "./support/db";
import { uniqueName } from "./support/teams";

// Story #143 „Termin löschen“: Jedes Akzeptanzkriterium hat hier einen Test. Verlauf und Ereignis prüft der erste Test per psql (wie in #98).

test.describe("Story #143: Termin löschen", () => {
  test("Kriterien 1, 2 und 4: Mitglied löscht nach Bestätigung, Verlaufseintrag, Ereignis, Löschmarkierung ohne Benachrichtigung", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const person = personOf(fixture.team.id);
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      // Der Unterschied zu „entfallen lassen“ steht im Titel, im Button und im Text des Dialogs.
      await expect(dialog.getByRole("button", { name: "Termin löschen" })).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin entfallen lassen" })).toHaveCount(0);
      expect(queryRows("SELECT deleted_at IS NOT NULL FROM appointment WHERE id = :'id'", { id: fixture.id })).toEqual([["f"]]);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toBeVisible();

      // Die Zeile bleibt für das Wiederherstellen (#35) erhalten, mit Marke und Löschgruppe.
      expect(queryRows("SELECT deleted_at IS NOT NULL, deletion_group_id IS NOT NULL, status FROM appointment WHERE id = :'id'", { id: fixture.id })).toEqual([["t", "t", "planned"]]);
      expect(queryRows("SELECT action, object_kind, actor FROM history WHERE object_id = :'id' ORDER BY occurred_at, id", { id: fixture.id })).toEqual([
        ["appointment.create", "appointment", person],
        ["appointment.delete", "appointment", person],
      ]);
      expect(queryRows("SELECT event, actor, payload->>'team_id' FROM outbox WHERE payload->>'id' = :'id' ORDER BY id", { id: fixture.id })).toEqual([
        ["appointment.created", person, fixture.team.id],
        ["appointment.deleted", person, fixture.team.id],
      ]);
      expect(queryRows("SELECT count(*) FROM outbox WHERE payload->>'id' = :'id' AND event NOT IN ('appointment.created', 'appointment.deleted')", { id: fixture.id })).toEqual([["0"]]);
    } finally {
      fixture.cleanup();
    }
  });

  test("Kriterium 1: Ohne Mitgliedschaft ist der Termin „nicht gefunden“ und bleibt unverändert", async ({ page }) => {
    const team = insertTeam(uniqueName());
    const title = `Te${uniqueName(6)} Fremd`;
    const id = insertAppointment(team, title, "5 days");
    try {
      await page.goto(`/termine/${id}`);
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
      await expect(page.getByRole("button", { name: /Weitere Aktionen/ })).toHaveCount(0);
      expect(queryRows("SELECT deleted_at IS NOT NULL FROM appointment WHERE id = :'id'", { id })).toEqual([["f"]]);
    } finally {
      queryRows("DELETE FROM appointment WHERE id = :'id'", { id });
    }
  });

  test("Kriterium 5: Löschen ist auf 320 px bedienbar", async ({ page, request }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    } finally {
      fixture.cleanup();
    }
  });
});

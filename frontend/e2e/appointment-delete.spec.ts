import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { APPOINTMENT_DELETE, baseURL, createFixture, moreButton, openDelete, openDetail } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { queryRows } from "./support/db";

const deletedAt = (id: string) => queryRows("SELECT deleted_at IS NOT NULL FROM appointment WHERE id = :'id'", { id })[0]![0];

const listRow = (page: import("@playwright/test").Page, title: string) => page.locator("main a[href^='/termine/']").filter({ hasText: title });

test.describe("Termin löschen", () => {
  test("Löschen mit Bestätigung: Fokus auf „Abbrechen“, danach Liste mit Meldung, Termin fehlt, Direktaufruf „nicht gefunden“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
      await expect(dialog.getByText("Der Termin wird aus allen Listen entfernt und ist für niemanden mehr zu sehen.")).toBeVisible();
      await expect(dialog.getByText("19:00 – 21:00 Uhr")).toBeVisible();
      await expect(dialog.getByText(/wiederherstellen/i)).toHaveCount(0);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();

      await expect(page).toHaveURL(/\/termine$/);
      await expect(page.getByRole("dialog")).toHaveCount(0);
      const notice = page.getByRole("status").filter({ hasText: "Termin gelöscht" });
      await expect(notice).toBeVisible();
      await expect(notice).toBeFocused();
      await expect(listRow(page, fixture.title)).toHaveCount(0);
      expect(deletedAt(fixture.id)).toBe("t");

      await page.goto(`/termine/${fixture.id}`);
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
      await page.goto("/termine");
      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Abbrechen, Schließen und Escape ändern nichts", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      let dialog = await openDelete(page, fixture.title);
      await dialog.getByRole("button", { name: "Abbrechen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();

      dialog = await openDelete(page, fixture.title);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);

      expect(deletedAt(fixture.id)).toBe("f");
      await expect(page).toHaveURL(new RegExp(`/termine/${fixture.id}$`));
      await expect(page.getByRole("heading", { level: 1, name: fixture.title })).toBeVisible();
      await page.goto("/termine");
      await expect(listRow(page, fixture.title)).toHaveCount(1);
    } finally {
      fixture.cleanup();
    }
  });

  test("auch ein entfallender Termin lässt sich löschen; der Dialog verweist nicht auf „Stattdessen entfallen lassen“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await expect(dialog.getByText("Dieser Termin entfällt bereits.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Stattdessen entfallen lassen" })).toHaveCount(0);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();

      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toBeVisible();
      await expect(listRow(page, fixture.title)).toHaveCount(0);
      expect(deletedAt(fixture.id)).toBe("t");
    } finally {
      fixture.cleanup();
    }
  });

  test("„Stattdessen entfallen lassen“ schließt den Dialog und öffnet den zum Entfallenlassen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await dialog.getByRole("button", { name: "Stattdessen entfallen lassen" }).click();
      const cancel = page.getByRole("dialog", { name: `Termin „${fixture.title}“ entfallen lassen?` });
      await expect(cancel).toBeVisible();
      await expect(page.getByRole("dialog")).toHaveCount(1);
      await expect(cancel.getByRole("button", { name: "Termin behalten" })).toBeFocused();
      expect(deletedAt(fixture.id)).toBe("f");
    } finally {
      fixture.cleanup();
    }
  });

  test("Serverfehler: Meldung im Dialog, er bleibt offen, ein zweiter Versuch gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(APPOINTMENT_DELETE, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(dialog.getByText("Der Termin konnte nicht gelöscht werden. Bitte erneut versuchen.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin löschen" })).toBeEnabled();
      expect(deletedAt(fixture.id)).toBe("f");

      fail = false;
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(page).toHaveURL(/\/termine$/);
      expect(deletedAt(fixture.id)).toBe("t");
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen weg: Warnung im Dialog, nur „Schließen“ mit Fokus", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(APPOINTMENT_DELETE, (route) => json(route, { code: "not_found", params: {} }, 404));
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(page.getByRole("dialog", { name: `Termin „${fixture.title}“ löschen?` })).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin löschen" })).toHaveCount(0);
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Menü: „Löschen“ steht nach „Entfallen lassen“ und ist per Tastatur erreichbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await moreButton(page, fixture.title).focus();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("menuitem", { name: /^Entfallen lassen/ })).toBeFocused();
      await page.keyboard.press("ArrowDown");
      const item = page.getByRole("menuitem", { name: /^Löschen/ });
      await expect(item).toBeFocused();
      await expect(item).toContainText("Entfernt den Termin aus allen Listen.");
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: `Termin „${fixture.title}“ löschen?` });
      await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(moreButton(page, fixture.title)).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("auf 320 px bedienbar: Dialog als Bottom Sheet, nichts läuft über", async ({ page, request }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openDelete(page, fixture.title);
      const sheet = (await dialog.boundingBox())!;
      expect(sheet.width).toBe(320);
      for (const button of await dialog.getByRole("button").all()) {
        const b = (await button.boundingBox())!;
        expect(b.x + b.width).toBeLessThanOrEqual(320);
        expect(b.y + b.height).toBeLessThanOrEqual(568);
      }
      await dialog.getByRole("button", { name: "Termin löschen" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    } finally {
      fixture.cleanup();
    }
  });
});

import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { APPOINTMENT_CANCEL, baseURL, createFixture, editButton, moreButton, openCancel, openDetail } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { queryRows } from "./support/db";

const status = (id: string) => queryRows("SELECT status FROM appointment WHERE id = :'id'", { id })[0]![0];

test.describe("Termin entfallen lassen", () => {
  test("Entfallen lassen mit Bestätigung: Fokus auf „Termin behalten“, danach entfällt der Termin, ohne „Bearbeiten“, in der Liste mit Abzeichen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await expect(dialog.getByRole("button", { name: "Termin behalten" })).toBeFocused();
      await expect(dialog.getByText("Gelöschte Termine verschwinden aus allen Listen.")).toBeVisible();
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Termin „${fixture.title}“ entfällt.` })).toBeVisible();
      await expect(page.getByText("Dieser Termin entfällt.")).toBeVisible();
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();
      expect(status(fixture.id)).toBe("cancelled");

      await page.goto("/termine");
      const row = page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: fixture.title }) });
      await expect(row.getByText("Entfällt")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Abbrechen, „Termin behalten“ und Escape ändern nichts", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      let dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin behalten" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();

      dialog = await openCancel(page, fixture.title);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);

      expect(status(fixture.id)).toBe("planned");
      await expect(editButton(page, fixture.title)).toBeVisible();
      await expect(page.getByText("entfällt.")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Serverfehler: Meldung im Dialog, er bleibt offen, ein zweiter Versuch gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(APPOINTMENT_CANCEL, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(dialog.getByText("Das Entfallen des Termins konnte nicht gespeichert werden. Bitte erneut versuchen.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin entfallen lassen" })).toBeEnabled();
      expect(status(fixture.id)).toBe("planned");

      fail = false;
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(status(fixture.id)).toBe("cancelled");
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen nicht verfügbar: Warnung im Dialog, nur „Schließen“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(APPOINTMENT_CANCEL, (route) => json(route, { code: "not_found", params: {} }, 404));
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(page.getByRole("dialog", { name: `Termin „${fixture.title}“ entfallen lassen?` })).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin entfallen lassen" })).toHaveCount(0);
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("entfiel der Termin schon, ist das kein Fehler", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByText("Dieser Termin entfällt.")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Menü per Tastatur: Fokus auf dem Eintrag, Escape schließt und gibt den Fokus zurück", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const more = moreButton(page, fixture.title);
      await more.focus();
      await page.keyboard.press("Enter");
      await expect(more).toHaveAttribute("aria-expanded", "true");
      await expect(page.getByRole("menuitem", { name: /^Entfallen lassen/ })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("menu")).toHaveCount(0);
      await expect(more).toBeFocused();
      await expect(more).toHaveAttribute("aria-expanded", "false");
    } finally {
      fixture.cleanup();
    }
  });

  test("entfallender Termin: Das Menü bietet „Wieder stattfinden lassen“ statt „Entfallen lassen“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await moreButton(page, fixture.title).click();
      await expect(page.getByRole("menuitem", { name: /^Wieder stattfinden lassen/ })).toContainText("Der Termin gilt wieder als geplant, die Informierten erfahren es.");
      await expect(page.getByRole("menuitem", { name: /^Entfallen lassen/ })).toHaveCount(0);
      await expect(page.getByRole("menuitem")).toHaveCount(2);
    } finally {
      fixture.cleanup();
    }
  });
});

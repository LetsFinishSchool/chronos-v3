import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { APPOINTMENT_CANCEL, baseURL, createFixture, editButton, moreButton, openCancel, openDetail } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { queryRows } from "./support/db";

const status = (id: string) => queryRows("SELECT status FROM appointment WHERE id = :'id'", { id })[0]![0];

test.describe("Termin absagen", () => {
  test("Absagen mit Bestätigung: Fokus auf „Nicht absagen“, danach abgesagt, ohne „Bearbeiten“, in der Liste mit Abzeichen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await expect(dialog.getByRole("button", { name: "Nicht absagen" })).toBeFocused();
      await expect(dialog.getByText("Gelöschte Termine verschwinden aus allen Listen.")).toBeVisible();
      await dialog.getByRole("button", { name: "Termin absagen" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Termin „${fixture.title}“ abgesagt.` })).toBeVisible();
      await expect(page.getByText("Dieser Termin wurde abgesagt.")).toBeVisible();
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();
      expect(status(fixture.id)).toBe("cancelled");

      await page.goto("/termine");
      const row = page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: fixture.title }) });
      await expect(row.getByText("Termin abgesagt")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Abbrechen, „Nicht absagen“ und Escape ändern nichts", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      let dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Nicht absagen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();

      dialog = await openCancel(page, fixture.title);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);

      expect(status(fixture.id)).toBe("planned");
      await expect(editButton(page, fixture.title)).toBeVisible();
      await expect(page.getByText("abgesagt.")).toHaveCount(0);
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
      await dialog.getByRole("button", { name: "Termin absagen" }).click();
      await expect(dialog.getByText("Der Termin konnte nicht abgesagt werden. Bitte erneut versuchen.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin absagen" })).toBeEnabled();
      expect(status(fixture.id)).toBe("planned");

      fail = false;
      await dialog.getByRole("button", { name: "Termin absagen" }).click();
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
      await dialog.getByRole("button", { name: "Termin absagen" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(page.getByRole("dialog", { name: `Termin „${fixture.title}“ absagen?` })).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Termin absagen" })).toHaveCount(0);
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("war der Termin schon abgesagt, ist das kein Fehler", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await dialog.getByRole("button", { name: "Termin absagen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByText("Dieser Termin wurde abgesagt.")).toBeVisible();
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
      await expect(page.getByRole("menuitem", { name: /^Absagen/ })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("menu")).toHaveCount(0);
      await expect(more).toBeFocused();
      await expect(more).toHaveAttribute("aria-expanded", "false");
    } finally {
      fixture.cleanup();
    }
  });

  test("abgesagter Termin: Menü zeigt „Absagen“ deaktiviert und löst nichts aus", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await moreButton(page, fixture.title).click();
      const item = page.getByRole("menuitem", { name: /^Absagen/ });
      await expect(item).toHaveAttribute("aria-disabled", "true");
      await expect(item).toContainText("Der Termin ist bereits abgesagt.");
      // aria-disabled gilt für Playwright als nicht anklickbar, die Person kann es aber versuchen.
      await item.click({ force: true });
      await expect(page.getByRole("dialog")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });
});

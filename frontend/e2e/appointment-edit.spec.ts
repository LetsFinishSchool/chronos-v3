import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi } from "./support/appointments";
import { APPOINTMENT_UPDATE, baseURL, createFixture, editButton, moreButton, openDetail, openEdit } from "./support/appointment-detail";
import { fillWhen, json } from "./support/appointment-form";
import { queryRows } from "./support/db";

test.describe("Termin bearbeiten und verschieben", () => {
  test("Titel und Ort ändern: Ergebnis in Detail und Liste, Statusmeldung, Fokus auf „Bearbeiten“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue(fixture.title);
      await expect(dialog.getByRole("textbox", { name: "Ort (optional)" })).toHaveValue("Gemeindehaus");
      await expect(dialog.getByRole("group", { name: "Beginn" }).getByLabel("Uhrzeit")).toHaveValue("19:00");
      // Art und Team lassen sich lesen, nicht ändern
      for (const label of ["Art", "Team"]) {
        const field = dialog.getByRole("textbox", { name: label, exact: true });
        await expect(field).toHaveAttribute("readonly", "");
      }
      await expect(dialog.getByRole("textbox", { name: "Art", exact: true })).toHaveValue("Mit Ende");
      await expect(dialog.getByRole("textbox", { name: "Team", exact: true })).toHaveValue(fixture.team.name);

      const newTitle = `${fixture.prefix} Leiterrunde neu`;
      await dialog.getByRole("textbox", { name: "Titel" }).fill(newTitle);
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Pfarrsaal");
      await dialog.getByRole("button", { name: "Speichern" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Termin „${newTitle}“ gespeichert.` })).toBeVisible();
      await expect(page.getByRole("heading", { level: 1, name: newTitle })).toBeVisible();
      await expect(page.getByText("Pfarrsaal")).toBeVisible();
      await expect(editButton(page, newTitle)).toBeFocused();

      await page.goto("/termine");
      const row = page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: newTitle }) });
      await expect(row).toBeVisible();
      await expect(row).toContainText("Pfarrsaal");
    } finally {
      fixture.cleanup();
    }
  });

  test("Verschieben: Beginn und Ende ändern, Detail und Liste zeigen den neuen Tag", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const moved = new Date(Date.now() + 12 * 86_400_000).toISOString().slice(0, 10);
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await fillWhen(dialog, "Beginn", moved, "18:30");
      await fillWhen(dialog, "Ende", moved, "20:00");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      await expect(page.getByText("18:30")).toBeVisible();
      const [stored] = queryRows(
        "SELECT to_char(starts_at AT TIME ZONE time_zone, 'YYYY-MM-DD\"T\"HH24:MI'), to_char(ends_at AT TIME ZONE time_zone, 'YYYY-MM-DD\"T\"HH24:MI') FROM appointment WHERE id = :'id'",
        { id: fixture.id },
      );
      expect(stored).toEqual([`${moved}T18:30`, `${moved}T20:00`]);

      await page.goto("/termine");
      const row = page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: fixture.title }) });
      await expect(row).toContainText("18:30");
    } finally {
      fixture.cleanup();
    }
  });

  test("„Nur Zeitpunkt“: ein Zeitpunkt, kein Ende, Verschieben ändert nur ihn", async ({ page, request }) => {
    const fixture = await createFixture(request, { kind: "deadline", title: "Anmeldeschluss" });
    const moved = new Date(Date.now() + 9 * 86_400_000).toISOString().slice(0, 10);
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await expect(dialog.getByRole("textbox", { name: "Art", exact: true })).toHaveValue("Nur Zeitpunkt");
      await expect(dialog.getByRole("group", { name: "Zeitpunkt" })).toBeVisible();
      await expect(dialog.getByRole("group", { name: "Ende" })).toHaveCount(0);
      await fillWhen(dialog, "Zeitpunkt", moved, "23:59");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      const [stored] = queryRows("SELECT to_char(starts_at AT TIME ZONE time_zone, 'YYYY-MM-DD\"T\"HH24:MI'), ends_at IS NULL FROM appointment WHERE id = :'id'", { id: fixture.id });
      expect(stored).toEqual([`${moved}T23:59`, "t"]);
    } finally {
      fixture.cleanup();
    }
  });

  test("ohne Änderung schließt „Speichern“ den Dialog ohne Anfrage und ohne Meldung", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let updates = 0;
    await page.route(APPOINTMENT_UPDATE, (route) => {
      updates += 1;
      return route.continue();
    });
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(updates).toBe(0);
      await expect(page.getByText("gespeichert.")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Abbrechen und Escape lassen den Termin unverändert", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      let dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Titel" }).fill("Etwas anderes");
      await dialog.getByRole("button", { name: "Abbrechen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toBeFocused();

      dialog = await openEdit(page, fixture.title);
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue(fixture.title);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      const [[stored]] = [queryRows("SELECT title FROM appointment WHERE id = :'id'", { id: fixture.id })[0]!];
      expect(stored).toBe(fixture.title);
    } finally {
      fixture.cleanup();
    }
  });
});

test.describe("Termin bearbeiten: Fehlerfälle bleiben im Dialog", () => {
  test("Eingaben ungültig: Fehler am Feld, Fokus auf dem ersten, Dialog bleibt, nichts wird gesendet", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let updates = 0;
    await page.route(APPOINTMENT_UPDATE, (route) => {
      updates += 1;
      return route.continue();
    });
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Titel" }).fill("   ");
      await fillWhen(dialog, "Ende", fixture.day, "18:00");
      await dialog.getByRole("button", { name: "Speichern" }).click();

      await expect(dialog).toBeVisible();
      await expect(dialog.getByText("Bitte einen Titel eingeben.")).toBeVisible();
      await expect(dialog.getByText("Das Ende muss nach dem Beginn liegen.")).toBeVisible();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveAttribute("aria-invalid", "true");
      expect(updates).toBe(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Ablehnung des Servers am Feld: Meldung dort, Dialog bleibt, Eingaben bleiben", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(APPOINTMENT_UPDATE, (route) => json(route, { code: "validation_error", params: { field: "title", reason: "too_long" } }, 422));
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Neuer Ort");
      await dialog.getByRole("textbox", { name: "Titel" }).fill(`${fixture.title} neu`);
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(dialog.getByText("Der Titel darf höchstens 100 Zeichen lang sein.")).toBeVisible();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
      await expect(dialog.getByRole("textbox", { name: "Ort (optional)" })).toHaveValue("Neuer Ort");
    } finally {
      fixture.cleanup();
    }
  });

  test("Serverfehler: Meldung im Dialog, Werte bleiben, ein zweiter Versuch gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(APPOINTMENT_UPDATE, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Pfarrsaal");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      const alert = dialog.getByRole("alert").filter({ hasText: "Der Termin konnte nicht gespeichert werden. Bitte erneut versuchen." });
      await expect(alert).toBeVisible();
      await expect(alert).toBeFocused();
      await expect(dialog.getByRole("textbox", { name: "Ort (optional)" })).toHaveValue("Pfarrsaal");
      await expect(dialog.getByRole("button", { name: "Speichern" })).toBeEnabled();

      fail = false;
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByText("Pfarrsaal")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen abgesagt: Warnung im Dialog, nur „Schließen“; danach zeigt die Seite den abgesagten Termin", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Titel" }).fill(`${fixture.title} neu`);
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await dialog.getByRole("button", { name: "Speichern" }).click();

      await expect(dialog.getByText("Dieser Termin wurde inzwischen abgesagt und lässt sich nicht mehr ändern.")).toBeVisible();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveCount(0);
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
      await expect(dialog.getByRole("button", { name: "Speichern" })).toHaveCount(0);

      await dialog.getByRole("button", { name: "Schließen" }).last().click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByText("Dieser Termin wurde abgesagt.")).toBeVisible();
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen nicht verfügbar: dieselbe Meldung für „nicht gefunden“, die Seite dahinter zeigt es auch", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(APPOINTMENT_UPDATE, (route) => json(route, { code: "not_found", params: {} }, 404));
    try {
      await openDetail(page, fixture);
      const dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Titel" }).fill(`${fixture.title} neu`);
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Laden im Dialog schlägt fehl: Hinweis mit „Erneut versuchen“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      let fail = true;
      await page.route("**/api/v1/operations/appointment.get", (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
      await editButton(page, fixture.title).click();
      const dialog = page.getByRole("dialog", { name: "Termin bearbeiten" });
      await expect(dialog.getByText("Der Termin konnte nicht geladen werden.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Speichern" })).toBeDisabled();
      fail = false;
      await dialog.getByRole("button", { name: "Erneut versuchen" }).click();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue(fixture.title);
    } finally {
      fixture.cleanup();
    }
  });
});

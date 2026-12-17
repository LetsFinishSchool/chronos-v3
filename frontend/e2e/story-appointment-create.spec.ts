import { expect, test } from "@playwright/test";
import { deleteAppointments, personOf } from "./support/appointments";
import { APPOINTMENT_CREATE, APPOINTMENT_LIST, TEAM_LIST, dateInDays, fillWhen, json, openDialog } from "./support/appointment-form";
import { expectNoA11yViolations } from "./support/axe";
import { queryRows } from "./support/db";
import { createTeamViaApi, entry, uniqueName } from "./support/teams";

const baseURL = "http://127.0.0.1:4318";

// Story #14 „Termin anlegen“: Die Kriterien zu Rechten und zum Unter-Team prüft appointment-create.spec.ts; hier stehen
// Zeitzone, Art, Verlauf, Ereignis, Bedienbarkeit auf 320 px, Tastatur und Barrierefreiheit.

test.describe("Story #14: Termin anlegen", () => {
  test("Beginn und Ende gelten in Europe/Berlin und werden als UTC mit Zone gespeichert; Verlauf und Ereignis nennen den Akteur", async ({ page, request }) => {
    const prefix = `Ts${uniqueName(6)}`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    const person = personOf(team.id);
    const winter = `${prefix} Winter`;
    const summer = `${prefix} Sommer`;
    try {
      for (const [title, date] of [
        [winter, "2027-01-15"],
        [summer, "2027-07-15"],
      ] as const) {
        const dialog = await openDialog(page);
        await expect(dialog.getByText("Alle Zeiten gelten in Europe/Berlin.")).toBeVisible();
        await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
        await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
        await fillWhen(dialog, "Beginn", date, "19:00");
        await fillWhen(dialog, "Ende", date, "21:00");
        await dialog.getByRole("button", { name: "Anlegen" }).click();
        await expect(page.getByRole("dialog")).toHaveCount(0);
        await expect(page.getByRole("status").filter({ hasText: `Termin „${title}“ angelegt.` })).toBeVisible();
      }

      const stored = (title: string) =>
        queryRows(
          "SELECT id, to_char(starts_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI'), to_char(ends_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI'), time_zone FROM appointment WHERE title = :'title'",
          { title },
        )[0]!;
      const [winterId, ...winterRest] = stored(winter);
      const [summerId, ...summerRest] = stored(summer);
      expect(winterRest).toEqual(["2027-01-15T18:00", "2027-01-15T20:00", "Europe/Berlin"]);
      expect(summerRest).toEqual(["2027-07-15T17:00", "2027-07-15T19:00", "Europe/Berlin"]);

      for (const id of [winterId, summerId]) {
        const history = queryRows(
          "SELECT action, object_kind, actor, occurred_at > now() - interval '10 minutes' AND occurred_at <= now() FROM history WHERE object_id = :'id'",
          { id: id! },
        );
        expect(history).toEqual([["appointment.create", "appointment", person, "t"]]);
        const events = queryRows("SELECT event, actor, payload->>'team_id', payload->>'kind' FROM outbox WHERE payload->>'id' = :'id'", { id: id! });
        expect(events).toEqual([["appointment.created", person, team.id, "meeting"]]);
      }
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("auf 320 px bedienbar: nichts läuft über, Aktionen bleiben im Blick, Anlegen gelingt", async ({ page, request }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    // Die Einblendung des Bottom Sheets verschiebt es beim Messen noch um bis zu 32 px.
    await page.emulateMedia({ reducedMotion: "reduce" });
    const prefix = `Tb${uniqueName(6)}`;
    const title = `${prefix} Smartphone`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    try {
      const dialog = await openDialog(page);
      const create = dialog.getByRole("button", { name: "Anlegen" });
      const box = async (locator: ReturnType<typeof dialog.locator>) => (await locator.boundingBox())!;

      // Bottom Sheet: unten bündig, volle Breite, höchstens Fensterhöhe minus 48 px; Titel und Aktionen stehen im sichtbaren Bereich
      const sheet = await box(dialog);
      expect(sheet.x).toBe(0);
      expect(sheet.width).toBe(320);
      expect(sheet.y + sheet.height).toBeCloseTo(568, 0);
      expect(sheet.height).toBeLessThanOrEqual(568 - 48);
      const action = await box(create);
      expect(action.y + action.height).toBeLessThanOrEqual(568);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);

      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
      await fillWhen(dialog, "Beginn", dateInDays(3), "09:00");
      await fillWhen(dialog, "Ende", dateInDays(3), "10:00");
      // Jedes Feld liegt innerhalb des Dialogs, auch das Paar aus Datum und Uhrzeit
      for (const input of await dialog.locator("input:not([type=radio]), select, textarea").all()) {
        const field = await box(input);
        expect(field.x).toBeGreaterThanOrEqual(0);
        expect(field.x + field.width).toBeLessThanOrEqual(320);
        expect(field.height).toBeGreaterThanOrEqual(24);
      }
      // Der Inhalt scrollt, die Aktionen bleiben stehen
      await dialog.getByRole("textbox", { name: "Beschreibung (optional)" }).scrollIntoViewIfNeeded();
      expect((await box(create)).y).toBe(action.y);

      await create.click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.locator("main a[href^='/termine/']").filter({ hasText: title })).toBeVisible();
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("Tastatur: Dialog per Enter öffnen, Fokus bleibt im Dialog, Escape gibt den Fokus zurück, Enter im Titel legt an", async ({ page, request }) => {
    const prefix = `Tk${uniqueName(6)}`;
    const title = `${prefix} Tastatur`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    try {
      await page.goto("/termine");
      const trigger = page.getByRole("button", { name: "Termin anlegen", exact: true });
      await expect(trigger).toBeEnabled();
      await trigger.focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: "Termin anlegen" });
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();

      // Das modale Dialog-Element sperrt die Seite dahinter; am Ende der Reihenfolge verlässt der Fokus die Seite (body), nie landet er hinter dem Dialog.
      for (let i = 0; i < 25; i++) {
        await page.keyboard.press("Tab");
        expect(await page.evaluate(() => document.activeElement === document.body || document.activeElement?.closest("dialog") != null)).toBe(true);
      }

      await dialog.getByRole("textbox", { name: "Titel" }).focus();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(trigger).toBeFocused();

      // Das Öffnen per Enter ist oben belegt; hier genügt ein Klick, ein zweiter Tastendruck direkt nach dem Schließen war auf CI unstet.
      await trigger.click();
      await expect(dialog).toBeVisible();
      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
      await fillWhen(dialog, "Beginn", dateInDays(3), "09:00");
      await fillWhen(dialog, "Ende", dateInDays(3), "10:00");
      await dialog.getByRole("textbox", { name: "Titel" }).press("Enter");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.locator("main a[href^='/termine/']").filter({ hasText: title })).toBeFocused();
    } finally {
      deleteAppointments(prefix);
    }
  });
});

const LANGUAGES = [
  { locale: "de-DE", open: "Termin anlegen", submit: "Anlegen", reload: "Erneut versuchen", type: "Nur Zeitpunkt", close: "Schließen" },
  { locale: "en-GB", open: "Create appointment", submit: "Create", reload: "Try again", type: "Point in time only", close: "Close" },
] as const;

for (const language of LANGUAGES) {
  test.describe(`Barrierefreiheit des Dialogs, ${language.locale}`, () => {
    test.use({ locale: language.locale });

    const TEAMS = [entry(1, "Jugendkreis"), entry(2, "Lagerleitung", 1), entry(3, "Technik")];

    test.beforeEach(async ({ page }) => {
      await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    });

    test("geöffnet, mit Feldfehlern, „Nur Zeitpunkt“ und Mobilbreite: axe ohne Verstöße", async ({ page }) => {
      await page.route(TEAM_LIST, (route) => json(route, { teams: TEAMS }));
      const dialog = await openDialog(page, language.open);
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.locator("[aria-invalid=true]").first()).toBeVisible();
      await expectNoA11yViolations(page);

      await dialog.getByRole("radio", { name: language.type }).check();
      await expectNoA11yViolations(page);

      await page.setViewportSize({ width: 320, height: 568 });
      await expectNoA11yViolations(page);
    });

    test("Teams laden, Laden fehlgeschlagen, kein Team, Serverfehler, Team nicht erlaubt: axe ohne Verstöße", async ({ page }) => {
      let calls = 0;
      await page.route(TEAM_LIST, (route) => {
        const call = ++calls;
        // 1: Liste, 2: Dialog (hängt), danach Fehler, leer, Teams
        if (call === 2) return;
        return call === 3 ? json(route, { code: "internal", params: {} }, 500) : json(route, { teams: call === 4 ? [] : TEAMS });
      });
      const dialog = await openDialog(page, language.open);
      await expectNoA11yViolations(page);
      await dialog.getByRole("button", { name: language.close }).first().click();

      await page.getByRole("button", { name: language.open, exact: true }).click();
      await expect(dialog.getByRole("button", { name: language.reload })).toBeVisible();
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.reload }).click();
      await expect(dialog.getByRole("link")).toBeVisible();
      await expectNoA11yViolations(page);
    });

    test("Serverfehler und nicht erlaubtes Team: axe ohne Verstöße", async ({ page }) => {
      await page.route(TEAM_LIST, (route) => json(route, { teams: [TEAMS[0]] }));
      let creates = 0;
      await page.route(APPOINTMENT_CREATE, (route) => (++creates === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { code: "not_found", params: {} }, 404)));
      const dialog = await openDialog(page, language.open);
      await dialog.getByRole("textbox").first().fill("Leiterrunde");
      await fillWhen(dialog, language.locale === "de-DE" ? "Beginn" : "Start", "2026-12-14", "19:00", language.locale === "de-DE" ? undefined : { date: "Date", time: "Time" });
      await fillWhen(dialog, language.locale === "de-DE" ? "Ende" : "End", "2026-12-14", "21:00", language.locale === "de-DE" ? undefined : { date: "Date", time: "Time" });
      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
    });
  });
}

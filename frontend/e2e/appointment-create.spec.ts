import { expect, test, type Locator } from "@playwright/test";
import { addMember, deleteAppointments, insertTeam, personOf } from "./support/appointments";
import { APPOINTMENT_CREATE, APPOINTMENT_LIST, TEAM_LIST, dateInDays, fillWhen, json, openDialog } from "./support/appointment-form";
import { queryRows } from "./support/db";
import { createTeamViaApi, entry, uniqueName } from "./support/teams";

const baseURL = "http://127.0.0.1:4318";

function appointmentLink(page: import("@playwright/test").Page, title: string): Locator {
  return page.locator("main a[href^='/termine/']").filter({ hasText: title });
}

/** Die Zeile oder die Karte „Als Nächstes“ mit dem Termin; Zeit und Ort stehen neben dem Link, nicht darin. */
function appointmentRow(page: import("@playwright/test").Page, title: string): Locator {
  return page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: title }) });
}

test.describe("Dialog „Termin anlegen“ mit dem echten Server", () => {
  test("„Mit Ende“ anlegen: Termin erscheint mit den richtigen Zeiten, Statusmeldung, Fokus auf dem Eintrag", async ({ page, request }) => {
    const prefix = `Ta${uniqueName(6)}`;
    const title = `${prefix} Leiterrunde`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    const day = dateInDays(5);
    try {
      const dialog = await openDialog(page);
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
      await expect(dialog.getByRole("radio", { name: "Mit Ende" })).toBeChecked();

      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
      await fillWhen(dialog, "Beginn", day, "19:00");
      // Das Enddatum übernimmt das Beginndatum
      await expect(dialog.getByRole("group", { name: "Ende" }).getByLabel("Datum")).toHaveValue(day);
      await fillWhen(dialog, "Ende", day, "21:00");
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Gemeindehaus");
      await dialog.getByRole("button", { name: "Anlegen" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Termin „${title}“ angelegt.` })).toBeVisible();
      const row = appointmentRow(page, title);
      await expect(row).toBeVisible();
      await expect(row).toContainText("19:00");
      await expect(row).toContainText("21:00");
      await expect(row).toContainText("Gemeindehaus");
      await expect(appointmentLink(page, title)).toBeFocused();

      const [stored] = queryRows(
        "SELECT kind, to_char(starts_at AT TIME ZONE time_zone, 'YYYY-MM-DD\"T\"HH24:MI'), to_char(ends_at AT TIME ZONE time_zone, 'YYYY-MM-DD\"T\"HH24:MI'), location, team_id " +
          "FROM appointment WHERE title = :'title'",
        { title },
      );
      expect(stored).toEqual(["meeting", `${day}T19:00`, `${day}T21:00`, "Gemeindehaus", team.id]);
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("über Mitternacht: Ende am Folgetag wird angenommen und angezeigt", async ({ page, request }) => {
    const prefix = `Tm${uniqueName(6)}`;
    const title = `${prefix} Nachtwanderung`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    try {
      const dialog = await openDialog(page);
      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
      await fillWhen(dialog, "Beginn", dateInDays(6), "22:00");
      await fillWhen(dialog, "Ende", dateInDays(7), "01:00");
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      const row = appointmentRow(page, title);
      await expect(row).toContainText("22:00");
      await expect(row).toContainText("01:00");
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("„Nur Zeitpunkt“: Wechsel der Art schaltet die Felder um, ohne Eingaben zu verlieren; Anlegen ohne Ende", async ({ page, request }) => {
    const prefix = `Tp${uniqueName(6)}`;
    const title = `${prefix} Anmeldeschluss`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    const day = dateInDays(4);
    try {
      const dialog = await openDialog(page);
      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await dialog.getByLabel("Team", { exact: true }).selectOption({ label: team.name });
      await fillWhen(dialog, "Beginn", day, "23:59");
      await fillWhen(dialog, "Ende", dateInDays(5), "08:15");

      await dialog.getByRole("radio", { name: "Nur Zeitpunkt" }).check();
      await expect(dialog.getByRole("group", { name: "Zeitpunkt", exact: true })).toBeVisible();
      await expect(dialog.getByRole("group", { name: "Beginn", exact: true })).toHaveCount(0);
      await expect(dialog.getByRole("group", { name: "Ende", exact: true })).toHaveCount(0);
      // Der Wechsel wird Hilfstechnik angesagt, der Fokus bleibt auf der Radiogruppe
      await expect(dialog.locator("[aria-live=polite]")).toHaveText("Nur Zeitpunkt: ein Zeitpunkt");
      await expect(dialog.getByRole("radio", { name: "Nur Zeitpunkt" })).toBeFocused();
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue(title);
      const when = dialog.getByRole("group", { name: "Zeitpunkt", exact: true });
      await expect(when.getByLabel("Datum")).toHaveValue(day);
      await expect(when.getByLabel("Uhrzeit")).toHaveValue("23:59");

      // Zurück: Das gemerkte Ende ist wieder da
      await dialog.getByRole("radio", { name: "Mit Ende" }).check();
      const end = dialog.getByRole("group", { name: "Ende", exact: true });
      await expect(end.getByLabel("Datum")).toHaveValue(dateInDays(5));
      await expect(end.getByLabel("Uhrzeit")).toHaveValue("08:15");

      await dialog.getByRole("radio", { name: "Nur Zeitpunkt" }).check();
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(appointmentRow(page, title)).toContainText("23:59");

      const [stored] = queryRows("SELECT kind, ends_at IS NULL FROM appointment WHERE title = :'title'", { title });
      expect(stored).toEqual(["deadline", "t"]);
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("Mitglied von Ober- und Unter-Team legt den Termin im Oberteam an; das Unter-Team steht mit Pfad", async ({ page, request }) => {
    const prefix = `Tu${uniqueName(6)}`;
    const title = `${prefix} Oberteam`;
    try {
      const own = await createTeamViaApi(request, baseURL, uniqueName());
      const person = personOf(own.id);
      const parentName = uniqueName();
      const childName = uniqueName();
      const parent = insertTeam(parentName);
      const child = insertTeam(childName, parent);
      addMember(person, parent);
      addMember(person, child);

      const dialog = await openDialog(page);
      const select = dialog.getByLabel("Team", { exact: true });
      await expect(select.locator("option", { hasText: `${parentName} › ${childName}` })).toHaveCount(1);
      await dialog.getByRole("textbox", { name: "Titel" }).fill(title);
      await select.selectOption({ label: parentName });
      await fillWhen(dialog, "Beginn", dateInDays(8), "18:00");
      await fillWhen(dialog, "Ende", dateInDays(8), "19:00");
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(appointmentRow(page, title)).toContainText(parentName);
      expect(queryRows("SELECT team_id FROM appointment WHERE title = :'title'", { title })).toEqual([[parent]]);
    } finally {
      deleteAppointments(prefix);
    }
  });
});

test.describe("Dialog „Termin anlegen“: Zustände mit festen Antworten", () => {
  const TEAMS = [entry(1, "Jugendkreis"), entry(2, "Lagerleitung", 1), entry(3, "Technik")];

  test.beforeEach(async ({ page }) => {
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
  });

  test("Pflichtfelder fehlen: Meldungen am Feld, Fokus auf dem ersten Feld mit Fehler, Dialog bleibt offen", async ({ page }) => {
    await page.route(TEAM_LIST, (route) => json(route, { teams: TEAMS }));
    const dialog = await openDialog(page);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    const title = dialog.getByRole("textbox", { name: "Titel" });
    await expect(title).toBeFocused();
    await expect(title).toHaveAttribute("aria-invalid", "true");
    await expect(dialog.getByText("Bitte einen Titel eingeben.")).toBeVisible();
    await expect(dialog.getByText("Bitte ein Team wählen.")).toBeVisible();
    await expect(dialog.getByText("Bitte Datum und Uhrzeit angeben.")).toHaveCount(2);
    const description = await title.getAttribute("aria-describedby");
    await expect(dialog.locator(`[id="${description}"]`)).toHaveText("Bitte einen Titel eingeben.");
    const start = dialog.getByRole("group", { name: "Beginn", exact: true });
    await expect(start.getByLabel("Datum")).toHaveAttribute("aria-invalid", "true");
    await expect(start.getByLabel("Uhrzeit")).toHaveAttribute("aria-invalid", "true");

    // Eingabe räumt die Meldung des Feldes ab
    await title.fill("Etwas");
    await expect(dialog.getByText("Bitte einen Titel eingeben.")).toHaveCount(0);
  });

  test("Titel mit 101 Zeichen, Ende vor Beginn, zu langer Ort: Meldungen nennen die Grenze", async ({ page }) => {
    await page.route(TEAM_LIST, (route) => json(route, { teams: [TEAMS[0]] }));
    let calls = 0;
    await page.route(APPOINTMENT_CREATE, (route) => {
      calls += 1;
      return route.abort();
    });
    const dialog = await openDialog(page);
    // Genau ein Team: vorgewählt
    await expect(dialog.getByLabel("Team", { exact: true })).toHaveValue(TEAMS[0]!.id);
    await dialog.getByRole("textbox", { name: "Titel" }).fill("x".repeat(101));
    await fillWhen(dialog, "Beginn", "2026-12-14", "21:00");
    await fillWhen(dialog, "Ende", "2026-12-14", "19:00");
    await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("o".repeat(101));
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByText("Der Titel darf höchstens 100 Zeichen lang sein.")).toBeVisible();
    await expect(dialog.getByText("Das Ende muss nach dem Beginn liegen.")).toBeVisible();
    await expect(dialog.getByText("Der Ort darf höchstens 100 Zeichen lang sein.")).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
    expect(calls).toBe(0);

    await dialog.getByRole("textbox", { name: "Titel" }).fill("x".repeat(100));
    await expect(dialog.getByText("Der Titel darf höchstens 100 Zeichen lang sein.")).toHaveCount(0);
  });

  test("Serverfehler erscheint im Dialog, ohne ihn zu schließen; die Eingaben bleiben", async ({ page }) => {
    await page.route(TEAM_LIST, (route) => json(route, { teams: [TEAMS[0]] }));
    let calls = 0;
    await page.route(APPOINTMENT_CREATE, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { code: "validation_error", params: { field: "title", reason: "too_long" } }, 422)));
    const dialog = await openDialog(page);
    await dialog.getByRole("textbox", { name: "Titel" }).fill("Leiterrunde");
    await fillWhen(dialog, "Beginn", "2026-12-14", "19:00");
    await fillWhen(dialog, "Ende", "2026-12-14", "21:00");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    const alert = dialog.getByRole("alert").filter({ hasText: "Der Termin konnte nicht angelegt werden. Bitte erneut versuchen." });
    await expect(alert).toBeVisible();
    await expect(alert).toBeFocused();
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue("Leiterrunde");
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeEnabled();

    // Eine Feldmeldung des Servers erscheint am Feld
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByText("Der Titel darf höchstens 100 Zeichen lang sein.")).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
    await expect(alert).toHaveCount(0);
  });

  test("Team nicht mehr erlaubt: Warnung, Teamliste lädt neu, Fokus auf dem Feld Team, Eingaben bleiben", async ({ page }) => {
    // Aufruf 1 gehört der Liste, 2 dem Dialog, 3 dem Neuladen nach der Ablehnung
    let teamCalls = 0;
    await page.route(TEAM_LIST, (route) => json(route, { teams: ++teamCalls <= 2 ? [TEAMS[0], TEAMS[2]] : [TEAMS[2]] }));
    await page.route(APPOINTMENT_CREATE, (route) => json(route, { code: "not_found", params: {} }, 404));
    const dialog = await openDialog(page);
    await dialog.getByRole("textbox", { name: "Titel" }).fill("Leiterrunde");
    await dialog.getByLabel("Team", { exact: true }).selectOption({ label: "Jugendkreis" });
    await fillWhen(dialog, "Beginn", "2026-12-14", "19:00");
    await fillWhen(dialog, "Ende", "2026-12-14", "21:00");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("alert").filter({ hasText: "Du darfst in diesem Team keine Termine mehr anlegen. Wähle ein anderes Team." })).toBeVisible();
    await expect(dialog.getByLabel("Team", { exact: true }).locator("option", { hasText: "Jugendkreis" })).toHaveCount(0);
    // Ein einziges verbliebenes Team ist vorgewählt
    await expect(dialog.getByLabel("Team", { exact: true })).toHaveValue(TEAMS[2]!.id);
    await expect(dialog.getByLabel("Team", { exact: true })).toBeFocused();
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue("Leiterrunde");
  });

  test("Teams werden geladen, Laden schlägt fehl, erneut versuchen", async ({ page }) => {
    let calls = 0;
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(TEAM_LIST, async (route) => {
      const call = ++calls;
      // Der erste Aufruf gehört der Liste (Leervariante), der zweite dem Dialog
      if (call === 2) {
        await gate;
        return json(route, { code: "internal", params: {} }, 500);
      }
      return json(route, { teams: call === 1 ? [TEAMS[0]] : TEAMS });
    });
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    const dialog = await openDialog(page);
    const team = dialog.getByLabel("Team", { exact: true });
    await expect(team).toBeDisabled();
    await expect(team).toHaveAttribute("aria-busy", "true");
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeDisabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeEnabled();
    // Die übrigen Felder sind schon bedienbar
    await dialog.getByRole("textbox", { name: "Titel" }).fill("Schon getippt");

    release();
    await expect(dialog.getByText("Die Teams konnten nicht geladen werden.")).toBeVisible();
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeDisabled();
    await dialog.getByRole("button", { name: "Erneut versuchen" }).click();
    await expect(team).toBeEnabled();
    await expect(team).toBeFocused();
    await expect(team.locator("option")).toHaveCount(4);
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveValue("Schon getippt");
  });

  test("ohne Team: Hinweis mit Weg zu den Teams statt des Formulars", async ({ page }) => {
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    let calls = 0;
    // Die Liste kennt eine Mitgliedschaft, der Dialog findet beim Öffnen keine mehr
    await page.route(TEAM_LIST, (route) => json(route, { teams: ++calls === 1 ? [TEAMS[0]] : [] }));
    const dialog = await openDialog(page);
    await expect(dialog.getByText("Du bist noch in keinem Team. Termine gehören immer zu einem Team. Lege zuerst ein Team an.")).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Titel" })).toHaveCount(0);
    await expect(dialog.getByRole("link", { name: "Zu den Teams" })).toBeFocused();
    await dialog.getByRole("button", { name: "Schließen" }).first().click();
    await expect(page.getByRole("dialog")).toHaveCount(0);

    await page.getByRole("button", { name: "Termin anlegen", exact: true }).click();
    await page.getByRole("dialog").getByRole("link", { name: "Zu den Teams" }).click();
    await expect(page).toHaveURL(/\/teams$/);
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test("ohne Mitgliedschaft in einem Team gibt es auf der Liste keinen Button „Termin anlegen“", async ({ page }) => {
    await page.route(TEAM_LIST, (route) => json(route, { teams: [] }));
    await page.goto("/termine");
    await expect(page.getByText("Du bist noch in keinem Team.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Termin anlegen" })).toHaveCount(0);
  });
});

import { expect, test, type Locator, type Page, type Route } from "@playwright/test";
import {
  addMember,
  cancelAppointmentViaApi,
  createAppointmentViaApi,
  deleteAppointments,
  inDays,
  insertAppointment,
  insertTeam,
  personOf,
} from "./support/appointments";
import { createTeamViaApi, uniqueName } from "./support/teams";

const baseURL = "http://127.0.0.1:4318";
const APPOINTMENT_LIST = "**/api/v1/operations/appointment.list";
const APPOINTMENT_GET = "**/api/v1/operations/appointment.get";
const TEAM_LIST = "**/api/v1/operations/team.list";

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

/** Die Verweise auf Termine der Seite in Dokumentreihenfolge (Karte „Als Nächstes“, dann die Liste), begrenzt auf die Titel dieses Tests. */
function appointmentLinks(page: Page, prefix: string): Locator {
  return page.locator("main a[href^='/termine/']").filter({ hasText: prefix });
}

async function titlesOf(links: Locator, prefix: string): Promise<string[]> {
  return (await links.allTextContents()).map((text) => text.match(new RegExp(`${prefix}\\w*`))![0]);
}

test.describe("Terminliste mit dem echten Server", () => {
  test("kommende Termine in der Reihenfolge ihres Beginns, Vergangene hinter dem Link, abgesagt trägt die Kennzeichnung", async ({ page, request }) => {
    const prefix = `Tl${uniqueName(6)}`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    try {
      // Absichtlich nicht nach Beginn angelegt: Die Reihenfolge kommt vom Server.
      await createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}C`, kind: "meeting", starts_local: inDays(6), ends_local: inDays(6, "20:00"), location: "Gemeindehaus" });
      await createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}A`, kind: "meeting", starts_local: inDays(4), ends_local: inDays(4, "20:00") });
      const cancelled = await createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}B`, kind: "meeting", starts_local: inDays(5), ends_local: inDays(5, "20:00") });
      await cancelAppointmentViaApi(request, baseURL, cancelled.id);
      insertAppointment(team.id, `${prefix}P1`, "-3 days");
      insertAppointment(team.id, `${prefix}P2`, "-1 day");

      await page.goto("/termine");
      await expect(page.getByRole("heading", { level: 1, name: "Termine" })).toBeVisible();
      await expect(appointmentLinks(page, prefix)).toHaveCount(3);
      expect(await titlesOf(appointmentLinks(page, prefix), prefix)).toEqual([`${prefix}A`, `${prefix}B`, `${prefix}C`]);

      const cancelledRow = appointmentLinks(page, prefix).filter({ hasText: `${prefix}B` });
      await expect(cancelledRow).toContainText("Termin abgesagt");
      await expect(appointmentLinks(page, prefix).filter({ hasText: `${prefix}A` })).not.toContainText("Termin abgesagt");
      await expect(appointmentLinks(page, prefix).filter({ hasText: `${prefix}C` })).toContainText("Gemeindehaus");
      await expect(page.getByText(`${prefix}P1`)).toHaveCount(0);

      await page.getByRole("link", { name: "Vergangene", exact: true }).click();
      await expect(page).toHaveURL(/\/termine\/vergangen$/);
      await expect(page.getByRole("heading", { level: 1, name: "Vergangene Termine" })).toBeFocused();
      // Neueste zuerst
      await expect(appointmentLinks(page, prefix)).toHaveCount(2);
      expect(await titlesOf(appointmentLinks(page, prefix), prefix)).toEqual([`${prefix}P2`, `${prefix}P1`]);
      await expect(page.getByText(`${prefix}A`)).toHaveCount(0);

      await page.getByRole("link", { name: "Termine", exact: true }).first().click();
      await expect(page).toHaveURL(/\/termine$/);
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("Mitglied eines Unter-Teams sieht den Termin des Oberteams, ein Fremder sieht ihn nicht, das Detail eines fremden Termins ist „nicht gefunden“", async ({ page, request }) => {
    const prefix = `Tv${uniqueName(6)}`;
    try {
      const own = await createTeamViaApi(request, baseURL, uniqueName());
      const person = personOf(own.id);
      const parent = insertTeam(uniqueName());
      const child = insertTeam(uniqueName(), parent);
      addMember(person, child);
      const stranger = insertTeam(uniqueName());
      const ofParent = insertAppointment(parent, `${prefix}Ober`, "3 days");
      const ofStranger = insertAppointment(stranger, `${prefix}Fremd`, "3 days");

      await page.goto("/termine");
      await expect(appointmentLinks(page, prefix)).toHaveCount(1);
      await expect(appointmentLinks(page, prefix)).toContainText(`${prefix}Ober`);
      await expect(page.getByText(`${prefix}Fremd`)).toHaveCount(0);

      await appointmentLinks(page, prefix).click();
      await expect(page).toHaveURL(new RegExp(`/termine/${ofParent}$`));
      await expect(page.getByRole("heading", { level: 1, name: `${prefix}Ober` })).toBeVisible();

      await page.goto(`/termine/${ofStranger}`);
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeFocused();
      await expect(page.getByText("Prüfe den Link oder wähle einen Termin aus der Liste.")).toBeVisible();
      await expect(page.getByText(`${prefix}Fremd`)).toHaveCount(0);

      // Eine unbekannte Kennung sieht genauso aus.
      await page.goto("/termine/00000000-0000-4000-8000-000000000000");
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
    } finally {
      deleteAppointments(prefix);
    }
  });

  test("Detail: Titel, Team, Datum, Zeit, Ort und Beschreibung; Absage als Text", async ({ page, request }) => {
    const prefix = `Td${uniqueName(6)}`;
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    try {
      const created = await createAppointmentViaApi(request, baseURL, {
        team_id: team.id,
        title: `${prefix} Leiterrunde`,
        kind: "meeting",
        starts_local: "2030-12-16T19:00:00",
        ends_local: "2030-12-16T21:00:00",
        location: "Gemeindehaus",
        description: "Erste Zeile\nZweite Zeile",
      });
      await page.goto(`/termine/${created.id}`);
      await expect(page.getByRole("heading", { level: 1, name: `${prefix} Leiterrunde` })).toBeFocused();
      await expect(page.getByText(team.name, { exact: true })).toBeVisible();
      await expect(page.getByRole("term").nth(0)).toHaveText("Datum");
      await expect(page.getByRole("definition").nth(0)).toHaveText("Montag, 16. Dezember 2030");
      await expect(page.getByRole("definition").nth(1)).toHaveText("19:00 – 21:00 Uhr");
      await expect(page.getByRole("definition").nth(2)).toHaveText("Gemeindehaus");
      await expect(page.getByText("Erste Zeile")).toContainText("Zweite Zeile");
      await expect(page.getByText("Dieser Termin wurde abgesagt.")).toHaveCount(0);

      await cancelAppointmentViaApi(request, baseURL, created.id);
      await page.reload();
      await expect(page.getByText("Dieser Termin wurde abgesagt.")).toBeVisible();
      await expect(page.getByRole("heading", { level: 1 })).toHaveCSS("text-decoration-line", "line-through");

      await page.getByRole("link", { name: "Termine", exact: true }).first().click();
      await expect(page).toHaveURL(/\/termine$/);
    } finally {
      deleteAppointments(prefix);
    }
  });

  // Der Browser steht absichtlich in einer anderen Zone: Maßgeblich ist die Zeitzone des Termins.
  test.describe("Zeitzone des Termins", () => {
    test.use({ timezoneId: "America/New_York" });

    test("im Sommer und im Winter steht dieselbe Ortszeit (MESZ und MEZ), auch in der Liste", async ({ page, request }) => {
      const prefix = `Tz${uniqueName(6)}`;
      const team = await createTeamViaApi(request, baseURL, uniqueName());
      try {
        const summer = await createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}Sommer`, kind: "meeting", starts_local: "2030-07-15T19:00:00", ends_local: "2030-07-15T21:00:00" });
        const winter = await createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}Winter`, kind: "meeting", starts_local: "2030-12-16T19:00:00", ends_local: "2030-12-16T21:00:00" });
        const expected = await page.request.post("/api/v1/operations/appointment.get", { data: { id: summer.id }, headers: { origin: baseURL } });
        // Der Server hat die Zeit in UTC gespeichert: Sommer 17:00, Winter 18:00.
        expect((await expected.json()).starts_at).toMatch(/T17:00:00/);

        for (const [id, day] of [
          [summer.id, "Montag, 15. Juli 2030"],
          [winter.id, "Montag, 16. Dezember 2030"],
        ] as const) {
          await page.goto(`/termine/${id}`);
          await expect(page.getByRole("definition").nth(0)).toHaveText(day);
          await expect(page.getByRole("definition").nth(1)).toHaveText("19:00 – 21:00 Uhr");
        }

        await page.goto("/termine");
        await expect(appointmentLinks(page, prefix)).toHaveCount(2);
        await expect(appointmentLinks(page, prefix).filter({ hasText: `${prefix}Sommer` })).toContainText("19:00 – 21:00 Uhr");
        await expect(appointmentLinks(page, prefix).filter({ hasText: `${prefix}Winter` })).toContainText("19:00 – 21:00 Uhr");
      } finally {
        deleteAppointments(prefix);
      }
    });
  });
});

test.describe("Zustände der Terminliste", () => {
  const team = { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik", parent_team_id: null, member: true };

  test("Leer ohne Team: Hinweis und „Zu den Teams“, keine Karte und kein Link zu Vergangenen", async ({ page }) => {
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    await page.route(TEAM_LIST, (route) => json(route, { teams: [] }));
    await page.goto("/termine");

    await expect(page.getByText("Termine gehören zu Teams. Du bist noch in keinem Team.")).toBeVisible();
    await page.getByRole("link", { name: "Zu den Teams" }).click();
    await expect(page).toHaveURL(/\/teams$/);

    await page.goBack();
    await expect(page.getByRole("heading", { name: "Als Nächstes" })).toHaveCount(0);
    await expect(page.getByRole("link", { name: /Vergangene/ })).toHaveCount(0);
  });

  test("Leer als Mitglied: „Als Nächstes“ leer, Link zu vergangenen Terminen, Unterseite leer", async ({ page }) => {
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    await page.route(TEAM_LIST, (route) => json(route, { teams: [team] }));
    await page.goto("/termine");

    await expect(page.getByText("Noch keine Termine")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Demnächst" })).toHaveCount(0);
    await page.getByRole("link", { name: "Vergangene Termine" }).click();
    await expect(page.getByText("Es gibt keine vergangenen Termine.")).toBeVisible();
  });

  test("Ladezustand ist ein Status", async ({ page }) => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(APPOINTMENT_LIST, async (route) => {
      await gate;
      await json(route, { appointments: [], truncated: false });
    });
    await page.route(TEAM_LIST, (route) => json(route, { teams: [team] }));
    await page.goto("/termine");

    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toHaveCount(1);
    release();
    await expect(page.getByText("Noch keine Termine")).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toHaveCount(0);
  });

  test("Fehlerzustand mit „Erneut versuchen“, danach die Liste und der Fokus auf der Überschrift", async ({ page }) => {
    let calls = 0;
    await page.route(APPOINTMENT_LIST, (route) => {
      calls += 1;
      return calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { appointments: [], truncated: false });
    });
    await page.route(TEAM_LIST, (route) => json(route, { teams: [team] }));
    await page.goto("/termine");

    await expect(page.getByRole("alert")).toContainText("Die Termine konnten nicht geladen werden.");
    await page.getByRole("button", { name: "Erneut versuchen" }).click();
    await expect(page.getByText("Noch keine Termine")).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(page.getByRole("heading", { level: 1, name: "Termine" })).toBeFocused();
  });

  test("Fehlerzustand der Unterseite „Vergangene“", async ({ page }) => {
    await page.route(APPOINTMENT_LIST, (route) => json(route, { code: "internal", params: {} }, 500));
    await page.goto("/termine/vergangen");
    await expect(page.getByRole("alert")).toContainText("Die Termine konnten nicht geladen werden.");
    await expect(page.getByRole("link", { name: "Termine", exact: true }).first()).toBeVisible();
  });

  test("Fehlerzustand im Detail mit „Erneut versuchen“", async ({ page }) => {
    let calls = 0;
    const detail = {
      id: "0190a1b2-0000-7000-8000-000000000099",
      team_id: team.id,
      team_name: team.name,
      title: "Leiterrunde",
      description: "",
      location: "",
      kind: "deadline",
      status: "planned",
      starts_at: "2030-12-16T22:59:00Z",
      ends_at: null,
      starts_local: "2030-12-16T23:59:00",
      ends_local: null,
      time_zone: "Europe/Berlin",
    };
    await page.route(APPOINTMENT_GET, (route) => {
      calls += 1;
      return calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, detail);
    });
    await page.goto(`/termine/${detail.id}`);

    await expect(page.getByRole("alert")).toContainText("Der Termin konnte nicht geladen werden.");
    await page.getByRole("button", { name: "Erneut versuchen" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Leiterrunde" })).toBeFocused();
    // Eine Frist steht als Zeitpunkt da, ohne Art und ohne Ort.
    await expect(page.getByRole("definition")).toHaveText(["Montag, 16. Dezember 2030", "23:59 Uhr"]);
  });

  test("auf Englisch stehen Oberfläche und Zeit in der Sprache der Oberfläche", async ({ browser }) => {
    const context = await browser.newContext({ locale: "en-GB" });
    const page = await context.newPage();
    await page.route(APPOINTMENT_LIST, (route) => json(route, { appointments: [], truncated: false }));
    await page.route(TEAM_LIST, (route) => json(route, { teams: [team] }));
    await page.goto("/termine");
    await expect(page.getByRole("heading", { level: 1, name: "Appointments" })).toBeVisible();
    await expect(page.getByText("No appointments yet")).toBeVisible();
    await context.close();
  });
});

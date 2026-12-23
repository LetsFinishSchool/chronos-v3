import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";
import { cancelAppointmentViaApi, createAppointmentViaApi, deleteAppointments, inDays, insertAppointment, insertResponse, personOf } from "./support/appointments";
import { baseURL } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { expectNoA11yViolations } from "./support/axe";
import { queryRows } from "./support/db";
import { mockSession } from "./support/auth";
import { createTeamViaApi, uniqueName } from "./support/teams";

const APPOINTMENT_LIST = "**/api/v1/operations/appointment.list";
const RESPONSE_SET = "**/api/v1/operations/response.set";

const stored = (id: string) => queryRows("SELECT status FROM response WHERE appointment_id = :'id'", { id }).map(([status]) => status);

/** Die echte Antwort von `appointment.list`, begrenzt auf die Termine dieses Tests: Der Test-Principal sieht sonst die Termine aller Läufe, und „der nächste“ wäre nie eindeutig. */
async function listOnly(page: Page, ids: () => string[]) {
  await page.route(APPOINTMENT_LIST, async (route) => {
    const body = await (await route.fetch()).json();
    await json(route, { ...body, appointments: body.appointments.filter((entry: { id: string }) => ids().includes(entry.id)).sort((a: { starts_at: string }, b: { starts_at: string }) => a.starts_at.localeCompare(b.starts_at)) });
  });
}

const cardOf = (page: Page, title: string): Locator => page.locator("article").filter({ has: page.getByRole("link", { name: title, exact: true }) });
const rowOf = (page: Page, title: string): Locator => page.getByRole("listitem").filter({ has: page.getByRole("link", { name: new RegExp(title) }) });
const yes = (card: Locator): Locator => card.getByRole("button", { name: "Zusage" });
const no = (card: Locator): Locator => card.getByRole("button", { name: "Absage" });

type Fixture = { prefix: string; team: { id: string }; next: { id: string; title: string }; later: { id: string; title: string }; cleanup: () => void };

async function fixture(request: APIRequestContext): Promise<Fixture> {
  const prefix = `Rn${uniqueName(6)}`;
  const team = await createTeamViaApi(request, baseURL, uniqueName());
  const make = async (days: number, name: string, over: { kind?: "meeting" | "deadline" } = {}) => {
    const title = `${prefix} ${name}`;
    const deadline = over.kind === "deadline";
    const { id } = await createAppointmentViaApi(request, baseURL, {
      team_id: team.id,
      title,
      kind: over.kind ?? "meeting",
      starts_local: inDays(days),
      ...(deadline ? {} : { ends_local: inDays(days, "21:00") }),
    });
    return { id, title };
  };
  const next = await make(1, "Nächster");
  const later = await make(2, "Später");
  return { prefix, team, next, later, cleanup: () => deleteAppointments(prefix) };
}

test.describe("Antwort in Terminzeile und Karte „Als Nächstes“", () => {
  test("Zeile zeigt „Noch nicht geantwortet“; Zusage in der Karte erscheint nach dem Neuladen als „Zugesagt“ in der Zeile", async ({ page, request }) => {
    const f = await fixture(request);
    const ids = [f.next.id, f.later.id];
    try {
      await listOnly(page, () => ids);
      await page.goto("/termine");
      await expect(cardOf(page, f.next.title)).toBeVisible();
      await expect(rowOf(page, f.later.title)).toContainText("Noch nicht geantwortet");
      await expect(rowOf(page, f.later.title).getByRole("button")).toHaveCount(0);

      await yes(cardOf(page, f.next.title)).click();
      await expect(yes(cardOf(page, f.next.title))).toHaveAttribute("aria-pressed", "true");
      expect(stored(f.next.id)).toEqual(["accepted"]);

      // Ein früherer Termin macht den zugesagten zur Zeile.
      const earlier = await createAppointmentViaApi(request, baseURL, { team_id: f.team.id, title: `${f.prefix} Früher`, kind: "meeting", starts_local: inDays(1, "08:00"), ends_local: inDays(1, "09:00") });
      ids.push(earlier.id);
      await page.reload();
      await expect(rowOf(page, f.next.title)).toContainText("Zugesagt");
      await expect(rowOf(page, f.later.title)).toContainText("Noch nicht geantwortet");
    } finally {
      f.cleanup();
    }
  });

  test("In der Karte zusagen, auf Absage wechseln, Neuladen zeigt den Stand; die Liste lädt dabei nicht neu", async ({ page, request }) => {
    const f = await fixture(request);
    let loads = 0;
    try {
      await listOnly(page, () => [f.next.id, f.later.id]);
      page.on("request", (r) => r.url().endsWith("appointment.list") && (loads += 1));
      await page.goto("/termine");
      const card = cardOf(page, f.next.title);
      await expect(card.getByText("Noch nicht geantwortet")).toBeVisible();

      await yes(card).click();
      await expect(yes(card)).toHaveAttribute("aria-pressed", "true");
      await expect(yes(card)).toBeFocused();
      await expect(card.getByText("Noch nicht geantwortet")).toHaveCount(0);
      await no(card).click();
      await expect(no(card)).toHaveAttribute("aria-pressed", "true");
      await expect(yes(card)).toHaveAttribute("aria-pressed", "false");
      expect(stored(f.next.id)).toEqual(["declined"]);
      expect(loads).toBe(1);

      await page.reload();
      await expect(no(cardOf(page, f.next.title))).toHaveAttribute("aria-pressed", "true");
    } finally {
      f.cleanup();
    }
  });

  test("Ein Tippen auf Titel, Team oder freie Fläche öffnet das Detail, ein Tippen auf „Zusage“ nicht", async ({ page, request }) => {
    const f = await fixture(request);
    try {
      await listOnly(page, () => [f.next.id]);
      await page.goto("/termine");
      const card = cardOf(page, f.next.title);
      await expect(page.getByRole("link", { name: f.next.title, exact: true })).toHaveText(f.next.title);

      await yes(card).click();
      await expect(yes(card)).toHaveAttribute("aria-pressed", "true");
      await expect(page).toHaveURL(/\/termine$/);

      const box = (await card.boundingBox())!;
      await page.mouse.click(box.x + box.width - 30, box.y + 30);
      await expect(page).toHaveURL(new RegExp(`/termine/${f.next.id}$`));
      await page.goBack();
      await cardOf(page, f.next.title).getByRole("link", { name: f.next.title, exact: true }).click();
      await expect(page).toHaveURL(new RegExp(`/termine/${f.next.id}$`));
    } finally {
      f.cleanup();
    }
  });

  test("Tastatur: Tab geht vom Titel zu Zusage und Absage; Leertaste speichert", async ({ page, request }) => {
    const f = await fixture(request);
    try {
      await listOnly(page, () => [f.next.id]);
      await page.goto("/termine");
      const card = cardOf(page, f.next.title);
      await card.getByRole("link", { name: f.next.title, exact: true }).focus();
      await page.keyboard.press("Tab");
      await expect(yes(card)).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(no(card)).toBeFocused();
      await page.keyboard.press("Space");
      await expect(no(card)).toHaveAttribute("aria-pressed", "true");
      expect(stored(f.next.id)).toEqual(["declined"]);
    } finally {
      f.cleanup();
    }
  });

  test("Begonnener Termin: Antwort nur lesbar, mit und ohne Antwort, in Karte und Zeile ohne Buttons", async ({ page, request }) => {
    const f = await fixture(request);
    const started = insertAppointment(f.team.id, `${f.prefix} Begonnen`, "-10 minutes", "3 hours");
    const startedAnswered = insertAppointment(f.team.id, `${f.prefix} Begonnen2`, "-5 minutes", "3 hours");
    insertResponse(startedAnswered, personOf(f.team.id), "accepted");
    try {
      await listOnly(page, () => [started]);
      await page.goto("/termine");
      const card = cardOf(page, `${f.prefix} Begonnen`);
      await expect(card.getByText("Nicht geantwortet", { exact: true })).toBeVisible();
      await expect(card.getByText("Der Termin hat begonnen.")).toBeVisible();
      await expect(card.getByRole("button")).toHaveCount(0);

      await page.unroute(APPOINTMENT_LIST);
      await listOnly(page, () => [started, startedAnswered]);
      await page.reload();
      await expect(rowOf(page, `${f.prefix} Begonnen2`)).toContainText("Zugesagt");
    } finally {
      f.cleanup();
    }
  });

  test("Meldet der Server „abgesagt“, wird der Block nur lesbar; „nicht mehr verfügbar“ lässt die Karte stehen", async ({ page, request }) => {
    const f = await fixture(request);
    try {
      await listOnly(page, () => [f.next.id]);
      await page.goto("/termine");
      const card = cardOf(page, f.next.title);
      await page.route(RESPONSE_SET, (route) => json(route, { code: "validation_error", params: { field: "appointment", reason: "cancelled" } }, 422));
      await yes(card).click();
      await expect(card.getByText("Der Termin ist abgesagt.")).toBeVisible();
      await expect(card.getByRole("button")).toHaveCount(0);

      await page.unroute(RESPONSE_SET);
      await page.reload();
      await page.route(RESPONSE_SET, (route) => json(route, { code: "not_found", params: {} }, 404));
      await yes(cardOf(page, f.next.title)).click();
      await expect(cardOf(page, f.next.title)).toBeVisible();
      await expect(cardOf(page, f.next.title).getByText("Dieser Termin ist nicht mehr verfügbar.", { exact: false })).toBeVisible();
    } finally {
      f.cleanup();
    }
  });

  test("Abgesagter Termin: die Zeile trägt nur „Termin abgesagt“, auch mit gegebener Antwort", async ({ page, request }) => {
    const f = await fixture(request);
    try {
      insertResponse(f.later.id, personOf(f.team.id), "accepted");
      await cancelAppointmentViaApi(request, baseURL, f.later.id);
      await listOnly(page, () => [f.next.id, f.later.id]);
      await page.goto("/termine");
      const row = rowOf(page, f.later.title);
      await expect(row).toContainText("Termin abgesagt");
      await expect(row).not.toContainText("Zugesagt");
      await expect(row).not.toContainText("Noch nicht geantwortet");
    } finally {
      f.cleanup();
    }
  });

  test("„Nur Zeitpunkt“: weder Antwortbereich in der Karte noch Badge in der Zeile", async ({ page, request }) => {
    const f = await fixture(request);
    const prefix = f.prefix;
    try {
      const make = async (days: number, name: string) => {
        const title = `${prefix} ${name}`;
        const { id } = await createAppointmentViaApi(request, baseURL, { team_id: f.team.id, title, kind: "deadline", starts_local: inDays(days, "10:00") });
        return { id, title };
      };
      const first = await make(1, "Frist A");
      const second = await make(2, "Frist B");
      await listOnly(page, () => [first.id, second.id]);
      await page.goto("/termine");
      await expect(cardOf(page, first.title)).toBeVisible();
      await expect(cardOf(page, first.title).getByText("Deine Antwort")).toHaveCount(0);
      await expect(rowOf(page, second.title)).toBeVisible();
      await expect(rowOf(page, second.title)).not.toContainText("Noch nicht geantwortet");
    } finally {
      f.cleanup();
    }
  });

  for (const size of [320, 1280]) {
    test(`axe ohne Verstöße und kein horizontales Scrollen auf ${size} px, Liste und Startseite`, async ({ page, request }) => {
      const f = await fixture(request);
      try {
        await page.setViewportSize({ width: size, height: 800 });
        await listOnly(page, () => [f.next.id, f.later.id]);
        // Die Startseite für Angemeldete braucht eine Sitzung; der Test-Principal des Servers hat keine.
        await mockSession(page, { authenticated: true });
        for (const path of ["/termine", "/"]) {
          await page.goto(path);
          await expect(cardOf(page, f.next.title)).toBeVisible();
          await expect(cardOf(page, f.next.title).getByText("Noch nicht geantwortet")).toBeVisible();
          await expectNoA11yViolations(page);
          expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
          await yes(cardOf(page, f.next.title)).click();
          await expect(yes(cardOf(page, f.next.title))).toHaveAttribute("aria-pressed", "true");
          await expectNoA11yViolations(page);
          queryRows("DELETE FROM response WHERE appointment_id = :'id'", { id: f.next.id });
        }
      } finally {
        f.cleanup();
      }
    });
  }
});

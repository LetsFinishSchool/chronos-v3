import { expect, test, type Locator, type Page } from "@playwright/test";
import { cancelAppointmentViaApi, insertAppointment } from "./support/appointments";
import { baseURL, createFixture, openDetail } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { expectNoA11yViolations } from "./support/axe";
import { queryRows } from "./support/db";

const RESPONSE_SET = "**/api/v1/operations/response.set";

const block = (page: Page): Locator => page.getByRole("group", { name: "Deine Antwort" });
const yes = (page: Page): Locator => block(page).getByRole("button", { name: "Zusage" });
const no = (page: Page): Locator => block(page).getByRole("button", { name: "Absage" });
const stored = (id: string) => queryRows("SELECT status FROM response WHERE appointment_id = :'id'", { id }).map(([status]) => status);

test.describe("Antwort setzen und ändern", () => {
  test("Zusagen, auf Absage ändern, Neuladen zeigt den Stand; der Fokus bleibt auf dem Button", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await expect(page.getByText("Noch nicht geantwortet")).toBeVisible();
      await expect(yes(page)).toHaveAttribute("aria-pressed", "false");
      await expect(no(page)).toHaveAttribute("aria-pressed", "false");

      await yes(page).click();
      await expect(yes(page)).toHaveAttribute("aria-pressed", "true");
      await expect(no(page)).toHaveAttribute("aria-pressed", "false");
      await expect(yes(page)).toBeFocused();
      await expect(page.getByText("Noch nicht geantwortet")).toHaveCount(0);
      expect(stored(fixture.id)).toEqual(["accepted"]);

      await no(page).click();
      await expect(no(page)).toHaveAttribute("aria-pressed", "true");
      await expect(yes(page)).toHaveAttribute("aria-pressed", "false");
      await expect(no(page)).toBeFocused();
      expect(stored(fixture.id)).toEqual(["declined"]);

      await page.reload();
      await expect(no(page)).toHaveAttribute("aria-pressed", "true");
      await expect(yes(page)).toHaveAttribute("aria-pressed", "false");
    } finally {
      fixture.cleanup();
    }
  });

  test("Auf 320 px stehen beide Buttons nebeneinander und ein Tippen speichert", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await page.setViewportSize({ width: 320, height: 700 });
      await openDetail(page, fixture);
      const [a, b] = [await yes(page).boundingBox(), await no(page).boundingBox()];
      expect(Math.abs(a!.y - b!.y)).toBeLessThan(2);
      expect(b!.x).toBeGreaterThan(a!.x + a!.width - 1);
      expect(b!.x + b!.width).toBeLessThanOrEqual(320);
      await no(page).click();
      await expect(no(page)).toHaveAttribute("aria-pressed", "true");
      expect(stored(fixture.id)).toEqual(["declined"]);
    } finally {
      fixture.cleanup();
    }
  });

  test("Beim Speichern: gewählter Button lädt, der andere ist gesperrt, keine zweite Anfrage", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    let calls = 0;
    await page.route(RESPONSE_SET, async (route) => {
      calls += 1;
      await gate;
      await route.continue();
    });
    try {
      await openDetail(page, fixture);
      await yes(page).click();
      await expect(yes(page)).toHaveAttribute("aria-busy", "true");
      await expect(no(page)).toBeDisabled();
      await expect(page.getByRole("status").filter({ hasText: "Antwort wird gespeichert …" })).toBeVisible();
      await yes(page).click({ force: true });
      release();
      await expect(yes(page)).toHaveAttribute("aria-pressed", "true");
      await expect(page.getByText("Antwort wird gespeichert …")).toHaveCount(0);
      expect(calls).toBe(1);
    } finally {
      release();
      fixture.cleanup();
    }
  });

  test("Serverfehler: Meldung, die vorherige Antwort bleibt, ein zweiter Versuch gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = false;
    await page.route(RESPONSE_SET, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      await yes(page).click();
      await expect(yes(page)).toHaveAttribute("aria-pressed", "true");

      fail = true;
      await no(page).click();
      await expect(page.getByRole("alert").filter({ hasText: "Die Antwort konnte nicht gespeichert werden. Bitte erneut versuchen." })).toBeVisible();
      await expect(yes(page)).toHaveAttribute("aria-pressed", "true");
      await expect(no(page)).toBeEnabled();
      await expect(no(page)).toBeFocused();
      expect(stored(fixture.id)).toEqual(["accepted"]);

      fail = false;
      await no(page).click();
      await expect(no(page)).toHaveAttribute("aria-pressed", "true");
      await expect(page.getByRole("alert")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen nicht mehr verfügbar: Warnung, Buttons gesperrt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(RESPONSE_SET, (route) => json(route, { code: "not_found", params: {} }, 404));
    try {
      await openDetail(page, fixture);
      await yes(page).click();
      // Die Seite lädt den Termin still neu; ist er fort, ersetzt die Seite den Block durch „nicht gefunden“, sonst bleibt die Warnung stehen.
      await page.unroute(RESPONSE_SET);
      await expect(page.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(yes(page)).toBeDisabled();
      await expect(no(page)).toBeDisabled();
      expect(stored(fixture.id)).toEqual([]);
    } finally {
      fixture.cleanup();
    }
  });

  test("Der Server meldet „begonnen“: Der Block ist sofort nur lesbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(RESPONSE_SET, (route) => json(route, { code: "validation_error", params: { field: "appointment", reason: "started" } }, 422));
    try {
      await openDetail(page, fixture);
      await yes(page).click();
      await expect(page.getByText("Der Termin hat begonnen.")).toBeVisible();
      await expect(page.getByText("Nicht geantwortet")).toBeVisible();
      await expect(block(page)).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin hat begonnen: nur lesbar, mit und ohne Antwort", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const started = insertAppointment(fixture.team.id, `${fixture.prefix} Begonnen`, "-2 hours", "4 hours");
    try {
      await page.goto(`/termine/${started}`);
      await expect(page.getByRole("heading", { level: 1, name: `${fixture.prefix} Begonnen` })).toBeVisible();
      await expect(page.getByText("Der Termin hat begonnen.")).toBeVisible();
      await expect(page.getByText("Nicht geantwortet")).toBeVisible();
      await expect(page.getByRole("button", { name: "Zusage" })).toHaveCount(0);

      queryRows("INSERT INTO response (appointment_id, person_id, status) SELECT :'id', person_id, 'accepted' FROM membership WHERE team_id = :'team'", { id: started, team: fixture.team.id });
      await page.reload();
      await expect(page.getByText("Zugesagt", { exact: true })).toBeVisible();
      await expect(page.getByRole("button", { name: "Absage" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Abgesagter Termin: nur lesbar, die Antwort bleibt sichtbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await no(page).click();
      await expect(no(page)).toHaveAttribute("aria-pressed", "true");
      await cancelAppointmentViaApi(request, baseURL, fixture.id);

      await page.reload();
      await expect(page.getByText("Der Termin ist abgesagt.")).toBeVisible();
      await expect(block(page)).toHaveCount(0);
      await expect(page.locator("section").filter({ hasText: "Deine Antwort" }).getByText("Abgesagt", { exact: true })).toBeVisible();
      await expect(page.getByRole("button", { name: "Zusage" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("„Nur Zeitpunkt“ zeigt keinen Antwortblock", async ({ page, request }) => {
    const fixture = await createFixture(request, { kind: "deadline" });
    try {
      await openDetail(page, fixture);
      await expect(page.getByText("Deine Antwort")).toHaveCount(0);
      await expect(page.getByRole("button", { name: "Zusage" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  for (const viewport of [
    { width: 320, height: 700 },
    { width: 1280, height: 900 },
  ]) {
    test(`axe ohne Verstöße bei ${viewport.width} px, offen und zugesagt`, async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        await page.setViewportSize(viewport);
        await openDetail(page, fixture);
        await expect(page.getByText("Noch nicht geantwortet")).toBeVisible();
        await expectNoA11yViolations(page);

        await yes(page).click();
        await expect(yes(page)).toHaveAttribute("aria-pressed", "true");
        await expectNoA11yViolations(page);

        await no(page).click();
        await expect(no(page)).toHaveAttribute("aria-pressed", "true");
        await expectNoA11yViolations(page);
      } finally {
        fixture.cleanup();
      }
    });
  }
});

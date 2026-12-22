import { expect, test, type Locator, type Page } from "@playwright/test";
import { insertPerson, insertResponse, personOf } from "./support/appointments";
import { createFixture, openDetail, type Fixture } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { expectNoA11yViolations } from "./support/axe";
import { queryRows } from "./support/db";

const SUMMARY = "**/api/v1/operations/response.summary";

const card = (page: Page): Locator => page.locator("section").filter({ has: page.getByRole("heading", { level: 2, name: "Antworten" }) });
const head = (page: Page, group: string): Locator => card(page).getByRole("button", { name: new RegExp(`^${group} \\(\\d+\\)$`) });
const yes = (page: Page): Locator => page.getByRole("group", { name: "Deine Antwort" }).getByRole("button", { name: "Zusage" });

/** Anzeigename der Test-Person, wie ihn die Übersicht zeigt. */
function ownName(fixture: Fixture): string {
  const [[name = ""] = []] = queryRows("SELECT coalesce(display_name, '') FROM person WHERE id = :'id'", { id: personOf(fixture.team.id) });
  return name || "Ohne Namen";
}

function mixed(fixture: Fixture) {
  const emma = insertPerson(`${fixture.prefix} Emma`, fixture.team.id);
  const jonas = insertPerson(`${fixture.prefix} Jonas`, fixture.team.id);
  insertPerson(`${fixture.prefix} Lena`, fixture.team.id);
  insertResponse(fixture.id, emma, "accepted");
  insertResponse(fixture.id, jonas, "declined");
}

test.describe("Antwortübersicht im Termin-Detail", () => {
  test("zeigt drei Gruppen mit Zahl und Namen; die eigene Antwort aktualisiert sie ohne Meldung und ohne Fokusverlust", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      mixed(fixture);
      await openDetail(page, fixture);
      await expect(head(page, "Zugesagt")).toHaveText(`Zugesagt (1)`);
      await expect(head(page, "Abgesagt")).toHaveText(`Abgesagt (1)`);
      await expect(head(page, "Offen")).toHaveText(`Offen (2)`);
      await expect(card(page).getByText(`${fixture.prefix} Emma`)).toBeVisible();
      await expect(card(page).getByText(`${fixture.prefix} Jonas`)).toBeVisible();
      await expect(card(page).getByText(`${fixture.prefix} Lena`)).toBeVisible();
      await expect(card(page).getByText(ownName(fixture))).toBeVisible();

      const order = await card(page).getByRole("button", { expanded: true }).allTextContents();
      expect(order.map((text) => text.trim().split(" ")[0])).toEqual(["Zugesagt", "Abgesagt", "Offen"]);

      await yes(page).click();
      await expect(head(page, "Zugesagt")).toHaveText("Zugesagt (2)");
      await expect(head(page, "Offen")).toHaveText("Offen (1)");
      await expect(yes(page)).toBeFocused();
      await expect(card(page).getByRole("status")).toHaveCount(0);
      await expect(page.getByRole("alert")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Gruppen lassen sich per Tastatur ein- und ausklappen; das Neuladen setzt das nicht zurück", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      mixed(fixture);
      await openDetail(page, fixture);
      const open = head(page, "Offen");
      await expect(open).toHaveAttribute("aria-expanded", "true");
      const controls = await open.getAttribute("aria-controls");
      expect(controls).toBeTruthy();
      await expect(page.locator(`#${controls}`)).toBeVisible();

      await open.focus();
      await page.keyboard.press("Enter");
      await expect(open).toHaveAttribute("aria-expanded", "false");
      await expect(card(page).getByText(`${fixture.prefix} Lena`)).toHaveCount(0);

      await yes(page).click();
      await expect(head(page, "Offen")).toHaveText("Offen (1)");
      await expect(head(page, "Offen")).toHaveAttribute("aria-expanded", "false");

      await open.focus();
      await page.keyboard.press("Space");
      await expect(open).toHaveAttribute("aria-expanded", "true");
      await expect(card(page).getByText(`${fixture.prefix} Lena`)).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Leer: Gruppen ohne Namen zeigen „Niemand“ und die Zahl 0", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await expect(head(page, "Zugesagt")).toHaveText("Zugesagt (0)");
      await expect(head(page, "Abgesagt")).toHaveText("Abgesagt (0)");
      await expect(card(page).getByText("Niemand")).toHaveCount(2);
    } finally {
      fixture.cleanup();
    }
  });

  test("Lange Liste: „und N weitere“, die Zahl in der Kopfzeile bleibt die volle Zahl", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const people = Array.from({ length: 500 }, (_, i) => ({ id: `p${i}`, display_name: i === 3 ? null : `Person ${i}` }));
    await page.route(SUMMARY, (route) =>
      json(route, { responds: true, truncated: true, accepted: { count: 0, people: [] }, declined: { count: 0, people: [] }, open: { count: 612, people } }),
    );
    try {
      await openDetail(page, fixture);
      await expect(head(page, "Offen")).toHaveText("Offen (612)");
      await expect(card(page).getByText("und 112 weitere")).toBeVisible();
      await expect(card(page).getByText("Ohne Namen")).toHaveCount(1);
    } finally {
      fixture.cleanup();
    }
  });

  test("Laden: Titel sofort, Skelett und Hinweis, danach die Gruppen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(SUMMARY, async (route) => {
      await gate;
      await route.continue();
    });
    try {
      await openDetail(page, fixture);
      await expect(page.getByRole("heading", { level: 2, name: "Antworten" })).toBeVisible();
      await expect(card(page).getByRole("status")).toHaveText("Lädt …");
      await expect(card(page).getByRole("button")).toHaveCount(0);
      release();
      await expect(head(page, "Offen")).toBeVisible();
      await expect(card(page).getByRole("status")).toHaveCount(0);
    } finally {
      release();
      fixture.cleanup();
    }
  });

  test("Fehler: Meldung und „Erneut versuchen“ nur im Bereich, der Rest bleibt bedienbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(SUMMARY, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      await expect(card(page).getByRole("alert")).toHaveText(/Die Antworten konnten nicht geladen werden\./);
      await expect(yes(page)).toBeEnabled();
      await expect(page.getByRole("heading", { level: 1, name: fixture.title })).toBeVisible();

      fail = false;
      await card(page).getByRole("button", { name: "Erneut versuchen" }).click();
      await expect(head(page, "Offen")).toBeVisible();
      await expect(card(page).getByRole("alert")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin nicht mehr sichtbar: der Bereich verschwindet", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(SUMMARY, (route) => json(route, { code: "not_found", params: {} }, 404));
    let gets = 0;
    page.on("request", (req) => {
      if (req.url().endsWith("/appointment.get")) gets += 1;
    });
    try {
      await openDetail(page, fixture);
      await expect.poll(() => gets).toBe(2);
      await expect(page.getByRole("group", { name: "Deine Antwort" })).toBeVisible();
      await expect(page.getByRole("heading", { level: 2, name: "Antworten" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Antwortet niemand (responds: false): der Bereich erscheint nicht", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const none = { count: 0, people: [] };
    await page.route(SUMMARY, (route) => json(route, { responds: false, truncated: false, accepted: none, declined: none, open: none }));
    try {
      await openDetail(page, fixture);
      await expect(page.getByRole("group", { name: "Deine Antwort" })).toBeVisible();
      await expect(page.getByRole("heading", { level: 2, name: "Antworten" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Schlägt das stille Neuladen nach der eigenen Antwort fehl, erscheint die Fehlermeldung statt falscher Zahlen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = false;
    await page.route(SUMMARY, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      await expect(head(page, "Offen")).toHaveText("Offen (1)");
      fail = true;
      await yes(page).click();
      await expect(card(page).getByRole("alert")).toHaveText(/Die Antworten konnten nicht geladen werden\./);
      await expect(yes(page)).toHaveAttribute("aria-pressed", "true");
    } finally {
      fixture.cleanup();
    }
  });

  test("„Nur Zeitpunkt“ zeigt keinen Bereich", async ({ page, request }) => {
    const fixture = await createFixture(request, { kind: "deadline" });
    try {
      await openDetail(page, fixture);
      await expect(page.getByRole("heading", { level: 2, name: "Antworten" })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Namen stehen auf 320 und 767 px in einer, ab 768 px in mehreren Spalten", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const people = Array.from({ length: 12 }, (_, i) => ({ id: `p${i}`, display_name: `Person ${i}` }));
    await page.route(SUMMARY, (route) =>
      json(route, { responds: true, truncated: false, accepted: { count: 12, people }, declined: { count: 0, people: [] }, open: { count: 0, people: [] } }),
    );
    const columns = async () => new Set(await card(page).getByRole("listitem").evaluateAll((items) => items.map((item) => Math.round(item.getBoundingClientRect().x)))).size;
    try {
      await page.setViewportSize({ width: 320, height: 800 });
      await openDetail(page, fixture);
      await expect(card(page).getByText("Person 11")).toBeVisible();
      expect(await columns()).toBe(1);
      await page.setViewportSize({ width: 767, height: 800 });
      await expect.poll(columns).toBe(1);
      await page.setViewportSize({ width: 768, height: 800 });
      await expect.poll(columns).toBeGreaterThan(1);
      await page.setViewportSize({ width: 1280, height: 900 });
      await expect.poll(columns).toBeGreaterThan(1);
    } finally {
      fixture.cleanup();
    }
  });

  for (const viewport of [
    { width: 320, height: 700 },
    { width: 1280, height: 900 },
  ]) {
    test(`axe ohne Verstöße bei ${viewport.width} px: Normal, Leer, Fehler`, async ({ page, request }) => {
      const empty = await createFixture(request);
      const filled = await createFixture(request);
      let fail = false;
      await page.route(SUMMARY, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
      try {
        mixed(filled);
        await page.setViewportSize(viewport);
        await openDetail(page, filled);
        await expect(head(page, "Offen")).toBeVisible();
        await expectNoA11yViolations(page);

        await openDetail(page, empty);
        await expect(card(page).getByText("Niemand")).toHaveCount(2);
        await expectNoA11yViolations(page);

        fail = true;
        await openDetail(page, empty);
        await expect(card(page).getByRole("alert")).toBeVisible();
        await expectNoA11yViolations(page);
      } finally {
        empty.cleanup();
        filled.cleanup();
      }
    });
  }
});

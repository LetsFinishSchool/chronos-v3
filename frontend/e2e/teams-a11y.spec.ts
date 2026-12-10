import { expect, test, type Page, type Route } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";

const LIST = "**/api/v1/operations/team.list";
const CREATE = "**/api/v1/operations/team.create";
const TEAMS = [
  { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik" },
  { id: "0190a1b2-0000-7000-8000-000000000043", name: "W".repeat(32) },
];

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

type ListState = "loading" | "empty" | "error" | "filled";

/** Der Ladezustand bleibt stehen: die Anfrage wird nie beantwortet. */
async function showList(page: Page, state: ListState) {
  await page.route(LIST, (route) => {
    switch (state) {
      case "loading":
        return;
      case "empty":
        return json(route, { teams: [] });
      case "error":
        return json(route, { code: "internal", params: {} }, 500);
      case "filled":
        return json(route, { teams: TEAMS });
    }
  });
  await page.goto("/teams");
}

async function expectState(page: Page, state: ListState, texts: { loading: string; empty: string; error: string; create: string }) {
  switch (state) {
    case "loading":
      await expect(page.getByRole("status").filter({ hasText: texts.loading })).toBeVisible();
      break;
    case "empty":
      await expect(page.getByText(texts.empty)).toBeVisible();
      break;
    case "error":
      await expect(page.getByRole("alert")).toContainText(texts.error);
      break;
    case "filled":
      await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);
      break;
  }
}

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

const STATES: ListState[] = ["loading", "empty", "error", "filled"];

const LANGUAGES = [
  {
    locale: "de-DE",
    lang: "de",
    texts: { loading: "Lädt …", empty: "Du bist noch in keinem Team.", error: "Die Teams konnten nicht geladen werden.", create: "Team anlegen" },
    tooLong: "Der Name darf höchstens 32 Zeichen lang sein.",
    saveError: "Das Team konnte nicht angelegt werden.",
    submit: "Anlegen",
  },
  {
    locale: "en-GB",
    lang: "en",
    texts: { loading: "Loading …", empty: "You are not in any team yet.", error: "The teams could not be loaded.", create: "Create team" },
    tooLong: "The name must be at most 32 characters long.",
    saveError: "The team could not be created.",
    submit: "Create",
  },
];

const DE = LANGUAGES[0]!;

for (const language of LANGUAGES) {
  test.describe(`Barrierefreiheit (${language.lang})`, () => {
    test.use({ locale: language.locale });

    for (const state of STATES) {
      test(`Teamliste im Zustand ${state}: axe ohne Verstöße`, async ({ page }) => {
        await showList(page, state);
        await expect(page.locator("html")).toHaveAttribute("lang", language.lang);
        await expectState(page, state, language.texts);
        await expectNoA11yViolations(page);
      });
    }

    test("geöffneter Dialog, mit Feldfehler und mit Speicherfehler: axe ohne Verstöße", async ({ page }) => {
      await page.route(CREATE, (route) => json(route, { code: "internal", params: {} }, 500));
      await showList(page, "filled");
      await page.getByRole("button", { name: language.texts.create, exact: true }).click();
      const dialog = page.getByRole("dialog");
      await expect(dialog).toBeVisible();
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("a".repeat(33));
      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("textbox")).toHaveAccessibleDescription(language.tooLong);
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("Technik");
      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("alert")).toContainText(language.saveError);
      await expectNoA11yViolations(page);
    });
  });
}

test.describe("Dunkelmodus", () => {
  test.use({ colorScheme: "dark" });

  for (const state of STATES) {
    test(`Teamliste im Zustand ${state}: axe ohne Verstöße`, async ({ page }) => {
      await showList(page, state);
      await expectNoA11yViolations(page);
    });
  }
});

test.describe("Tastatur", () => {
  test("Team anlegen allein mit der Tastatur", async ({ page }) => {
    await page.route(CREATE, (route) => json(route, { id: "0190a1b2-0000-7000-8000-000000000060", name: "Neu" }));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);

    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
    await page.keyboard.press("Enter");

    const dialog = page.getByRole("dialog", { name: "Team anlegen" });
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await page.keyboard.type("Neu");
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
  });

  test("Erneut versuchen allein mit der Tastatur", async ({ page }) => {
    let calls = 0;
    await page.route(LIST, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { teams: TEAMS })));
    await page.goto("/teams");
    await expect(page.getByRole("alert")).toBeVisible();

    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Erneut versuchen" })).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeFocused();
  });
});

test.describe("320 px Breite", () => {
  test.use({ viewport: { width: 320, height: 640 } });

  for (const state of STATES) {
    test(`Teamliste im Zustand ${state}: kein horizontales Scrollen`, async ({ page }) => {
      await showList(page, state);
      await expectState(page, state, DE.texts);
      await noHorizontalScroll(page);
    });
  }

  test("Dialog mit Feldfehler und Speicherfehler: kein horizontales Scrollen, Buttons erreichbar", async ({ page }) => {
    await page.route(CREATE, (route) => json(route, { code: "internal", params: {} }, 500));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);
    const create = page.getByRole("button", { name: "Team anlegen", exact: true });
    expect((await create.boundingBox())!.width).toBeLessThan(60);
    await create.click();
    const dialog = page.getByRole("dialog");

    await dialog.getByRole("textbox").fill("W".repeat(33));
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByRole("textbox")).toHaveAttribute("aria-invalid", "true");
    await noHorizontalScroll(page);

    await dialog.getByRole("textbox").fill("W".repeat(32));
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByRole("alert")).toBeVisible();
    await noHorizontalScroll(page);
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeInViewport();
  });
});

import { expect, test, type Page, type Route } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";
import { chain, entry } from "./support/teams";

const LIST = "**/api/v1/operations/team.list";
const CREATE = "**/api/v1/operations/team.create";
const RENAME = "**/api/v1/operations/team.rename";
const PREVIEW = "**/api/v1/operations/team.delete_preview";
const DELETE = "**/api/v1/operations/team.delete";
const TEAMS = [
  { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik", parent_team_id: null, member: true },
  { id: "0190a1b2-0000-7000-8000-000000000043", name: "W".repeat(32), parent_team_id: null, member: true },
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

type DeleteState = "counting" | "count-error" | "ready" | "ready-single" | "ready-appointments" | "ready-both" | "delete-error" | "deleting" | "denied" | "deleted";
const DELETE_STATES: DeleteState[] = ["counting", "count-error", "ready", "ready-single", "ready-appointments", "ready-both", "delete-error", "deleting", "denied", "deleted"];

/** Öffnet den Löschdialog für „Technik“ und bringt ihn in den Zustand; „deleted“ schließt ihn und zeigt die Statusmeldung. */
async function showDeletion(page: Page, state: DeleteState, name = TEAMS[0]!.name) {
  const gone = { value: false };
  const id = TEAMS[0]!.id;
  await page.route(LIST, (route) => json(route, { teams: gone.value ? TEAMS.slice(1) : TEAMS.map((team) => (team.id === id ? { ...team, name } : team)) }));
  await page.route(PREVIEW, (route) => {
    switch (state) {
      case "counting":
        return;
      case "count-error":
        return json(route, { code: "internal", params: {} }, 500);
      case "denied":
        return json(route, { code: "not_found", params: {} }, 404);
      case "ready-single":
        return json(route, { id, name, sub_teams: 0, appointments: 0 });
      case "ready-appointments":
        return json(route, { id, name, sub_teams: 0, appointments: 5 });
      case "ready-both":
        return json(route, { id, name, sub_teams: 3, appointments: 5 });
      default:
        return json(route, { id, name, sub_teams: 3, appointments: 0 });
    }
  });
  await page.route(DELETE, (route) => {
    switch (state) {
      case "delete-error":
        return json(route, { code: "internal", params: {} }, 500);
      case "deleting":
        return;
      default:
        gone.value = true;
        return json(route, { id, deleted_teams: 4 });
    }
  });
  await page.goto("/teams");
  await page.getByRole("button", { name: /^(Team „.*“ löschen|Delete team “.*”)$/ }).first().click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  if (["delete-error", "deleting", "deleted"].includes(state)) {
    await dialog.getByRole("button", { name: /^(Team und 3 Unter-Teams löschen|Delete team and 3 sub-teams)$/ }).click();
  }
  return dialog;
}

const LANGUAGES = [
  {
    locale: "de-DE",
    lang: "de",
    texts: { loading: "Lädt …", empty: "Du bist noch in keinem Team.", error: "Die Teams konnten nicht geladen werden.", create: "Team anlegen" },
    tooLong: "Der Name darf höchstens 32 Zeichen lang sein.",
    saveError: "Das Team konnte nicht angelegt werden.",
    submit: "Anlegen",
    renameAction: "Team Technik umbenennen",
    renameTitle: "Team umbenennen",
    renameSubmit: "Speichern",
    renameSaveError: "Das Team konnte nicht gespeichert werden.",
    renameNotPermitted: "Du bist nicht Mitglied dieses Teams",
    renamed: "Team umbenannt",
    notMember: "Nicht Mitglied",
    childAction: "Unter-Team von Technik anlegen",
    childTitle: "Unter-Team von „Technik“ anlegen",
    childSaveError: "Das Unter-Team konnte nicht angelegt werden.",
    childNotPermitted: "Das Team „Technik“ ist nicht mehr verfügbar",
    childCreated: "Unter-Team „Neuer Name“ von „Technik“ angelegt.",
    deleteAction: (name: string) => `Team „${name}“ löschen`,
    deleteTitle: (name: string) => `Team „${name}“ löschen?`,
    counting: "Betroffene Teams und Termine werden gezählt …",
    countError: "Die betroffenen Teams und Termine konnten nicht gezählt werden.",
    deleteError: "Das Team konnte nicht gelöscht werden.",
    denied: "Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied.",
    deleted: "Team gelöscht",
    deleteText: "und seine 3 Unter-Teams werden gelöscht.",
    deleteSubmit: "Team löschen",
    deleteSubmitChildren: "Team und 3 Unter-Teams löschen",
    appointmentsText: "hat keine Unter-Teams und wird mit seinen 5 Terminen gelöscht.",
    appointmentsSubmit: "Team und 5 Termine löschen",
    bothText: "seine 3 Unter-Teams und 5 Termine werden gelöscht.",
    bothSubmit: "Team, 3 Unter-Teams und 5 Termine löschen",
  },
  {
    locale: "en-GB",
    lang: "en",
    texts: { loading: "Loading …", empty: "You are not in any team yet.", error: "The teams could not be loaded.", create: "Create team" },
    tooLong: "The name must be at most 32 characters long.",
    saveError: "The team could not be created.",
    submit: "Create",
    renameAction: "Rename team Technik",
    renameTitle: "Rename team",
    renameSubmit: "Save",
    renameSaveError: "The team could not be saved.",
    renameNotPermitted: "You are not a member of this team",
    renamed: "Team renamed",
    notMember: "Not a member",
    childAction: "Create sub-team of Technik",
    childTitle: "Create sub-team of “Technik”",
    childSaveError: "The sub-team could not be created.",
    childNotPermitted: "The team “Technik” is no longer available",
    childCreated: "Sub-team “Neuer Name” of “Technik” created.",
    deleteAction: (name: string) => `Delete team “${name}”`,
    deleteTitle: (name: string) => `Delete team “${name}”?`,
    counting: "Counting the affected teams and appointments …",
    countError: "The affected teams and appointments could not be counted.",
    deleteError: "The team could not be deleted.",
    denied: "The team no longer exists, or you are no longer a member.",
    deleted: "Team deleted",
    deleteText: "and its 3 sub-teams will be deleted.",
    deleteSubmit: "Delete team",
    deleteSubmitChildren: "Delete team and 3 sub-teams",
    appointmentsText: "has no sub-teams and will be deleted with its 5 appointments.",
    appointmentsSubmit: "Delete team and 5 appointments",
    bothText: "its 3 sub-teams and 5 appointments will be deleted.",
    bothSubmit: "Delete team, 3 sub-teams and 5 appointments",
  },
];

const DE = LANGUAGES[0]!;

/** Acht Ebenen; drei Zeilen ohne Mitgliedschaft: ein Unter-Team von Ebene 1, eine zweite Wurzel und deren Unter-Team. */
const TREE = [
  ...chain(8),
  entry(200, "Geschwister ohne Mitgliedschaft", 101, false),
  entry(201, "Zweite Wurzel", null, false),
  entry(202, "W".repeat(32), 201, false),
];

// Klappt beide Wurzeln ein: „Ebene 0“ hat acht Unter-Teams, „Zweite Wurzel“ eines (mit 32 Zeichen langem Namen).
async function collapseAll(page: Page) {
  const roots = page.locator("main > ul > li > .row button[aria-expanded]");
  await expect(roots).toHaveCount(2);
  for (const root of await roots.all()) await root.click();
  await expect(page.getByText(/^(8|1) (Unter-Teams?|sub-teams?)$/)).toHaveCount(2);
}

const VIEWPORTS = [
  { name: "Mobil", width: 320, height: 800 },
  { name: "Tablet", width: 768, height: 1024 },
  { name: "Desktop", width: 1280, height: 800 },
];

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

    for (const viewport of VIEWPORTS) {
      test(`Team-Baum mit Unter-Teams und Zeilen ohne Mitgliedschaft (${viewport.name}): axe ohne Verstöße`, async ({ page }) => {
        await page.setViewportSize(viewport);
        await page.route(LIST, (route) => json(route, { teams: TREE }));
        await page.goto("/teams");
        await expect(page.locator("html")).toHaveAttribute("lang", language.lang);
        await expect(page.getByText(language.notMember)).toHaveCount(3);
        await expectNoA11yViolations(page);
      });
    }

    for (const viewport of VIEWPORTS) {
      test(`Team-Baum mit eingeklappten Teams (${viewport.name}): axe ohne Verstöße`, async ({ page }) => {
        await page.setViewportSize(viewport);
        await page.route(LIST, (route) => json(route, { teams: TREE }));
        await page.goto("/teams");
        await expect(page.locator("html")).toHaveAttribute("lang", language.lang);
        await collapseAll(page);
        await expect(page.getByText(language.notMember)).toHaveCount(1);
        await expectNoA11yViolations(page);
      });
    }

    for (const viewport of VIEWPORTS) {
      test(`Löschdialog mit Unter-Teams (${viewport.name}): axe ohne Verstöße`, async ({ page }) => {
        await page.setViewportSize(viewport);
        const dialog = await showDeletion(page, "ready");
        await expect(dialog.getByRole("button", { name: language.deleteSubmitChildren })).toBeEnabled();
        await expectNoA11yViolations(page);
      });
    }

    for (const viewport of VIEWPORTS) {
      test(`Löschdialog mit Unter-Teams und Terminen (${viewport.name}): axe ohne Verstöße, Aktionen erreichbar`, async ({ page }) => {
        await page.setViewportSize(viewport);
        const dialog = await showDeletion(page, "ready-both");
        await expect(dialog.getByRole("button", { name: language.bothSubmit, exact: true })).toBeEnabled();
        await expect(dialog.getByRole("button", { name: language.bothSubmit, exact: true })).toBeInViewport();
        await expect(dialog.getByRole("button", { name: /^(Abbrechen|Cancel)$/ })).toBeInViewport();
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

    test("Umbenennen: geöffneter Dialog, Feldfehler, Fehler im Dialog und Statusmeldung: axe ohne Verstöße", async ({ page }) => {
      let renames = 0;
      await page.route(RENAME, (route) => {
        renames += 1;
        if (renames === 1) return json(route, { code: "internal", params: {} }, 500);
        if (renames === 2) return json(route, { code: "not_found", params: {} }, 404);
        return json(route, { id: TEAMS[0]!.id, name: "Neuer Name" });
      });
      await showList(page, "filled");
      await page.getByRole("button", { name: language.renameAction }).click();
      const dialog = page.getByRole("dialog", { name: language.renameTitle });
      await expect(dialog).toBeVisible();
      await expect(dialog.getByRole("textbox")).toHaveValue("Technik");
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("a".repeat(33));
      await dialog.getByRole("button", { name: language.renameSubmit }).click();
      await expect(dialog.getByRole("textbox")).toHaveAccessibleDescription(language.tooLong);
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("Neuer Name");
      await dialog.getByRole("button", { name: language.renameSubmit }).click();
      await expect(dialog.getByRole("alert")).toContainText(language.renameSaveError);
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.renameSubmit }).click();
      await expect(dialog.getByRole("alert")).toContainText(language.renameNotPermitted);
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.renameSubmit }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: language.renamed })).toBeVisible();
      await expectNoA11yViolations(page);
    });

    test("Unter-Team anlegen: geöffneter Dialog, Feldfehler, Fehler im Dialog, nicht erlaubt und Statusmeldung: axe ohne Verstöße", async ({ page }) => {
      let creates = 0;
      await page.route(CREATE, (route) => {
        creates += 1;
        if (creates === 1) return json(route, { code: "internal", params: {} }, 500);
        if (creates === 2) return json(route, { code: "not_found", params: {} }, 404);
        return json(route, { id: "0190a1b2-0000-7000-8000-000000000061", name: "Neuer Name", parent_team_id: TEAMS[0]!.id });
      });
      await showList(page, "filled");
      await page.getByRole("button", { name: language.childAction }).click();
      const dialog = page.getByRole("dialog", { name: language.childTitle });
      await expect(dialog).toBeVisible();
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("a".repeat(33));
      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("textbox")).toHaveAccessibleDescription(language.tooLong);
      await expectNoA11yViolations(page);

      await dialog.getByRole("textbox").fill("Neuer Name");
      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("alert")).toContainText(language.childSaveError);
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(dialog.getByRole("alert")).toContainText(language.childNotPermitted);
      await expectNoA11yViolations(page);

      await dialog.getByRole("button", { name: language.submit }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: language.childCreated })).toBeVisible();
      await expectNoA11yViolations(page);
    });
    for (const state of DELETE_STATES) {
      test(`Löschen im Zustand ${state}: axe ohne Verstöße`, async ({ page }) => {
        const dialog = await showDeletion(page, state);
        await expect(page.locator("html")).toHaveAttribute("lang", language.lang);
        switch (state) {
          case "counting":
            await expect(dialog.getByRole("status")).toHaveText(language.counting);
            break;
          case "count-error":
            await expect(dialog.getByRole("alert")).toContainText(language.countError);
            break;
          case "ready":
            await expect(dialog).toContainText(language.deleteText);
            await expect(dialog.getByRole("button", { name: language.deleteSubmitChildren })).toBeEnabled();
            break;
          case "ready-single":
            await expect(dialog.getByRole("button", { name: language.deleteSubmit, exact: true })).toBeEnabled();
            break;
          case "ready-appointments":
            await expect(dialog).toContainText(language.appointmentsText);
            await expect(dialog.getByRole("button", { name: language.appointmentsSubmit, exact: true })).toBeEnabled();
            break;
          case "ready-both":
            await expect(dialog).toContainText(language.bothText);
            await expect(dialog.getByRole("button", { name: language.bothSubmit, exact: true })).toBeEnabled();
            break;
          case "delete-error":
            await expect(dialog.getByRole("alert")).toContainText(language.deleteError);
            break;
          case "deleting":
            await expect(dialog.getByRole("button", { name: language.texts.loading })).toHaveAttribute("aria-busy", "true");
            break;
          case "denied":
            await expect(dialog.getByRole("alert")).toContainText(language.denied);
            break;
          case "deleted":
            await expect(page.getByRole("dialog")).toHaveCount(0);
            await expect(page.getByRole("status").filter({ hasText: language.deleted })).toBeVisible();
            break;
        }
        await expect(page.getByRole("dialog", { name: language.deleteTitle("Technik") })).toHaveCount(state === "deleted" ? 0 : 1);
        await expectNoA11yViolations(page);
      });
    }
  });
}

test.describe("Dunkelmodus", () => {
  test.use({ colorScheme: "dark" });

  test("Team-Baum mit Zeilen ohne Mitgliedschaft: axe ohne Verstöße", async ({ page }) => {
    await page.route(LIST, (route) => json(route, { teams: TREE }));
    await page.goto("/teams");
    await expect(page.getByText("Nicht Mitglied")).toHaveCount(3);
    await expectNoA11yViolations(page);
  });

  test("Team-Baum mit eingeklappten Teams: axe ohne Verstöße", async ({ page }) => {
    await page.route(LIST, (route) => json(route, { teams: TREE }));
    await page.goto("/teams");
    await collapseAll(page);
    await expectNoA11yViolations(page);
  });

  for (const state of STATES) {
    test(`Teamliste im Zustand ${state}: axe ohne Verstöße`, async ({ page }) => {
      await showList(page, state);
      await expectNoA11yViolations(page);
    });
  }

  test("Unter-Team-Dialog und Statusmeldung: axe ohne Verstöße", async ({ page }) => {
    await page.route(CREATE, (route) => json(route, { id: "0190a1b2-0000-7000-8000-000000000063", name: "Neu", parent_team_id: TEAMS[0]!.id }));
    await showList(page, "filled");
    await page.getByRole("button", { name: "Unter-Team von Technik anlegen" }).click();
    const dialog = page.getByRole("dialog", { name: "Unter-Team von „Technik“ anlegen" });
    await expect(dialog).toBeVisible();
    await expectNoA11yViolations(page);

    await dialog.getByRole("textbox").fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(page.getByRole("status").filter({ hasText: "Unter-Team „Neu“ von „Technik“ angelegt." })).toBeVisible();
    await expectNoA11yViolations(page);
  });

  for (const state of DELETE_STATES) {
    test(`Löschen im Zustand ${state}: axe ohne Verstöße`, async ({ page }) => {
      await showDeletion(page, state);
      await expectNoA11yViolations(page);
    });
  }

  test("Umbenennen-Dialog und Statusmeldung: axe ohne Verstöße", async ({ page }) => {
    await page.route(RENAME, (route) => json(route, { id: TEAMS[0]!.id, name: "Technik" }));
    await showList(page, "filled");
    await page.getByRole("button", { name: "Team Technik umbenennen" }).click();
    await expect(page.getByRole("dialog", { name: "Team umbenennen" })).toBeVisible();
    await expectNoA11yViolations(page);

    await page.getByRole("button", { name: "Speichern" }).click();
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toBeVisible();
    await expectNoA11yViolations(page);
  });
});

/** Die Kopfzeile und der Sprunglink gehören nicht zu diesen Tests; Tab zählt ab der Überschrift. */
async function startAtContent(page: Page) {
  await page.getByRole("heading", { level: 1 }).click();
}

test.describe("Tastatur", () => {
  test("Unter-Team anlegen allein mit der Tastatur", async ({ page }) => {
    await page.route(CREATE, (route) => json(route, { id: "0190a1b2-0000-7000-8000-000000000062", name: "Neu", parent_team_id: TEAMS[0]!.id }));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);

    await startAtContent(page);
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Technik", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    const action = page.getByRole("button", { name: "Unter-Team von Technik anlegen" });
    await expect(action).toBeFocused();
    await page.keyboard.press("Enter");

    const dialog = page.getByRole("dialog", { name: "Unter-Team von „Technik“ anlegen" });
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await page.keyboard.type("Neu");
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Unter-Team „Neu“ von „Technik“ angelegt." })).toBeVisible();
    await expect(action).toBeFocused();
  });

  test("Team anlegen allein mit der Tastatur", async ({ page }) => {
    await page.route(CREATE, (route) => json(route, { id: "0190a1b2-0000-7000-8000-000000000060", name: "Neu" }));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);

    await startAtContent(page);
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

  test("Team umbenennen allein mit der Tastatur", async ({ page }) => {
    await page.route(RENAME, (route) => json(route, { id: TEAMS[0]!.id, name: "Neu" }));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);

    await startAtContent(page);
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Technik", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team Technik umbenennen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Unter-Team von Technik anlegen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team „Technik“ löschen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: TEAMS[1]!.name })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: `Team ${TEAMS[1]!.name} umbenennen` })).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Enter");

    const dialog = page.getByRole("dialog", { name: "Team umbenennen" });
    const field = dialog.getByRole("textbox", { name: "Name" });
    await expect(field).toBeFocused();
    await expect(field).toHaveValue("Technik");
    await page.keyboard.press("Control+A");
    await page.keyboard.type("Neu");
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Speichern" })).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team Technik umbenennen" })).toBeFocused();
  });

  test("Aktionen im Baum allein mit der Tastatur: Zeilen ohne Mitgliedschaft haben keine Aktionen", async ({ page }) => {
    await page.route(LIST, (route) =>
      json(route, { teams: [entry(1, "Jugend", null), entry(2, "Füchse", 1, false), entry(3, "Wölfe", 1), entry(4, "Küche", 3)] }),
    );
    await page.route(RENAME, (route) => json(route, { id: entry(3, "").id, name: "Neu" }));
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team Jugend umbenennen" })).toBeVisible();

    await startAtContent(page);
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Jugend einklappen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Jugend", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team Jugend umbenennen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Unter-Team von Jugend anlegen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team „Jugend“ löschen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Wölfe einklappen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Wölfe", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team Wölfe umbenennen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Unter-Team von Wölfe anlegen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team „Wölfe“ löschen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Küche", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team Küche umbenennen" })).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Enter");

    const dialog = page.getByRole("dialog", { name: "Team umbenennen" });
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Wölfe");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team Wölfe umbenennen" })).toBeFocused();
  });

  test("Ein- und Ausklappen allein mit der Tastatur: Enter und Leertaste, der Fokus bleibt auf dem Knopf", async ({ page }) => {
    await page.route(LIST, (route) => json(route, { teams: [entry(1, "Jugend", null), entry(2, "Wölfe", 1), entry(3, "Küche", 2)] }));
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Jugend einklappen" })).toBeVisible();

    await startAtContent(page);
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    const toggle = page.getByRole("button", { name: "Jugend einklappen" });
    await expect(toggle).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByText("Wölfe", { exact: true })).toHaveCount(0);
    const expanded = page.getByRole("button", { name: "Jugend ausklappen" });
    await expect(expanded).toBeFocused();
    await expect(expanded).toHaveAttribute("aria-expanded", "false");

    await page.keyboard.press("Space");
    await expect(page.getByText("Wölfe", { exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Jugend einklappen" })).toBeFocused();

    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Jugend", exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team Jugend umbenennen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Unter-Team von Jugend anlegen" })).toBeFocused();
  });

  test("Team löschen allein mit der Tastatur: Fokus auf Abbrechen, Bestätigung nur über den Gefahr-Button, danach Fokus am nächsten Team", async ({ page }) => {
    const id = TEAMS[0]!.id;
    let deleted = false;
    await page.route(LIST, (route) => json(route, { teams: deleted ? TEAMS.slice(1) : TEAMS }));
    await page.route(PREVIEW, (route) => json(route, { id, name: "Technik", sub_teams: 0, appointments: 0 }));
    await page.route(DELETE, (route) => {
      deleted = true;
      return json(route, { id, deleted_teams: 1 });
    });
    await page.goto("/teams");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);

    await startAtContent(page);
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Team „Technik“ löschen" })).toBeFocused();
    await page.keyboard.press("Enter");

    const dialog = page.getByRole("dialog", { name: "Team „Technik“ löschen?" });
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    await expect(page.getByRole("button", { name: `Team „${TEAMS[1]!.name}“ löschen` })).toBeFocused();
  });

  test("Löschdialog auf Mobil: Der Gefahr-Button steht in der Fokusreihenfolge vor Abbrechen, Escape bricht ab", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    const dialog = await showDeletion(page, "ready");
    // Solange die Zählung läuft, ist der Gefahr-Button gesperrt und Shift+Tab überspringt ihn.
    await expect(dialog.getByRole("button", { name: "Team und 3 Unter-Teams löschen" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();

    await page.keyboard.press("Shift+Tab");
    await expect(dialog.getByRole("button", { name: "Team und 3 Unter-Teams löschen" })).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(dialog.getByRole("button", { name: "Schließen" })).toBeFocused();
    await page.keyboard.press("Escape");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team „Technik“ löschen" })).toBeFocused();
  });

  test("Erneut versuchen allein mit der Tastatur", async ({ page }) => {
    let calls = 0;
    await page.route(LIST, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { teams: TEAMS })));
    await page.goto("/teams");
    await expect(page.getByRole("alert")).toBeVisible();

    await startAtContent(page);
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

  test("Teamliste mit 32 Zeichen ohne Leerzeichen und Umbenennen-Dialog: kein horizontales Scrollen, Aktion erreichbar", async ({ page }) => {
    await page.route(RENAME, (route) => json(route, { code: "internal", params: {} }, 500));
    await showList(page, "filled");
    await expect(page.getByRole("listitem")).toHaveCount(TEAMS.length);
    const action = page.getByRole("button", { name: `Team ${"W".repeat(32)} umbenennen` });
    await expect(action).toBeInViewport();
    await noHorizontalScroll(page);

    await action.click();
    const dialog = page.getByRole("dialog", { name: "Team umbenennen" });
    await expect(dialog.getByRole("textbox")).toHaveValue("W".repeat(32));
    await dialog.getByRole("textbox").fill("W".repeat(33));
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(dialog.getByRole("textbox")).toHaveAttribute("aria-invalid", "true");
    await noHorizontalScroll(page);

    await dialog.getByRole("textbox").fill("W".repeat(32));
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(dialog.getByRole("alert")).toBeVisible();
    await noHorizontalScroll(page);
    await expect(dialog.getByRole("button", { name: "Speichern" })).toBeInViewport();
  });

  test("Team-Baum mit sechs Ebenen und langen Namen: kein horizontales Scrollen, Aktionen erreichbar", async ({ page }) => {
    const long = (level: number) => `${level}`.repeat(32);
    await page.route(LIST, (route) => json(route, { teams: [...chain(6, long), entry(300, "W".repeat(32), 105, false)] }));
    await page.goto("/teams");
    const deepest = page.getByRole("button", { name: `Team ${long(5)} umbenennen` });
    await expect(deepest).toBeVisible();

    await noHorizontalScroll(page);
    await deepest.scrollIntoViewIfNeeded();
    await expect(deepest).toBeInViewport();
    await expect(page.getByText("Nicht Mitglied")).toBeVisible();
    await deepest.click();
    await expect(page.getByRole("dialog", { name: "Team umbenennen" })).toBeVisible();
    await noHorizontalScroll(page);
  });

  test("Unter-Team-Dialog bei 32 Zeichen langem Oberteam in der tiefsten Ebene: kein horizontales Scrollen, Buttons erreichbar", async ({ page }) => {
    const long = (level: number) => `${level}`.repeat(32);
    await page.route(LIST, (route) => json(route, { teams: chain(6, long) }));
    await page.route(CREATE, (route) => json(route, { code: "internal", params: {} }, 500));
    await page.goto("/teams");
    const action = page.getByRole("button", { name: `Unter-Team von ${long(5)} anlegen` });
    await expect(action).toBeVisible();
    await action.scrollIntoViewIfNeeded();
    await expect(action).toBeInViewport();
    await noHorizontalScroll(page);

    await action.click();
    const dialog = page.getByRole("dialog", { name: `Unter-Team von „${long(5)}“ anlegen` });
    await expect(dialog.getByRole("textbox")).toBeFocused();
    await noHorizontalScroll(page);

    await dialog.getByRole("textbox").fill("W".repeat(33));
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByRole("textbox")).toHaveAttribute("aria-invalid", "true");
    await noHorizontalScroll(page);

    await dialog.getByRole("textbox").fill("W".repeat(32));
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByRole("alert")).toBeVisible();
    await noHorizontalScroll(page);
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeInViewport();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeInViewport();
  });
  for (const state of DELETE_STATES.filter((state) => state !== "deleted")) {
    test(`Löschdialog im Zustand ${state} mit 32 Zeichen ohne Leerzeichen: kein horizontales Scrollen, Buttons erreichbar`, async ({ page }) => {
      const name = "W".repeat(32);
      const dialog = await showDeletion(page, state, name);
      await expect(dialog.getByRole("heading", { name: `Team „${name}“ löschen?` })).toBeVisible();
      await noHorizontalScroll(page);
      await expect(dialog.getByRole("button", { name: state === "denied" ? "Schließen" : "Abbrechen" }).last()).toBeInViewport();
      if (state === "ready" || state === "delete-error") await expect(dialog.getByRole("button", { name: "Team und 3 Unter-Teams löschen" })).toBeInViewport();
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

import { expect, test, type Page } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";
import { FakeMembers, person } from "./support/members";
import { entry } from "./support/teams";

const WIDTHS = [320, 768, 1280] as const;

const TEAM = entry(1, "Verband Mitte");
const SUB = entry(2, "Bezirk Nord", 1);
const PATH = `/teams/${TEAM.id}`;

const DE = {
  back: "Meine Teams",
  members: "Mitglieder",
  hint: "Neue Mitglieder kommen über einen Einladungslink dazu.",
  last: "Du bist das letzte Mitglied und kannst das Team nicht verlassen. Wenn du es nicht mehr brauchst, lösche das Team in der Teamliste.",
  remove: "Entfernen",
  leave: "Team verlassen",
  cancel: "Abbrechen",
  close: "Schließen",
  self: "Du",
  guest: "Gast",
  removeTitle: (name: string) => `„${name}“ entfernen?`,
  removed: (name: string) => `„${name}“ wurde aus dem Team entfernt.`,
  removeError: (name: string) => `„${name}“ konnte nicht entfernt werden. Bitte erneut versuchen.`,
  removeGone: (name: string) => `„${name}“ ist nicht mehr im Team. Die Liste wird neu geladen.`,
  leaveTitle: "Team „Verband Mitte“ verlassen?",
  leaveError: "Du konntest das Team nicht verlassen. Bitte erneut versuchen.",
  leaveLast: "Du bist inzwischen das letzte Mitglied und kannst das Team nicht verlassen.",
  left: "Du hast das Team „Verband Mitte“ verlassen.",
  loadError: "Die Mitglieder konnten nicht geladen werden.",
  retry: "Erneut versuchen",
  notFound: "Team nicht gefunden",
  parent: "Unter-Team von Verband Mitte",
};

const EN = {
  ...DE,
  back: "My teams",
  members: "Members",
  hint: "New members join through an invite link.",
  remove: "Remove",
  leave: "Leave team",
  cancel: "Cancel",
  close: "Close",
  self: "You",
  guest: "Guest",
  removeTitle: (name: string) => `Remove “${name}”?`,
  leaveTitle: "Leave team “Verband Mitte”?",
};

function members() {
  return [
    person(1, "Anna Albrecht", { self: true }),
    person(2, "Emma Brandt"),
    person(3, "Jonas Keller"),
    person(4, "Paul Neumann", { guest: true }),
  ];
}

async function open(page: Page, fake = new FakeMembers(TEAM, members()), path = PATH) {
  await fake.install(page);
  await page.goto(path);
  return fake;
}

async function ready(page: Page, text: { members: string } = DE) {
  await expect(page.getByRole("heading", { level: 2, name: new RegExp(`^${text.members}`) })).toBeVisible();
}

function row(page: Page, name: string) {
  return page.getByRole("listitem").filter({ hasText: name });
}

test.describe("Team-Seite", () => {
  test("zeigt Name, Mitglieder mit Kennzeichnung und je Zeile die passende Aktion", async ({ page }) => {
    await open(page);
    await ready(page);
    await expect(page.getByRole("heading", { level: 1, name: "Verband Mitte" })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(/Mitglieder\s*\(4\)/);
    await expect(page.getByText(DE.hint)).toBeVisible();
    await expect(page.getByText(DE.last)).toHaveCount(0);

    await expect(page.getByRole("listitem")).toHaveCount(4);
    await expect(row(page, "Anna Albrecht").getByText(DE.self, { exact: true })).toBeVisible();
    await expect(row(page, "Anna Albrecht").getByRole("button", { name: DE.leave })).toBeEnabled();
    await expect(row(page, "Anna Albrecht").getByRole("button", { name: DE.remove })).toHaveCount(0);
    await expect(row(page, "Paul Neumann").getByText(DE.guest, { exact: true })).toBeVisible();
    for (const name of ["Emma Brandt", "Jonas Keller", "Paul Neumann"]) {
      await expect(row(page, name).getByRole("button", { name: `${name} aus dem Team entfernen` })).toBeVisible();
    }
    await expect(page.getByText(/Unter-Team|geerbt/)).toHaveCount(0);
  });

  test("ein Unter-Team nennt das Oberteam und nicht den Einladungslink", async ({ page }) => {
    await open(page, new FakeMembers(SUB, members(), [TEAM]), `/teams/${SUB.id}`);
    await ready(page);
    await expect(page.getByRole("heading", { level: 1, name: "Bezirk Nord" })).toBeVisible();
    await expect(page.getByText(DE.parent)).toBeVisible();
    await expect(page.getByText(DE.hint)).toHaveCount(0);
  });

  test("Namenlose Mitglieder und lange Namen brechen um und bleiben bedienbar", async ({ page }) => {
    const long = "Maximilian Alexander von Hohenstein-Rosenberg";
    await open(page, new FakeMembers(TEAM, [person(1, "Anna Albrecht", { self: true }), person(2, long), person(3, null)]));
    await page.setViewportSize({ width: 320, height: 800 });
    await ready(page);
    await expect(row(page, long)).toBeVisible();
    await expect(row(page, "Ohne Namen").getByRole("button", { name: "Ohne Namen aus dem Team entfernen" })).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
  });

  test("mehr als 500 Mitglieder: Zähler mit Plus und Hinweis", async ({ page }) => {
    const fake = new FakeMembers(TEAM, members());
    fake.truncated = true;
    await open(page, fake);
    await ready(page);
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(/\(4\+\)/);
    await expect(page.getByText("Angezeigt werden die ersten 4 Mitglieder.")).toBeVisible();
  });

  test("die Teamliste verlinkt Zeilen mit Mitgliedschaft auf die Team-Seite, die ohne bleiben ohne Link", async ({ page }) => {
    const other = entry(3, "Fremdes Team", null, false);
    await page.route("**/api/v1/operations/team.list", (route) => route.fulfill({ json: { teams: [TEAM, other] } }));
    await page.goto("/teams");
    await expect(page.getByRole("link", { name: "Verband Mitte" })).toHaveAttribute("href", PATH);
    await expect(page.getByText("Fremdes Team")).toBeVisible();
    await expect(page.getByRole("link", { name: "Fremdes Team" })).toHaveCount(0);
    await page.getByRole("link", { name: "Verband Mitte" }).click();
    await expect(page).toHaveURL(new RegExp(`${PATH}$`));
  });
});

test.describe("Mitglied entfernen", () => {
  test("Dialog erklärt die Folgen, Entfernen meldet und lässt die Person aus der Liste fallen", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    await row(page, "Emma Brandt").getByRole("button", { name: /entfernen/ }).click();
    const dialog = page.getByRole("dialog", { name: DE.removeTitle("Emma Brandt") });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByText("„Emma Brandt“ sieht das Team danach nicht mehr und wird benachrichtigt.")).toBeVisible();
    await expect(dialog.getByRole("button", { name: DE.cancel })).toBeFocused();

    await dialog.getByRole("button", { name: DE.remove, exact: true }).click();
    await expect(dialog).toBeHidden();
    expect(fake.callsOf("team.remove_member")).toEqual([{ team_id: TEAM.id, person_id: person(2, null).person_id }]);
    await expect(page.getByRole("status").filter({ hasText: DE.removed("Emma Brandt") })).toBeVisible();
    await expect(page.getByRole("listitem")).toHaveCount(3);
    await expect(row(page, "Emma Brandt")).toHaveCount(0);
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(/\(3\)/);
    await expect(page.getByRole("status").filter({ hasText: DE.removed("Emma Brandt") })).toBeFocused();
  });

  test("ein Gast bekommt den Gast-Text", async ({ page }) => {
    await open(page);
    await ready(page);
    await row(page, "Paul Neumann").getByRole("button", { name: /entfernen/ }).click();
    const dialog = page.getByRole("dialog", { name: DE.removeTitle("Paul Neumann") });
    await expect(dialog.getByText("Der Gast verliert den Zugang zum Team. Die Mitglieder des Teams werden benachrichtigt.")).toBeVisible();
  });

  test("Abbrechen und Escape senden nichts und geben den Fokus zurück; per Tastatur bedienbar", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    const trigger = row(page, "Jonas Keller").getByRole("button", { name: /entfernen/ });
    await trigger.focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();

    await trigger.click();
    await dialog.getByRole("button", { name: DE.cancel }).click();
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    expect(fake.callsOf("team.remove_member")).toEqual([]);
  });

  test("Fehlschlag: Hinweis im Dialog, erneuter Versuch gelingt", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.remove_member", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {} } }));
    await ready(page);
    await row(page, "Emma Brandt").getByRole("button", { name: /entfernen/ }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: DE.remove, exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText(DE.removeError("Emma Brandt"));
    await expect(row(page, "Emma Brandt")).toBeVisible();

    await dialog.getByRole("button", { name: DE.remove, exact: true }).click();
    await expect(dialog).toBeHidden();
    await expect(row(page, "Emma Brandt")).toHaveCount(0);
  });

  test("inzwischen letztes Mitglied: eigener Hinweis, „Entfernen“ entfällt", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.remove_member", (route) =>
      route.fulfill({ status: 422, json: { code: "validation_error", params: { field: "person", reason: "last_member" } } }),
    );
    await ready(page);
    await row(page, "Emma Brandt").getByRole("button", { name: /entfernen/ }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: DE.remove, exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText("Das letzte Mitglied kann nicht entfernt werden.");
    await expect(dialog.getByRole("button", { name: DE.remove, exact: true })).toHaveCount(0);
    await expect(dialog.locator("[data-member-remove-close]")).toBeFocused();
  });

  test("Person schon weg: Erklärung, Liste lädt neu, Schließen", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.remove_member", async (route) => {
      fake.members = fake.members.filter((member) => member.name !== "Emma Brandt");
      await route.fulfill({ status: 422, json: { code: "validation_error", params: { field: "person", reason: "not_direct" } } });
    });
    await ready(page);
    await row(page, "Emma Brandt").getByRole("button", { name: /entfernen/ }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: DE.remove, exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText(DE.removeGone("Emma Brandt"));
    await expect(dialog.locator("[data-member-remove-close]")).toBeFocused();
    await expect(row(page, "Emma Brandt")).toHaveCount(0);
    await dialog.locator("[data-member-remove-close]").click();
    await expect(dialog).toBeHidden();
  });
});

test.describe("Team verlassen", () => {
  test("Dialog, Verlassen führt zur Teamliste mit Meldung", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    await page.getByRole("button", { name: DE.leave, exact: true }).click();
    const dialog = page.getByRole("dialog", { name: DE.leaveTitle });
    await expect(dialog.getByText("Du siehst das Team danach nicht mehr, auch nicht seine Termine.")).toBeVisible();
    await expect(dialog.getByRole("button", { name: DE.cancel })).toBeFocused();

    await dialog.getByRole("button", { name: DE.leave, exact: true }).click();
    await expect(page).toHaveURL(/\/teams$/);
    await expect(page.getByRole("status").filter({ hasText: DE.left })).toBeVisible();
    expect(fake.callsOf("team.leave")).toEqual([{ team_id: TEAM.id }]);
  });

  test("Abbrechen lässt alles beim Alten", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    const trigger = page.getByRole("button", { name: DE.leave, exact: true });
    await trigger.click();
    await page.getByRole("dialog").getByRole("button", { name: DE.cancel }).click();
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(trigger).toBeFocused();
    expect(fake.callsOf("team.leave")).toEqual([]);
  });

  test("Fehlschlag zeigt den Hinweis, der zweite Versuch gelingt", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.leave", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {} } }));
    await ready(page);
    await page.getByRole("button", { name: DE.leave, exact: true }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: DE.leave, exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText(DE.leaveError);
    await dialog.getByRole("button", { name: DE.leave, exact: true }).click();
    await expect(page).toHaveURL(/\/teams$/);
  });

  test("inzwischen letztes Mitglied: Erklärung im Dialog, Seite lädt neu", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.leave", async (route) => {
      fake.members = fake.members.filter((member) => member.self);
      await route.fulfill({ status: 422, json: { code: "validation_error", params: { field: "person", reason: "last_member" } } });
    });
    await ready(page);
    await page.getByRole("button", { name: DE.leave, exact: true }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: DE.leave, exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText(DE.leaveLast);
    await expect(dialog.locator("[data-team-leave-close]")).toBeFocused();
    await dialog.locator("[data-team-leave-close]").click();
    await expect(page.getByText(DE.last)).toBeVisible();
    await expect(page.getByRole("button", { name: DE.leave, exact: true })).toBeDisabled();
  });
});

test.describe("Letztes Mitglied und Sonderfälle", () => {
  test("nur man selbst: Verlassen gesperrt, Erklärung statt Hinweis", async ({ page }) => {
    await open(page, new FakeMembers(TEAM, [person(1, "Anna Albrecht", { self: true })]));
    await ready(page);
    await expect(page.getByRole("button", { name: DE.leave, exact: true })).toBeDisabled();
    await expect(page.getByText(DE.last)).toBeVisible();
    await expect(page.getByText(DE.hint)).toHaveCount(0);
  });

  test("mit Gästen, aber ohne weitere Person: Verlassen gesperrt, Gäste lassen sich entfernen", async ({ page }) => {
    await open(page, new FakeMembers(TEAM, [person(1, "Anna Albrecht", { self: true }), person(2, "Paul Neumann", { guest: true }), person(3, "Zoe Winter", { guest: true })]));
    await ready(page);
    await expect(page.getByRole("button", { name: DE.leave, exact: true })).toBeDisabled();
    await expect(page.getByText(DE.last)).toBeVisible();
    await expect(page.getByRole("button", { name: /entfernen/ })).toHaveCount(2);
  });

  test("Nichtmitglied: „Team nicht gefunden“ ohne Mitgliederliste", async ({ page }) => {
    const fake = new FakeMembers(TEAM, members());
    fake.denied = true;
    await open(page, fake);
    await expect(page.getByRole("heading", { level: 1, name: DE.notFound })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2 })).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveCount(0);
  });

  test("Team nicht in der eigenen Liste: ebenfalls „Team nicht gefunden“", async ({ page }) => {
    await open(page, new FakeMembers(TEAM, members()), `/teams/${entry(99, "x").id}`);
    await expect(page.getByRole("heading", { level: 1, name: DE.notFound })).toBeVisible();
  });

  test("Ladefehler mit „Erneut versuchen“", async ({ page }) => {
    const fake = new FakeMembers(TEAM, members());
    fake.loadFails = true;
    await open(page, fake);
    await expect(page.getByRole("alert")).toHaveText(DE.loadError);
    fake.loadFails = false;
    await page.getByRole("button", { name: DE.retry }).click();
    await ready(page);
    await expect(page.getByRole("heading", { level: 1, name: "Verband Mitte" })).toBeFocused();
  });

  test("Ladezustand zeigt „Lädt …“", async ({ page }) => {
    const fake = new FakeMembers(TEAM, members());
    fake.loadHangs = true;
    await open(page, fake);
    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toBeVisible();
  });

  test("der Rücksprung führt zur Teamliste", async ({ page }) => {
    await open(page);
    await ready(page);
    await page.getByRole("link", { name: DE.back }).click();
    await expect(page).toHaveURL(/\/teams$/);
  });
});

for (const [lang, locale, text] of [
  ["Deutsch", "de-DE", DE],
  ["Englisch", "en-GB", EN],
] as const) {
  test.describe(`Barrierefreiheit (${lang})`, () => {
    test.use({ locale });

    for (const width of WIDTHS) {
      test(`Seite und Dialoge bei ${width} px ohne axe-Verstöße`, async ({ page }) => {
        await page.setViewportSize({ width, height: 800 });
        await open(page);
        await ready(page, text);
        await expectNoA11yViolations(page);

        await row(page, "Emma Brandt").getByRole("button", { name: /^(Remove|Entfernen)|(Remove|entfernen)/ }).click();
        await expect(page.getByRole("dialog", { name: text.removeTitle("Emma Brandt") })).toBeVisible();
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");

        await page.getByRole("button", { name: text.leave, exact: true }).click();
        await expect(page.getByRole("dialog", { name: text.leaveTitle })).toBeVisible();
        await expectNoA11yViolations(page);
      });
    }

    test("Fehler- und Sonderzustände ohne axe-Verstöße", async ({ page }) => {
      const only = new FakeMembers(TEAM, [person(1, "Anna Albrecht", { self: true }), person(2, "Paul Neumann", { guest: true })]);
      await open(page, only);
      await ready(page, text);
      await expectNoA11yViolations(page);
      await page.unrouteAll();

      const denied = new FakeMembers(TEAM, members());
      denied.denied = true;
      await open(page, denied);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(/Team nicht gefunden|Team not found/);
      await expectNoA11yViolations(page);
    });
  });
}

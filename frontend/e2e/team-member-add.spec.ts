import { expect, test, type Page } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";
import { FakeMembers, person } from "./support/members";
import { entry } from "./support/teams";

const WIDTHS = [320, 768, 1280] as const;

const ROOT = entry(1, "Verband Mitte");
const SUB = entry(2, "Bezirk Nord", 1);
const PATH = `/teams/${SUB.id}`;

const DE = {
  members: "Mitglieder",
  add: "Mitglied hinzufügen",
  title: "Mitglied zu „Bezirk Nord“ hinzufügen",
  text: "Wähle eine Person aus „Verband Mitte“. Sie wird benachrichtigt.",
  search: "Person suchen",
  submit: "Hinzufügen",
  cancel: "Abbrechen",
  close: "Schließen",
  none: "Keine Person gefunden.",
  empty: "Alle Mitglieder des Oberteams sind schon dabei.",
  loadError: "Die Mitglieder von „Verband Mitte“ konnten nicht geladen werden.",
  retry: "Erneut versuchen",
  error: "Die Person konnte nicht hinzugefügt werden. Bitte erneut versuchen.",
  already: "„Clara Bauer“ ist inzwischen schon im Team. Die Auswahl wurde neu geladen.",
  gone: "Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Seite wird neu geladen.",
  added: "„Clara Bauer“ wurde zum Team hinzugefügt.",
  invite: "Neue Mitglieder kommen über einen Einladungslink dazu.",
};

const EN = {
  ...DE,
  add: "Add member",
  title: "Add member to “Bezirk Nord”",
  text: "Choose a person from “Verband Mitte”. They will be notified.",
  search: "Search for a person",
  submit: "Add",
  cancel: "Cancel",
  close: "Close",
  none: "No person found.",
  empty: "All members of the parent team are already in this team.",
  loadError: "The members of “Verband Mitte” could not be loaded.",
  retry: "Try again",
  error: "The person could not be added. Please try again.",
  already: "“Clara Bauer” is already in the team. The list was reloaded.",
  gone: "The team no longer exists, or you are no longer a member. The page will reload.",
  added: "“Clara Bauer” was added to the team.",
  members: "Members",
};

const CANDIDATES = [person(11, "Ben Arnold"), person(12, "Clara Bauer"), person(13, "Eva Berger"), person(14, "Felix Böhm"), person(15, null)];

function build(): FakeMembers {
  const fake = new FakeMembers(SUB, [person(1, "Anna Albrecht", { self: true }), person(2, "Emma Brandt"), person(3, "Paul Neumann", { guest: true })], [ROOT]);
  fake.candidates = CANDIDATES.map(({ person_id, name }) => ({ person_id, name }));
  return fake;
}

async function open(page: Page, fake = build(), path = PATH) {
  await fake.install(page);
  await page.goto(path);
  await expect(page.getByRole("heading", { level: 2, name: /^(Mitglieder|Members)/ })).toBeVisible();
  return fake;
}

function dialog(page: Page, name: string = DE.title) {
  return page.getByRole("dialog", { name });
}

test.describe("Mitglied hinzufügen", () => {
  test("Unter-Team: Knopf öffnet den Dialog mit Text, Suchfeld und Auswahl; nichts ist gewählt", async ({ page }) => {
    const fake = await open(page);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box).toBeVisible();
    await expect(box.getByText(DE.text)).toBeVisible();
    await expect(box.getByLabel(DE.search)).toBeFocused();
    await expect(box.getByRole("radio")).toHaveCount(5);
    await expect(box.getByRole("radio", { checked: true })).toHaveCount(0);
    await expect(box.getByRole("radio", { name: "Ohne Namen" })).toBeVisible();
    await expect(box.getByRole("button", { name: DE.submit, exact: true })).toBeDisabled();
    expect(fake.callsOf("team.add_candidates")).toEqual([{ team_id: SUB.id }]);
  });

  test("Wurzel-Team: kein Knopf, nur der Hinweis auf den Einladungslink", async ({ page }) => {
    const fake = new FakeMembers(ROOT, [person(1, "Anna Albrecht", { self: true }), person(2, "Emma Brandt")]);
    await open(page, fake, `/teams/${ROOT.id}`);
    await expect(page.getByText(DE.invite)).toBeVisible();
    await expect(page.getByRole("button", { name: DE.add })).toHaveCount(0);
    expect(fake.callsOf("team.add_candidates")).toEqual([]);
  });

  test("Suche ist entprellt und ruft team.add_candidates mit query", async ({ page }) => {
    const fake = await open(page);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box.getByRole("radio")).toHaveCount(5);
    await box.getByLabel(DE.search).pressSequentially("be");
    await expect(box.getByRole("radio")).toHaveCount(2);
    expect(fake.callsOf("team.add_candidates")).toEqual([{ team_id: SUB.id }, { team_id: SUB.id, query: "be" }]);
  });

  test("Suche ohne Treffer meldet es und lässt Hinzufügen gesperrt", async ({ page }) => {
    await open(page);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await box.getByLabel(DE.search).fill("Xa");
    await expect(box.getByText(DE.none)).toBeVisible();
    await expect(box.getByRole("button", { name: DE.submit, exact: true })).toBeDisabled();
  });

  test("Auswahl per Tastatur, Hinzufügen schließt, meldet und setzt den Fokus auf die neue Zeile", async ({ page }) => {
    const fake = await open(page);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box.getByRole("radio")).toHaveCount(5);
    await box.getByRole("radio", { name: "Ben Arnold" }).focus();
    await page.keyboard.press("ArrowDown");
    await expect(box.getByRole("radio", { name: "Clara Bauer" })).toBeChecked();
    const submit = box.getByRole("button", { name: DE.submit, exact: true });
    await expect(submit).toBeEnabled();
    await submit.click();

    await expect(box).toBeHidden();
    expect(fake.callsOf("team.add_member")).toEqual([{ team_id: SUB.id, person_id: CANDIDATES[1]!.person_id }]);
    await expect(page.getByRole("status").filter({ hasText: DE.added })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(/\(4\)/);
    const added = page.getByRole("listitem").filter({ hasText: "Clara Bauer" });
    await expect(added).toBeVisible();
    await expect(added).toBeFocused();
  });

  test("Escape und Abbrechen senden nichts und geben den Fokus an den Knopf zurück", async ({ page }) => {
    const fake = await open(page);
    const trigger = page.getByRole("button", { name: DE.add });
    await trigger.focus();
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(trigger).toBeFocused();

    await trigger.click();
    await dialog(page).getByRole("button", { name: DE.cancel }).click();
    await expect(dialog(page)).toBeHidden();
    await expect(trigger).toBeFocused();
    expect(fake.callsOf("team.add_member")).toEqual([]);
  });

  test("leerer Zustand: alle Mitglieder des Oberteams sind schon dabei", async ({ page }) => {
    const fake = build();
    fake.candidates = [];
    await open(page, fake);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box.getByText(DE.empty)).toBeVisible();
    await expect(box.getByRole("button", { name: DE.submit, exact: true })).toHaveCount(0);
    await box.locator("[data-member-add-close]").click();
    await expect(box).toBeHidden();
  });

  test("Laden der Auswahl zeigt „Lädt …“ und sperrt Hinzufügen", async ({ page }) => {
    const fake = build();
    fake.candidatesHang = true;
    await open(page, fake);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box.getByRole("status")).toHaveText("Lädt …");
    await expect(box.getByLabel(DE.search)).toBeEnabled();
    await expect(box.getByRole("button", { name: DE.submit, exact: true })).toBeDisabled();
  });

  test("Auswahl nicht ladbar: Fehler mit „Erneut versuchen“, danach die Liste", async ({ page }) => {
    const fake = build();
    fake.failNext("team.add_candidates", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {} } }));
    await open(page, fake);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await expect(box.getByRole("alert")).toHaveText(DE.loadError);
    await box.getByRole("button", { name: DE.retry }).click();
    await expect(box.getByRole("radio")).toHaveCount(5);
  });

  test("Hinzufügen läuft: Dialog bleibt im Ladezustand", async ({ page }) => {
    const fake = build();
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    fake.failNext("team.add_member", async (route) => {
      await gate;
      await route.fulfill({ json: { team_id: SUB.id, person_id: CANDIDATES[0]!.person_id, added: true } });
    });
    await open(page, fake);
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await box.getByRole("radio", { name: "Ben Arnold" }).check();
    await box.getByRole("button", { name: DE.submit, exact: true }).click();
    await expect(box.getByRole("button", { name: "Lädt …" })).toBeVisible();
    await expect(box.getByRole("button", { name: DE.cancel })).toBeDisabled();
    release();
    await expect(box).toBeHidden();
  });

  test("Fehlschlag beim Hinzufügen: Hinweis im Dialog, zweiter Versuch gelingt", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.add_member", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {} } }));
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await box.getByRole("radio", { name: "Clara Bauer" }).check();
    await box.getByRole("button", { name: DE.submit, exact: true }).click();
    await expect(box.getByRole("alert")).toHaveText(DE.error);
    await expect(box.getByRole("radio", { name: "Clara Bauer" })).toBeChecked();

    await box.getByRole("button", { name: DE.submit, exact: true }).click();
    await expect(box).toBeHidden();
    await expect(page.getByRole("listitem").filter({ hasText: "Clara Bauer" })).toBeVisible();
  });

  test("Person inzwischen schon dabei: Hinweis, Auswahl neu geladen ohne sie", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.add_member", (route) => {
      fake.candidates = fake.candidates.filter((candidate) => candidate.name !== "Clara Bauer");
      return route.fulfill({ json: { team_id: SUB.id, person_id: CANDIDATES[1]!.person_id, added: false } });
    });
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await box.getByRole("radio", { name: "Clara Bauer" }).check();
    await box.getByRole("button", { name: DE.submit, exact: true }).click();
    await expect(box.getByRole("alert")).toHaveText(DE.already);
    await expect(box.getByRole("radio")).toHaveCount(4);
    await expect(box.getByRole("radio", { name: "Clara Bauer" })).toHaveCount(0);
    await expect(box.getByRole("button", { name: DE.submit, exact: true })).toBeDisabled();
  });

  test("Team weg oder nicht mehr Mitglied: Erklärung mit „Schließen“", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("team.add_member", (route) => route.fulfill({ status: 404, json: { code: "not_found", params: {} } }));
    await page.getByRole("button", { name: DE.add }).click();
    const box = dialog(page);
    await box.getByRole("radio", { name: "Clara Bauer" }).check();
    await box.getByRole("button", { name: DE.submit, exact: true }).click();
    await expect(box.getByRole("alert")).toHaveText(DE.gone);
    await expect(box.locator("[data-member-add-close]")).toBeFocused();
    expect(fake.callsOf("team.members").length).toBeGreaterThan(1);
  });

  test("Oberteam nicht in der eigenen Liste: Text nennt es allgemein", async ({ page }) => {
    const fake = build();
    fake.otherTeams = [];
    await open(page, fake);
    await page.getByRole("button", { name: DE.add }).click();
    await expect(dialog(page).getByText("Wähle eine Person aus dem Oberteam. Sie wird benachrichtigt.")).toBeVisible();
  });
});

for (const [lang, locale, text] of [
  ["Deutsch", "de-DE", DE],
  ["Englisch", "en-GB", EN],
] as const) {
  test.describe(`Barrierefreiheit Mitglied hinzufügen (${lang})`, () => {
    test.use({ locale });

    for (const width of WIDTHS) {
      test(`Seite und Dialog bei ${width} px ohne axe-Verstöße`, async ({ page }) => {
        await page.setViewportSize({ width, height: 800 });
        await open(page);
        await expectNoA11yViolations(page);

        await page.getByRole("button", { name: text.add }).click();
        const box = dialog(page, text.title);
        await expect(box.getByRole("radio")).toHaveCount(5);
        await expectNoA11yViolations(page);

        await box.getByRole("radio").first().check();
        await expectNoA11yViolations(page);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
      });
    }

    test("Sonderzustände ohne axe-Verstöße", async ({ page }) => {
      const fake = build();
      fake.failNext("team.add_candidates", (route) => route.fulfill({ status: 500, json: { code: "internal", params: {} } }));
      await open(page, fake);
      await page.getByRole("button", { name: text.add }).click();
      const box = dialog(page, text.title);
      await expect(box.getByRole("alert")).toHaveText(text.loadError);
      await expectNoA11yViolations(page);
      await box.getByRole("button", { name: text.retry }).click();
      await box.getByLabel(text.search).fill("Xa");
      await expect(box.getByText(text.none)).toBeVisible();
      await expectNoA11yViolations(page);
    });

    test("leerer Zustand ohne axe-Verstöße", async ({ page }) => {
      const fake = build();
      fake.candidates = [];
      await open(page, fake);
      await page.getByRole("button", { name: text.add }).click();
      await expect(dialog(page, text.title).getByText(text.empty)).toBeVisible();
      await expectNoA11yViolations(page);
    });
  });
}

import { expect, test, type Page, type Route } from "@playwright/test";
import { chain, createTeamViaApi, entry, treeOutline, uniqueName } from "./support/teams";

const LIST = "**/api/v1/operations/team.list";
const technik = { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik", parent_team_id: null, member: true };

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

async function listReturns(page: Page, teams: unknown[]) {
  await page.route(LIST, (route) => json(route, { teams }));
}

test.describe("Teamliste", () => {
  test("leerer Zustand fordert zum ersten Team auf", async ({ page }) => {
    await listReturns(page, []);
    await page.goto("/teams");

    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeVisible();
    await expect(page.getByText("Du bist noch in keinem Team.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Erstes Team anlegen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeEnabled();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("gefüllter Zustand zeigt die Teams", async ({ page }) => {
    await listReturns(page, [technik, { id: "0190a1b2-0000-7000-8000-000000000043", name: "Jugendkreis", parent_team_id: null, member: true }]);
    await page.goto("/teams");

    await expect(page.getByRole("listitem")).toHaveText(["Technik", "Jugendkreis"]);
    await expect(page.getByRole("button", { name: "Erstes Team anlegen" })).toHaveCount(0);
  });

  test("Ladezustand ist ein Status, der Button zum Anlegen ist bis dahin deaktiviert", async ({ page }) => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(LIST, async (route) => {
      await gate;
      await json(route, { teams: [technik] });
    });
    await page.goto("/teams");

    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeDisabled();

    release();
    await expect(page.getByRole("listitem")).toHaveText(["Technik"]);
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeEnabled();
  });

  test("Serverfehler zeigt den Fehlerzustand, „Erneut versuchen“ lädt neu", async ({ page }) => {
    let calls = 0;
    await page.route(LIST, (route) => {
      calls += 1;
      return calls === 1 ? json(route, { code: "internal", params: {}, correlation_id: "c1" }, 500) : json(route, { teams: [technik] });
    });
    await page.goto("/teams");

    await expect(page.getByRole("alert")).toContainText("Die Teams konnten nicht geladen werden.");
    await expect(page.getByRole("listitem")).toHaveCount(0);

    await page.getByRole("button", { name: "Erneut versuchen" }).click();

    await expect(page.getByRole("listitem")).toHaveText(["Technik"]);
    await expect(page.getByRole("alert")).toHaveCount(0);
    expect(calls).toBe(2);
  });

  test("Netzfehler zeigt ebenfalls den Fehlerzustand", async ({ page }) => {
    await page.route(LIST, (route) => route.abort());
    await page.goto("/teams");

    await expect(page.getByRole("alert")).toContainText("Die Teams konnten nicht geladen werden.");
  });

  test("lädt gegen den echten Server ohne Fehler und ist von der Startseite erreichbar", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("link", { name: "Meine Teams" }).click();

    await expect(page).toHaveURL(/\/teams$/);
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeFocused();
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeEnabled();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});

const CREATE = "**/api/v1/operations/team.create";

/** Die erste Liste ist leer, danach antwortet der echte Server. */
async function emptyFirstList(page: Page) {
  let calls = 0;
  await page.route(LIST, (route) => (++calls === 1 ? json(route, { teams: [] }) : route.continue()));
}

async function openDialog(page: Page) {
  await page.getByRole("button", { name: "Team anlegen", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Team anlegen" });
  await expect(dialog).toBeVisible();
  return dialog;
}

test.describe("Team anlegen", () => {
  test("aus dem leeren Zustand: Team erscheint in der Liste, Fokus bleibt auf einem sichtbaren Button", async ({ page }) => {
    await emptyFirstList(page);
    await page.goto("/teams");
    await page.getByRole("button", { name: "Erstes Team anlegen" }).click();

    const dialog = page.getByRole("dialog", { name: "Team anlegen" });
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    const name = uniqueName();
    await dialog.getByRole("textbox", { name: "Name" }).fill(name);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem").filter({ hasText: name })).toBeVisible();
    await expect(page.getByText("Du bist noch in keinem Team.")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
  });

  test("Enter im Feld sendet das Formular, das Feld ist beim zweiten Öffnen leer", async ({ page }) => {
    await listReturns(page, [technik]);
    await page.route(CREATE, (route) => json(route, { id: "0190a1b2-0000-7000-8000-000000000050", name: "Neu" }));
    await page.goto("/teams");

    let dialog = await openDialog(page);
    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();

    dialog = await openDialog(page);
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("");
  });

  test("33 Zeichen zeigen den Feldfehler mit Grenze und senden nichts", async ({ page }) => {
    await listReturns(page, [technik]);
    let posts = 0;
    await page.route(CREATE, (route) => {
      posts += 1;
      return route.abort();
    });
    await page.goto("/teams");
    const dialog = await openDialog(page);
    const field = dialog.getByRole("textbox", { name: "Name" });

    await expect(field).toHaveAccessibleDescription("Höchstens 32 Zeichen.");
    await field.fill("a".repeat(33));
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toHaveAccessibleDescription("Der Name darf höchstens 32 Zeichen lang sein.");
    await expect(field).toBeFocused();
    await expect(dialog).toBeVisible();
    expect(posts).toBe(0);

    await field.fill("a".repeat(34));
    await field.fill("a".repeat(32));
    await expect(field).not.toHaveAttribute("aria-invalid", "true");
  });

  test("32 Zeichen werden vom echten Server angenommen, auch mit Emoji", async ({ page }) => {
    await emptyFirstList(page);
    await page.goto("/teams");
    const plain = uniqueName(32);
    // Mit Kennung, damit wiederholte Läufe gegen dieselbe Datenbank eindeutig bleiben; 8 + 24 Emoji = 32 Zeichen, aber 56 UTF-16-Einheiten.
    const emoji = uniqueName(8) + "😀".repeat(24);

    for (const name of [plain, emoji]) {
      const dialog = await openDialog(page);
      await dialog.getByRole("textbox", { name: "Name" }).fill(name);
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("listitem").filter({ hasText: name })).toBeVisible();
    }
  });

  test("leerer Name zeigt den Pflichtfehler", async ({ page }) => {
    await listReturns(page, [technik]);
    await page.goto("/teams");
    const dialog = await openDialog(page);

    await dialog.getByRole("textbox", { name: "Name" }).fill("   ");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveAccessibleDescription("Bitte einen Namen eingeben.");
  });

  test("lehnt der Server den Namen ab, steht der Fehler am Feld", async ({ page }) => {
    await listReturns(page, [technik]);
    await page.route(CREATE, (route) => json(route, { code: "validation_error", params: { field: "name", reason: "too_long", max: "32" } }, 422));
    await page.goto("/teams");
    const dialog = await openDialog(page);

    await dialog.getByRole("textbox", { name: "Name" }).fill("Ein gültiger Name");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveAccessibleDescription("Der Name darf höchstens 32 Zeichen lang sein.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await expect(dialog.getByRole("alert")).toHaveCount(0);
  });

  test("Serverfehler beim Anlegen: Meldung im Dialog, Name bleibt, zweiter Versuch gelingt", async ({ page }) => {
    await emptyFirstList(page);
    let calls = 0;
    await page.route(CREATE, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    await page.goto("/teams");
    const dialog = await openDialog(page);
    const name = uniqueName();

    await dialog.getByRole("textbox", { name: "Name" }).fill(name);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("alert")).toContainText("Das Team konnte nicht angelegt werden.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue(name);
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeEnabled();

    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem").filter({ hasText: name })).toBeVisible();
  });

  test("während des Speicherns sind Feld, Abbrechen und Button gesperrt, der Button zeigt den Ladezustand", async ({ page }) => {
    await listReturns(page, [technik]);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(CREATE, async (route) => {
      await gate;
      await json(route, { id: "0190a1b2-0000-7000-8000-000000000051", name: "Neu" });
    });
    await page.goto("/teams");
    const dialog = await openDialog(page);

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("button", { name: "Lädt …" })).toHaveAttribute("aria-busy", "true");
    await expect(dialog.getByRole("button", { name: "Lädt …" })).toBeDisabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeDisabled();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeDisabled();

    release();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test("Escape und Abbrechen schließen ohne Anlegen, der Fokus geht an den Auslöser zurück", async ({ page }) => {
    await listReturns(page, [technik]);
    await page.goto("/teams");
    const trigger = page.getByRole("button", { name: "Team anlegen", exact: true });

    await openDialog(page);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(trigger).toBeFocused();

    const dialog = await openDialog(page);
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(page.getByRole("listitem")).toHaveText(["Technik"]);
  });

  test("Tab und Shift+Tab bleiben im Dialog", async ({ page }) => {
    await listReturns(page, [technik]);
    await page.goto("/teams");
    const dialog = await openDialog(page);
    // Am Ende der Reihenfolge verlässt der Fokus die Seite (Browseroberfläche), dann ist body aktiv; ein Element der Seite dahinter wird nie erreicht.
    const inDialog = () => dialog.evaluate((el) => el.contains(document.activeElement) || document.activeElement === document.body);

    for (let i = 0; i < 6; i++) {
      await page.keyboard.press("Tab");
      expect(await inDialog()).toBe(true);
    }
    for (let i = 0; i < 6; i++) {
      await page.keyboard.press("Shift+Tab");
      expect(await inDialog()).toBe(true);
    }
  });

  test("schließt der Nutzer den Dialog während des Speicherns, legt der Server an und die Liste lädt neu", async ({ page }) => {
    let calls = 0;
    await page.route(LIST, (route) => (++calls === 1 ? json(route, { teams: [] }) : json(route, { teams: [technik] })));
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(CREATE, async (route) => {
      await gate;
      await json(route, { id: technik.id, name: technik.name });
    });
    await page.goto("/teams");
    let dialog = await openDialog(page);
    await dialog.getByRole("textbox", { name: "Name" }).fill("Technik");
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(dialog.getByRole("button", { name: "Lädt …" })).toBeDisabled();

    await dialog.getByRole("button", { name: "Schließen" }).click();
    dialog = await openDialog(page);
    await dialog.getByRole("textbox", { name: "Name" }).fill("Zweites");
    release();

    await expect(page.getByRole("listitem")).toHaveText(["Technik"]);
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Zweites");
    await expect(dialog.getByRole("button", { name: "Anlegen" })).toBeEnabled();
  });
});

const RENAME = "**/api/v1/operations/team.rename";
const alpha = { id: "0190a1b2-0000-7000-8000-000000000071", name: "Alpha", parent_team_id: null, member: true };
const beta = { id: "0190a1b2-0000-7000-8000-000000000072", name: "Beta", parent_team_id: null, member: true };

async function openRename(page: Page, teamName: string) {
  await page.getByRole("button", { name: `Team ${teamName} umbenennen` }).click();
  const dialog = page.getByRole("dialog", { name: "Team umbenennen" });
  await expect(dialog).toBeVisible();
  return dialog;
}

test.describe("Team umbenennen", () => {
  test("gegen den echten Server: Dialog ist vorbelegt, Liste zeigt den neuen Namen, Statusmeldung, Fokus auf der Aktion", async ({ page, request, baseURL }) => {
    const oldName = uniqueName();
    const newName = uniqueName();
    await createTeamViaApi(request, baseURL!, oldName);
    await page.goto("/teams");

    await page.getByRole("button", { name: `Team ${oldName} umbenennen` }).click();
    const dialog = page.getByRole("dialog", { name: "Team umbenennen" });
    const field = dialog.getByRole("textbox", { name: "Name" });
    await expect(field).toHaveValue(oldName);
    await expect(field).toBeFocused();

    await field.fill(newName);
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toBeVisible();
    await expect(page.getByRole("listitem").filter({ hasText: newName })).toBeVisible();
    await expect(page.getByRole("listitem").filter({ hasText: oldName })).toHaveCount(0);
    await expect(page.getByRole("button", { name: `Team ${newName} umbenennen` })).toBeFocused();
  });

  test("der Name der Aktion nennt das Team, jede Zeile hat eine eigene Aktion", async ({ page }) => {
    await listReturns(page, [alpha, beta]);
    await page.goto("/teams");

    await expect(page.getByRole("button", { name: /umbenennen$/ })).toHaveCount(2);
    await expect(page.getByRole("button", { name: "Team Alpha umbenennen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team Beta umbenennen" })).toBeVisible();
    // Die sichtbare Beschriftung der Zeile bleibt der Teamname; die Aktion hat kein eigenes sichtbares Textlabel.
    await expect(page.getByRole("listitem")).toHaveText(["Alpha", "Beta"]);
  });

  test("ungültiger Name: Feldfehler, Dialog bleibt offen, nichts wird gesendet", async ({ page }) => {
    await listReturns(page, [alpha]);
    let posts = 0;
    await page.route(RENAME, (route) => {
      posts += 1;
      return route.abort();
    });
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");
    const field = dialog.getByRole("textbox", { name: "Name" });

    await field.fill("   ");
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toHaveAccessibleDescription("Bitte einen Namen eingeben.");
    await expect(field).toBeFocused();
    await expect(dialog).toBeVisible();

    await field.fill("a".repeat(33));
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(field).toHaveAccessibleDescription("Der Name darf höchstens 32 Zeichen lang sein.");
    await expect(dialog).toBeVisible();
    expect(posts).toBe(0);
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toHaveCount(0);
  });

  test("lehnt der Server den Namen ab, steht der Fehler am Feld und der Dialog bleibt offen", async ({ page }) => {
    await listReturns(page, [alpha]);
    await page.route(RENAME, (route) => json(route, { code: "validation_error", params: { field: "name", reason: "empty" } }, 422));
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Gültig");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveAccessibleDescription("Bitte einen Namen eingeben.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await expect(dialog.getByRole("alert")).toHaveCount(0);
  });

  test("fehlende Berechtigung erscheint im Dialog, der Dialog bleibt offen", async ({ page }) => {
    await listReturns(page, [alpha]);
    await page.route(RENAME, (route) => json(route, { code: "not_found", params: {} }, 404));
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(dialog.getByRole("alert")).toContainText("Du bist nicht Mitglied dieses Teams");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Neu");
    await expect(dialog.getByRole("button", { name: "Speichern" })).toBeEnabled();
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toHaveCount(0);
  });

  test("Serverfehler erscheint im Dialog, Name bleibt, zweiter Versuch gelingt", async ({ page }) => {
    let lists = 0;
    await page.route(LIST, (route) => json(route, { teams: ++lists === 1 ? [alpha, beta] : [{ ...alpha, name: "Neu" }, beta] }));
    let calls = 0;
    await page.route(RENAME, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, { id: alpha.id, name: "Neu" })));
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(dialog.getByRole("alert")).toContainText("Das Team konnte nicht gespeichert werden.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Neu");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();

    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Neu", "Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toBeVisible();
  });

  test("der Server bekommt Team und getrimmten Namen", async ({ page }) => {
    await listReturns(page, [alpha]);
    let body: unknown;
    await page.route(RENAME, (route) => {
      body = route.request().postDataJSON();
      return json(route, { id: alpha.id, name: "Neu" });
    });
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("  Neu  ");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(body).toEqual({ team_id: alpha.id, name: "Neu" });
  });

  test("ändert sich die Reihenfolge, geht der Fokus an die Aktion des umbenannten Teams", async ({ page }) => {
    let lists = 0;
    await page.route(LIST, (route) => json(route, { teams: ++lists === 1 ? [alpha, beta] : [beta, { ...alpha, name: "Zulu" }] }));
    await page.route(RENAME, (route) => json(route, { id: alpha.id, name: "Zulu" }));
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Zulu");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(page.getByRole("listitem")).toHaveText(["Beta", "Zulu"]);
    await expect(page.getByRole("button", { name: "Team Zulu umbenennen" })).toBeFocused();
  });

  test("schlägt das Neuladen nach dem Umbenennen fehl, geht der Fokus an den Button im Kopf", async ({ page }) => {
    let lists = 0;
    await page.route(LIST, (route) => (++lists === 1 ? json(route, { teams: [alpha] }) : json(route, { code: "internal", params: {} }, 500)));
    await page.route(RENAME, (route) => json(route, { id: alpha.id, name: "Neu" }));
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(page.getByRole("alert")).toContainText("Die Teams konnten nicht geladen werden.");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
  });

  test("Escape schließt ohne Änderung, der Fokus geht an die Aktion zurück, das Feld ist beim nächsten Öffnen wieder vorbelegt", async ({ page }) => {
    await listReturns(page, [alpha, beta]);
    await page.goto("/teams");
    const trigger = page.getByRole("button", { name: "Team Beta umbenennen" });

    let dialog = await openRename(page, "Beta");
    await dialog.getByRole("textbox", { name: "Name" }).fill("Verworfen");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(page.getByRole("listitem")).toHaveText(["Alpha", "Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toHaveCount(0);

    dialog = await openRename(page, "Beta");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Beta");
  });

  test("die Statusmeldung lässt sich schließen und verschwindet beim nächsten Umbenennen", async ({ page }) => {
    await listReturns(page, [alpha]);
    await page.route(RENAME, (route) => json(route, { id: alpha.id, name: "Alpha" }));
    await page.goto("/teams");
    const notice = page.getByRole("status").filter({ hasText: "Team umbenannt" });

    let dialog = await openRename(page, "Alpha");
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(notice).toBeVisible();

    await notice.getByRole("button", { name: "Schließen" }).click();
    await expect(notice).toHaveCount(0);

    dialog = await openRename(page, "Alpha");
    await dialog.getByRole("button", { name: "Speichern" }).click();
    await expect(notice).toBeVisible();
    await openRename(page, "Alpha");
    await expect(notice).toHaveCount(0);
  });

  test("während des Speicherns sind Feld und Button gesperrt", async ({ page }) => {
    await listReturns(page, [alpha]);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(RENAME, async (route) => {
      await gate;
      await json(route, { id: alpha.id, name: "Neu" });
    });
    await page.goto("/teams");
    const dialog = await openRename(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(dialog.getByRole("button", { name: "Lädt …" })).toBeDisabled();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeDisabled();

    release();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
});

async function openCreateChild(page: Page, parentName: string) {
  await page.getByRole("button", { name: `Unter-Team von ${parentName} anlegen` }).click();
  const dialog = page.getByRole("dialog", { name: `Unter-Team von „${parentName}“ anlegen` });
  await expect(dialog).toBeVisible();
  return dialog;
}

test.describe("Unter-Team anlegen", () => {
  test("gegen den echten Server: in einem Wurzel-Team und in einem Unter-Team (drei Ebenen), der Baum zeigt es an der richtigen Stelle", async ({ page, request, baseURL }) => {
    // Der Server sortiert Geschwister nach Name; die Anfangsbuchstaben legen die erwartete Reihenfolge fest.
    const rootName = uniqueName();
    const childName = `B${uniqueName(11)}`;
    const grandchildName = `C${uniqueName(11)}`;
    await createTeamViaApi(request, baseURL!, rootName);
    await page.goto("/teams");

    let dialog = await openCreateChild(page, rootName);
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await dialog.getByRole("textbox", { name: "Name" }).fill(childName);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: `Unter-Team „${childName}“ von „${rootName}“ angelegt.` })).toBeVisible();
    await expect(page.getByRole("button", { name: `Unter-Team von ${rootName} anlegen` })).toBeFocused();

    dialog = await openCreateChild(page, childName);
    await dialog.getByRole("textbox", { name: "Name" }).fill(grandchildName);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: `Unter-Team „${grandchildName}“ von „${childName}“ angelegt.` })).toBeVisible();
    await expect(page.getByRole("button", { name: `Unter-Team von ${childName} anlegen` })).toBeFocused();

    const names = [rootName, childName, grandchildName];
    expect((await treeOutline(page)).filter((row) => names.includes(row.name))).toEqual([
      { depth: 0, name: rootName, notMember: false, canRename: true },
      { depth: 1, name: childName, notMember: false, canRename: true },
      { depth: 2, name: grandchildName, notMember: false, canRename: true },
    ]);

    await page.reload();
    await expect(page.getByRole("button", { name: `Team ${grandchildName} umbenennen` })).toBeVisible();
    expect((await treeOutline(page)).filter((row) => names.includes(row.name)).map((row) => row.depth)).toEqual([0, 1, 2]);
  });

  test("der Name der Aktion nennt das Team; Zeilen ohne Mitgliedschaft haben keine", async ({ page }) => {
    await listReturns(page, [entry(1, "Jugendkreis"), entry(2, "Gruppe Füchse", 1, false), entry(3, "Gruppe Wölfe", 1)]);
    await page.goto("/teams");

    await expect(page.getByRole("button", { name: /^Unter-Team von .* anlegen$/ })).toHaveText(["", ""]);
    await expect(page.getByRole("button", { name: "Unter-Team von Jugendkreis anlegen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Unter-Team von Gruppe Wölfe anlegen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Unter-Team von Gruppe Füchse anlegen" })).toHaveCount(0);
  });

  test("der Server bekommt Oberteam und getrimmten Namen", async ({ page }) => {
    await listReturns(page, [alpha, beta]);
    let body: unknown;
    await page.route(CREATE, (route) => {
      body = route.request().postDataJSON();
      return json(route, { id: "0190a1b2-0000-7000-8000-000000000099", name: "Neu", parent_team_id: beta.id });
    });
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Beta");

    await dialog.getByRole("textbox", { name: "Name" }).fill("  Neu  ");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(body).toEqual({ name: "Neu", parent_team_id: beta.id });
  });

  test("ungültiger Name: Feldfehler, Dialog bleibt offen, nichts wird gesendet", async ({ page }) => {
    await listReturns(page, [alpha]);
    let posts = 0;
    await page.route(CREATE, (route) => {
      posts += 1;
      return route.abort();
    });
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Alpha");
    const field = dialog.getByRole("textbox", { name: "Name" });

    await field.fill("   ");
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toHaveAccessibleDescription("Bitte einen Namen eingeben.");
    await expect(field).toBeFocused();
    await expect(dialog).toBeVisible();

    await field.fill("a".repeat(33));
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(field).toHaveAccessibleDescription("Der Name darf höchstens 32 Zeichen lang sein.");
    await expect(dialog).toBeVisible();
    expect(posts).toBe(0);
    await expect(page.getByRole("status").filter({ hasText: "angelegt" })).toHaveCount(0);
  });

  test("lehnt der Server den Namen ab, steht der Fehler am Feld und der Dialog bleibt offen", async ({ page }) => {
    await listReturns(page, [alpha]);
    await page.route(CREATE, (route) => json(route, { code: "validation_error", params: { field: "name", reason: "too_long" } }, 422));
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Gültig");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveAccessibleDescription("Der Name darf höchstens 32 Zeichen lang sein.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();
    await expect(dialog.getByRole("alert")).toHaveCount(0);
  });

  test("Serverfehler erscheint im Dialog, Name bleibt, zweiter Versuch gelingt", async ({ page }) => {
    const created = { id: "0190a1b2-0000-7000-8000-000000000099", name: "Neu", parent_team_id: alpha.id };
    let lists = 0;
    await page.route(LIST, (route) => json(route, { teams: ++lists === 1 ? [alpha, beta] : [alpha, { ...created, member: true }, beta] }));
    let calls = 0;
    await page.route(CREATE, (route) => (++calls === 1 ? json(route, { code: "internal", params: {} }, 500) : json(route, created)));
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("alert")).toContainText("Das Unter-Team konnte nicht angelegt werden.");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Neu");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeFocused();

    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team Neu umbenennen" })).toBeVisible();
    expect((await treeOutline(page)).map((row) => [row.depth, row.name])).toEqual([
      [0, "Alpha"],
      [1, "Neu"],
      [0, "Beta"],
    ]);
    await expect(page.getByRole("status").filter({ hasText: "Unter-Team „Neu“ von „Alpha“ angelegt." })).toBeVisible();
  });

  test("nicht erlaubt: der Dialog erklärt es und bleibt offen, der Baum lädt neu und zeigt den heutigen Stand", async ({ page }) => {
    let lists = 0;
    await page.route(LIST, (route) => json(route, { teams: ++lists === 1 ? [alpha, beta] : [beta] }));
    await page.route(CREATE, (route) => json(route, { code: "not_found", params: {} }, 404));
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("alert")).toContainText("Das Team „Alpha“ ist nicht mehr verfügbar");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Neu");
    await expect(page.getByRole("listitem")).toHaveText(["Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "angelegt" })).toHaveCount(0);

    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeFocused();
  });

  test("Escape schließt ohne Anlegen, der Fokus geht an die Aktion zurück, das Feld ist beim nächsten Öffnen leer", async ({ page }) => {
    await listReturns(page, [alpha, beta]);
    await page.goto("/teams");
    const trigger = page.getByRole("button", { name: "Unter-Team von Beta anlegen" });

    let dialog = await openCreateChild(page, "Beta");
    await dialog.getByRole("textbox", { name: "Name" }).fill("Verworfen");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(page.getByRole("listitem")).toHaveText(["Alpha", "Beta"]);

    dialog = await openCreateChild(page, "Beta");
    await expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("");
  });

  test("während des Speicherns sind Feld und Button gesperrt", async ({ page }) => {
    await listReturns(page, [alpha]);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(CREATE, async (route) => {
      await gate;
      await json(route, { id: "0190a1b2-0000-7000-8000-000000000099", name: "Neu", parent_team_id: alpha.id });
    });
    await page.goto("/teams");
    const dialog = await openCreateChild(page, "Alpha");

    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(dialog.getByRole("button", { name: "Lädt …" })).toBeDisabled();
    await expect(dialog.getByRole("textbox", { name: "Name" })).toBeDisabled();

    release();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
});

test.describe("Team-Baum", () => {
  test("Unter-Teams, per API angelegt, erscheinen verschachtelt unter ihrem Oberteam", async ({ page, request, baseURL }) => {
    // Der Server sortiert Geschwister nach Name; die Anfangsbuchstaben legen die erwartete Reihenfolge fest.
    const names = [uniqueName(), `B${uniqueName(11)}`, `C${uniqueName(11)}`, `D${uniqueName(11)}`];
    const root = await createTeamViaApi(request, baseURL!, names[0]!);
    const child = await createTeamViaApi(request, baseURL!, names[1]!, root.id);
    await createTeamViaApi(request, baseURL!, names[2]!, child.id);
    await createTeamViaApi(request, baseURL!, names[3]!, root.id);
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: `Team ${names[0]} umbenennen` })).toBeVisible();

    const mine = (await treeOutline(page)).filter((row) => names.includes(row.name));
    expect(mine).toEqual([
      { depth: 0, name: names[0], notMember: false, canRename: true },
      { depth: 1, name: names[1], notMember: false, canRename: true },
      { depth: 2, name: names[2], notMember: false, canRename: true },
      { depth: 1, name: names[3], notMember: false, canRename: true },
    ]);
  });

  test("Reihenfolge und Verschachtelung folgen der Liste des Servers, ein Team ohne Elternteil in der Liste ist eine Wurzel", async ({ page }) => {
    await listReturns(page, [
      entry(1, "Verband", null),
      entry(2, "Bezirk Nord", 1),
      entry(3, "Gemeinde", 2),
      entry(4, "Bezirk Süd", 1),
      entry(5, "Waise", 99),
      entry(6, "Waisenkind", 5),
    ]);
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team Verband umbenennen" })).toBeVisible();

    expect((await treeOutline(page)).map((row) => `${row.depth}:${row.name}`)).toEqual([
      "0:Verband",
      "1:Bezirk Nord",
      "2:Gemeinde",
      "1:Bezirk Süd",
      "0:Waise",
      "1:Waisenkind",
    ]);
  });

  test("Zeilen ohne Mitgliedschaft tragen die Kennzeichnung als Text und haben keine Umbenennen-Aktion", async ({ page }) => {
    await listReturns(page, [entry(1, "Jugendkreis", null), entry(2, "Gruppe Füchse", 1, false), entry(3, "Gruppe Wölfe", 1), entry(4, "Fremdes Team", null, false)]);
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team Jugendkreis umbenennen" })).toBeVisible();

    expect(await treeOutline(page)).toEqual([
      { depth: 0, name: "Jugendkreis", notMember: false, canRename: true },
      { depth: 1, name: "Gruppe Füchse", notMember: true, canRename: false },
      { depth: 1, name: "Gruppe Wölfe", notMember: false, canRename: true },
      { depth: 0, name: "Fremdes Team", notMember: true, canRename: false },
    ]);
    await expect(page.getByText("Nicht Mitglied")).toHaveCount(2);
    await expect(page.getByRole("button", { name: /umbenennen$/ })).toHaveCount(2);
    await expect(page.getByRole("button", { name: "Team Gruppe Füchse umbenennen" })).toHaveCount(0);
  });

  test("ein Unter-Team lässt sich umbenennen, der Fokus geht an seine Aktion, auch wenn sich die Reihenfolge ändert", async ({ page, request, baseURL }) => {
    const rootName = uniqueName();
    const oldName = `B${uniqueName(11)}`;
    const newName = `D${uniqueName(11)}`;
    const siblingName = `C${uniqueName(11)}`;
    const root = await createTeamViaApi(request, baseURL!, rootName);
    await createTeamViaApi(request, baseURL!, siblingName, root.id);
    await createTeamViaApi(request, baseURL!, oldName, root.id);
    await page.goto("/teams");

    const dialog = await openRename(page, oldName);
    await dialog.getByRole("textbox", { name: "Name" }).fill(newName);
    await dialog.getByRole("button", { name: "Speichern" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: `Team ${newName} umbenennen` })).toBeFocused();
    const rows = (await treeOutline(page)).filter((row) => [rootName, siblingName, newName].includes(row.name));
    expect(rows.map((row) => `${row.depth}:${row.name}`)).toEqual([`0:${rootName}`, `1:${siblingName}`, `1:${newName}`]);
  });

  test("die Einrückung endet auf dem Handy nach zwei, ab Tablet nach sechs Ebenen; tiefere Teams nennen ihre Oberteams", async ({ page }) => {
    await listReturns(page, chain(9));
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team Ebene 0 umbenennen" })).toBeVisible();
    const left = async (level: number) => (await page.getByText(`Ebene ${level}`, { exact: true }).boundingBox())!.x;

    await page.setViewportSize({ width: 320, height: 800 });
    expect(await left(1)).toBeGreaterThan(await left(0));
    expect(await left(2)).toBeGreaterThan(await left(1));
    expect(await left(3)).toBe(await left(2));
    expect(await left(8)).toBe(await left(2));
    await expect(page.getByText("… › Ebene 6 › Ebene 7")).toBeVisible();
    await expect(page.getByText("… › Ebene 1 › Ebene 2", { exact: true })).toBeVisible();
    await expect(page.getByText("Ebene 1 › Ebene 2", { exact: true })).toHaveCount(0);

    await page.setViewportSize({ width: 768, height: 800 });
    expect(await left(6)).toBeGreaterThan(await left(5));
    expect(await left(7)).toBe(await left(6));
    await expect(page.getByText("… › Ebene 1 › Ebene 2", { exact: true })).toBeHidden();

    await page.setViewportSize({ width: 1280, height: 800 });
    expect(await left(6)).toBeGreaterThan(await left(5));
    expect(await left(7)).toBe(await left(6));
    await expect(page.getByText("… › Ebene 6 › Ebene 7")).toBeVisible();
    await expect(page.getByText("… › Ebene 1 › Ebene 2", { exact: true })).toBeHidden();
  });
});

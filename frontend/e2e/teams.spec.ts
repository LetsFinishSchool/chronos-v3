import { expect, test, type Page, type Route } from "@playwright/test";
import { mockSession } from "./support/auth";
import { chain, createTeamViaApi, entry, treeOutline, uniqueName, type TeamEntry } from "./support/teams";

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
    // Der Testmodus des Servers meldet über `/api/v1/session` niemanden an; die Navigation gibt es nur Angemeldeten.
    await mockSession(page, { authenticated: true });
    await page.goto("/");
    await page.getByRole("link", { name: "Teams", exact: true }).click();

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

const PREVIEW = "**/api/v1/operations/team.delete_preview";
const DELETE = "**/api/v1/operations/team.delete";

// Ein Server im Kleinen: Die Liste folgt dem, was `team.delete` gelöscht hat, und jeder Aufruf wird festgehalten.
async function fakeDeletion(page: Page, initial: TeamEntry[], options: { subTeams?: (id: string) => number; appointments?: (id: string) => number } = {}) {
  let teams = [...initial];
  const calls = { preview: [] as string[], delete: [] as string[] };
  await page.route(LIST, (route) => json(route, { teams }));
  await page.route(PREVIEW, (route) => {
    const id = route.request().postDataJSON().team_id as string;
    calls.preview.push(id);
    const team = teams.find((candidate) => candidate.id === id)!;
    return json(route, { id, name: team.name, sub_teams: options.subTeams?.(id) ?? 0, appointments: options.appointments?.(id) ?? 0 });
  });
  await page.route(DELETE, (route) => {
    const id = route.request().postDataJSON().team_id as string;
    calls.delete.push(id);
    const doomed = new Set([id]);
    for (let grew = true; grew; ) {
      grew = false;
      for (const team of teams) {
        if (team.parent_team_id && doomed.has(team.parent_team_id) && !doomed.has(team.id)) grew = !!doomed.add(team.id);
      }
    }
    teams = teams.filter((team) => !doomed.has(team.id));
    return json(route, { id, deleted_teams: doomed.size });
  });
  return calls;
}

async function openDelete(page: Page, teamName: string) {
  await page.getByRole("button", { name: `Team „${teamName}“ löschen` }).click();
  const dialog = page.getByRole("dialog", { name: `Team „${teamName}“ löschen?` });
  await expect(dialog).toBeVisible();
  return dialog;
}

test.describe("Team löschen", () => {
  test("gegen den echten Server: Dialog nennt die Zahl der Unter-Teams, danach sind Team und Unter-Teams weg und die Statusmeldung steht da", async ({ page, request, baseURL }) => {
    const names = [uniqueName(), `B${uniqueName(11)}`, `C${uniqueName(11)}`];
    const root = await createTeamViaApi(request, baseURL!, names[0]!);
    const child = await createTeamViaApi(request, baseURL!, names[1]!, root.id);
    await createTeamViaApi(request, baseURL!, names[2]!, child.id);
    await page.goto("/teams");

    const dialog = await openDelete(page, names[0]!);
    const danger = dialog.getByRole("button", { name: "Team und 2 Unter-Teams löschen" });
    await expect(danger).toBeEnabled();
    await expect(dialog).toContainText(`Das Team „${names[0]}“ und seine 2 Unter-Teams werden gelöscht.`);
    await expect(dialog.getByRole("term")).toHaveText("Unter-Teams");
    await expect(dialog.getByRole("definition")).toHaveText("2");
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();

    await danger.click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    for (const name of names) await expect(page.getByRole("listitem").filter({ hasText: name })).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeVisible();
    for (const name of names) await expect(page.getByText(name)).toHaveCount(0);
  });

  test("ein einzelnes Unter-Team steht in der Einzahl", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Jugendkreis"), entry(2, "Füchse", 1)], { subTeams: () => 1 });
    await page.goto("/teams");

    const dialog = await openDelete(page, "Jugendkreis");

    await expect(dialog).toContainText("Das Team „Jugendkreis“ und sein Unter-Team werden gelöscht.");
    await expect(dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" })).toBeEnabled();
    expect(calls.preview).toEqual([entry(1, "Jugendkreis").id]);
  });

  test("Abbrechen und Escape ändern nichts, der Fokus geht an die Aktion zurück", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta")]);
    await page.goto("/teams");

    let dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team „Alpha“ löschen" })).toBeFocused();

    dialog = await openDelete(page, "Beta");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team „Beta“ löschen" })).toBeFocused();

    await expect(page.getByRole("listitem")).toHaveText(["Alpha", "Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toHaveCount(0);
    expect(calls.delete).toEqual([]);
  });

  test("ein Team ohne Unter-Teams verlangt weiter die ausdrückliche Bestätigung", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Technik")]);
    await page.goto("/teams");

    const dialog = await openDelete(page, "Technik");

    await expect(dialog).toContainText("Das Team „Technik“ hat keine Unter-Teams und wird gelöscht.");
    await expect(dialog.getByRole("term")).toHaveCount(0);
    const abort = dialog.getByRole("button", { name: "Abbrechen" });
    await expect(abort).toBeFocused();
    // Enter auf dem fokussierten Button bricht ab; gelöscht wird nur durch den Klick auf den Gefahr-Button.
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(calls.delete).toEqual([]);

    const again = await openDelete(page, "Technik");
    await again.getByRole("button", { name: "Team löschen", exact: true }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(calls.delete).toEqual([entry(2, "Technik").id]);
    await expect(page.getByRole("listitem")).toHaveText(["Alpha"]);
  });

  test("die Zählung lädt: Der Gefahr-Button ist gesperrt, Abbrechen und Schließen bleiben bedienbar", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha")]);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(PREVIEW, async (route) => {
      await gate;
      await route.fallback();
    });
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");

    await expect(dialog.getByRole("status")).toHaveText("Betroffene Teams und Termine werden gezählt …");
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeDisabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Schließen" })).toBeEnabled();

    release();
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
    expect(calls.delete).toEqual([]);
  });

  test("schließt der Nutzer den Dialog während der Zählung, gilt die späte Antwort nicht für ein späteres Öffnen", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta")], { subTeams: (id) => (id === entry(1, "Alpha").id ? 5 : 0) });
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(PREVIEW, async (route) => {
      if (route.request().postDataJSON().team_id === entry(1, "Alpha").id) await gate;
      await route.fallback();
    });
    await page.goto("/teams");

    let dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    dialog = await openDelete(page, "Beta");
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
    release();

    await expect(dialog).toContainText("hat keine Unter-Teams");
    await expect(dialog.getByRole("term")).toHaveCount(0);
  });

  test("während des Löschens sind Abbrechen, Schließen und Escape gesperrt, der Gefahr-Button zeigt den Ladezustand", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Füchse", 1)], { subTeams: () => 1 });
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(DELETE, async (route) => {
      await gate;
      await route.fallback();
    });
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" }).click();

    const busy = dialog.getByRole("button", { name: "Lädt …" });
    await expect(busy).toBeDisabled();
    await expect(busy).toHaveAttribute("aria-busy", "true");
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeDisabled();
    await expect(dialog.getByRole("button", { name: "Schließen" })).toBeDisabled();
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await expect(dialog).toBeVisible();
    await expect(dialog).toContainText("Das Team „Alpha“ und sein Unter-Team werden gelöscht.");

    release();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
  });

  test("nur Zeilen mit Mitgliedschaft haben die Aktion, ihr Name nennt das Team", async ({ page }) => {
    await listReturns(page, [entry(1, "Jugendkreis"), entry(2, "Gruppe Füchse", 1, false), entry(3, "Gruppe Wölfe", 1)]);
    await page.goto("/teams");

    await expect(page.getByRole("button", { name: /löschen$/ })).toHaveCount(2);
    await expect(page.getByRole("button", { name: "Team „Jugendkreis“ löschen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team „Gruppe Wölfe“ löschen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Team „Gruppe Füchse“ löschen" })).toHaveCount(0);
  });

  test("der Fokus geht an das nächste Team der Liste, am Ende an das vorherige", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta"), entry(3, "Gamma")]);
    await page.goto("/teams");

    let dialog = await openDelete(page, "Beta");
    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team „Gamma“ löschen" })).toBeFocused();

    dialog = await openDelete(page, "Gamma");
    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Team „Alpha“ löschen" })).toBeFocused();
    await expect(page.getByRole("listitem")).toHaveText(["Alpha"]);
  });

  test("ohne Unter-Teams in der Nachbarschaft überspringt der Fokus gelöschte Unter-Teams und Zeilen ohne Aktion", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Füchse", 1), entry(3, "Fremd", null, false), entry(4, "Zeta")], { subTeams: (id) => (id === entry(1, "Alpha").id ? 1 : 0) });
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Fremd Nicht Mitglied", "Zeta"]);
    await expect(page.getByRole("button", { name: "Team „Zeta“ löschen" })).toBeFocused();
  });

  test("wird die Liste leer, steht der Leerzustand unter der Statusmeldung und die Überschrift hat den Fokus", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha")]);
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    await expect(page.getByText("Du bist noch in keinem Team.")).toBeVisible();
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeFocused();
  });

  test("die Statusmeldung lässt sich schließen und verschwindet beim nächsten Öffnen des Löschdialogs", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta"), entry(3, "Gamma")]);
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");
    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();
    const notice = page.getByRole("status").filter({ hasText: "Team gelöscht" });
    await expect(notice).toBeVisible();

    await notice.getByRole("button", { name: "Schließen" }).click();
    await expect(notice).toHaveCount(0);

    const next = await openDelete(page, "Beta");
    await next.getByRole("button", { name: "Team löschen", exact: true }).click();
    await expect(notice).toBeVisible();
    await openDelete(page, "Gamma");
    await expect(notice).toHaveCount(0);
  });

  test("die Zählung lässt sich nicht laden: Meldung im Dialog, Gefahr-Button gesperrt, „Erneut versuchen“ zählt neu", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Füchse", 1)], { subTeams: () => 1 });
    let previews = 0;
    await page.route(PREVIEW, (route) => (++previews === 1 ? json(route, { code: "internal", params: {} }, 500) : route.fallback()));
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");

    await expect(dialog.getByRole("alert")).toHaveText("Die betroffenen Teams und Termine konnten nicht gezählt werden.");
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeDisabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await expect(dialog).toBeVisible();

    await dialog.getByRole("button", { name: "Erneut versuchen" }).click();

    await expect(dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" })).toBeEnabled();
    await expect(dialog.getByRole("alert")).toHaveCount(0);
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    expect(previews).toBe(2);
    expect(calls.delete).toEqual([]);
  });

  test("ein Netzfehler bei der Zählung ist derselbe Fehlerzustand, Abbrechen schließt den Dialog", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha")]);
    await page.route(PREVIEW, (route) => route.abort("connectionfailed"));
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");
    await expect(dialog.getByRole("alert")).toHaveText("Die betroffenen Teams und Termine konnten nicht gezählt werden.");
    await dialog.getByRole("button", { name: "Abbrechen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Alpha"]);
    expect(calls.delete).toEqual([]);
  });

  test("Löschen schlägt fehl: Meldung im Dialog, Titel und Zahl bleiben, alles ist wieder bedienbar, der zweite Versuch gelingt", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Füchse", 1), entry(3, "Beta")], { subTeams: (id) => (id === entry(1, "Alpha").id ? 1 : 0) });
    let attempts = 0;
    await page.route(DELETE, (route) => (++attempts === 1 ? json(route, { code: "internal", params: {} }, 500) : route.fallback()));
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");

    await dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" }).click();

    await expect(dialog.getByRole("alert")).toHaveText("Das Team konnte nicht gelöscht werden. Bitte erneut versuchen.");
    await expect(dialog).toBeVisible();
    await expect(dialog).toContainText("Das Team „Alpha“ und sein Unter-Team werden gelöscht.");
    await expect(dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Schließen" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
    await expect(page.getByRole("listitem")).toHaveText(["Alpha Füchse", "Füchse", "Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toHaveCount(0);

    await dialog.getByRole("button", { name: "Team und 1 Unter-Team löschen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Beta"]);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    // Der erste Versuch wurde vom Fehler-Mock beantwortet und erreicht den Server im Kleinen nicht.
    expect(attempts).toBe(2);
    expect(calls.delete).toEqual([entry(1, "Alpha").id]);
  });

  test("Team inzwischen gelöscht: Warnung im Dialog ohne Zählung und Gefahr-Button, der Baum lädt neu, Schließen beendet", async ({ page }) => {
    let teams = [entry(1, "Alpha"), entry(2, "Beta")];
    let lists = 0;
    await page.route(LIST, (route) => {
      lists += 1;
      return json(route, { teams });
    });
    await page.route(PREVIEW, (route) => json(route, { id: entry(1, "Alpha").id, name: "Alpha", sub_teams: 0, appointments: 0 }));
    await page.route(DELETE, (route) => {
      // Jemand anderes war schneller.
      teams = [entry(2, "Beta")];
      return json(route, { code: "not_found", params: {} }, 404);
    });
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
    const before = lists;

    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();

    await expect(dialog.getByRole("alert")).toHaveText("Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Teams werden neu geladen.");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toHaveCount(0);
    await expect(dialog.getByRole("term")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Beta"]);
    expect(lists).toBe(before + 1);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toHaveCount(0);

    const close = dialog.getByRole("button", { name: "Schließen" }).last();
    await expect(close).toBeFocused();
    await close.click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("listitem")).toHaveText(["Beta"]);
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeFocused();
  });

  test("Team schon bei der Zählung nicht mehr verfügbar: gleiche Warnung, der Baum lädt neu", async ({ page }) => {
    let teams = [entry(1, "Alpha"), entry(2, "Beta")];
    await page.route(LIST, (route) => json(route, { teams }));
    await page.route(PREVIEW, (route) => {
      teams = [entry(2, "Beta")];
      return json(route, { code: "not_found", params: {} }, 404);
    });
    const calls = { delete: 0 };
    await page.route(DELETE, (route) => {
      calls.delete += 1;
      return json(route, { code: "internal", params: {} }, 500);
    });
    await page.goto("/teams");

    const dialog = await openDelete(page, "Alpha");

    await expect(dialog.getByRole("alert")).toContainText("Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied.");
    await expect(page.getByRole("listitem")).toHaveText(["Beta"]);
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toHaveCount(0);
    await expect(dialog.getByRole("button", { name: "Schließen" })).toHaveCount(2);
    expect(calls.delete).toBe(0);
  });

  test("nach einem Fehler beim Öffnen eines anderen Teams ist der Dialog frisch", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta")]);
    await page.route(PREVIEW, (route) => (route.request().postDataJSON().team_id === entry(1, "Alpha").id ? json(route, { code: "internal", params: {} }, 500) : route.fallback()));
    await page.goto("/teams");

    let dialog = await openDelete(page, "Alpha");
    await expect(dialog.getByRole("alert")).toBeVisible();
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    dialog = await openDelete(page, "Beta");

    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
    await expect(dialog.getByRole("alert")).toHaveCount(0);
    expect(calls.delete).toEqual([]);
  });

  test("ein einziger Klick-Doppelschlag auf den Gefahr-Button löscht nur einmal", async ({ page }) => {
    const calls = await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta")]);
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");

    await dialog.getByRole("button", { name: "Team löschen", exact: true }).dblclick();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(calls.delete).toEqual([entry(1, "Alpha").id]);
  });

  test("schlägt das Neuladen nach dem Löschen fehl, steht die Statusmeldung trotzdem neben dem Fehlerzustand, die Überschrift hat den Fokus", async ({ page }) => {
    await fakeDeletion(page, [entry(1, "Alpha"), entry(2, "Beta")]);
    let lists = 0;
    await page.route(LIST, (route) => (++lists === 1 ? route.fallback() : json(route, { code: "internal", params: {} }, 500)));
    await page.goto("/teams");
    const dialog = await openDelete(page, "Alpha");

    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("alert")).toContainText("Die Teams konnten nicht geladen werden.");
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeFocused();
  });
});

const FOLDABLE = [
  entry(1, "Verband"),
  entry(2, "Bezirk Nord", 1),
  entry(3, "Gemeinde", 2),
  entry(4, "Bezirk Süd", 1, false),
  entry(5, "Gemeinde Süd", 4, false),
  entry(6, "Einzelteam"),
  entry(7, "Bezirk Ost", 1),
];

function toggle(page: Page, name: string, action: "einklappen" | "ausklappen") {
  return page.getByRole("button", { name: `${name} ${action}`, exact: true });
}

test.describe("Team-Baum: Ein- und Ausklappen", () => {
  test("nur Teams mit Unter-Teams haben den Knopf (24 × 24 px, aria-expanded), die Namen fluchten", async ({ page }) => {
    await listReturns(page, FOLDABLE);
    await page.goto("/teams");
    await expect(toggle(page, "Verband", "einklappen")).toBeVisible();

    const toggles = page.locator("button[aria-expanded]");
    await expect(toggles).toHaveCount(3);
    await expect(page.locator("button[aria-expanded=true]")).toHaveCount(3);
    for (const [index, name] of ["Verband", "Bezirk Nord", "Bezirk Süd"].entries()) {
      await expect(toggles.nth(index)).toHaveAccessibleName(`${name} einklappen`);
      expect(await toggles.nth(index).boundingBox()).toMatchObject({ width: 24, height: 24 });
    }
    for (const name of ["Gemeinde", "Gemeinde Süd", "Einzelteam", "Bezirk Ost"]) {
      await expect(page.getByRole("button", { name: new RegExp(`^${name} (ein|aus)klappen$`) })).toHaveCount(0);
    }

    const left = async (name: string) => (await page.getByText(name, { exact: true }).boundingBox())!.x;
    expect(await left("Verband")).toBe(await left("Einzelteam"));
    expect(await left("Bezirk Nord")).toBe(await left("Bezirk Ost"));
    expect(await left("Bezirk Nord")).toBe(await left("Bezirk Süd"));
  });

  test("Einklappen blendet alle Unter-Teams aus und nennt ihre Zahl, Ausklappen zeigt sie wieder, andere Teams bleiben unverändert", async ({ page }) => {
    await listReturns(page, FOLDABLE);
    await page.goto("/teams");
    const hidden = ["Bezirk Nord", "Gemeinde", "Bezirk Süd", "Gemeinde Süd", "Bezirk Ost"];

    await toggle(page, "Bezirk Süd", "einklappen").click();
    await expect(page.getByText("Gemeinde Süd", { exact: true })).toHaveCount(0);
    await expect(page.getByText("1 Unter-Team", { exact: true })).toBeVisible();
    await expect(toggle(page, "Bezirk Süd", "ausklappen")).toHaveAttribute("aria-expanded", "false");

    await toggle(page, "Verband", "einklappen").click();
    for (const name of hidden) await expect(page.getByText(name, { exact: true })).toHaveCount(0);
    await expect(page.getByText("5 Unter-Teams", { exact: true })).toBeVisible();
    await expect(toggle(page, "Verband", "ausklappen")).toHaveAttribute("aria-expanded", "false");
    await expect(page.getByText("Einzelteam", { exact: true })).toBeVisible();
    await expect(page.locator("button[aria-expanded]")).toHaveCount(1);

    await toggle(page, "Verband", "ausklappen").click();
    for (const name of ["Bezirk Nord", "Gemeinde", "Bezirk Süd", "Bezirk Ost"]) await expect(page.getByText(name, { exact: true })).toBeVisible();
    await expect(page.getByText("Gemeinde Süd", { exact: true })).toHaveCount(0);
    await expect(page.getByText("1 Unter-Team", { exact: true })).toBeVisible();
    await expect(page.getByText("5 Unter-Teams", { exact: true })).toHaveCount(0);
    await expect(toggle(page, "Bezirk Nord", "einklappen")).toHaveAttribute("aria-expanded", "true");
  });

  test("auch Zeilen ohne Mitgliedschaft lassen sich einklappen, die Aktionen eines eingeklappten Teams bleiben", async ({ page }) => {
    await listReturns(page, FOLDABLE);
    await page.goto("/teams");

    await expect(page.getByText("Nicht Mitglied")).toHaveCount(2);
    await toggle(page, "Bezirk Süd", "einklappen").click();
    await expect(page.getByText("Nicht Mitglied")).toHaveCount(1);
    await toggle(page, "Bezirk Nord", "einklappen").click();
    await expect(page.getByRole("button", { name: "Team Bezirk Nord umbenennen" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Unter-Team von Bezirk Nord anlegen" })).toBeVisible();
  });

  test.describe("englisch", () => {
    test.use({ locale: "en-GB" });

    test("Namen der Knöpfe und Mehrzahl der Unter-Teams", async ({ page }) => {
      await listReturns(page, FOLDABLE);
      await page.goto("/teams");

      await page.getByRole("button", { name: "Collapse Bezirk Süd", exact: true }).click();
      await expect(page.getByText("1 sub-team", { exact: true })).toBeVisible();
      await page.getByRole("button", { name: "Collapse Verband", exact: true }).click();
      await expect(page.getByText("5 sub-teams", { exact: true })).toBeVisible();
      await expect(page.getByRole("button", { name: "Expand Verband", exact: true })).toHaveAttribute("aria-expanded", "false");
    });
  });

  test("der Zustand wird nicht gespeichert: nach dem Neuladen ist alles aufgeklappt", async ({ page }) => {
    await listReturns(page, FOLDABLE);
    await page.goto("/teams");
    await toggle(page, "Verband", "einklappen").click();
    await expect(page.getByText("Bezirk Nord", { exact: true })).toHaveCount(0);

    await page.reload();

    await expect(page.getByText("Bezirk Nord", { exact: true })).toBeVisible();
    await expect(page.locator("button[aria-expanded=false]")).toHaveCount(0);
    expect(await page.evaluate(() => localStorage.length)).toBe(0);
  });

  test("aria-controls nennt die Unterliste, aria-level die Ebene", async ({ page }) => {
    await listReturns(page, chain(3));
    await page.goto("/teams");

    const first = toggle(page, "Ebene 0", "einklappen");
    const target = await first.getAttribute("aria-controls");
    expect(target).toBeTruthy();
    await expect(page.locator(`ul[id="${target}"]`)).toHaveCount(1);
    await expect(page.locator(`ul[id="${target}"] > li`)).toHaveCount(1);
    await expect(page.locator("main li")).toHaveCount(3);
    expect(await page.locator("main li").evaluateAll((items) => items.map((item) => item.getAttribute("aria-level")))).toEqual(["1", "2", "3"]);

    await first.click();
    await expect(page.locator(`ul[id="${target}"]`)).toHaveCount(0);
    await expect(toggle(page, "Ebene 0", "ausklappen")).not.toHaveAttribute("aria-controls");
  });

  test("Unter-Team anlegen klappt das Oberteam auf, andere eingeklappte Teams und der Zustand beim Umbenennen bleiben", async ({ page, request, baseURL }) => {
    const first = uniqueName();
    const second = `B${uniqueName(11)}`;
    const firstChild = `C${uniqueName(11)}`;
    const secondChild = `D${uniqueName(11)}`;
    const created = `E${uniqueName(11)}`;
    const renamed = `F${uniqueName(11)}`;
    const firstRoot = await createTeamViaApi(request, baseURL!, first);
    await createTeamViaApi(request, baseURL!, firstChild, firstRoot.id);
    const secondRoot = await createTeamViaApi(request, baseURL!, second);
    await createTeamViaApi(request, baseURL!, secondChild, secondRoot.id);
    await page.goto("/teams");
    await toggle(page, first, "einklappen").click();
    await toggle(page, second, "einklappen").click();
    await expect(page.getByText(firstChild, { exact: true })).toHaveCount(0);

    const dialog = await openCreateChild(page, first);
    await dialog.getByRole("textbox", { name: "Name" }).fill(created);
    await dialog.getByRole("button", { name: "Anlegen" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: `Unter-Team „${created}“ von „${first}“ angelegt.` })).toBeVisible();
    await expect(page.getByText(created, { exact: true })).toBeVisible();
    await expect(page.getByText(firstChild, { exact: true })).toBeVisible();
    await expect(toggle(page, first, "einklappen")).toHaveAttribute("aria-expanded", "true");
    await expect(page.getByRole("button", { name: `Unter-Team von ${first} anlegen` })).toBeFocused();
    await expect(page.getByText(secondChild, { exact: true })).toHaveCount(0);
    await expect(toggle(page, second, "ausklappen")).toHaveAttribute("aria-expanded", "false");

    const rename = await openRename(page, first);
    await rename.getByRole("textbox", { name: "Name" }).fill(renamed);
    await rename.getByRole("button", { name: "Speichern" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("button", { name: `Team ${renamed} umbenennen` })).toBeFocused();
    await expect(page.getByText(secondChild, { exact: true })).toHaveCount(0);
    await expect(toggle(page, second, "ausklappen")).toHaveAttribute("aria-expanded", "false");
    await expect(toggle(page, renamed, "einklappen")).toHaveAttribute("aria-expanded", "true");

    await page.reload();
    await expect(page.getByText(secondChild, { exact: true })).toBeVisible();
    await expect(page.getByText(created, { exact: true })).toBeVisible();
  });

  test("Unter-Team anlegen im eingeklappten Team: das Oberteam bleibt bedienbar und wird erst nach Erfolg aufgeklappt", async ({ page, request, baseURL }) => {
    const rootName = uniqueName();
    const childName = `B${uniqueName(11)}`;
    const newName = `C${uniqueName(11)}`;
    const root = await createTeamViaApi(request, baseURL!, rootName);
    await createTeamViaApi(request, baseURL!, childName, root.id);
    await page.goto("/teams");
    await toggle(page, rootName, "einklappen").click();

    const dialog = await openCreateChild(page, rootName);
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByText(childName, { exact: true })).toHaveCount(0);
    await expect(toggle(page, rootName, "ausklappen")).toHaveAttribute("aria-expanded", "false");

    const again = await openCreateChild(page, rootName);
    await again.getByRole("textbox", { name: "Name" }).fill(newName);
    await again.getByRole("button", { name: "Anlegen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByText(newName, { exact: true })).toBeVisible();
    await expect(page.getByText(childName, { exact: true })).toBeVisible();
  });

  test("Löschen im ein- und im aufgeklappten Baum: der Dialog zählt alle Unter-Teams, der Fokus geht an ein sichtbares Team", async ({ page, request, baseURL }) => {
    const names = [uniqueName(), `B${uniqueName(11)}`, `C${uniqueName(11)}`];
    const survivor = `D${uniqueName(11)}`;
    const root = await createTeamViaApi(request, baseURL!, names[0]!);
    const child = await createTeamViaApi(request, baseURL!, names[1]!, root.id);
    await createTeamViaApi(request, baseURL!, names[2]!, child.id);
    await createTeamViaApi(request, baseURL!, survivor);
    await page.goto("/teams");
    await toggle(page, names[0]!, "einklappen").click();

    const dialog = await openDelete(page, names[0]!);
    await expect(dialog.getByRole("button", { name: "Team und 2 Unter-Teams löschen" })).toBeEnabled();
    await dialog.getByRole("button", { name: "Abbrechen" }).click();
    await expect(page.getByRole("button", { name: `Team „${names[0]}“ löschen` })).toBeFocused();

    const confirm = await openDelete(page, names[0]!);
    await confirm.getByRole("button", { name: "Team und 2 Unter-Teams löschen" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
    for (const name of names) await expect(page.getByText(name, { exact: true })).toHaveCount(0);
    await expect(page.getByText(survivor, { exact: true })).toBeVisible();
    await expect(page.locator(":focus")).toHaveAttribute("data-delete-team", /.+/);
  });

  test("wird ein Oberteam eingeklappt, während der Dialog offen ist, geht der Fokus beim Schließen an seinen Knopf", async ({ page }) => {
    await listReturns(page, [entry(1, "Jugend"), entry(2, "Wölfe", 1), entry(3, "Küche", 2)]);
    await page.goto("/teams");
    await openRename(page, "Küche");

    // Ein Klick per Skript erreicht den Knopf hinter dem modalen Dialog.
    await page.evaluate(() => {
      document.querySelector<HTMLElement>(`[data-toggle-team="${"0190a1b2-0000-7000-8000-000000000001"}"]`)!.click();
    });
    await expect(page.getByText("Wölfe", { exact: true })).toHaveCount(0);
    await page.keyboard.press("Escape");

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(toggle(page, "Jugend", "ausklappen")).toBeFocused();
  });
});

type Guide = { id: string; x: number; top: number; bottom: number; shown: boolean; toggleCenter: number };
type Separator = { x: number; y: number };

// Pseudo-Elemente haben keine Koordinaten im DOM: Lage der Linie aus dem berechneten `left` und dem Rechteck ihrer Liste.
async function guideGeometry(page: Page): Promise<{ guides: Guide[]; separators: Separator[] }> {
  return page.evaluate(() => {
    const guides = [...document.querySelectorAll<HTMLElement>("ul.children")].map((list) => {
      const line = getComputedStyle(list, "::before");
      const box = list.getBoundingClientRect();
      const toggle = document.querySelector(`[aria-controls="${list.id}"]`)!.getBoundingClientRect();
      return {
        id: list.id,
        x: box.left + parseFloat(line.left),
        top: box.top,
        bottom: box.bottom,
        shown: line.display !== "none" && parseFloat(line.borderLeftWidth) === 1,
        toggleCenter: toggle.left + toggle.width / 2,
      };
    });
    const separators = [...document.querySelectorAll<HTMLElement>("main li > .row")]
      .map((row) => ({ row, line: getComputedStyle(row, "::before") }))
      .filter(({ line }) => line.display !== "none")
      .map(({ row, line }) => ({ x: row.getBoundingClientRect().left + parseFloat(line.left), y: row.getBoundingClientRect().top }));
    return { guides, separators };
  });
}

const GUIDE_VIEWPORTS = [
  { name: "Handy", width: 320, lines: 2 },
  { name: "Tablet", width: 768, lines: 6 },
  { name: "Desktop", width: 1280, lines: 6 },
];

test.describe("Team-Baum: Führungslinien", () => {
  for (const viewport of GUIDE_VIEWPORTS) {
    test(`${viewport.name} (${viewport.width} px): Linien mittig unter dem Knopf des Oberteams, höchstens ${viewport.lines}, keine Zeilentrenner kreuzen sie, kein horizontales Scrollen`, async ({ page }) => {
      await listReturns(page, [...chain(9), entry(1, "Zweig"), entry(2, "Ast", 1), entry(3, "Blatt", 2, false)]);
      await page.setViewportSize({ width: viewport.width, height: 900 });
      await page.goto("/teams");
      await expect(page.getByRole("button", { name: "Ebene 0 einklappen" })).toBeVisible();

      const { guides, separators } = await guideGeometry(page);
      const shown = guides.filter((guide) => guide.shown);
      expect(guides).toHaveLength(8 + 2);
      // Die Kette hat 8 Oberteams, der Zweig zwei; je Oberteam unterhalb der Grenze eine Linie.
      expect(shown).toHaveLength(viewport.lines + Math.min(2, viewport.lines));
      for (const guide of shown) expect(Math.abs(guide.x + 0.5 - guide.toggleCenter)).toBeLessThanOrEqual(1);
      for (const guide of shown) {
        for (const separator of separators) {
          // Der Trenner der Zeile unter der Liste liegt auf ihrer Unterkante und beginnt an der Ebene dieser Zeile, links der Linie.
          if (separator.y > guide.top && separator.y < guide.bottom) expect(separator.x).toBeGreaterThan(guide.x + 1);
        }
      }
      expect(separators.length).toBe(9 + 3 - 1);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
    });
  }

  test("eingeklappte Teams haben keine Linie mehr, die übrigen behalten ihre", async ({ page }) => {
    await listReturns(page, [entry(1, "Verband"), entry(2, "Bezirk", 1), entry(3, "Gemeinde", 2), entry(4, "Gemeinde Zwei", 2), entry(5, "Einzelteam")]);
    await page.goto("/teams");
    await expect(toggle(page, "Verband", "einklappen")).toBeVisible();
    expect((await guideGeometry(page)).guides.filter((guide) => guide.shown)).toHaveLength(2);

    await toggle(page, "Bezirk", "einklappen").click();
    const folded = (await guideGeometry(page)).guides;
    expect(folded.filter((guide) => guide.shown)).toHaveLength(1);
    expect(folded[0]!.id).toContain(entry(1, "").id);

    await toggle(page, "Verband", "einklappen").click();
    expect((await guideGeometry(page)).guides).toHaveLength(0);
  });

  test("die Linie läuft von der Zeile des Oberteams bis zum Ende seiner Unter-Teams", async ({ page }) => {
    await listReturns(page, [entry(1, "Verband"), entry(2, "Bezirk", 1), entry(3, "Gemeinde", 2), entry(4, "Einzelteam")]);
    await page.goto("/teams");
    await expect(toggle(page, "Verband", "einklappen")).toBeVisible();

    const { guides } = await guideGeometry(page);
    const rowBox = async (name: string) => (await page.getByText(name, { exact: true }).locator("xpath=ancestor::div[contains(@class,'row')][1]").boundingBox())!;
    const [verband, bezirk, gemeinde, einzelteam] = [await rowBox("Verband"), await rowBox("Bezirk"), await rowBox("Gemeinde"), await rowBox("Einzelteam")];
    const root = guides.find((guide) => guide.id.endsWith(entry(1, "").id))!;
    const inner = guides.find((guide) => guide.id.endsWith(entry(2, "").id))!;
    expect(root.top).toBeCloseTo(verband.y + verband.height, 0);
    expect(root.bottom).toBeCloseTo(gemeinde.y + gemeinde.height, 0);
    expect(inner.top).toBeCloseTo(bezirk.y + bezirk.height, 0);
    expect(inner.bottom).toBeCloseTo(gemeinde.y + gemeinde.height, 0);
    expect(einzelteam.y).toBeGreaterThanOrEqual(root.bottom - 1);
  });
});


// Task #336: Der Löschdialog nennt Unter-Teams und Termine (Wireframe S12), je Sprache mit Ein- und Mehrzahl.
type CountCase = { children: number; appointments: number; text: string; submit: string; rows: [string, string][] };

const COUNT_CASES: Record<"de" | "en", CountCase[]> = {
  de: [
    { children: 0, appointments: 0, text: "Das Team „Alpha“ hat keine Unter-Teams und wird gelöscht.", submit: "Team löschen", rows: [] },
    {
      children: 0,
      appointments: 1,
      text: "Das Team „Alpha“ hat keine Unter-Teams und wird mit seinem Termin gelöscht.",
      submit: "Team und 1 Termin löschen",
      rows: [["Termine", "1"]],
    },
    {
      children: 0,
      appointments: 5,
      text: "Das Team „Alpha“ hat keine Unter-Teams und wird mit seinen 5 Terminen gelöscht.",
      submit: "Team und 5 Termine löschen",
      rows: [["Termine", "5"]],
    },
    { children: 1, appointments: 0, text: "Das Team „Alpha“ und sein Unter-Team werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.", submit: "Team und 1 Unter-Team löschen", rows: [["Unter-Teams", "1"]] },
    {
      children: 1,
      appointments: 1,
      text: "Das Team „Alpha“, sein Unter-Team und 1 Termin werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.",
      submit: "Team, 1 Unter-Team und 1 Termin löschen",
      rows: [
        ["Unter-Teams", "1"],
        ["Termine", "1"],
      ],
    },
    {
      children: 3,
      appointments: 5,
      text: "Das Team „Alpha“, seine 3 Unter-Teams und 5 Termine werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.",
      submit: "Team, 3 Unter-Teams und 5 Termine löschen",
      rows: [
        ["Unter-Teams", "3"],
        ["Termine", "5"],
      ],
    },
  ],
  en: [
    { children: 0, appointments: 0, text: "The team “Alpha” has no sub-teams and will be deleted.", submit: "Delete team", rows: [] },
    {
      children: 0,
      appointments: 1,
      text: "The team “Alpha” has no sub-teams and will be deleted with its appointment.",
      submit: "Delete team and 1 appointment",
      rows: [["Appointments", "1"]],
    },
    {
      children: 0,
      appointments: 5,
      text: "The team “Alpha” has no sub-teams and will be deleted with its 5 appointments.",
      submit: "Delete team and 5 appointments",
      rows: [["Appointments", "5"]],
    },
    { children: 1, appointments: 0, text: "The team “Alpha” and its sub-team will be deleted. This also applies to sub-teams you are not a member of.", submit: "Delete team and 1 sub-team", rows: [["Sub-teams", "1"]] },
    {
      children: 1,
      appointments: 1,
      text: "The team “Alpha”, its sub-team and 1 appointment will be deleted. This also applies to sub-teams you are not a member of.",
      submit: "Delete team, 1 sub-team and 1 appointment",
      rows: [
        ["Sub-teams", "1"],
        ["Appointments", "1"],
      ],
    },
    {
      children: 3,
      appointments: 5,
      text: "The team “Alpha”, its 3 sub-teams and 5 appointments will be deleted. This also applies to sub-teams you are not a member of.",
      submit: "Delete team, 3 sub-teams and 5 appointments",
      rows: [
        ["Sub-teams", "3"],
        ["Appointments", "5"],
      ],
    },
  ],
};

for (const language of ["de", "en"] as const) {
  test.describe(`Team löschen mit Terminen (${language})`, () => {
    test.use({ locale: language === "de" ? "de-DE" : "en-GB" });
    const openAlpha = async (page: Page) => {
      const label = language === "de" ? "Team „Alpha“ löschen" : "Delete team “Alpha”";
      await page.getByRole("button", { name: label }).click();
      const dialog = page.getByRole("dialog", { name: language === "de" ? "Team „Alpha“ löschen?" : "Delete team “Alpha”?" });
      await expect(dialog).toBeVisible();
      return dialog;
    };

    for (const { children, appointments, text, submit, rows } of COUNT_CASES[language]) {
      test(`${children} Unter-Teams, ${appointments} Termine: Satz, Zeilen und Gefahr-Button`, async ({ page }) => {
        await fakeDeletion(page, [entry(1, "Alpha")], { subTeams: () => children, appointments: () => appointments });
        await page.goto("/teams");

        const dialog = await openAlpha(page);

        await expect(dialog.locator("p.text")).toHaveText(text);
        await expect(dialog.getByRole("term")).toHaveText(rows.map(([term]) => term));
        await expect(dialog.getByRole("definition")).toHaveText(rows.map(([, count]) => count));
        await expect(dialog.getByRole("button", { name: submit, exact: true })).toBeEnabled();
      });
    }

    test("Löschen schlägt fehl: Zahlen und Fehlermeldung bleiben im Dialog, Löschen lässt sich wiederholen", async ({ page }) => {
      await fakeDeletion(page, [entry(1, "Alpha")], { subTeams: () => 3, appointments: () => 5 });
      await page.unroute(DELETE);
      await page.route(DELETE, (route) => json(route, { code: "internal", params: {} }, 500));
      await page.goto("/teams");

      const dialog = await openAlpha(page);
      await dialog.getByRole("button", { name: COUNT_CASES[language][5]!.submit, exact: true }).click();

      await expect(dialog.getByRole("alert")).toHaveText(language === "de" ? "Das Team konnte nicht gelöscht werden. Bitte erneut versuchen." : "The team could not be deleted. Please try again.");
      await expect(dialog.getByRole("definition")).toHaveText(["3", "5"]);
      await expect(dialog.getByRole("button", { name: COUNT_CASES[language][5]!.submit, exact: true })).toBeEnabled();
    });
  });
}

test.describe("Team löschen: Anordnung der Aktionen", () => {
  const button = (page: Page, name: string | RegExp) => page.getByRole("dialog").getByRole("button", { name, exact: typeof name === "string" });

  for (const width of [768, 1280]) {
    test(`${width} px: mit Unter-Teams und Terminen stehen die Aktionen untereinander, Hauptaktion oben`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await fakeDeletion(page, [entry(1, "Alpha")], { subTeams: () => 3, appointments: () => 5 });
      await page.goto("/teams");
      await openDelete(page, "Alpha");

      // Der Dialog blendet beim Öffnen ein; erst danach sind die Maße stabil.
      await expect
        .poll(async () => {
          const primary = (await button(page, "Team, 3 Unter-Teams und 5 Termine löschen").boundingBox())!;
          const cancel = (await button(page, "Abbrechen").boundingBox())!;
          return [Math.abs(primary.x - cancel.x) < 1, Math.abs(primary.width - cancel.width) < 1, primary.y + primary.height <= cancel.y];
        })
        .toEqual([true, true, true]);
    });

    test(`${width} px: mit Terminen allein stehen die Aktionen nebeneinander`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await fakeDeletion(page, [entry(1, "Alpha")], { appointments: () => 5 });
      await page.goto("/teams");
      await openDelete(page, "Alpha");

      const primary = (await button(page, "Team und 5 Termine löschen").boundingBox())!;
      const cancel = (await button(page, "Abbrechen").boundingBox())!;
      expect(Math.abs(primary.y - cancel.y)).toBeLessThan(2);
      expect(cancel.x + cancel.width).toBeLessThan(primary.x);
    });
  }

  test("Tastaturreihenfolge folgt der Anordnung: gestapelt zuerst die Hauptaktion", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await fakeDeletion(page, [entry(1, "Alpha")], { subTeams: () => 3, appointments: () => 5 });
    await page.goto("/teams");
    await openDelete(page, "Alpha");
    // Erst wenn die Zählung da ist, hat die Anordnung ihre endgültige Form und der Fokus ist zurück auf „Abbrechen“; vorher ist die Hauptaktion gesperrt.
    await expect(button(page, "Team, 3 Unter-Teams und 5 Termine löschen")).toBeEnabled();
    await expect(button(page, "Abbrechen")).toBeFocused();

    await page.keyboard.press("Shift+Tab");
    await expect(button(page, "Team, 3 Unter-Teams und 5 Termine löschen")).toBeFocused();
  });
});

import { expect, test, type Page, type Route } from "@playwright/test";

const LIST = "**/api/v1/operations/team.list";
const technik = { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik" };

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
    await listReturns(page, [technik, { id: "0190a1b2-0000-7000-8000-000000000043", name: "Jugendkreis" }]);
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

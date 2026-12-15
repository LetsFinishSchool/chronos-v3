import { expect, test } from "@playwright/test";
import { expectNoA11yViolations } from "../support/axe";
import { mockSession, TEXTS } from "../support/auth";

const SESSION_PAGE = "/session.html";
const RETURN_TO = "/auth/login?return_to=%2Fsession.html";

async function operationsAnswer401(page: import("@playwright/test").Page) {
  const calls: string[] = [];
  await page.route("**/api/v1/operations/**", async (route) => {
    calls.push(new URL(route.request().url()).pathname);
    await route.fulfill({ status: 401, json: { code: "unauthenticated", params: {}, correlation_id: "test" } });
  });
  return calls;
}

for (const locale of ["de-DE", "en-GB"] as const) {
  test.describe(`Weiterleitung bei fehlender Sitzung, ${locale}`, () => {
    test.use({ locale });
    const text = TEXTS[locale];

    test("401 bei einem Operationsaufruf löst genau eine Weiterleitung auf /auth/login?return_to=… aus", async ({ page }) => {
      await mockSession(page, { authenticated: false });
      const calls = await operationsAnswer401(page);
      const logins: string[] = [];
      await page.route(/\/auth\/login/, async (route) => {
        const url = new URL(route.request().url());
        logins.push(url.pathname + url.search);
        await route.fulfill({ status: 204 });
      });

      await page.goto(SESSION_PAGE, { waitUntil: "commit" });

      await expect(page.getByRole("status").filter({ hasText: text.redirecting })).toBeVisible();
      await expect.poll(() => logins).toEqual([RETURN_TO]);
      // Weitere Aufrufe oder 401 dürfen keine zweite Weiterleitung auslösen.
      await page.waitForTimeout(300);
      expect(logins).toEqual([RETURN_TO]);
      expect(calls).toHaveLength(1);
    });

    test("bei erneutem 401 nach der Rückkehr erscheint „Sitzung beendet“ statt einer Schleife", async ({ page }) => {
      await mockSession(page, { authenticated: false });
      const calls = await operationsAnswer401(page);
      const logins: string[] = [];
      // Die Anmeldung „gelingt“ und führt zurück, die Sitzung bleibt aber ungültig.
      await page.route(/\/auth\/login/, async (route) => {
        logins.push(new URL(route.request().url()).search);
        await route.fulfill({ status: 303, headers: { location: SESSION_PAGE } });
      });

      await page.goto(SESSION_PAGE);

      await expect(page.getByRole("status").filter({ hasText: text.signedOut })).toBeVisible();
      await expect(page.getByRole("link", { name: text.relogin })).toHaveAttribute("href", RETURN_TO);
      await page.waitForTimeout(300);
      expect(logins).toHaveLength(1);
      expect(calls).toHaveLength(2);
      await expectNoA11yViolations(page);
    });

    test("ohne 401 bleibt die Seite stehen", async ({ page }) => {
      await mockSession(page, { authenticated: true });
      await page.route("**/api/v1/operations/**", (route) => route.fulfill({ json: { teams: [] } }));
      await page.route(/\/auth\/login/, (route) => route.abort());

      await page.goto(SESSION_PAGE);

      await expect(page.getByText("Ergebnis: ok")).toBeVisible();
      await expect(page.getByRole("button", { name: text.account })).toBeVisible();
    });
  });
}

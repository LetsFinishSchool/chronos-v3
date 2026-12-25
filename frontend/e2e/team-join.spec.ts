import { expect, test, type Page } from "@playwright/test";
import { mockSession, stayOnPageAtLogin } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { revokeInviteLinkViaApi, teamGuestLink } from "./support/guest";
import { FakeProfile } from "./support/profile";

const REDEEM = "**/api/v1/operations/team_link.redeem";
const VIEWPORTS = [320, 768, 1280];

async function signIn(page: Page) {
  await mockSession(page, { authenticated: true });
  await new FakeProfile({ display_name: "Anna Albrecht", language: null }).install(page);
}

async function storageDump(page: Page) {
  return page.evaluate(() => ({
    href: location.href,
    local: JSON.stringify({ ...localStorage }),
    session: JSON.stringify({ ...sessionStorage }),
    cookie: document.cookie,
  }));
}

test.describe("Beitritt mit Konto", () => {
  test("angemeldet: eine Interaktion bis zum Beitritt, danach Meldung und Weiterleitung zur Team-Seite", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    await page.route(REDEEM, (route) => route.fulfill({ json: { team_id: "00000000-0000-4000-8000-000000000001", joined: true } }));
    await page.route("**/teams/00000000-0000-4000-8000-000000000001", (route) => route.fulfill({ contentType: "text/html", body: "<title>Team</title><h1>Team-Seite</h1>" }));

    await page.goto(link.url);
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await expect(page.getByText("Angemeldet als Anna Albrecht")).toBeVisible();
    await expect(page.getByRole("button", { name: "Mit Konto beitreten" })).toHaveCount(0);

    await page.getByRole("button", { name: "Beitreten" }).click();
    await expect(page.getByRole("status").filter({ hasText: `Du bist jetzt Mitglied von ${name}.` })).toBeVisible();
    await expect(page.getByRole("link", { name: "Zum Team" })).toHaveAttribute("href", "/teams/00000000-0000-4000-8000-000000000001");
    await page.waitForURL("**/teams/00000000-0000-4000-8000-000000000001");

    const dump = await storageDump(page);
    expect(dump).toMatchObject({ local: "{}", session: "{}", cookie: "" });
    expect(JSON.stringify(dump)).not.toContain(link.token);
  });

  test("bereits Mitglied: keine Änderung, Hinweis und „Zum Team“ ohne Weiterleitung", async ({ page, request, baseURL }) => {
    const { name, teamId, link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    await page.goto(link.url);
    await page.getByRole("button", { name: "Beitreten" }).click();

    await expect(page.getByText(`Du bist schon Mitglied von ${name}.`)).toBeVisible();
    const toTeam = page.getByRole("link", { name: "Zum Team" });
    await expect(toTeam).toHaveAttribute("href", `/teams/${teamId}`);
    await page.waitForTimeout(2000);
    expect(new URL(page.url()).pathname).toMatch(/^\/beitreten\/?$/);
  });

  test("Unter-Team: nur der Gast-Weg, die Prüfung zeigt es schon vor dem Beitritt", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!, true);
    await signIn(page);
    const redeems: string[] = [];
    page.on("request", (req) => req.url().includes("team_link.redeem") && redeems.push(req.url()));
    await page.goto(link.url);

    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await expect(page.getByText("Mit einem Konto kannst du über diesen Link nicht beitreten.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Beitreten", exact: true })).toHaveCount(0);
    await page.getByRole("button", { name: "Als Gast fortfahren" }).click();
    await page.getByLabel("Dein Name").fill("Anna Berg");
    await page.getByRole("button", { name: "Weiter" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    expect(redeems).toEqual([]);
  });

  test("Server lehnt trotzdem ab (guests_only): dieselbe Seite wie beim Unter-Team", async ({ page, request, baseURL }) => {
    const { link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    await page.route(REDEEM, (route) => route.fulfill({ status: 422, json: { code: "validation_error", params: { field: "token", reason: "guests_only" }, correlation_id: "c1" } }));
    await page.goto(link.url);
    await page.getByRole("button", { name: "Beitreten" }).click();
    await expect(page.getByText("Mit einem Konto kannst du über diesen Link nicht beitreten.")).toBeVisible();
    await page.getByRole("button", { name: "Als Gast fortfahren" }).click();
    await expect(page.getByLabel("Dein Name")).toBeVisible();
  });

  test("ungültiger Link: einheitliche Seite, angemeldet wie abgemeldet", async ({ page }) => {
    for (const authenticated of [true, false]) {
      await mockSession(page, { authenticated });
      await new FakeProfile().install(page);
      await page.goto("/beitreten#unbekannt-0123456789");
      await expect(page.getByRole("heading", { level: 1, name: "Dieser Link funktioniert nicht" })).toBeVisible();
      await expect(page.getByRole("button")).toHaveCount(0);
    }
  });

  test("Link wird während des Beitritts widerrufen: einheitliche Seite", async ({ page, request, baseURL }) => {
    const { link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    await page.goto(link.url);
    await expect(page.getByRole("button", { name: "Beitreten" })).toBeVisible();
    await revokeInviteLinkViaApi(request, baseURL!, link.id);
    await page.getByRole("button", { name: "Beitreten" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Dieser Link funktioniert nicht" })).toBeVisible();
  });

  test("Netzfehler beim Beitritt: Meldung, zweiter Versuch gelingt; Doppelklick tritt nur einmal bei", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    let calls = 0;
    await page.route(REDEEM, async (route) => {
      calls += 1;
      if (calls === 1) return route.fulfill({ status: 500, json: { code: "internal", params: {}, correlation_id: "c1" } });
      await new Promise((resolve) => setTimeout(resolve, 300));
      return route.continue();
    });
    await page.goto(link.url);
    await page.getByRole("button", { name: "Beitreten" }).click();
    await expect(page.getByRole("alert").filter({ hasText: "Das hat nicht geklappt." })).toBeVisible();

    await page.getByRole("button", { name: "Beitreten" }).dblclick();
    await expect(page.getByText(`Du bist schon Mitglied von ${name}.`)).toBeVisible();
    expect(calls).toBe(2);
  });
});

test.describe("Anmelde-Umweg", () => {
  test("das Token geht über die Anmeldung in der Browsersitzung und liegt danach nirgends mehr", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!);
    const state = { authenticated: false };
    await mockSession(page, state);
    await new FakeProfile({ display_name: "Anna Albrecht", language: null }).install(page);
    const logins = await stayOnPageAtLogin(page);

    await page.goto(link.url);
    expect(page.url()).not.toContain("#");
    await page.getByRole("button", { name: "Mit Konto beitreten" }).click();
    await expect(page.getByRole("button", { name: "Mit Konto beitreten" })).toBeDisabled();
    await expect(page.getByRole("button", { name: "Als Gast fortfahren" })).toBeDisabled();
    await expect.poll(() => logins).toEqual(["/auth/login?return_to=%2Fbeitreten"]);
    const duringLogin = await storageDump(page);
    expect(duringLogin.local).toBe("{}");
    expect(duringLogin.cookie).toBe("");
    expect(duringLogin.session).toContain(link.token);

    // Rückkehr von der Anmeldung: die Adresse hat kein Fragment mehr.
    state.authenticated = true;
    await page.goto("/beitreten");
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await expect(page.getByText("Angemeldet als Anna Albrecht")).toBeVisible();
    expect(await storageDump(page)).toMatchObject({ local: "{}", session: "{}", cookie: "" });

    await page.getByRole("button", { name: "Beitreten" }).click();
    await expect(page.getByText(`Du bist schon Mitglied von ${name}.`)).toBeVisible();
    const after = await storageDump(page);
    expect(after).toMatchObject({ local: "{}", session: "{}", cookie: "" });
    expect(JSON.stringify(after)).not.toContain(link.token);
  });

  test("Abbruch der Anmeldung: nach der Rückkehr ohne Anmeldung gibt es wieder die Wahl, der Speicher ist leer", async ({ page, request, baseURL }) => {
    const { link } = await teamGuestLink(request, baseURL!);
    await mockSession(page, { authenticated: false });
    await stayOnPageAtLogin(page);
    await page.goto(link.url);
    await page.getByRole("button", { name: "Mit Konto beitreten" }).click();
    await page.goto("/beitreten");
    await expect(page.getByRole("button", { name: "Mit Konto beitreten" })).toBeVisible();
    expect((await storageDump(page)).session).toBe("{}");
  });

  test("ein Token im Speicher ohne Rückkehr wird beim nächsten Öffnen der Seite verworfen", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/beitreten#x");
    await page.evaluate(() => sessionStorage.setItem("chronos.join-token", JSON.stringify({ token: "alt", at: Date.now() - 16 * 60 * 1000 })));
    await page.goto("/beitreten");
    await expect(page.getByRole("heading", { level: 1, name: "Dieser Link funktioniert nicht" })).toBeVisible();
    expect((await storageDump(page)).session).toBe("{}");
  });
});

test.describe("Barrierefreiheit", () => {
  for (const locale of ["de-DE", "en-GB"] as const) {
    for (const width of VIEWPORTS) {
      test(`axe, kein horizontales Scrollen und Fokus: ${locale}, ${width} px`, async ({ browser, request, baseURL }) => {
        const context = await browser.newContext({ locale, baseURL, viewport: { width, height: 800 } });
        const page = await context.newPage();
        const scrolls = () => page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
        const root = await teamGuestLink(request, baseURL!);
        const sub = await teamGuestLink(request, baseURL!, true);

        // Besucher: Wahl mit beiden Wegen.
        await page.goto(root.link.url);
        await expect(page.getByRole("heading", { level: 1, name: root.name })).toBeVisible();
        await expectNoA11yViolations(page);
        expect(await scrolls()).toBe(false);

        // Angemeldet: Beitreten, danach „schon Mitglied“.
        await signIn(page);
        await page.goto(root.link.url);
        const join = page.getByRole("button", { name: locale === "de-DE" ? "Beitreten" : "Join", exact: true });
        await expect(join).toBeVisible();
        await expectNoA11yViolations(page);
        expect(await scrolls()).toBe(false);
        await join.click();
        await expect(page.getByRole("link", { name: locale === "de-DE" ? "Zum Team" : "Go to the team" })).toBeVisible();
        await expectNoA11yViolations(page);
        expect(await scrolls()).toBe(false);

        // Unter-Team: Warnung mit Gast-Weg.
        await page.goto(sub.link.url);
        await expect(page.getByRole("heading", { level: 1, name: sub.name })).toBeVisible();
        await expectNoA11yViolations(page);
        expect(await scrolls()).toBe(false);
        await context.close();
      });
    }
  }

  test("Tastatur: Beitreten mit Enter, der Fokus landet auf der Überschrift", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!);
    await signIn(page);
    await page.goto(link.url);
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Beitreten" })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1, name })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Zum Team" })).toBeFocused();
  });

  test("Tastatur: Wahl der Wege in sinnvoller Reihenfolge, „Mit Konto“ zuerst", async ({ page, request, baseURL }) => {
    const { link } = await teamGuestLink(request, baseURL!);
    await mockSession(page, { authenticated: false });
    await page.goto(link.url);
    await expect(page.getByRole("button", { name: "Mit Konto beitreten" })).toBeVisible();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Mit Konto beitreten" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Als Gast fortfahren" })).toBeFocused();
  });
});

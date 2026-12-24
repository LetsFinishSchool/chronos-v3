import { expect, test, type BrowserContext, type Page } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";
import { appointmentGuestLink, createInviteLinkViaApi, revokeInviteLinkViaApi, teamGuestLink } from "./support/guest";

const GUEST_COOKIE = "__Host-chronos_guest";

// Alles, was die Person bis zur fertigen Seite tut (ADR-007: höchstens drei Interaktionen): Link öffnen, Namen eingeben, „Weiter“ wählen.
const INTERACTIONS_TO_READY = ["Link öffnen", "Namen eingeben", "„Weiter“ wählen"] as const;

async function enterName(page: Page, name: string) {
  await page.getByLabel("Dein Name").fill(name);
  await page.getByRole("button", { name: "Weiter" }).click();
}

async function expectInvalidLinkPage(page: Page) {
  await expect(page.getByRole("heading", { level: 1, name: "Dieser Link funktioniert nicht" })).toBeVisible();
  await expect(page.getByText("Er ist abgelaufen, wurde zurückgezogen oder stimmt nicht.")).toBeVisible();
}

test.describe("Namensschritt", () => {
  test("Termin-Link: Name eingeben, bereit in drei Interaktionen, Cookie und Rückkehr-Link", async ({ page, request, baseURL, context }) => {
    const { title, link } = await appointmentGuestLink(request, baseURL!);
    const externalRequests: string[] = [];
    page.on("request", (req) => {
      if (!req.url().startsWith(baseURL!) && !req.url().startsWith("data:")) externalRequests.push(req.url());
    });

    let interactions = 0;
    await page.goto(link.url);
    interactions += 1;
    await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
    await expect(page.getByText("Du bist eingeladen")).toBeVisible();
    await expect(page.getByText("Alle, die diesen Termin sehen, können deinen Namen lesen.")).toBeVisible();
    expect(await context.cookies()).toEqual([]);

    await page.getByLabel("Dein Name").fill("Anna Berg");
    interactions += 1;
    await page.getByRole("button", { name: "Weiter" }).click();
    interactions += 1;

    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    expect(interactions).toBe(INTERACTIONS_TO_READY.length);
    const cookie = (await context.cookies()).find((c) => c.name === GUEST_COOKIE);
    expect(cookie).toMatchObject({ httpOnly: true, secure: true, sameSite: "Lax", path: "/" });

    const returnUrl = await page.getByLabel("Dein persönlicher Link").inputValue();
    expect(returnUrl).toMatch(new RegExp(`^${baseURL}/gast/zurueck#\\S+$`));
    expect(returnUrl).not.toContain(link.token);
    expect(externalRequests).toEqual([]);
  });

  test("Pflichtfeld: ohne Namen kommt eine Meldung am Feld, der Server wird nicht gefragt", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    const posts: string[] = [];
    page.on("request", (req) => req.method() === "POST" && posts.push(req.url()));
    await page.goto(link.url);
    await page.getByRole("button", { name: "Weiter" }).click();

    const field = page.getByLabel("Dein Name");
    await expect(page.getByText("Bitte gib deinen Namen an.")).toBeVisible();
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toHaveAccessibleDescription(/Bitte gib deinen Namen an/);
    expect(posts.filter((url) => url.includes("/guest/session"))).toHaveLength(1);

    await field.fill("x".repeat(65));
    await page.getByRole("button", { name: "Weiter" }).click();
    await expect(page.getByText("Der Name darf höchstens 64 Zeichen lang sein.")).toBeVisible();

    await field.fill("Anna");
    await expect(page.getByText("Der Name darf höchstens 64 Zeichen lang sein.")).toBeHidden();
  });

  test("Speichern fehlgeschlagen: Meldung, Name bleibt, zweiter Versuch gelingt", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    let fail = true;
    await page.route("**/guest/session", async (route) => {
      const body = route.request().postDataJSON() as { name?: string };
      if (fail && body.name !== undefined) await route.fulfill({ status: 500, json: { code: "internal", params: {}, correlation_id: "c1" } });
      else await route.continue();
    });
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("alert").filter({ hasText: "Das hat nicht geklappt. Bitte versuche es noch einmal." })).toBeVisible();
    await expect(page.getByLabel("Dein Name")).toHaveValue("Anna Berg");

    fail = false;
    await page.getByRole("button", { name: "Weiter" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
  });

  test("Tastatur: Namen tippen, mit Enter absenden, Fokus landet auf der Überschrift", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    await page.keyboard.press("Tab");
    await expect(page.getByLabel("Dein Name")).toBeFocused();
    await page.keyboard.type("Anna Berg");
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Weiter" })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByLabel("Dein persönlicher Link")).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: "Link kopieren" })).toBeFocused();
  });

  test("Englisch nach Browsersprache, Rückfall Deutsch für andere Sprachen", async ({ browser, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    for (const [locale, heading] of [["en-GB", "You are invited"], ["fr-FR", "Du bist eingeladen"]] as const) {
      const context = await browser.newContext({ locale, baseURL });
      const page = await context.newPage();
      await page.goto(link.url);
      await expect(page.getByText(heading)).toBeVisible();
      await expect(page.locator("html")).toHaveAttribute("lang", locale === "en-GB" ? "en" : "de");
      await context.close();
    }
  });
});

test.describe("Token im Fragment", () => {
  test("verschwindet nach dem Lesen aus der Adresszeile und liegt in keinem Speicher des Browsers", async ({ page, request, baseURL, context }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    await expect(page.getByLabel("Dein Name")).toBeVisible();
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();

    expect(page.url()).not.toContain("#");
    expect(page.url()).not.toContain(link.token);
    const dump = await page.evaluate(async () => ({
      href: location.href,
      hash: location.hash,
      historyLength: history.length,
      local: JSON.stringify({ ...localStorage }),
      session: JSON.stringify({ ...sessionStorage }),
      cookie: document.cookie,
      databases: ((await indexedDB.databases?.()) ?? []).map((db) => db.name),
      caches: await caches.keys(),
    }));
    expect(dump).toMatchObject({ hash: "", local: "{}", session: "{}", cookie: "", databases: [], caches: [] });
    const returnUrl = await page.getByLabel("Dein persönlicher Link").inputValue();
    const returnToken = returnUrl.split("#")[1]!;
    for (const secret of [link.token, returnToken]) {
      expect(JSON.stringify(dump)).not.toContain(secret);
      for (const cookie of await context.cookies()) expect(cookie.value).not.toContain(secret);
    }
  });

  test("auch die Adresse bei einem Fehler ist danach ohne Fragment", async ({ page }) => {
    await page.goto("/gast#unbekannt");
    await expectInvalidLinkPage(page);
    expect(page.url()).not.toContain("#");
  });
});

test.describe("Fehlerseite", () => {
  test("zeigt für unbekannt, widerrufen und fehlenden Token dieselbe Seite", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await revokeInviteLinkViaApi(request, baseURL!, link.id);

    const texts: string[] = [];
    for (const url of [link.url, "/gast#unbekannt-0123456789", "/gast", "/gast#", "/beitreten#unbekannt", "/gast/zurueck#unbekannt"]) {
      await page.goto(url);
      await expectInvalidLinkPage(page);
      texts.push((await page.locator("main").innerText()).trim());
    }
    expect(new Set(texts).size).toBe(1);
  });

  test("Link beim Speichern widerrufen: dieselbe Seite", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    await expect(page.getByLabel("Dein Name")).toBeVisible();
    await revokeInviteLinkViaApi(request, baseURL!, link.id);
    await enterName(page, "Anna Berg");
    await expectInvalidLinkPage(page);
  });

  test("Server nicht erreichbar: Meldung und „Erneut versuchen“ lädt den Link noch einmal", async ({ page, request, baseURL }) => {
    const { title, link } = await appointmentGuestLink(request, baseURL!);
    let down = true;
    await page.route("**/guest/session", async (route) => (down ? route.abort("failed") : route.continue()));
    await page.goto(link.url);
    await expect(page.getByRole("alert").filter({ hasText: "Das hat nicht geklappt." })).toBeVisible();
    down = false;
    await page.getByRole("button", { name: "Erneut versuchen" }).click();
    await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
  });
});

test.describe("Rückkehr-Link", () => {
  async function guestWithReturnLink(page: Page, link: { url: string }) {
    await page.goto(link.url);
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    return page.getByLabel("Dein persönlicher Link").inputValue();
  }

  async function freshVisitor(browser: import("@playwright/test").Browser, baseURL: string): Promise<{ context: BrowserContext; page: Page }> {
    const context = await browser.newContext({ baseURL, locale: "de-DE" });
    return { context, page: await context.newPage() };
  }

  test("kopieren: der Knopf meldet „Kopiert“", async ({ browser, request, baseURL }) => {
    const context = await browser.newContext({ baseURL, permissions: ["clipboard-read", "clipboard-write"] });
    const page = await context.newPage();
    const { link } = await appointmentGuestLink(request, baseURL!);
    const returnUrl = await guestWithReturnLink(page, link);
    await page.getByRole("button", { name: "Link kopieren" }).click();
    await expect(page.getByRole("button", { name: "Kopiert" })).toBeVisible();
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(returnUrl);
    await context.close();
  });

  test("kopieren scheitert: Hinweis, den Link von Hand zu kopieren", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.addInitScript(() => {
      Object.defineProperty(navigator, "clipboard", { value: { writeText: () => Promise.reject(new Error("verweigert")) } });
    });
    await guestWithReturnLink(page, link);
    await page.getByRole("button", { name: "Link kopieren" }).click();
    await expect(page.getByText("Kopieren hat nicht geklappt. Markiere den Link und kopiere ihn von Hand.")).toBeVisible();
  });

  test("ein neuer Browser kommt mit dem Rückkehr-Link zurück, der Link bleibt danach nicht sichtbar", async ({ page, browser, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    const returnUrl = await guestWithReturnLink(page, link);

    const visitor = await freshVisitor(browser, baseURL!);
    expect(await visitor.context.cookies()).toEqual([]);
    await visitor.page.goto(returnUrl.replace(baseURL!, ""));
    await expect(visitor.page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    expect(visitor.page.url()).not.toContain("#");
    expect((await visitor.context.cookies()).some((c) => c.name === GUEST_COOKIE)).toBe(true);
    await expect(visitor.page.getByLabel("Dein persönlicher Link")).toHaveCount(0);
    await expect(visitor.page.getByText("Aus Sicherheitsgründen zeigen wir den Link nur einmal.")).toBeVisible();

    // Der Rückkehr-Token bleibt gültig, bis ein neuer erzeugt wird (er ist kein Cookie-Ersatz, sondern die Wiederkehr).
    const again = await freshVisitor(browser, baseURL!);
    await again.page.goto(returnUrl.replace(baseURL!, ""));
    await expect(again.page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    await visitor.context.close();
    await again.context.close();
  });

  test("„Neuen Link erzeugen“ zeigt den neuen Link und macht den alten ungültig", async ({ page, browser, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    const oldUrl = await guestWithReturnLink(page, link);

    const visitor = await freshVisitor(browser, baseURL!);
    await visitor.page.goto(oldUrl.replace(baseURL!, ""));
    await visitor.page.getByRole("button", { name: "Neuen Link erzeugen" }).click();
    const newUrl = await visitor.page.getByLabel("Dein persönlicher Link").inputValue();
    expect(newUrl).not.toBe(oldUrl);
    expect(newUrl).toContain("/gast/zurueck#");

    const stale = await freshVisitor(browser, baseURL!);
    await stale.page.goto(oldUrl.replace(baseURL!, ""));
    await expectInvalidLinkPage(stale.page);
    const current = await freshVisitor(browser, baseURL!);
    await current.page.goto(newUrl.replace(baseURL!, ""));
    await expect(current.page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    for (const { context } of [visitor, stale, current]) await context.close();
  });

  test("„Neuen Link erzeugen“ scheitert: Hinweis, alter Link gilt weiter", async ({ page, browser, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    const oldUrl = await guestWithReturnLink(page, link);
    const visitor = await freshVisitor(browser, baseURL!);
    await visitor.page.goto(oldUrl.replace(baseURL!, ""));
    await visitor.page.route("**/guest/return-link", (route) => route.abort("failed"));
    await visitor.page.getByRole("button", { name: "Neuen Link erzeugen" }).click();
    await expect(visitor.page.getByText("Der neue Link konnte nicht erzeugt werden. Der alte gilt weiter.")).toBeVisible();
    await visitor.context.close();
  });
});

test.describe("Beitrittsseite /beitreten", () => {
  test("Wurzel-Team: erst die Wahl, nur „Als Gast fortfahren“, dann Name mit „Zurück“", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!);
    await page.goto(link.url);
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await expect(page.getByText("Du wurdest zu diesem Team eingeladen. Wie möchtest du beitreten?")).toBeVisible();
    await expect(page.getByRole("button", { name: /Konto/ })).toHaveCount(0);
    await page.getByRole("button", { name: "Als Gast fortfahren" }).click();
    await expect(page.getByLabel("Dein Name")).toBeVisible();
    await expect(page.getByText(`Alle im Team ${name} können deinen Namen lesen.`)).toBeVisible();

    await page.getByRole("button", { name: "Zurück" }).click();
    await expect(page.getByRole("button", { name: "Als Gast fortfahren" })).toBeVisible();
    await page.getByRole("button", { name: "Als Gast fortfahren" }).click();
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
  });

  test("Unter-Team: gleich der Name, mit Hinweis „nur für Gäste“", async ({ page, request, baseURL }) => {
    const { name, link } = await teamGuestLink(request, baseURL!, true);
    await page.goto(link.url);
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
    await expect(page.getByText("Dieser Link ist nur für Gäste.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Zurück" })).toHaveCount(0);
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
  });

  test("ein Termin-Link auf /beitreten läuft wie auf /gast", async ({ page, request, baseURL }) => {
    const { title, link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(`/beitreten#${link.token}`);
    await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
  });

  test("zweites Öffnen mit gültigem Cookie führt gleich zu „bereit“", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    await page.goto(link.url);
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    await expect(page.getByLabel("Dein persönlicher Link")).toHaveCount(0);
  });

  test("zwei Team-Links sind getrennt: der Name des einen gilt nicht für den anderen", async ({ page, request, baseURL }) => {
    const { link } = await teamGuestLink(request, baseURL!);
    const other = await createInviteLinkViaApi(request, baseURL!, { team_id: (await (await request.post("/api/v1/operations/team.create", { data: { name: `Z${Date.now().toString(36)}` }, headers: { origin: new URL(baseURL!).origin } })).json()).id });
    await page.goto(link.url);
    await page.getByRole("button", { name: "Als Gast fortfahren" }).click();
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 1, name: "Du bist dabei" })).toBeVisible();
    await page.goto(other.url);
    await expect(page.getByRole("button", { name: "Als Gast fortfahren" })).toBeVisible();
  });
});

for (const locale of ["de-DE", "en-US"] as const) {
  for (const width of [320, 768, 1280]) {
    test.describe(`axe ${locale} ${width} px`, () => {
      test.use({ locale, viewport: { width, height: 900 } });

      test("Namensschritt, Fehler, Fehlerseite und Bereit-Seite ohne Verstöße", async ({ page, request, baseURL }) => {
        const { link } = await appointmentGuestLink(request, baseURL!);
        const send = locale === "de-DE" ? "Weiter" : "Continue";
        await page.goto(link.url);
        await expect(page.getByRole("button", { name: send })).toBeVisible();
        await expectNoA11yViolations(page);

        await page.getByRole("button", { name: send }).click();
        await expect(page.locator("#guest-name-error")).toBeVisible();
        await expectNoA11yViolations(page);

        await page.getByRole("textbox").fill("Anna Berg");
        await page.getByRole("button", { name: send }).click();
        await expect(page.getByRole("heading", { level: 2 })).toBeVisible();
        await expectNoA11yViolations(page);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);

        await page.goto("/gast#unbekannt");
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await expectNoA11yViolations(page);
      });

      test("Wahl und Team-Namensschritt ohne Verstöße", async ({ page, request, baseURL }) => {
        const { link } = await teamGuestLink(request, baseURL!);
        await page.goto(link.url);
        await expect(page.getByRole("button")).toBeVisible();
        await expectNoA11yViolations(page);
        await page.getByRole("button").click();
        await expect(page.getByRole("textbox")).toBeVisible();
        await expectNoA11yViolations(page);
      });
    });
  }
}

test.describe("Dunkelmodus", () => {
  test.use({ colorScheme: "dark" });

  test("Namensschritt und Bereit-Seite ohne Verstöße", async ({ page, request, baseURL }) => {
    const { link } = await appointmentGuestLink(request, baseURL!);
    await page.goto(link.url);
    await expect(page.getByLabel("Dein Name")).toBeVisible();
    await expectNoA11yViolations(page);
    await enterName(page, "Anna Berg");
    await expect(page.getByRole("heading", { level: 2 })).toBeVisible();
    await expectNoA11yViolations(page);
  });
});

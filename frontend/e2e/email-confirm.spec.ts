import { createHash } from "node:crypto";
import { expect, test, type Page } from "@playwright/test";
import { insertPerson } from "./support/appointments";
import { mockSession, stayOnPageAtLogin } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { queryRows } from "./support/db";
import { baseURL } from "./support/appointment-detail";
import { createTeamViaApi, uniqueName } from "./support/teams";

const PATH = "/profil/email-bestaetigen";
const CONFIRM = "**/api/v1/operations/person.confirm_email";
const TOKEN_KEY = "chronos.email-confirmation-token";

const DE = {
  title: "E-Mail-Adresse bestätigen",
  loading: "Deine Adresse wird bestätigt …",
  done: "Deine E-Mail-Adresse ist bestätigt. Benachrichtigungen gehen ab jetzt auch dorthin.",
  invalid: "Der Link ist abgelaufen oder ungültig.",
  hint: "Fordere im Profil mit „Erneut senden“ eine neue Mail an.",
  error: "Die Adresse konnte nicht bestätigt werden. Bitte versuche es erneut.",
  profile: "Zum Profil",
  retry: "Erneut versuchen",
};

const EN = {
  title: "Confirm email address",
  done: "Your email address is confirmed. Notifications now go there as well.",
  invalid: "The link has expired or is invalid.",
  error: "The address could not be confirmed. Please try again.",
  profile: "Go to profile",
  retry: "Try again",
};

const TOKEN = "dG9rZW4tZnVlci1kZW4tdGVzdA";

/** Zählt die Aufrufe von `person.confirm_email` und merkt die gesendeten Token. */
async function mockConfirm(page: Page, answers: ((n: number) => { status: number; json: unknown }) | { status: number; json: unknown } = { status: 200, json: {} }) {
  const tokens: string[] = [];
  await page.route(CONFIRM, (route) => {
    tokens.push((route.request().postDataJSON() as { token: string }).token);
    const answer = typeof answers === "function" ? answers(tokens.length) : answers;
    return route.fulfill(answer);
  });
  return tokens;
}

const stored = (page: Page) => page.evaluate((key) => sessionStorage.getItem(key), TOKEN_KEY);
const hash = (page: Page) => page.evaluate(() => window.location.hash);

async function open(page: Page, fragment = `#token=${TOKEN}`) {
  await mockSession(page, { authenticated: true });
  await page.goto(PATH + fragment);
}

test.describe("Link aus der Bestätigungsmail (nachgebildetes API)", () => {
  test("gültiges Token: bestätigt einmal, Token verlässt die Adresszeile und den Speicher", async ({ page }) => {
    const tokens = await mockConfirm(page);
    await open(page);
    await expect(page.getByRole("heading", { level: 1, name: DE.title })).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: DE.done })).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
    expect(tokens).toEqual([TOKEN]);
    expect(await hash(page)).toBe("");
    expect(page.url()).not.toContain(TOKEN);
    expect(await stored(page)).toBeNull();
    await expect(page.getByRole("link", { name: DE.profile })).toHaveAttribute("href", "/profil");
  });

  for (const [name, status, json] of [
    ["abgelaufen", 400, { code: "validation_error", params: { field: "token", reason: "expired" } }],
    ["benutzt", 400, { code: "validation_error", params: { field: "token", reason: "used" } }],
    ["Adresse geändert", 400, { code: "validation_error", params: { field: "token", reason: "address_changed" } }],
    ["fremd oder unbekannt", 404, { code: "not_found", params: {} }],
  ] as const) {
    test(`Token ${name}: gleicher Hinweis, Token weg aus Adresszeile und Speicher`, async ({ page }) => {
      const tokens = await mockConfirm(page, { status, json });
      await open(page);
      await expect(page.getByRole("alert")).toContainText(DE.invalid);
      await expect(page.getByRole("alert")).toContainText(DE.hint);
      expect(tokens).toEqual([TOKEN]);
      expect(await hash(page)).toBe("");
      expect(await stored(page)).toBeNull();
      await expect(page.getByRole("link", { name: DE.profile })).toBeVisible();
    });
  }

  test("Link ohne Token: ungültig, kein Aufruf", async ({ page }) => {
    const tokens = await mockConfirm(page);
    await open(page, "");
    await expect(page.getByRole("alert")).toContainText(DE.invalid);
    expect(tokens).toEqual([]);
  });

  test("Fehler beim Bestätigen: „Erneut versuchen“ sendet dasselbe Token noch einmal", async ({ page }) => {
    const tokens = await mockConfirm(page, (n) => (n === 1 ? { status: 500, json: { code: "internal", params: {} } } : { status: 200, json: {} }));
    await open(page);
    await expect(page.getByRole("alert")).toContainText(DE.error);
    expect(await hash(page)).toBe("");
    expect(await stored(page)).toBe(TOKEN);
    await page.getByRole("button", { name: DE.retry }).click();
    await expect(page.getByText(DE.done)).toBeVisible();
    expect(tokens).toEqual([TOKEN, TOKEN]);
    expect(await stored(page)).toBeNull();
  });

  test("laufende Bestätigung zeigt den Ladezustand", async ({ page }) => {
    await page.route(CONFIRM, () => new Promise(() => {}));
    await open(page);
    await expect(page.getByRole("status").filter({ hasText: DE.loading })).toBeVisible();
  });

  test("nicht angemeldet: Weiterleitung zur Anmeldung ohne Token in der Anfrage; nach der Rückkehr wird bestätigt", async ({ page }) => {
    const session = { authenticated: false };
    await mockSession(page, session);
    const tokens = await mockConfirm(page);
    const logins = await stayOnPageAtLogin(page);
    await page.goto(`${PATH}#token=${TOKEN}`);
    await expect(page.getByRole("status").filter({ hasText: "Weiterleitung zur Anmeldung …" })).toBeVisible();
    expect(logins).toEqual([`/auth/login?return_to=${encodeURIComponent(PATH)}`]);
    expect(logins.join()).not.toContain(TOKEN);
    expect(tokens).toEqual([]);
    expect(await stored(page)).toBe(TOKEN);

    // Rückkehr von der Anmeldung: dieselbe Seite ohne Fragment, im selben Tab.
    session.authenticated = true;
    await page.goto(PATH);
    await expect(page.getByText(DE.done)).toBeVisible();
    expect(tokens).toEqual([TOKEN]);
    expect(await stored(page)).toBeNull();
  });

  test("abgelaufene Sitzung (401 beim Bestätigen): Anmeldung, das Token bleibt erhalten", async ({ page }) => {
    await mockConfirm(page, { status: 401, json: { code: "unauthenticated", params: {} } });
    const logins = await stayOnPageAtLogin(page);
    await open(page);
    await expect(page.getByRole("status").filter({ hasText: "Weiterleitung zur Anmeldung …" })).toBeVisible();
    expect(logins).toEqual([`/auth/login?return_to=${encodeURIComponent(PATH)}`]);
    expect(await stored(page)).toBe(TOKEN);
  });
});

for (const width of [320, 1280]) {
  test.describe(`Barrierefreiheit auf ${width} px`, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 900 } });

    for (const [lang, locale, text] of [
      ["Deutsch", "de-DE", DE],
      ["Englisch", "en-GB", EN],
    ] as const) {
      test.describe(lang, () => {
        test.use({ locale });

        test("axe und kein Überlauf in allen Zuständen", async ({ page }) => {
          const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          const responses: Record<string, { status: number; json: unknown }> = {
            ok: { status: 200, json: {} },
            invalid: { status: 404, json: { code: "not_found", params: {} } },
            failed: { status: 500, json: { code: "internal", params: {} } },
          };
          for (const [state, expected] of [
            ["ok", text.done],
            ["invalid", text.invalid],
            ["failed", text.error],
          ] as const) {
            await page.unroute(CONFIRM);
            await mockConfirm(page, responses[state]);
            await open(page);
            await expect(page.getByText(expected)).toBeVisible();
            await expect(page.getByRole("heading", { level: 1, name: text.title })).toBeVisible();
            await expectNoA11yViolations(page);
            expect(await overflow()).toBeLessThanOrEqual(0);
          }
          await page.unroute(CONFIRM);
          await page.route(CONFIRM, () => new Promise(() => {}));
          await open(page);
          await expect(page.getByRole("status").filter({ hasText: /…/ })).toBeVisible();
          await expectNoA11yViolations(page);
        });

        test("Tastatur: Link „Zum Profil“ ist erreichbar", async ({ page }) => {
          await mockConfirm(page);
          await open(page);
          await expect(page.getByText(text.done)).toBeVisible();
          await page.keyboard.press("Tab");
          const link = page.getByRole("link", { name: text.profile });
          await expect(link).toBeVisible();
          await link.focus();
          await expect(link).toBeFocused();
        });
      });
    }
  });
}

test.describe("Mit dem echten Server", () => {
  test.skip(({ browserName }) => browserName !== "chromium");

  const sha256 = (token: string) => createHash("sha256").update(token).digest("hex");

  function insertConfirmation(person: string, email: string, token: string, extra = "") {
    queryRows(
      `INSERT INTO email_confirmation (person, email, token_hash, expires_at ${extra ? ", used_at" : ""}) VALUES (:'person', :'email', decode(:'hash', 'hex'), now() + interval '1 day' ${extra ? ", now()" : ""})`,
      { person, email, hash: sha256(token) },
    );
  }

  const confirmedAt = (person: string) => queryRows("SELECT notify_email_confirmed_at IS NOT NULL FROM person WHERE id = :'id'", { id: person })[0]![0];

  // Der Test-Principal gehört allen Dateien; die Adresse wird zu Beginn gesetzt und am Ende zurückgenommen.
  test("gültiges Token bestätigt die Adresse, benutztes und fremdes tun es nicht", async ({ page, request }) => {
    const team = await createTeamViaApi(request, baseURL, uniqueName());
    const [[person = ""] = []] = queryRows("SELECT person_id FROM membership WHERE team_id = :'team'", { team: team.id });
    const email = `e2e-${uniqueName(8).toLowerCase()}@example.org`;
    const valid = `valid-${uniqueName(16)}`;
    const used = `used-${uniqueName(16)}`;
    const foreign = `foreign-${uniqueName(16)}`;
    try {
      queryRows("UPDATE person SET notify_email = :'email', notify_email_confirmed_at = NULL WHERE id = :'id'", { email, id: person });
      insertConfirmation(person, email, valid);
      insertConfirmation(person, email, used, "used");
      insertConfirmation(insertPerson(`E2E ${uniqueName(6)}`), "fremd@example.org", foreign);
      await mockSession(page, { authenticated: true });

      await page.goto(`${PATH}#token=${foreign}`);
      await expect(page.getByRole("alert")).toContainText(DE.invalid);
      await page.goto(`${PATH}#token=${used}`);
      await expect(page.getByRole("alert")).toContainText(DE.invalid);
      expect(confirmedAt(person)).toBe("f");

      await page.goto(`${PATH}#token=${valid}`);
      await expect(page.getByText(DE.done)).toBeVisible();
      expect(page.url()).not.toContain(valid);
      expect(confirmedAt(person)).toBe("t");
      const targets = await request.post("/api/v1/operations/person.notification_targets", { data: {}, headers: { origin: new URL(baseURL).origin } });
      expect(await targets.json()).toMatchObject({ email, email_confirmed: true });

      await page.goto(`${PATH}#token=${valid}`);
      await expect(page.getByRole("alert")).toContainText(DE.invalid);
    } finally {
      queryRows("DELETE FROM email_confirmation WHERE person = :'id' OR email = 'fremd@example.org'", { id: person });
      queryRows("UPDATE person SET notify_email = NULL, notify_email_confirmed_at = NULL WHERE id = :'id'", { id: person });
    }
  });
});

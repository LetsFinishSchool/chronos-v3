import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { FakeTargets, mockPush, serverError, validation, VAPID_KEY } from "./support/notifications";
import { FakeProfile } from "./support/profile";

const ADDRESS = "maria.becker@example.org";

const DE = {
  section: "Benachrichtigungen",
  card: "E-Mail-Adresse",
  label: "E-Mail-Adresse",
  save: "Adresse speichern",
  resend: "Erneut senden",
  remove: "Adresse entfernen",
  none: "Keine Adresse",
  pending: "Bestätigung ausstehend",
  confirmed: "Bestätigt",
  resent: "Wir haben die Mail erneut geschickt.",
  invalid: "Gib eine gültige E-Mail-Adresse ein.",
  empty: "Gib eine E-Mail-Adresse ein.",
  tooLong: "Die Adresse darf höchstens 254 Zeichen lang sein.",
  resendFailed: "Die Mail konnte nicht gesendet werden. Bitte versuche es erneut.",
  rate: "Du hast zu viele Mails angefordert. Versuche es in einer Stunde noch einmal.",
  saveFailed: "Die Adresse konnte nicht gespeichert werden. Bitte versuche es erneut.",
  changeHint: "Die neue Adresse gilt erst, wenn du sie bestätigt hast.",
  removeTitle: "Adresse entfernen?",
  removeError: "Die Adresse konnte nicht entfernt werden. Bitte versuche es erneut.",
  removed: "Die Adresse wurde entfernt.",
  loadError: "Die Benachrichtigungen konnten nicht geladen werden.",
  cancel: "Abbrechen",
};

async function open(page: Page, fake = new FakeTargets()) {
  await mockSession(page, { authenticated: true });
  await mockInstance(page, null, VAPID_KEY);
  await mockPush(page);
  await new FakeProfile().install(page);
  await fake.install(page);
  await page.goto("/profil");
  await expect(page.getByRole("heading", { level: 2, name: DE.section })).toBeVisible();
  return fake;
}

const card = (page: Page) => page.locator("article", { has: page.getByRole("heading", { level: 3, name: DE.card }) });
const field = (page: Page) => page.getByLabel(DE.label);
const save = (page: Page) => page.getByRole("button", { name: DE.save });

test.describe("Profil: E-Mail-Adresse", () => {
  test("leer: Hinweis, Speichern gesperrt; Adresse speichern zeigt „Bestätigung ausstehend“", async ({ page }) => {
    const fake = await open(page);
    await expect(card(page).getByText(DE.none, { exact: true })).toBeVisible();
    await expect(field(page)).toHaveAttribute("type", "email");
    await expect(field(page)).toHaveAttribute("placeholder", "name@example.org");
    await expect(card(page).getByText("Wir schicken dir eine Mail mit einem Bestätigungslink.")).toBeVisible();
    await expect(save(page)).toBeDisabled();
    await expect(page.getByRole("button", { name: DE.resend })).toHaveCount(0);
    await expect(page.getByRole("button", { name: DE.remove })).toHaveCount(0);

    await field(page).fill(`  ${ADDRESS} `);
    await expect(save(page)).toBeEnabled();
    await save(page).click();
    await expect(card(page).getByText(DE.pending, { exact: true })).toBeVisible();
    await expect(card(page).getByText(`Wir haben eine Mail an ${ADDRESS} geschickt.`)).toBeVisible();
    expect(fake.callsOf("person.set_email")).toEqual([{ email: ADDRESS }]);
    await expect(field(page)).toHaveValue(ADDRESS);
    await expect(field(page)).toBeFocused();
    await expect(save(page)).toBeDisabled();
    await expect(page.getByRole("button", { name: DE.resend })).toBeVisible();
    await expect(page.getByRole("button", { name: DE.remove })).toBeVisible();
  });

  test("Enter im Feld speichert", async ({ page }) => {
    const fake = await open(page);
    await field(page).fill(ADDRESS);
    await page.keyboard.press("Enter");
    await expect(card(page).getByText(DE.pending, { exact: true })).toBeVisible();
    expect(fake.callsOf("person.set_email")).toHaveLength(1);
  });

  test("ausstehend: „Erneut senden“ löst die Operation aus und meldet es", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS }));
    await expect(card(page).getByText(DE.pending, { exact: true })).toBeVisible();
    await page.getByRole("button", { name: DE.resend }).click();
    await expect(page.getByRole("status").filter({ hasText: DE.resent })).toBeVisible();
    expect(fake.callsOf("person.request_email_confirmation")).toHaveLength(1);
    await expect(page.getByRole("button", { name: DE.resend })).toBeFocused();
    await page.getByRole("button", { name: "Schließen" }).click();
    await expect(page.getByText(DE.resent)).toHaveCount(0);
  });

  test("bestätigt: kein „Erneut senden“; Ändern zeigt den Hinweis, Speichern setzt auf „ausstehend“", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS, confirmed: true }));
    await expect(card(page).getByText(DE.confirmed, { exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: DE.resend })).toHaveCount(0);
    await expect(page.getByText(DE.changeHint)).toHaveCount(0);

    await field(page).fill("maria@example.com");
    await expect(page.getByText(DE.changeHint)).toBeVisible();
    await expect(card(page).getByText(DE.confirmed, { exact: true })).toBeVisible();
    await save(page).click();
    await expect(card(page).getByText(DE.pending, { exact: true })).toBeVisible();
    await expect(page.getByText(DE.changeHint)).toHaveCount(0);
    expect(fake.callsOf("person.set_email")).toEqual([{ email: "maria@example.com" }]);
  });

  test("Eingabefehler erscheinen am Feld, nichts wird gesendet; Tippen räumt den Fehler weg", async ({ page }) => {
    const fake = await open(page);
    await field(page).fill("maria.becker@");
    await save(page).click();
    await expect(page.getByText(DE.invalid)).toBeVisible();
    await expect(field(page)).toHaveAttribute("aria-invalid", "true");
    await expect(field(page)).toBeFocused();
    expect(fake.callsOf("person.set_email")).toEqual([]);
    await field(page).fill("maria.becker@e");
    await expect(page.getByText(DE.invalid)).toHaveCount(0);
  });

  test("Fehlercodes des Servers erscheinen am Feld", async ({ page }) => {
    const fake = await open(page);
    for (const [reason, text, extra] of [
      ["invalid", DE.invalid, {}],
      ["empty", DE.empty, {}],
      ["too_long", DE.tooLong, { max: "254" }],
    ] as const) {
      fake.failNext("person.set_email", validation("email", reason, extra));
      await field(page).fill(`${reason}@example.org`);
      await save(page).click();
      await expect(page.getByText(text)).toBeVisible();
      await expect(field(page)).toBeFocused();
    }
    expect(fake.email).toBeNull();
  });

  test("Mail-Grenze und Speicherfehler bleiben als Meldung, die Eingabe bleibt stehen", async ({ page }) => {
    const fake = await open(page);
    await field(page).fill(ADDRESS);
    fake.failNext("person.set_email", validation("email", "rate_limited", { max: "5" }));
    await save(page).click();
    await expect(page.getByRole("alert").filter({ hasText: DE.rate })).toBeVisible();
    await expect(field(page)).toHaveValue(ADDRESS);
    await expect(save(page)).toBeFocused();

    fake.failNext("person.set_email", serverError);
    await save(page).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.saveFailed));
    await expect(page.getByText(DE.rate)).toHaveCount(0);
    await save(page).click();
    await expect(card(page).getByText(DE.pending, { exact: true })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("Fehler beim erneuten Senden und Mail-Grenze erscheinen als Meldung", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS }));
    fake.failNext("person.request_email_confirmation", serverError);
    await page.getByRole("button", { name: DE.resend }).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.resendFailed));
    fake.failNext("person.request_email_confirmation", validation("email", "rate_limited", { max: "5" }));
    await page.getByRole("button", { name: DE.resend }).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.rate));
    await expect(page.getByText(DE.resendFailed)).toHaveCount(0);
    await page.getByRole("button", { name: DE.resend }).click();
    await expect(page.getByRole("status").filter({ hasText: DE.resent })).toBeVisible();
  });

  test("war die Adresse inzwischen bestätigt, lädt die Karte den neuen Stand", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS }));
    fake.confirmed = true;
    fake.failNext("person.request_email_confirmation", validation("email", "already_confirmed"));
    await page.getByRole("button", { name: DE.resend }).click();
    await expect(card(page).getByText(DE.confirmed, { exact: true })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("Speichern sperrt Feld und Buttons", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS }));
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    fake.failNext("person.set_email", async (route) => {
      await gate;
      fake.email = "neu@example.org";
      return route.fulfill({ json: { email: "neu@example.org", email_confirmed: false, push_count: 0 } });
    });
    await field(page).fill("neu@example.org");
    await save(page).click();
    const busy = card(page).getByRole("button", { name: "Lädt …" });
    await expect(busy).toBeDisabled();
    await expect(busy).toHaveAttribute("aria-busy", "true");
    await expect(field(page)).toBeDisabled();
    await expect(page.getByRole("button", { name: DE.resend })).toBeDisabled();
    await expect(page.getByRole("button", { name: DE.remove })).toBeDisabled();
    release();
    await expect(field(page)).toBeEnabled();
    await expect(page.getByText("Wir haben eine Mail an neu@example.org geschickt.")).toBeVisible();
  });

  test("Entfernen fragt nach: Abbrechen ändert nichts, Bestätigen entfernt und fokussiert das Feld", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS }));
    const dialog = page.getByRole("dialog", { name: DE.removeTitle });
    await page.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeVisible();
    await expect(dialog.getByText(ADDRESS)).toBeVisible();
    await expect(dialog.getByText("Der Link in der Bestätigungsmail wird ungültig.")).toBeVisible();
    await expect(dialog.getByRole("button", { name: DE.cancel })).toBeFocused();

    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(page.getByRole("button", { name: DE.remove })).toBeFocused();
    expect(fake.callsOf("person.clear_email")).toEqual([]);

    await page.getByRole("button", { name: DE.remove }).click();
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeHidden();
    expect(fake.callsOf("person.clear_email")).toHaveLength(1);
    await expect(page.getByRole("status").filter({ hasText: DE.removed })).toBeVisible();
    await expect(card(page).getByText(DE.none, { exact: true })).toBeVisible();
    await expect(field(page)).toHaveValue("");
    await expect(field(page)).toBeFocused();
  });

  test("Dialog zur bestätigten Adresse nennt den Link nicht; Fehler bleibt im Dialog", async ({ page }) => {
    const fake = await open(page, new FakeTargets({ email: ADDRESS, confirmed: true }));
    const dialog = page.getByRole("dialog", { name: DE.removeTitle });
    await page.getByRole("button", { name: DE.remove }).click();
    await expect(dialog.getByText("Bestätigungsmail")).toHaveCount(0);
    fake.failNext("person.clear_email", serverError);
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog.getByRole("alert")).toHaveText(new RegExp(DE.removeError));
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("button", { name: DE.cancel })).toBeFocused();
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeHidden();
    await expect(card(page).getByText(DE.none, { exact: true })).toBeVisible();
  });

  test("Laden zeigt ein Skelett; nicht ladbar: Meldung mit „Erneut versuchen“", async ({ page }) => {
    const hanging = new FakeTargets();
    hanging.loadHangs = true;
    await mockSession(page, { authenticated: true });
    await mockPush(page);
    await new FakeProfile().install(page);
    await hanging.install(page);
    await page.goto("/profil");
    await expect(page.getByRole("status").filter({ hasText: "Die Benachrichtigungen werden geladen." })).toBeAttached();
    await expect(page.getByRole("region", { name: DE.section }).locator("[aria-busy=true]")).toBeAttached();
    await expect(field(page)).toHaveCount(0);

    const failing = new FakeTargets({ email: ADDRESS });
    failing.loadFails = true;
    const second = await page.context().newPage();
    await open(second, failing).catch(() => undefined);
    await expect(second.getByRole("alert")).toHaveText(new RegExp(DE.loadError));
    failing.loadFails = false;
    await second.getByRole("button", { name: "Erneut versuchen" }).click();
    await expect(second.getByLabel(DE.label)).toHaveValue(ADDRESS);
  });
});

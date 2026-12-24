import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession } from "./support/auth";
import { DEVICE_ENDPOINT, FakeTargets, mockPush, serverError, validation, VAPID_KEY, type PushMock } from "./support/notifications";
import { FakeProfile } from "./support/profile";

const DE = {
  section: "Benachrichtigungen",
  card: "Push auf diesem Gerät",
  enable: "Auf diesem Gerät aktivieren",
  remove: "Gerät entfernen",
  reload: "Seite neu laden",
  off: "Nicht aktiv",
  on: "Auf diesem Gerät aktiv",
  offText: "Auf diesem Gerät sind Benachrichtigungen aus.",
  removeTitle: "Gerät entfernen?",
  removed: "Das Gerät wurde entfernt.",
  removeError: "Das Gerät konnte nicht entfernt werden. Bitte versuche es erneut.",
  unsupported: "Dieser Browser kann keine Push-Benachrichtigungen empfangen.",
  ios: "Auf iPhone und iPad geht Push nur in der installierten App.",
  denied: "Benachrichtigungen sind für Chronos blockiert.",
  error: "Push konnte nicht aktiviert werden. Bitte versuche es erneut.",
  limit: "Du hast schon 10 Geräte eingerichtet.",
  cancel: "Abbrechen",
};

async function open(page: Page, push: PushMock = {}, fake = new FakeTargets()) {
  await mockSession(page, { authenticated: true });
  await mockInstance(page, null, VAPID_KEY);
  await mockPush(page, push);
  await new FakeProfile().install(page);
  await fake.install(page);
  await page.goto("/profil");
  await expect(page.getByRole("heading", { level: 3, name: DE.card })).toBeVisible();
  return fake;
}

const card = (page: Page) => page.locator("article", { has: page.getByRole("heading", { level: 3, name: DE.card }) });
const enable = (page: Page) => page.getByRole("button", { name: DE.enable });
const pushState = (page: Page) => page.evaluate(() => window.__push);

test.describe("Profil: Push auf diesem Gerät", () => {
  test("nichts passiert vor dem Klick; Aktivieren legt das Abo an und zeigt „aktiv“", async ({ page }) => {
    const fake = await open(page);
    await expect(card(page).getByText(DE.off, { exact: true })).toBeVisible();
    await expect(card(page).getByText(DE.offText)).toBeVisible();
    await expect(enable(page)).toBeVisible();
    expect(await pushState(page)).toMatchObject({ asked: 0, subscribeCalls: [] });
    expect(fake.callsOf("push_subscription.add")).toEqual([]);

    await enable(page).click();
    await expect(card(page).getByText(DE.on, { exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: DE.remove })).toBeFocused();
    await expect(enable(page)).toHaveCount(0);

    const state = await pushState(page);
    expect(state.asked).toBe(1);
    expect(state.subscribeCalls).toHaveLength(1);
    expect(state.subscribeCalls[0]!.userVisibleOnly).toBe(true);
    expect(state.subscribeCalls[0]!.key).toHaveLength(65);
    const added = fake.callsOf("push_subscription.add");
    expect(added).toHaveLength(1);
    expect(added[0]).toMatchObject({ endpoint: DEVICE_ENDPOINT, p256dh: "BPublicKey", auth: "authSecret" });
    expect(fake.subscriptions.get(DEVICE_ENDPOINT)).toBe("sub-1");
  });

  test("hat das Gerät schon ein Abo, das der Server kennt, steht die Karte auf „aktiv“; Entfernen löscht es", async ({ page }) => {
    const fake = new FakeTargets();
    fake.subscriptions.set(DEVICE_ENDPOINT, "sub-7");
    await open(page, { subscribed: true }, fake);
    await expect(card(page).getByText(DE.on, { exact: true })).toBeVisible();
    expect(fake.callsOf("push_subscription.find")).toEqual([{ endpoint: DEVICE_ENDPOINT }]);

    const dialog = page.getByRole("dialog", { name: DE.removeTitle });
    await page.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("button", { name: DE.cancel })).toBeFocused();
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeHidden();

    expect(fake.callsOf("push_subscription.remove")).toEqual([{ id: "sub-7" }]);
    expect(fake.subscriptions.size).toBe(0);
    expect((await pushState(page)).unsubscribed).toBe(1);
    await expect(card(page).getByText(DE.off, { exact: true })).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: DE.removed })).toBeVisible();
    await expect(enable(page)).toBeFocused();
  });

  test("Abbrechen im Dialog lässt das Abo bestehen", async ({ page }) => {
    const fake = new FakeTargets();
    fake.subscriptions.set(DEVICE_ENDPOINT, "sub-7");
    await open(page, { subscribed: true }, fake);
    await page.getByRole("button", { name: DE.remove }).click();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(page.getByRole("button", { name: DE.remove })).toBeFocused();
    expect(fake.callsOf("push_subscription.remove")).toEqual([]);
    expect((await pushState(page)).unsubscribed).toBe(0);
  });

  test("Fehler beim Entfernen bleibt im Dialog, das Abo im Browser bleibt", async ({ page }) => {
    const fake = new FakeTargets();
    fake.subscriptions.set(DEVICE_ENDPOINT, "sub-7");
    await open(page, { subscribed: true }, fake);
    const dialog = page.getByRole("dialog", { name: DE.removeTitle });
    await page.getByRole("button", { name: DE.remove }).click();
    fake.failNext("push_subscription.remove", serverError);
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog.getByRole("alert")).toHaveText(new RegExp(DE.removeError));
    await expect(dialog).toBeVisible();
    expect((await pushState(page)).unsubscribed).toBe(0);
    await dialog.getByRole("button", { name: DE.remove }).click();
    await expect(dialog).toBeHidden();
    expect(fake.subscriptions.size).toBe(0);
  });

  test("Abo im Browser, dem Server unbekannt: Karte zeigt „Nicht aktiv“", async ({ page }) => {
    await open(page, { subscribed: true });
    await expect(card(page).getByText(DE.off, { exact: true })).toBeVisible();
    await expect(enable(page)).toBeVisible();
  });

  test("Aktivieren sperrt den Button, solange der Server antwortet", async ({ page }) => {
    const fake = await open(page);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    fake.failNext("push_subscription.add", async (route) => {
      await gate;
      fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
      return route.fulfill({ json: { id: "sub-1" } });
    });
    await enable(page).click();
    const busy = card(page).getByRole("button", { name: "Lädt …" });
    await expect(busy).toBeDisabled();
    await expect(busy).toHaveAttribute("aria-busy", "true");
    release();
    await expect(card(page).getByText(DE.on, { exact: true })).toBeVisible();
  });

  test("Berechtigung beim Laden verweigert: Hinweis und „Seite neu laden“, kein Aktivieren", async ({ page }) => {
    await open(page, { permission: "denied" });
    await expect(card(page).getByText(DE.denied)).toBeVisible();
    await expect(page.getByRole("button", { name: DE.reload })).toBeVisible();
    await expect(enable(page)).toHaveCount(0);
    expect((await pushState(page)).asked).toBe(0);
  });

  test("Die Person verweigert in der Browser-Abfrage: Karte wechselt zu „verweigert“, nichts wird angelegt", async ({ page }) => {
    const fake = await open(page, { answer: "denied" });
    await enable(page).click();
    await expect(card(page).getByText(DE.denied)).toBeVisible();
    await expect(page.getByRole("button", { name: DE.reload })).toBeFocused();
    expect((await pushState(page)).subscribeCalls).toEqual([]);
    expect(fake.callsOf("push_subscription.add")).toEqual([]);
  });

  test("zurückgenommene Browser-Abfrage ist kein Fehler", async ({ page }) => {
    await open(page, { answer: "default" });
    await enable(page).click();
    await expect(enable(page)).toBeEnabled();
    await expect(enable(page)).toBeFocused();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(card(page).getByText(DE.off, { exact: true })).toBeVisible();
  });

  test("API fehlt: Hinweis ohne Button", async ({ page }) => {
    await open(page, { supported: false });
    await expect(card(page).getByText(DE.unsupported)).toBeVisible();
    await expect(enable(page)).toHaveCount(0);
    await expect(card(page).getByRole("button")).toHaveCount(0);
  });

  test("iOS im Browser-Tab: Anleitung zur installierten App; in der App gilt der normale Ablauf", async ({ page }) => {
    await open(page, { supported: false, ios: { standalone: false } });
    await expect(card(page).getByText(DE.ios)).toBeVisible();
    await expect(enable(page)).toHaveCount(0);

    const installed = await page.context().newPage();
    await open(installed, { ios: { standalone: true } });
    await expect(enable(installed)).toBeVisible();
  });

  test("Fehler beim Aktivieren, dann Grenze von zehn Geräten, dann Erfolg; der Button bleibt", async ({ page }) => {
    const fake = await open(page);
    fake.failNext("push_subscription.add", serverError);
    await enable(page).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.error));
    await expect(card(page).getByText(DE.off, { exact: true })).toHaveCount(0);
    await expect(enable(page)).toBeFocused();

    fake.failNext("push_subscription.add", validation("endpoint", "limit_reached", { max: "10" }));
    await enable(page).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.limit));
    await expect(page.getByText(DE.error)).toHaveCount(0);

    await enable(page).click();
    await expect(card(page).getByText(DE.on, { exact: true })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("Abonnieren scheitert beim Push-Dienst: Fehlermeldung, kein Aufruf an den Server", async ({ page }) => {
    const fake = await open(page, { subscribeFails: true });
    await enable(page).click();
    await expect(page.getByRole("alert")).toHaveText(new RegExp(DE.error));
    expect(fake.callsOf("push_subscription.add")).toEqual([]);
  });
});

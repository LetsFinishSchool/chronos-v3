import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession } from "./support/auth";
import { DEVICE_ENDPOINT, FakeTargets, mockPush, serverError, VAPID_KEY } from "./support/notifications";
import { FakeProfile } from "./support/profile";

const ADDRESS = "maria.becker@example.org";

const DE = {
  title: "Meldungen je Ereignis",
  created: "Einladung zu einem Termin",
  updated: "Termin geändert oder verschoben",
  cancelled: "Termin abgesagt",
  saved: "Gespeichert",
  error: "Die Einstellung konnte nicht gespeichert werden. Sie steht wieder auf dem alten Wert.",
  none: "Du bekommst keine Meldung zu diesem Ereignis.",
  pushMissing: "Web Push ist noch auf keinem deiner Geräte eingerichtet. Deine Wahl gilt, sobald du Push einrichtest.",
  emailMissing: "Für E-Mail fehlt eine bestätigte Adresse. Deine Wahl gilt, sobald du eine Adresse bestätigt hast.",
  bothMissing: "Weder Web Push noch E-Mail sind eingerichtet. Deine Wahl gilt, sobald du einen Weg eingerichtet hast.",
  setup: "Wege oben einrichten",
  loadError: "Die Einstellungen konnten nicht geladen werden.",
  retry: "Erneut versuchen",
};

/** Beide Wege sind eingerichtet, damit nur die Hinweise erscheinen, die ein Test prüft. */
function ready(): FakeTargets {
  const fake = new FakeTargets({ email: ADDRESS, confirmed: true });
  fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
  return fake;
}

async function open(page: Page, fake = ready(), language: "de" | "en" = "de") {
  await mockSession(page, { authenticated: true });
  await mockInstance(page, null, VAPID_KEY);
  await mockPush(page);
  await new FakeProfile({ display_name: "Maria Becker", language }).install(page);
  await fake.install(page);
  await page.goto("/profil");
  await expect(page.getByRole("heading", { level: 3, name: language === "de" ? DE.title : "Notifications per event" })).toBeVisible();
  return fake;
}

const card = (page: Page) => page.locator("article", { has: page.getByRole("heading", { level: 3, name: DE.title }) });
const box = (page: Page, channel: "Web Push" | "E-Mail", kind: string) => page.getByRole("checkbox", { name: `${channel}: ${kind}` });

test.describe("Profil: Meldungen je Ereignis", () => {
  test("die Liste zeigt nur die drei Termin-Ereignisse, die Bestätigungsmail ist nicht schaltbar", async ({ page }) => {
    await open(page);

    await expect(card(page).getByRole("checkbox")).toHaveCount(6);
    for (const kind of [DE.created, DE.updated, DE.cancelled]) {
      await expect(box(page, "Web Push", kind)).toBeVisible();
      await expect(box(page, "E-Mail", kind)).toBeVisible();
    }
    await expect(card(page).getByText("person.email_confirmation_requested")).toHaveCount(0);
  });

  test("Standard ist an; ausschalten wird gespeichert und bleibt nach dem Neuladen, wieder einschalten ebenso", async ({ page }) => {
    const fake = await open(page);
    for (const kind of [DE.created, DE.updated, DE.cancelled]) {
      await expect(box(page, "Web Push", kind)).toBeChecked();
      await expect(box(page, "E-Mail", kind)).toBeChecked();
    }

    await box(page, "E-Mail", DE.updated).uncheck();
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    expect(fake.preferences.setsOf()).toEqual([{ event: "appointment.updated", channel: "email", enabled: false }]);
    await expect(box(page, "E-Mail", DE.updated)).toBeFocused();

    await page.reload();
    await expect(box(page, "E-Mail", DE.updated)).not.toBeChecked();
    await expect(box(page, "Web Push", DE.updated)).toBeChecked();
    await expect(box(page, "E-Mail", DE.created)).toBeChecked();

    await box(page, "E-Mail", DE.updated).check();
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    expect(fake.preferences.setsOf().at(-1)).toEqual({ event: "appointment.updated", channel: "email", enabled: true });
    await page.reload();
    await expect(box(page, "E-Mail", DE.updated)).toBeChecked();
  });

  test("Tastatur: Tab geht Zeile für Zeile, Web Push vor E-Mail; Leertaste schaltet um", async ({ page }) => {
    const fake = await open(page);
    // Die Operation liefert die Ereignisarten nach Namen sortiert: abgesagt, angelegt, geändert.
    await box(page, "Web Push", DE.cancelled).focus();
    await page.keyboard.press("Tab");
    await expect(box(page, "E-Mail", DE.cancelled)).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(box(page, "Web Push", DE.created)).toBeFocused();
    await page.keyboard.press("Space");
    await expect(box(page, "Web Push", DE.created)).not.toBeChecked();
    expect(fake.preferences.setsOf()).toEqual([{ event: "appointment.created", channel: "push", enabled: false }]);
    // Solange gespeichert wird, ist das Kästchen gesperrt und hat den Fokus nicht; erst nach „Gespeichert“ ist er zurück.
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    await expect(box(page, "Web Push", DE.created)).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(box(page, "E-Mail", DE.cancelled)).toBeFocused();
  });

  test("beide Kanäle aus: Hinweis an der Zeile, kein Fehler; wieder an: Hinweis weg", async ({ page }) => {
    await open(page);
    await box(page, "Web Push", DE.created).uncheck();
    await expect(card(page).getByText(DE.none)).toHaveCount(0);
    await box(page, "E-Mail", DE.created).uncheck();
    await expect(card(page).getByText(DE.none)).toHaveCount(1);
    await expect(page.getByRole("alert")).toHaveCount(0);
    await box(page, "E-Mail", DE.created).check();
    await expect(card(page).getByText(DE.none)).toHaveCount(0);
  });

  test("Speichern läuft: Kästchen zeigt den neuen Wert und ist gesperrt, die anderen bleiben bedienbar", async ({ page }) => {
    const fake = await open(page);
    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    fake.preferences.failNext("notification_preference.set", async (route) => {
      await held;
      await route.fulfill({ json: { event: "appointment.created", channel: "push", enabled: false } });
    });
    await box(page, "Web Push", DE.created).uncheck();
    await expect(card(page).getByText("Speichert …")).toBeVisible();
    await expect(box(page, "Web Push", DE.created)).toBeDisabled();
    await expect(box(page, "Web Push", DE.created)).not.toBeChecked();
    await expect(box(page, "E-Mail", DE.created)).toBeEnabled();
    release();
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    await expect(box(page, "Web Push", DE.created)).toBeEnabled();
    await expect(box(page, "Web Push", DE.created)).toBeFocused();
  });

  test("Fehler beim Speichern: Kästchen springt zurück, Meldung mit Fehlerrahmen, nächster Versuch speichert", async ({ page }) => {
    const fake = await open(page);
    fake.preferences.failNext("notification_preference.set", serverError);
    // `uncheck()` prüft den neuen Zustand und scheitert, wenn das Kästchen zurückspringt.
    await box(page, "E-Mail", DE.created).click();
    await expect(page.getByRole("alert")).toHaveText(DE.error);
    await expect(box(page, "E-Mail", DE.created)).toBeChecked();
    await expect(box(page, "E-Mail", DE.created)).toHaveAttribute("aria-invalid", "true");
    await expect(box(page, "E-Mail", DE.created)).toBeFocused();
    await expect(card(page).getByText(DE.saved, { exact: true })).toHaveCount(0);

    await box(page, "E-Mail", DE.created).uncheck();
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(box(page, "E-Mail", DE.created)).not.toHaveAttribute("aria-invalid", "true");
    await page.reload();
    await expect(box(page, "E-Mail", DE.created)).not.toBeChecked();
  });

  test("Kanal ohne Ziel: Hinweis je fehlendem Weg, Kästchen bleiben bedienbar, Link springt zu den Karten", async ({ page }) => {
    const fake = await open(page, new FakeTargets());
    await expect(card(page).getByText(DE.bothMissing)).toBeVisible();
    await expect(box(page, "Web Push", DE.created)).toBeEnabled();
    await expect(box(page, "E-Mail", DE.created)).toBeEnabled();
    await box(page, "E-Mail", DE.created).uncheck();
    expect(fake.preferences.setsOf()).toHaveLength(1);

    await card(page).getByRole("button", { name: DE.setup }).click();
    await expect(page.getByLabel("E-Mail-Adresse")).toBeFocused();
  });

  test("nur Push fehlt: Hinweis zu Push, keiner zur Adresse", async ({ page }) => {
    const email = new FakeTargets({ email: ADDRESS, confirmed: true });
    await open(page, email);
    await expect(card(page).getByText(DE.pushMissing)).toBeVisible();
    await expect(card(page).getByText(DE.emailMissing)).toHaveCount(0);
    await card(page).getByRole("button", { name: DE.setup }).click();
    await expect(page.getByRole("button", { name: "Auf diesem Gerät aktivieren" })).toBeFocused();
  });

  test("nur E-Mail fehlt: Hinweis zur Adresse, auch bei unbestätigter Adresse", async ({ page }) => {
    const fake = new FakeTargets({ email: ADDRESS, confirmed: false });
    fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
    await open(page, fake);
    await expect(card(page).getByText(DE.emailMissing)).toBeVisible();
    await expect(card(page).getByText(DE.pushMissing)).toHaveCount(0);
    await card(page).getByRole("button", { name: DE.setup }).click();
    await expect(page.getByLabel("E-Mail-Adresse")).toBeFocused();
  });

  test("zwei Speichervorgänge gleichzeitig: der Fokus bleibt beim später erreichten Kästchen", async ({ page }) => {
    const fake = await open(page);
    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    fake.preferences.failNext("notification_preference.set", async (route) => {
      await held;
      await route.fulfill({ json: { event: "appointment.cancelled", channel: "push", enabled: false } });
    });
    await box(page, "Web Push", DE.cancelled).uncheck({ noWaitAfter: true });
    await box(page, "E-Mail", DE.updated).focus();
    release();
    await expect(card(page).getByText(DE.saved, { exact: true })).toBeVisible();
    await expect(box(page, "E-Mail", DE.updated)).toBeFocused();
  });

  test("Push einrichten nimmt den Hinweis zurück", async ({ page }) => {
    await open(page, new FakeTargets({ email: ADDRESS, confirmed: true }));
    await expect(card(page).getByText(DE.pushMissing)).toBeVisible();
    await page.getByRole("button", { name: "Auf diesem Gerät aktivieren" }).click();
    await expect(page.getByRole("button", { name: "Gerät entfernen" })).toBeVisible();
    await expect(card(page).getByText(DE.pushMissing)).toHaveCount(0);
  });

  test("Ladefehler: Meldung mit „Erneut versuchen“, die Karten E-Mail und Push bleiben benutzbar", async ({ page }) => {
    const fake = ready();
    fake.preferences.loadFails = true;
    await open(page, fake);
    await expect(card(page).getByRole("alert")).toHaveText(DE.loadError);
    await expect(page.getByLabel("E-Mail-Adresse")).toBeVisible();
    fake.preferences.loadFails = false;
    await card(page).getByRole("button", { name: DE.retry }).click();
    await expect(box(page, "Web Push", DE.created)).toBeVisible();
    await expect(card(page).getByRole("alert")).toHaveCount(0);
  });

  test("Laden zeigt ein Skelett und meldet sich als Ladebereich", async ({ page }) => {
    const fake = ready();
    fake.preferences.loadHangs = true;
    await mockSession(page, { authenticated: true });
    await mockInstance(page, null, VAPID_KEY);
    await mockPush(page);
    await new FakeProfile().install(page);
    await fake.install(page);
    await page.goto("/profil");
    await expect(card(page).getByText("Die Einstellungen werden geladen.")).toBeAttached();
    await expect(card(page).locator("[aria-busy=true]")).toHaveCount(1);
    await expect(page.getByRole("checkbox", { name: /Web Push:/ })).toHaveCount(0);
  });

  test("ohne Ereignisart und mit unbekannter Ereignisart", async ({ page }) => {
    const none = ready();
    none.preferences.events = [];
    await open(page, none);
    await expect(card(page).getByText("Es gibt noch keine Ereignisse, die du einstellen kannst.")).toBeVisible();
    await expect(page.getByRole("checkbox", { name: /Web Push:/ })).toHaveCount(0);

    const unknown = ready();
    unknown.preferences.events = ["message.posted"];
    const second = await page.context().newPage();
    await open(second, unknown);
    await expect(box(second, "Web Push", "message.posted")).toBeVisible();
    await expect(second.getByText("message.posted", { exact: true })).toBeVisible();
  });

  test("Englisch: Beschriftungen und Namen der Kästchen", async ({ page }) => {
    await open(page, ready(), "en");
    await expect(page.getByRole("checkbox", { name: "Web push: Invitation to an appointment" })).toBeChecked();
    await expect(page.getByRole("checkbox", { name: "Email: Appointment cancelled" })).toBeChecked();
    await expect(page.getByText("Choose how you get each event.", { exact: false })).toBeVisible();
  });
});

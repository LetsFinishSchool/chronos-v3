import { expect, test } from "@playwright/test";
import { openPreview } from "./support";

const TEXT_FIELDS = [
  { label: "Name", role: "textbox" },
  { label: "Notiz", role: "textbox" },
  { label: "Gruppe", role: "combobox" },
] as const;

const hints: Record<string, string> = {
  Name: "Wird in der Teamliste angezeigt.",
  Notiz: "Höchstens 500 Zeichen.",
  Gruppe: "Bestimmt, wer den Termin sieht.",
};

const errors: Record<string, string> = {
  Name: "Bitte einen Namen eingeben.",
  Notiz: "Die Notiz ist zu lang.",
  Gruppe: "Bitte eine Gruppe wählen.",
};

test.describe("Eingabefelder: Textfeld, Textbereich, Auswahl", () => {
  for (const { label, role } of TEXT_FIELDS) {
    test(`${label}: per Beschriftung auffindbar, Hinweis und Fehler als Beschreibung`, async ({ page }) => {
      await openPreview(page);

      const plain = page.getByLabel(label, { exact: true });
      await expect(plain).toHaveCount(1);
      await expect(plain).toHaveRole(role);
      await expect(plain).not.toHaveAttribute("aria-invalid", /.*/);
      await expect(plain).toHaveAccessibleDescription("");

      const hinted = page.getByLabel(`${label} mit Hinweis`, { exact: true });
      await expect(hinted).toHaveAccessibleDescription(hints[label]);
      await expect(hinted).not.toHaveAttribute("aria-invalid", /.*/);

      const invalid = page.getByLabel(`${label} mit Fehler`, { exact: true });
      await expect(invalid).toHaveAttribute("aria-invalid", "true");
      await expect(invalid).toHaveAccessibleDescription(errors[label]);
      await expect(page.getByText(errors[label], { exact: true })).toBeVisible();
    });

    test(`${label}: deaktiviert ist nicht fokussierbar und wird von Tab übersprungen`, async ({ page }) => {
      await openPreview(page);
      const disabled = page.getByLabel(`${label} deaktiviert`, { exact: true });
      await expect(disabled).toBeDisabled();
      await disabled.focus();
      await expect(disabled).not.toBeFocused();

      const focused = new Set<string>();
      for (let i = 0; i < 40; i++) {
        await page.keyboard.press("Tab");
        focused.add(await page.evaluate(() => document.activeElement?.id ?? ""));
      }
      expect(focused).not.toContain(await disabled.getAttribute("id"));
    });
  }

  test("Pflichtfelder tragen required, Felder ohne nicht", async ({ page }) => {
    await openPreview(page);
    await expect(page.getByLabel("Name", { exact: true })).toHaveJSProperty("required", true);
    await expect(page.getByLabel("Name mit Fehler", { exact: true })).toHaveJSProperty("required", true);
    await expect(page.getByLabel("Notiz", { exact: true })).toHaveJSProperty("required", false);
  });

  test("Werte sind über bind:value erreichbar: Eingabe und Auswahl ändern den Wert", async ({ page }) => {
    await openPreview(page);
    const name = page.getByLabel("Name", { exact: true });
    await name.fill("Berta");
    await expect(name).toHaveValue("Berta");

    const group = page.getByLabel("Gruppe", { exact: true });
    await expect(group).toHaveValue("");
    await group.selectOption({ label: "Team" });
    await expect(group).toHaveValue("team");
  });

  test("Eingabefelder sind mindestens 24 × 24 px groß und haben einen Fokusrahmen von 2 px", async ({ page }) => {
    await openPreview(page);
    for (const { label } of TEXT_FIELDS) {
      const field = page.getByLabel(label, { exact: true });
      const box = await field.boundingBox();
      expect(box!.width).toBeGreaterThanOrEqual(24);
      expect(box!.height).toBeGreaterThanOrEqual(24);
      await field.focus();
      const outline = await field.evaluate((el) => {
        const s = getComputedStyle(el);
        return { width: s.outlineWidth, style: s.outlineStyle };
      });
      expect(outline).toEqual({ width: "2px", style: "solid" });
    }
  });

  test("Fehlermeldung hat ein Symbol, das Screenreader auslässt", async ({ page }) => {
    await openPreview(page);
    const message = page.getByText("Bitte einen Namen eingeben.", { exact: true }).locator("..");
    await expect(message.locator("[aria-hidden='true']")).toHaveText("!");
  });
});

test.describe("Eingabefelder: Checkbox", () => {
  test("per Beschriftung auffindbar, Hinweis und Fehler als Beschreibung", async ({ page }) => {
    await openPreview(page);
    const plain = page.getByLabel("Erinnerung per E-Mail", { exact: true });
    await expect(plain).toHaveRole("checkbox");
    await expect(plain).not.toHaveAttribute("aria-invalid", /.*/);
    await expect(page.getByLabel("Erinnerung mit Hinweis", { exact: true })).toHaveAccessibleDescription("Einen Tag vor dem Termin.");

    const invalid = page.getByLabel("Erinnerung mit Fehler", { exact: true });
    await expect(invalid).toHaveAttribute("aria-invalid", "true");
    await expect(invalid).toHaveAccessibleDescription("Bitte bestätigen.");
    await expect(invalid).toHaveJSProperty("required", true);
  });

  test("Klick auf die Beschriftung und Leertaste wechseln den Wert (bind:checked)", async ({ page }) => {
    await openPreview(page);
    const box = page.getByLabel("Erinnerung per E-Mail", { exact: true });
    await expect(box).not.toBeChecked();
    await page.getByText("Erinnerung per E-Mail", { exact: true }).click();
    await expect(box).toBeChecked();
    await box.focus();
    await page.keyboard.press("Space");
    await expect(box).not.toBeChecked();
  });

  test("deaktiviert ist nicht fokussierbar, Größe mindestens 24 × 24 px", async ({ page }) => {
    await openPreview(page);
    for (const name of ["Erinnerung deaktiviert", "Erinnerung deaktiviert und gewählt"]) {
      const box = page.getByLabel(name, { exact: true });
      await expect(box).toBeDisabled();
      await box.focus();
      await expect(box).not.toBeFocused();
    }
    await expect(page.getByLabel("Erinnerung deaktiviert und gewählt", { exact: true })).toBeChecked();

    const size = await page.getByLabel("Erinnerung per E-Mail", { exact: true }).boundingBox();
    expect(size!.width).toBeGreaterThanOrEqual(24);
    expect(size!.height).toBeGreaterThanOrEqual(24);
  });
});

test.describe("Eingabefelder: Radiogruppe", () => {
  test("ist per Rolle group mit Namen auffindbar; Hinweis und Fehler beschreiben die Gruppe", async ({ page }) => {
    await openPreview(page);
    const group = page.getByRole("group", { name: "Rückmeldung", exact: true });
    await expect(group).toHaveCount(1);
    await expect(group.getByRole("radio")).toHaveCount(2);
    await expect(group.getByLabel("Zusagen")).toHaveRole("radio");
    await expect(group).toHaveAccessibleDescription("");

    await expect(page.getByRole("group", { name: "Rückmeldung mit Hinweis", exact: true })).toHaveAccessibleDescription("Gilt für diesen Termin.");
    const invalid = page.getByRole("group", { name: "Rückmeldung mit Fehler", exact: true });
    await expect(invalid).toHaveAccessibleDescription("Bitte eine Antwort wählen.");
    await expect(invalid.getByRole("radio").first()).toHaveJSProperty("required", true);
  });

  test("Pfeiltasten wechseln die Auswahl", async ({ page }) => {
    await openPreview(page);
    const group = page.getByRole("group", { name: "Rückmeldung", exact: true });
    const yes = group.getByLabel("Zusagen");
    const no = group.getByLabel("Absagen");
    await expect(yes).not.toBeChecked();
    await expect(no).not.toBeChecked();

    await yes.focus();
    await page.keyboard.press("ArrowDown");
    await expect(no).toBeChecked();
    await expect(no).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(yes).toBeChecked();
    await expect(no).not.toBeChecked();
    await page.keyboard.press("ArrowRight");
    await expect(no).toBeChecked();
  });

  test("Klick auf die Beschriftung wählt aus; die Gruppe hat einen Tabstopp", async ({ page }) => {
    await openPreview(page);
    const group = page.getByRole("group", { name: "Rückmeldung", exact: true });
    await group.getByText("Absagen", { exact: true }).click();
    await expect(group.getByLabel("Absagen")).toBeChecked();

    const stops = await group.getByRole("radio").evaluateAll((radios) => radios.filter((r) => (r as HTMLInputElement).tabIndex === 0).length);
    expect(stops).toBe(2);
  });

  test("deaktivierte Gruppe: kein Radio fokussierbar", async ({ page }) => {
    await openPreview(page);
    const group = page.getByRole("group", { name: "Rückmeldung deaktiviert", exact: true });
    for (const radio of await group.getByRole("radio").all()) {
      await expect(radio).toBeDisabled();
      await radio.focus();
      await expect(radio).not.toBeFocused();
    }
    await expect(group.getByLabel("Absagen")).toBeChecked();
  });
});

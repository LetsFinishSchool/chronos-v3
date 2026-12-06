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

import type { Page } from "@playwright/test";

export const WIDTHS = [320, 768, 1280] as const;
export const SCHEMES = ["light", "dark"] as const;

export async function openPreview(page: Page): Promise<void> {
  await page.goto("/");
  await page.getByRole("heading", { level: 1, name: "Vorschau Basiskomponenten" }).waitFor();
}

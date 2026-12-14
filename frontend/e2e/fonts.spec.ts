import { expect, test, type Page } from "@playwright/test";

async function loadedFamilies(page: Page): Promise<string[]> {
  return page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].filter((face) => face.status === "loaded").map((face) => face.family.replaceAll('"', ""));
  });
}

async function transitionDuration(page: Page): Promise<string> {
  return page.evaluate(() => {
    const probe = document.createElement("div");
    probe.style.transition = "opacity 5s";
    document.body.append(probe);
    const value = getComputedStyle(probe).transitionDuration;
    probe.remove();
    return value;
  });
}

test("Schriften kommen aus der eigenen Auslieferung, ohne Anfrage an fremde Hosts", async ({ page }) => {
  const foreign: string[] = [];
  const ownOrigin = new URL(test.info().project.use.baseURL ?? "http://127.0.0.1:4318").origin;
  const fontResponses: string[] = [];
  page.on("request", (request) => {
    if (!request.url().startsWith(ownOrigin)) foreign.push(request.url());
  });
  page.on("response", (response) => {
    if (response.url().endsWith(".woff2")) fontResponses.push(`${response.status()} ${response.url()}`);
  });

  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  const families = await loadedFamilies(page);

  expect(families).toContain("Inter");
  expect(families).toContain("Nunito");
  expect(fontResponses.length).toBeGreaterThanOrEqual(2);
  for (const response of fontResponses) expect(response).toMatch(new RegExp(`^200 ${ownOrigin}/`));
  expect(foreign).toEqual([]);
});

test("Überschriften erscheinen in Nunito, Fließtext in Inter", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toHaveCSS("font-family", /^Nunito,/);
  await expect(page.locator("body")).toHaveCSS("font-family", /^Inter,/);
});

test("Reduzierte Bewegung schaltet Übergänge ab", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  const duration = await transitionDuration(page);
  expect(duration).toBe("0.001s");
});

test("Ohne Reduzierung bleiben Übergänge erhalten", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("/");
  const duration = await transitionDuration(page);
  expect(duration).toBe("5s");
});

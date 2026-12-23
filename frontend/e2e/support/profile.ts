import type { Page, Route } from "@playwright/test";

const GET = "**/api/v1/operations/person.get_profile";
const UPDATE = "**/api/v1/operations/person.update_profile";

export type StoredProfile = { display_name: string | null; language: string | null };

/**
 * Zustand des Profils, den mehrere Seiten teilen können (neues Fenster = neue Browsersitzung).
 * Die Tests verändern das Profil des festen Test-Principals nicht, denn es gilt für alle parallel laufenden Dateien
 * (eine gespeicherte Sprache würde deren Oberfläche umstellen).
 */
export class FakeProfile {
  updates: { display_name: string; language: string | null }[] = [];
  /** Antworten auf `person.update_profile`; jede wird einmal verbraucht, danach gilt der normale Ablauf. */
  nextUpdates: ((route: Route) => unknown)[] = [];
  loadFails = false;
  loadHangs = false;
  loads = 0;

  constructor(public profile: StoredProfile = { display_name: "Maria Becker", language: null }) {}

  async install(page: Page): Promise<void> {
    await page.route(GET, (route) => {
      this.loads += 1;
      if (this.loadHangs) return;
      if (this.loadFails) return route.fulfill({ status: 500, json: { code: "internal", params: {} } });
      return route.fulfill({ json: this.profile });
    });
    await page.route(UPDATE, (route) => {
      const next = this.nextUpdates.shift();
      if (next) return next(route);
      const body = route.request().postDataJSON() as { display_name: string; language: string | null };
      this.updates.push(body);
      this.profile = { display_name: body.display_name, language: body.language };
      return route.fulfill({ json: this.profile });
    });
  }
}

export function failWith(status: number, body: unknown) {
  return (route: Route) => route.fulfill({ status, json: body });
}

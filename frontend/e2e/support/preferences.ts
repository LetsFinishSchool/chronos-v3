import type { Page, Route } from "@playwright/test";

const OPS = "**/api/v1/operations/";

type Handler = (route: Route) => unknown;
type Channel = "push" | "email";

export const EVENTS = ["appointment.cancelled", "appointment.created", "appointment.updated"];

/**
 * Kanaleinstellungen der Person. Wie bei `FakeProfile` und `FakeTargets` verändern die Tests nicht die Einstellungen
 * des festen Test-Principals, denn er gilt für alle parallel laufenden Dateien.
 */
export class FakePreferences {
  /** Abgeschaltete Kanäle je Ereignis; ohne Eintrag ist alles an (wie in der Datenbank). */
  off = new Map<string, Set<Channel>>();
  calls: { op: string; body: Record<string, unknown> }[] = [];
  /** Antworten je Operation; jede wird einmal verbraucht, danach gilt der normale Ablauf. */
  next = new Map<string, Handler[]>();
  loadFails = false;
  loadHangs = false;

  constructor(public events: string[] = EVENTS) {}

  failNext(op: string, handler: Handler): void {
    this.next.set(op, [...(this.next.get(op) ?? []), handler]);
  }

  setsOf(): Record<string, unknown>[] {
    return this.calls.filter((call) => call.op === "notification_preference.set").map((call) => call.body);
  }

  disable(event: string, channel: Channel): void {
    this.off.set(event, (this.off.get(event) ?? new Set()).add(channel));
  }

  isOn(event: string, channel: Channel): boolean {
    return !this.off.get(event)?.has(channel);
  }

  async install(page: Page): Promise<void> {
    const reply = (op: string, make: (body: Record<string, unknown>) => { status?: number; json: unknown } | "hang") =>
      page.route(OPS + op, (route) => {
        const body = (route.request().postDataJSON() ?? {}) as Record<string, unknown>;
        this.calls.push({ op, body });
        const override = this.next.get(op)?.shift();
        if (override) return override(route);
        const answer = make(body);
        return answer === "hang" ? undefined : route.fulfill(answer);
      });

    await reply("notification_preference.list", () => {
      if (this.loadHangs) return "hang";
      if (this.loadFails) return { status: 500, json: { code: "internal", params: {} } };
      return { json: { events: this.events.map((event) => ({ event, push: this.isOn(event, "push"), email: this.isOn(event, "email") })) } };
    });
    await reply("notification_preference.set", (body) => {
      const event = String(body.event);
      const channel = body.channel as Channel;
      if (body.enabled) this.off.get(event)?.delete(channel);
      else this.disable(event, channel);
      return { json: { event, channel, enabled: body.enabled } };
    });
  }
}

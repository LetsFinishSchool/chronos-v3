import type { Page, Route } from "@playwright/test";

import { FakePreferences } from "./preferences";

const OPS = "**/api/v1/operations/";

/** Ein echter öffentlicher P-256-Schlüssel (65 Bytes, base64url), damit `atob` im Browser ihn lesen kann. */
export const VAPID_KEY = "BEl62iUYgUivxIkv69yViEuiBIa-Ib9-SkvMeAtA3LFgDzkrxZJjSgSnfckjBJuBkr3qBUYIHBQFLXYp5Nksh8U";

export const DEVICE_ENDPOINT = "https://push.example/device-1";

type Handler = (route: Route) => unknown;

/**
 * Zustellziele der Person, die mehrere Seiten teilen können. Die Tests verändern die Ziele des festen Test-Principals
 * nicht, denn er gilt für alle parallel laufenden Dateien (siehe `FakeProfile`).
 */
export class FakeTargets {
  email: string | null;
  confirmed: boolean;
  /** Aufrufe, in der Reihenfolge ihres Eintreffens. */
  calls: { op: string; body: Record<string, unknown> }[] = [];
  /** Abos des Servers: Endpunkt zu Kennung. */
  subscriptions = new Map<string, string>();
  /** Antworten je Operation; jede wird einmal verbraucht, danach gilt der normale Ablauf. */
  next = new Map<string, Handler[]>();
  loadFails = false;
  loadHangs = false;
  /** Die Karte „Meldungen je Ereignis“ steht auf derselben Seite; ohne diese Antworten zeigte jede Seite einen Ladefehler. */
  preferences = new FakePreferences();
  private counter = 0;

  constructor(initial: { email?: string | null; confirmed?: boolean } = {}) {
    this.email = initial.email ?? null;
    this.confirmed = initial.confirmed ?? false;
  }

  failNext(op: string, handler: Handler): void {
    this.next.set(op, [...(this.next.get(op) ?? []), handler]);
  }

  callsOf(op: string): Record<string, unknown>[] {
    return this.calls.filter((call) => call.op === op).map((call) => call.body);
  }

  private state() {
    return { email: this.email, email_confirmed: this.email !== null && this.confirmed, push_count: this.subscriptions.size };
  }

  async install(page: Page): Promise<void> {
    await this.preferences.install(page);
    const reply = (op: string, make: (body: Record<string, unknown>) => { status?: number; json: unknown } | "hang") =>
      page.route(OPS + op, (route) => {
        const body = (route.request().postDataJSON() ?? {}) as Record<string, unknown>;
        this.calls.push({ op, body });
        const override = this.next.get(op)?.shift();
        if (override) return override(route);
        const answer = make(body);
        return answer === "hang" ? undefined : route.fulfill(answer);
      });

    await reply("person.notification_targets", () => {
      if (this.loadHangs) return "hang";
      if (this.loadFails) return { status: 500, json: { code: "internal", params: {} } };
      return { json: this.state() };
    });
    await reply("person.set_email", (body) => {
      this.email = String(body.email);
      this.confirmed = false;
      return { json: this.state() };
    });
    await reply("person.clear_email", () => {
      this.email = null;
      this.confirmed = false;
      return { json: this.state() };
    });
    await reply("person.request_email_confirmation", () => ({ json: this.state() }));
    await reply("push_subscription.add", (body) => {
      const endpoint = String(body.endpoint);
      const id = this.subscriptions.get(endpoint) ?? `sub-${++this.counter}`;
      this.subscriptions.set(endpoint, id);
      return { json: { id } };
    });
    await reply("push_subscription.find", (body) => ({ json: { id: this.subscriptions.get(String(body.endpoint)) ?? null } }));
    await reply("push_subscription.remove", (body) => {
      for (const [endpoint, id] of this.subscriptions) if (id === body.id) this.subscriptions.delete(endpoint);
      return { json: { id: body.id } };
    });
  }
}

export function validation(field: string, reason: string, extra: Record<string, string> = {}) {
  return (route: Route) => route.fulfill({ status: 422, json: { code: "validation_error", params: { field, reason, ...extra } } });
}

export function serverError(route: Route) {
  return route.fulfill({ status: 500, json: { code: "internal", params: {} } });
}

export type PushMock = {
  /** Browser kennt Service Worker, PushManager und Notification. Standard: ja. */
  supported?: boolean;
  /** `Notification.permission` beim Laden. Standard: `default`. */
  permission?: NotificationPermission;
  /** Was der Browser auf die Berechtigungsfrage antwortet. Standard: `granted`. */
  answer?: NotificationPermission;
  /** Das Gerät hat schon ein Abo beim Push-Dienst. */
  subscribed?: boolean;
  /** `subscribe` scheitert. */
  subscribeFails?: boolean;
  ios?: { standalone: boolean };
};

declare global {
  interface Window {
    __push: { subscribeCalls: { userVisibleOnly: boolean; key: number[] }[]; unsubscribed: number; asked: number; subscribed: boolean };
  }
}

/** Ersetzt die Push-Teile des Browsers, denn Chromium erreicht im Test keinen echten Push-Dienst. */
export async function mockPush(page: Page, options: PushMock = {}): Promise<void> {
  await page.addInitScript(
    ({ supported, permission, answer, subscribed, subscribeFails, ios, endpoint }) => {
      const state = { subscribeCalls: [] as { userVisibleOnly: boolean; key: number[] }[], unsubscribed: 0, asked: 0, subscribed };
      window.__push = state;
      let current = permission;
      if (ios) {
        Object.defineProperty(navigator, "userAgent", { value: "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15", configurable: true });
        Object.defineProperty(navigator, "maxTouchPoints", { value: 5, configurable: true });
        if (ios.standalone) Object.defineProperty(navigator, "standalone", { value: true, configurable: true });
      }
      if (!supported) {
        Reflect.deleteProperty(window, "PushManager");
        return;
      }
      const subscription = {
        endpoint,
        toJSON: () => ({ endpoint, keys: { p256dh: "BPublicKey", auth: "authSecret" } }),
        unsubscribe: async () => {
          state.unsubscribed += 1;
          state.subscribed = false;
          return true;
        },
      };
      const pushManager = {
        getSubscription: async () => (state.subscribed ? subscription : null),
        subscribe: async (opts: { userVisibleOnly: boolean; applicationServerKey: ArrayBuffer }) => {
          state.subscribeCalls.push({ userVisibleOnly: opts.userVisibleOnly, key: Array.from(new Uint8Array(opts.applicationServerKey)) });
          if (subscribeFails) throw new DOMException("push service unavailable", "AbortError");
          state.subscribed = true;
          return subscription;
        },
      };
      Object.defineProperty(navigator, "serviceWorker", {
        value: { ready: Promise.resolve({ pushManager }), register: async () => ({}), getRegistration: async () => ({}) },
        configurable: true,
      });
      Object.defineProperty(Notification, "permission", { get: () => current, configurable: true });
      Object.defineProperty(Notification, "requestPermission", {
        value: async () => {
          state.asked += 1;
          current = answer;
          return answer;
        },
        configurable: true,
      });
    },
    {
      supported: options.supported ?? true,
      permission: options.permission ?? "default",
      answer: options.answer ?? "granted",
      subscribed: options.subscribed ?? false,
      subscribeFails: options.subscribeFails ?? false,
      ios: options.ios,
      endpoint: DEVICE_ENDPOINT,
    },
  );
}

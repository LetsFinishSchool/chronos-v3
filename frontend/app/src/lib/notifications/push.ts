import { getInstance } from "@chronos/api";
import { addSubscription, findSubscription, removeSubscription } from "./api";

/** Der Teil des Browsers, den Push braucht; Tests setzen eine Nachbildung ein. */
export interface PushBrowser {
  userAgent: string;
  maxTouchPoints: number;
  /** Läuft die Seite als installierte App (Startbildschirm)? */
  standalone: boolean;
  /** `undefined`, wenn dem Browser Service Worker, PushManager oder Notification fehlen. */
  api?: {
    ready(): Promise<{ pushManager: PushManagerLike }>;
    permission(): NotificationPermission;
    requestPermission(): Promise<NotificationPermission>;
  };
}

export interface PushSubscriptionLike {
  endpoint: string;
  toJSON(): { keys?: Record<string, string> };
  unsubscribe(): Promise<boolean>;
}

export interface PushManagerLike {
  getSubscription(): Promise<PushSubscriptionLike | null>;
  subscribe(options: { userVisibleOnly: boolean; applicationServerKey: BufferSource }): Promise<PushSubscriptionLike>;
}

/** So lange wartet die Seite auf einen Service Worker, der nie bereit wird (Registrierung gescheitert oder gesperrt). */
export const READY_TIMEOUT_MS = 4000;

export function browserPush(): PushBrowser {
  const hasApi = "serviceWorker" in navigator && "PushManager" in window && "Notification" in window;
  return {
    userAgent: navigator.userAgent,
    maxTouchPoints: navigator.maxTouchPoints,
    standalone: window.matchMedia("(display-mode: standalone)").matches || (navigator as { standalone?: boolean }).standalone === true,
    api: hasApi
      ? {
          ready: () => navigator.serviceWorker.ready,
          permission: () => Notification.permission,
          requestPermission: () => Notification.requestPermission(),
        }
      : undefined,
  };
}

// iPadOS meldet sich als Mac; nur Touch verrät es.
function isIos({ userAgent, maxTouchPoints }: PushBrowser): boolean {
  return /iPhone|iPad|iPod/.test(userAgent) || (/Macintosh/.test(userAgent) && maxTouchPoints > 1);
}

export type PushState =
  | { kind: "unsupported" }
  | { kind: "ios-install" }
  | { kind: "denied" }
  | { kind: "active"; subscriptionId: string }
  | { kind: "off" };

async function withTimeout<T>(promise: Promise<T>, ms: number): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([promise, new Promise<never>((_, reject) => (timer = setTimeout(() => reject(new Error("timeout")), ms)))]);
  } finally {
    clearTimeout(timer);
  }
}

async function manager(browser: PushBrowser): Promise<PushManagerLike> {
  const api = browser.api;
  if (!api) throw new Error("push unsupported");
  return (await withTimeout(api.ready(), READY_TIMEOUT_MS)).pushManager;
}

/**
 * Der Zustand dieses Geräts. iOS im Browser-Tab zuerst: Dort fehlt die API nur, weil die App nicht installiert ist.
 * Wirft, wenn der Service Worker nicht bereit wird oder der Server nicht antwortet.
 */
export async function detectPush(browser: PushBrowser = browserPush()): Promise<PushState> {
  if (isIos(browser) && !browser.standalone) return { kind: "ios-install" };
  if (!browser.api) return { kind: "unsupported" };
  if (browser.api.permission() === "denied") return { kind: "denied" };
  const subscription = await (await manager(browser)).getSubscription();
  if (!subscription) return { kind: "off" };
  const id = await findSubscription(subscription.endpoint);
  return id ? { kind: "active", subscriptionId: id } : { kind: "off" };
}

export type EnableResult =
  | { kind: "enabled"; subscriptionId: string }
  | { kind: "denied" }
  // Die Person hat die Browser-Abfrage zurückgenommen: kein Fehler, die Karte bleibt unverändert.
  | { kind: "dismissed" }
  | { kind: "limit-reached" }
  | { kind: "failed" };

function applicationServerKey(key: string): Uint8Array<ArrayBuffer> {
  const padded = key.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(key.length / 4) * 4, "=");
  const raw = atob(padded);
  return Uint8Array.from(raw, (char) => char.charCodeAt(0));
}

/** Nur aus einem Klick aufrufen: `requestPermission` steht vor jedem `await`, weil Browser (iOS) eine Benutzeraktion verlangen. */
export async function enablePush(browser: PushBrowser = browserPush()): Promise<EnableResult> {
  const api = browser.api;
  if (!api) return { kind: "failed" };
  try {
    const permission = await api.requestPermission();
    if (permission === "denied") return { kind: "denied" };
    if (permission !== "granted") return { kind: "dismissed" };
    const { vapidPublicKey } = await getInstance();
    if (!vapidPublicKey) return { kind: "failed" };
    const push = await manager(browser);
    const subscription = await push.subscribe({ userVisibleOnly: true, applicationServerKey: applicationServerKey(vapidPublicKey) });
    const keys = subscription.toJSON().keys;
    const added = keys?.p256dh && keys.auth ? await addSubscription({ endpoint: subscription.endpoint, p256dh: keys.p256dh, auth: keys.auth }) : undefined;
    if (added?.kind === "added") return { kind: "enabled", subscriptionId: added.id };
    // Ein Abo, das der Server nicht kennt, würde nur Rauschen beim Push-Dienst erzeugen.
    await subscription.unsubscribe().catch(() => false);
    return added?.kind === "limit-reached" ? { kind: "limit-reached" } : { kind: "failed" };
  } catch {
    return { kind: "failed" };
  }
}

/**
 * Erst der Server, dann der Browser: Scheitert der Server, bleibt das Abo samt Kennung für einen neuen Versuch erhalten.
 * Scheitert danach nur `unsubscribe`, ist das Gerät für Chronos schon abgemeldet und der Rest harmlos.
 */
export async function disablePush(subscriptionId: string, browser: PushBrowser = browserPush()): Promise<"removed" | "failed"> {
  const removed = await removeSubscription(subscriptionId);
  if (removed.kind !== "removed") return "failed";
  try {
    const subscription = await (await manager(browser)).getSubscription();
    await subscription?.unsubscribe();
  } catch {
    // siehe oben
  }
  return "removed";
}

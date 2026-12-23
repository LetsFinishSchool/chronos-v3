import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";

type Handler = (event: Record<string, unknown>) => void;

const ORIGIN = "https://chronos.example";
const source = (name: string) => readFileSync(new URL(`../../../static/${name}`, import.meta.url), "utf8");

function worker(windows: { url: string; focus: () => unknown }[] = []) {
  const handlers = new Map<string, Handler>();
  const showNotification = vi.fn().mockResolvedValue(undefined);
  const openWindow = vi.fn().mockResolvedValue(undefined);
  const self: Record<string, unknown> = {
    location: { origin: ORIGIN },
    navigator: { languages: ["de-DE"] },
    registration: { showNotification },
    clients: { matchAll: vi.fn().mockResolvedValue(windows), openWindow, claim: vi.fn() },
    addEventListener: (type: string, handler: Handler) => handlers.set(type, handler),
  };
  const importScripts = () => new Function("self", source("sw-core.js"))(self);
  new Function("self", "importScripts", "caches", "fetch", source("sw.js"))(self, importScripts, {}, vi.fn());
  const dispatch = async (type: string, event: Record<string, unknown>) => {
    const pending: Promise<unknown>[] = [];
    handlers.get(type)!({ ...event, waitUntil: (p: Promise<unknown>) => pending.push(p) });
    await Promise.all(pending);
  };
  return { dispatch, showNotification, openWindow };
}

const pushEvent = (text: string | null) => ({ data: text === null ? null : { text: () => text } });

describe("push", () => {
  it("zeigt Titel, Text und Adresse einer gültigen Nutzlast", async () => {
    const { dispatch, showNotification } = worker();
    await dispatch("push", pushEvent(JSON.stringify({ title: "Probe", body: "18 Uhr", url: "/termine/1" })));
    expect(showNotification).toHaveBeenCalledWith("Probe", { body: "18 Uhr", data: { url: "/termine/1" } });
  });

  it("zeigt den generischen Text auch, wenn data.text() wirft", async () => {
    const { dispatch, showNotification } = worker();
    await dispatch("push", {
      data: {
        text: () => {
          throw new Error("nicht dekodierbar");
        },
      },
    });
    expect(showNotification).toHaveBeenCalledWith("Chronos", { body: "Es gibt Neuigkeiten in Chronos.", data: { url: "/" } });
  });

  it.each([null, "", "{kaputt"])("zeigt bei Nutzlast %j den generischen Text statt eines Fehlers", async (text) => {
    const { dispatch, showNotification } = worker();
    await dispatch("push", pushEvent(text));
    expect(showNotification).toHaveBeenCalledWith("Chronos", { body: "Es gibt Neuigkeiten in Chronos.", data: { url: "/" } });
  });
});

describe("notificationclick", () => {
  const click = (url: unknown) => ({ notification: { close: vi.fn(), data: { url } } });

  it("öffnet bei fremder Adresse /", async () => {
    const { dispatch, openWindow } = worker();
    await dispatch("notificationclick", click("https://evil.example/x"));
    expect(openWindow).toHaveBeenCalledWith(`${ORIGIN}/`);
  });

  it("öffnet die Seite der gleichen Herkunft, wenn kein Fenster auf ihr steht", async () => {
    const { dispatch, openWindow } = worker();
    await dispatch("notificationclick", click("/termine/7"));
    expect(openWindow).toHaveBeenCalledWith(`${ORIGIN}/termine/7`);
  });

  it("fokussiert ein offenes Fenster auf der Adresse", async () => {
    const focus = vi.fn();
    const { dispatch, openWindow } = worker([{ url: `${ORIGIN}/termine/7`, focus }]);
    await dispatch("notificationclick", click("/termine/7"));
    expect(focus).toHaveBeenCalled();
    expect(openWindow).not.toHaveBeenCalled();
  });
});

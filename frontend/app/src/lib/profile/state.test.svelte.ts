import { describe, expect, it, vi } from "vitest";
import type { Profile, UpdateProfileResult } from "./api";
import { createProfileState } from "./state.svelte";

function setup(overrides: { get?: () => Promise<Profile>; update?: (name: string, language: string | null) => Promise<UpdateProfileResult> } = {}) {
  const applyLanguage = vi.fn();
  const get = vi.fn(overrides.get ?? (() => Promise.resolve({ displayName: "Maria", language: "en" })));
  const update = vi.fn(
    overrides.update ?? ((name: string, language: string | null) => Promise.resolve<UpdateProfileResult>({ kind: "saved", profile: { displayName: name, language } })),
  );
  return { store: createProfileState({ get, update, applyLanguage }), get, update, applyLanguage };
}

describe("Profilzustand", () => {
  it("lädt beim Start einmal und wendet die gespeicherte Sprache an", async () => {
    const { store, get, applyLanguage } = setup();
    store.start();
    store.start();
    await store.load();
    expect(get).toHaveBeenCalledTimes(1);
    expect(store.state).toMatchObject({ status: "ready", displayName: "Maria", language: "en" });
    expect(applyLanguage).toHaveBeenCalledWith("en", { fromStorage: true });
  });

  it("meldet einen Ladefehler nur im Status", async () => {
    const { store, applyLanguage } = setup({ get: () => Promise.reject(new Error("offline")) });
    await store.load();
    expect(store.state.status).toBe("error");
    expect(applyLanguage).not.toHaveBeenCalled();
  });

  it("lädt nach einem Fehler erneut", async () => {
    const get = vi.fn().mockRejectedValueOnce(new Error("x")).mockResolvedValueOnce({ displayName: "Maria", language: null });
    const { store } = setup({ get });
    await store.load();
    await store.load();
    expect(store.state).toMatchObject({ status: "ready", displayName: "Maria" });
  });

  it("zeigt nach dem Speichern den neuen Namen und die neue Sprache", async () => {
    const { store, applyLanguage } = setup();
    await store.load();
    const result = await store.save("Maria B.", null);
    expect(result.kind).toBe("saved");
    expect(store.state).toMatchObject({ displayName: "Maria B.", language: null });
    expect(applyLanguage).toHaveBeenLastCalledWith(null, { fromStorage: false });
  });

  it("lässt den Zustand bei einem Fehler unverändert", async () => {
    const { store, applyLanguage } = setup({ update: () => Promise.resolve({ kind: "failed" }) });
    await store.load();
    applyLanguage.mockClear();
    expect((await store.save("Neu", "de")).kind).toBe("failed");
    expect(store.state).toMatchObject({ displayName: "Maria", language: "en" });
    expect(applyLanguage).not.toHaveBeenCalled();
  });

  it("verwirft eine Ladeantwort, die vor dem Speichern abgeschickt wurde", async () => {
    let resolveGet: (profile: Profile) => void = () => {};
    const { store } = setup({ get: () => new Promise((resolve) => (resolveGet = resolve)) });
    const loading = store.load();
    await store.save("Neu", "de");
    resolveGet({ displayName: "Alt", language: "en" });
    await loading;
    expect(store.state).toMatchObject({ displayName: "Neu", language: "de", status: "ready" });
  });

  it("lässt ein bekanntes Profil bei erneutem Laden und Ladefehler stehen", async () => {
    const get = vi.fn().mockResolvedValueOnce({ displayName: "Maria", language: null }).mockRejectedValueOnce(new Error("x"));
    const { store } = setup({ get });
    await store.load();
    const reload = store.load();
    expect(store.state.status).toBe("ready");
    await reload;
    expect(store.state).toMatchObject({ status: "ready", displayName: "Maria" });
  });
});

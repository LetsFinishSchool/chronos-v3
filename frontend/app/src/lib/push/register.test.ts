import { describe, expect, it, vi } from "vitest";
import { registerServiceWorker } from "./register";

describe("registerServiceWorker", () => {
  it("registriert /sw.js mit Geltungsbereich /", async () => {
    const registration = {} as ServiceWorkerRegistration;
    const register = vi.fn().mockResolvedValue(registration);
    const result = await registerServiceWorker({ serviceWorker: { register } } as unknown as Navigator);
    expect(result).toBe(registration);
    expect(register).toHaveBeenCalledWith("/sw.js", { scope: "/" });
  });

  it("tut nichts ohne Service-Worker-Unterstützung", async () => {
    expect(await registerServiceWorker({} as unknown as Navigator)).toBeNull();
    expect(await registerServiceWorker(undefined)).toBeNull();
  });

  it("verschluckt Fehler der Registrierung", async () => {
    const register = vi.fn().mockRejectedValue(new Error("SecurityError"));
    expect(await registerServiceWorker({ serviceWorker: { register } } as unknown as Navigator)).toBeNull();
  });
});

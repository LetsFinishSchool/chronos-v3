import { ApiError, GuestNameError, type GuestClient, type GuestSession } from "@chronos/api";
import { describe, expect, it, vi } from "vitest";
import { createGuestFlow, type GuestPage } from "./flow.svelte";

const NEEDS_NAME: GuestSession = { state: "needs_name", kind: "appointment", title: "Leiterrunde", guestsOnly: true };

function setup(page: GuestPage, hash: string, client: Partial<GuestClient>, copyText?: (text: string) => Promise<void>) {
  const history = { replaceState: vi.fn() };
  const location = { hash, pathname: "/gast/", search: "", origin: "https://chronos.example" };
  const full: GuestClient = {
    session: vi.fn().mockResolvedValue(NEEDS_NAME),
    returnWithToken: vi.fn().mockResolvedValue(undefined),
    newReturnLink: vi.fn().mockResolvedValue("neu"),
    ...client,
  };
  return { flow: createGuestFlow(page, { client: full, location, history, copyText }), history, client: full };
}

describe("Einstieg", () => {
  it("entfernt das Fragment sofort beim Erzeugen und tauscht den Token", async () => {
    const { flow, history, client } = setup("entry", "#tok", {});
    expect(history.replaceState).toHaveBeenCalledExactlyOnceWith(null, "", "/gast/");
    expect(flow.view.name).toBe("loading");
    await flow.start();
    expect(client.session).toHaveBeenCalledExactlyOnceWith("tok");
    expect(flow.view).toMatchObject({ name: "name", link: { title: "Leiterrunde" }, canGoBack: false });
  });

  it("zeigt ohne Token die Seite „Link ungültig“, ohne den Server zu fragen", async () => {
    const { flow, client } = setup("entry", "", {});
    await flow.start();
    expect(flow.view.name).toBe("invalid");
    expect(client.session).not.toHaveBeenCalled();
  });

  it("zeigt für unbekannt, widerrufen und abgelaufen dieselbe Seite", async () => {
    const { flow } = setup("entry", "#tok", { session: vi.fn().mockRejectedValue(new ApiError("not_found", 404)) });
    await flow.start();
    expect(flow.view.name).toBe("invalid");
  });

  it("trennt Netzfehler davon und erlaubt erneutes Versuchen mit demselben Token", async () => {
    const session = vi.fn().mockRejectedValueOnce(new ApiError("network")).mockResolvedValueOnce(NEEDS_NAME);
    const { flow } = setup("entry", "#tok", { session });
    await flow.start();
    expect(flow.view.name).toBe("unavailable");
    await flow.start();
    expect(session).toHaveBeenLastCalledWith("tok");
    expect(flow.view.name).toBe("name");
  });

  it("geht bei gültigem Cookie sofort zu „bereit“, ohne Rückkehr-Link", async () => {
    const { flow } = setup("entry", "#tok", { session: vi.fn().mockResolvedValue({ state: "ready" }) });
    await flow.start();
    expect(flow.view.name).toBe("ready");
    expect(flow.returnUrl).toBeUndefined();
  });
});

describe("Namensschritt", () => {
  it("verlangt einen Namen und fragt den Server dann nicht", async () => {
    const { flow, client } = setup("entry", "#tok", {});
    await flow.start();
    flow.name = "   ";
    await flow.submit();
    expect(flow.problem).toBe("empty");
    expect(client.session).toHaveBeenCalledTimes(1);
    flow.name = "A";
    expect(flow.problem).toBeUndefined();
  });

  it("lehnt einen zu langen Namen ab", async () => {
    const { flow } = setup("entry", "#tok", {});
    await flow.start();
    flow.name = "a".repeat(65);
    await flow.submit();
    expect(flow.problem).toBe("too_long");
  });

  it("speichert den getrimmten Namen und hält den Rückkehr-Link nur im Zustand", async () => {
    const session = vi.fn().mockResolvedValueOnce(NEEDS_NAME).mockResolvedValueOnce({ state: "ready", returnToken: "rt" });
    const { flow } = setup("entry", "#tok", { session });
    await flow.start();
    flow.name = "  Anna Berg ";
    await flow.submit();
    expect(session).toHaveBeenLastCalledWith("tok", "Anna Berg");
    expect(flow.view.name).toBe("ready");
    expect(flow.returnUrl).toBe("https://chronos.example/gast/zurueck#rt");
  });

  it("übernimmt die Ablehnung des Namens durch den Server", async () => {
    const session = vi.fn().mockResolvedValueOnce(NEEDS_NAME).mockRejectedValueOnce(new GuestNameError("too_long"));
    const { flow } = setup("entry", "#tok", { session });
    await flow.start();
    flow.name = "Anna";
    await flow.submit();
    expect(flow.problem).toBe("too_long");
    expect(flow.view.name).toBe("name");
  });

  it("zeigt bei einem Fehler beim Speichern eine Meldung und behält den Namen", async () => {
    const session = vi.fn().mockResolvedValueOnce(NEEDS_NAME).mockRejectedValueOnce(new ApiError("internal", 500));
    const { flow } = setup("entry", "#tok", { session });
    await flow.start();
    flow.name = "Anna";
    await flow.submit();
    expect(flow.saveFailed).toBe(true);
    expect(flow.name).toBe("Anna");
    expect(flow.saving).toBe(false);
  });

  it("wechselt zu „Link ungültig“, wenn der Link beim Speichern widerrufen wurde", async () => {
    const session = vi.fn().mockResolvedValueOnce(NEEDS_NAME).mockRejectedValueOnce(new ApiError("not_found", 404));
    const { flow } = setup("entry", "#tok", { session });
    await flow.start();
    flow.name = "Anna";
    await flow.submit();
    expect(flow.view.name).toBe("invalid");
  });
});

describe("Beitrittsseite", () => {
  const team = (guestsOnly: boolean): GuestSession => ({ state: "needs_name", kind: "team", title: "Jugendkreis", guestsOnly });

  it("zeigt bei einem Wurzel-Team erst die Wahl und dann den Namen mit „Zurück“", async () => {
    const { flow } = setup("join", "#tok", { session: vi.fn().mockResolvedValue(team(false)) });
    await flow.start();
    expect(flow.view.name).toBe("choice");
    flow.continueAsGuest();
    expect(flow.view).toMatchObject({ name: "name", canGoBack: true });
    flow.goBack();
    expect(flow.view.name).toBe("choice");
  });

  it("überspringt die Wahl bei einem Unter-Team (nur Gäste)", async () => {
    const { flow } = setup("join", "#tok", { session: vi.fn().mockResolvedValue(team(true)) });
    await flow.start();
    expect(flow.view).toMatchObject({ name: "name", canGoBack: false });
  });

  it("zeigt auf /gast auch bei einem Wurzel-Team gleich den Namen", async () => {
    const { flow } = setup("entry", "#tok", { session: vi.fn().mockResolvedValue(team(false)) });
    await flow.start();
    expect(flow.view.name).toBe("name");
  });
});

describe("Rückkehr-Seite", () => {
  it("tauscht den Rückkehr-Token und meldet „bereit“", async () => {
    const { flow, client, history } = setup("return", "#rt", {});
    expect(history.replaceState).toHaveBeenCalledOnce();
    await flow.start();
    expect(client.returnWithToken).toHaveBeenCalledExactlyOnceWith("rt");
    expect(client.session).not.toHaveBeenCalled();
    expect(flow.view.name).toBe("ready");
  });

  it("zeigt „Link ungültig“, wenn der Rückkehr-Link ersetzt wurde", async () => {
    const { flow } = setup("return", "#rt", { returnWithToken: vi.fn().mockRejectedValue(new ApiError("not_found", 404)) });
    await flow.start();
    expect(flow.view.name).toBe("invalid");
  });
});

describe("Rückkehr-Link", () => {
  async function ready(copyText?: (text: string) => Promise<void>, extra: Partial<GuestClient> = {}) {
    const session = vi.fn().mockResolvedValueOnce(NEEDS_NAME).mockResolvedValueOnce({ state: "ready", returnToken: "rt" });
    const made = setup("entry", "#tok", { session, ...extra }, copyText);
    await made.flow.start();
    made.flow.name = "Anna";
    await made.flow.submit();
    return made;
  }

  it("kopiert die Adresse und meldet es", async () => {
    const copyText = vi.fn().mockResolvedValue(undefined);
    const { flow } = await ready(copyText);
    await flow.copyReturnLink();
    expect(copyText).toHaveBeenCalledExactlyOnceWith("https://chronos.example/gast/zurueck#rt");
    expect(flow.copy).toBe("copied");
  });

  it("meldet, wenn Kopieren scheitert", async () => {
    const { flow } = await ready(vi.fn().mockRejectedValue(new Error("verweigert")));
    await flow.copyReturnLink();
    expect(flow.copy).toBe("failed");
  });

  it("ersetzt den Link und setzt die Kopiermeldung zurück", async () => {
    const { flow, client } = await ready(vi.fn().mockResolvedValue(undefined));
    await flow.copyReturnLink();
    await flow.renewReturnLink();
    expect(client.newReturnLink).toHaveBeenCalledOnce();
    expect(flow.returnUrl).toBe("https://chronos.example/gast/zurueck#neu");
    expect(flow.copy).toBe("idle");
  });

  it("behält den alten Link, wenn das Erzeugen scheitert", async () => {
    const { flow } = await ready(undefined, { newReturnLink: vi.fn().mockRejectedValue(new ApiError("network")) });
    await flow.renewReturnLink();
    expect(flow.renewFailed).toBe(true);
    expect(flow.returnUrl).toBe("https://chronos.example/gast/zurueck#rt");
  });
});

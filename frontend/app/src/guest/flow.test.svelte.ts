import { ApiError, createJoinStash, GuestNameError, type GuestClient, type GuestSession, type JoinClient, type StashStore } from "@chronos/api";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createGuestFlow, REDIRECT_DELAY_MS, type GuestPage } from "./flow.svelte";

const NEEDS_NAME: GuestSession = { state: "needs_name", kind: "appointment", title: "Leiterrunde", guestsOnly: true };

function memoryStore(initial?: string): StashStore & { data: Map<string, string> } {
  const data = new Map<string, string>(initial === undefined ? [] : [["chronos.join-token", JSON.stringify({ token: initial, at: Date.now() })]]);
  return { data, getItem: (key) => data.get(key) ?? null, setItem: (key, value) => void data.set(key, value), removeItem: (key) => void data.delete(key) };
}

type Extras = { join?: Partial<JoinClient>; store?: ReturnType<typeof memoryStore> };

function setup(page: GuestPage, hash: string, client: Partial<GuestClient>, copyText?: (text: string) => Promise<void>, extras: Extras = {}) {
  const history = { replaceState: vi.fn() };
  const location = { hash, pathname: "/gast/", search: "", origin: "https://chronos.example" };
  const full: GuestClient = {
    session: vi.fn().mockResolvedValue(NEEDS_NAME),
    returnWithToken: vi.fn().mockResolvedValue(undefined),
    newReturnLink: vi.fn().mockResolvedValue("neu"),
    ...client,
  };
  const join: JoinClient = {
    account: vi.fn().mockResolvedValue({ signedIn: false }),
    preview: vi.fn().mockResolvedValue({ teamName: "Jugendkreis", guestsOnly: false }),
    redeem: vi.fn().mockResolvedValue({ teamId: "t-1", joined: true }),
    ...extras.join,
  };
  const store = extras.store ?? memoryStore();
  const navigate = vi.fn();
  const flow = createGuestFlow(page, { client: full, location, history, copyText, join, stash: createJoinStash(store), navigate, redirectDelayMs: 10 });
  return { flow, history, client: full, join, store, navigate };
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

describe("Beitritt mit Konto", () => {
  afterEach(() => vi.useRealTimers());

  const rootTeam = { session: vi.fn().mockResolvedValue({ state: "needs_name", kind: "team", title: "Jugendkreis", guestsOnly: false }) };
  const signedIn = { account: vi.fn().mockResolvedValue({ signedIn: true, name: "Anna Albrecht" }) };

  it("legt das Token vor der Anmeldung ab und leitet mit Rückkehrziel weiter", async () => {
    const { flow, store, navigate } = setup("join", "#tok", rootTeam);
    await flow.start();
    flow.continueWithAccount();
    expect(flow.leaving).toBe(true);
    expect(navigate).toHaveBeenCalledExactlyOnceWith("/auth/login?return_to=%2Fbeitreten");
    expect(store.data.size).toBe(1);
    flow.continueWithAccount();
    expect(navigate).toHaveBeenCalledOnce();
  });

  it("gibt nach der Rückkehr aus dem Verlauf die Knöpfe frei und leert den Speicher", async () => {
    const { flow, store } = setup("join", "#tok", rootTeam);
    await flow.start();
    flow.continueWithAccount();
    flow.resume();
    expect(flow.leaving).toBe(false);
    expect(store.data.size).toBe(0);
  });

  it("holt das Token nach der Anmeldung aus dem Speicher und löscht es dort sofort", async () => {
    const store = memoryStore("tok");
    const { flow, join } = setup("join", "", {}, undefined, { store, join: signedIn });
    expect(store.data.size).toBe(0);
    await flow.start();
    expect(join.preview).toHaveBeenCalledExactlyOnceWith("tok");
    expect(flow.view).toMatchObject({ name: "account", accountName: "Anna Albrecht", link: { title: "Jugendkreis" } });
  });

  it("bevorzugt ein Token im Link und leert den Speicher trotzdem", async () => {
    const store = memoryStore("alt");
    const { flow, join } = setup("join", "#neu", {}, undefined, { store, join: signedIn });
    await flow.start();
    expect(join.preview).toHaveBeenCalledExactlyOnceWith("neu");
    expect(store.data.size).toBe(0);
  });

  it("zeigt ohne Anmeldung nach der Rückkehr wieder die Wahl", async () => {
    const { flow } = setup("join", "", rootTeam, undefined, { store: memoryStore("tok") });
    await flow.start();
    expect(flow.view.name).toBe("choice");
  });

  it("rührt den Speicher auf den anderen Gastseiten nicht an", async () => {
    const store = memoryStore("tok");
    const { flow } = setup("entry", "#x", {}, undefined, { store });
    await flow.start();
    expect(store.data.size).toBe(1);
  });

  it("tritt mit einer Interaktion bei und leitet nach der Meldung zur Team-Seite", async () => {
    vi.useFakeTimers();
    const { flow, join, navigate } = setup("join", "#tok", {}, undefined, { join: signedIn });
    await flow.start();
    await flow.joinTeam();
    expect(join.redeem).toHaveBeenCalledExactlyOnceWith("tok");
    expect(flow.view).toMatchObject({ name: "joined", teamId: "t-1", alreadyMember: false });
    expect(navigate).not.toHaveBeenCalled();
    vi.advanceTimersByTime(REDIRECT_DELAY_MS);
    expect(navigate).toHaveBeenCalledExactlyOnceWith("/teams/t-1");
  });

  it("zeigt „schon Mitglied“ ohne Weiterleitung", async () => {
    vi.useFakeTimers();
    const redeem = vi.fn().mockResolvedValue({ teamId: "t-1", joined: false });
    const { flow, navigate } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    await flow.joinTeam();
    expect(flow.view).toMatchObject({ name: "joined", alreadyMember: true });
    vi.advanceTimersByTime(60_000);
    expect(navigate).not.toHaveBeenCalled();
  });

  it("tritt nicht zweimal bei, wenn der Knopf doppelt gedrückt wird", async () => {
    let resolve!: (value: { teamId: string; joined: boolean }) => void;
    const redeem = vi.fn().mockReturnValue(new Promise((r) => (resolve = r)));
    const { flow } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    const first = flow.joinTeam();
    await flow.joinTeam();
    expect(flow.joining).toBe(true);
    resolve({ teamId: "t-1", joined: true });
    await first;
    expect(redeem).toHaveBeenCalledOnce();
  });

  it("zeigt bei einem Unter-Team schon nach der Vorschau nur den Gast-Weg", async () => {
    const preview = vi.fn().mockResolvedValue({ teamName: "Bezirk Nord", guestsOnly: true });
    const { flow, join } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, preview } });
    await flow.start();
    expect(flow.view).toMatchObject({ name: "denied", link: { title: "Bezirk Nord" } });
    await flow.joinTeam();
    expect(join.redeem).not.toHaveBeenCalled();
    flow.continueAsGuest();
    expect(flow.view).toMatchObject({ name: "name", canGoBack: false, link: { guestsOnly: true } });
  });

  it("behandelt die Ablehnung durch den Server wie das Unter-Team", async () => {
    const redeem = vi.fn().mockRejectedValue(new ApiError("validation_error", 422, { params: { field: "token", reason: "guests_only" } }));
    const { flow } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    await flow.joinTeam();
    expect(flow.view.name).toBe("denied");
  });

  it("zeigt „Link ungültig“, wenn der Link während des Beitritts widerrufen wird", async () => {
    const redeem = vi.fn().mockRejectedValue(new ApiError("not_found", 404));
    const { flow } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    await flow.joinTeam();
    expect(flow.view.name).toBe("invalid");
  });

  it("meldet Netzfehler beim Beitritt und erlaubt einen neuen Versuch", async () => {
    const redeem = vi.fn().mockRejectedValueOnce(new ApiError("network")).mockResolvedValueOnce({ teamId: "t-1", joined: true });
    const { flow } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    await flow.joinTeam();
    expect(flow.view.name).toBe("account");
    expect(flow.joinFailed).toBe(true);
    await flow.joinTeam();
    expect(flow.joinFailed).toBe(false);
    expect(flow.view.name).toBe("joined");
  });

  it("geht bei abgelaufener Sitzung zurück zur Wahl", async () => {
    const redeem = vi.fn().mockRejectedValue(new ApiError("unauthenticated", 401));
    const { flow } = setup("join", "#tok", {}, undefined, { join: { ...signedIn, redeem } });
    await flow.start();
    await flow.joinTeam();
    expect(flow.view).toMatchObject({ name: "choice", link: { title: "Jugendkreis" } });
  });

  it("trennt bei der Vorschau ungültige Links von Netzfehlern", async () => {
    const gone = setup("join", "#tok", {}, undefined, { join: { ...signedIn, preview: vi.fn().mockRejectedValue(new ApiError("not_found", 404)) } });
    await gone.flow.start();
    expect(gone.flow.view.name).toBe("invalid");
    const down = setup("join", "#tok", {}, undefined, { join: { ...signedIn, preview: vi.fn().mockRejectedValue(new ApiError("network")) } });
    await down.flow.start();
    expect(down.flow.view.name).toBe("unavailable");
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

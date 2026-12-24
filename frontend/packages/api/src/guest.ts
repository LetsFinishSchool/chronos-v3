import { apiError, ApiError, CLIENT_ERROR_CODES, type CallOptions, type Fetch } from "./client.js";

/** Höchstlänge eines Gastnamens in Unicode-Zeichen (`PERSON_NAME_MAX_CHARS` im Server). */
export const GUEST_NAME_MAX_CHARS = 64;

/** Seite des Rückkehr-Links; das Token steht im Fragment (ADR-007). */
export const GUEST_RETURN_PATH = "/gast/zurueck";

export type GuestLinkKind = "team" | "appointment";

export type GuestSession =
  | { state: "needs_name"; kind: GuestLinkKind; title: string; guestsOnly: boolean }
  /** `returnToken` nur direkt nach dem Speichern des Namens, sonst `undefined`. */
  | { state: "ready"; returnToken?: string };

/** Fehler der Gast-Seiten; widerrufen, abgelaufen und unbekannt sind absichtlich nicht unterscheidbar. */
export type GuestFailure = "invalid_link" | "unavailable";

export type NameProblem = "empty" | "too_long";

export interface GuestClient {
  /** Tauscht das Link-Token gegen eine Gast-Sitzung; mit `name` legt es den Gast an. */
  session(token: string, name?: string): Promise<GuestSession>;
  /** Tauscht den Rückkehr-Token gegen ein neues Gast-Cookie. */
  returnWithToken(returnToken: string): Promise<void>;
  /** Ersetzt den Rückkehr-Link; der alte gilt danach nicht mehr. */
  newReturnLink(): Promise<string>;
}

export function tokenFromHash(hash: string): string | undefined {
  const raw = hash.startsWith("#") ? hash.slice(1) : hash;
  let token = raw;
  try {
    token = decodeURIComponent(raw);
  } catch {
    // Kein gültiges Prozentmuster: der Rohwert bleibt, der Server lehnt ihn ab.
  }
  token = token.trim();
  return token === "" ? undefined : token;
}

interface FragmentLocation {
  readonly hash: string;
  readonly pathname: string;
  readonly search: string;
}

interface ReplaceHistory {
  replaceState(data: unknown, unused: string, url?: string | URL | null): void;
}

/**
 * Liest den Token aus dem Fragment und entfernt das Fragment sofort aus der Adresszeile, damit
 * es weder im Verlauf noch in einer weitergegebenen Adresse bleibt. Das Fragment verlässt den
 * Browser nie von selbst; entfernt wird es trotzdem, auch wenn es leer war.
 */
export function takeTokenFromFragment(location: FragmentLocation, history: ReplaceHistory): string | undefined {
  const token = tokenFromHash(location.hash);
  if (location.hash !== "") history.replaceState(null, "", `${location.pathname}${location.search}`);
  return token;
}

export function returnLinkUrl(origin: string, returnToken: string): string {
  return `${origin}${GUEST_RETURN_PATH}#${encodeURIComponent(returnToken)}`;
}

/** Prüft den Namen wie der Server (getrimmt, nicht leer, höchstens 64 Zeichen) und gibt das Problem zurück. */
export function nameProblem(name: string): NameProblem | undefined {
  const trimmed = name.trim();
  if (trimmed === "") return "empty";
  if ([...trimmed].length > GUEST_NAME_MAX_CHARS) return "too_long";
  return undefined;
}

/** Name vom Server abgelehnt (`validation_error` am Feld `name`), mit dem Grund. */
export class GuestNameError extends Error {
  constructor(readonly problem: NameProblem) {
    super(problem);
    this.name = "GuestNameError";
  }
}

/** Ordnet jeden Fehler einer der beiden Seiten zu; die Seite „Link ungültig“ zeigt nie mehr als der Server verrät. */
export function guestFailure(error: unknown): GuestFailure {
  if (error instanceof ApiError && (error.code === "not_found" || error.code === "unauthenticated")) {
    return "invalid_link";
  }
  return "unavailable";
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

async function post(path: string, body: unknown, options: CallOptions): Promise<unknown> {
  const doFetch: Fetch = options.fetch ?? ((input, init) => fetch(input, init));
  let response: Response;
  try {
    response = await doFetch(`${options.baseUrl ?? ""}${path}`, {
      method: "POST",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify(body),
    });
  } catch {
    throw new ApiError(CLIENT_ERROR_CODES.network);
  }
  if (!response.ok) throw await apiError(response);
  try {
    return await response.json();
  } catch {
    throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
  }
}

function invalid(status?: number): ApiError {
  return new ApiError(CLIENT_ERROR_CODES.invalidResponse, status);
}

function parseSession(body: unknown): GuestSession {
  if (!isRecord(body)) throw invalid();
  if (body.state === "ready") {
    return typeof body.return_token === "string" ? { state: "ready", returnToken: body.return_token } : { state: "ready" };
  }
  if (
    body.state === "needs_name" &&
    (body.kind === "team" || body.kind === "appointment") &&
    typeof body.title === "string" &&
    typeof body.guests_only === "boolean"
  ) {
    return { state: "needs_name", kind: body.kind, title: body.title, guestsOnly: body.guests_only };
  }
  throw invalid();
}

export function createGuestClient(options: CallOptions = {}): GuestClient {
  return {
    async session(token, name) {
      try {
        return parseSession(await post("/guest/session", name === undefined ? { token } : { token, name }, options));
      } catch (error) {
        if (error instanceof ApiError && error.code === "validation_error" && error.params.field === "name") {
          // Ein Grund, den dieser Client nicht kennt, bleibt ein allgemeiner Fehler statt einer falschen Meldung.
          if (error.params.reason === "too_long" || error.params.reason === "empty") throw new GuestNameError(error.params.reason);
        }
        throw error;
      }
    },
    async returnWithToken(returnToken) {
      parseSession(await post("/guest/return", { return_token: returnToken }, options));
    },
    async newReturnLink() {
      const body = await post("/guest/return-link", {}, options);
      if (isRecord(body) && typeof body.return_token === "string") return body.return_token;
      throw invalid();
    },
  };
}

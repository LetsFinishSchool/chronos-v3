import type { Operations } from "./generated/operations.js";

/** Form der erzeugten `Operations`-Abbildung; Tests setzen eigene Beispiele ein. */
export type OperationMap<M> = { [N in keyof M]: { params: unknown; result: unknown } };

export type OperationName = keyof Operations & string;
export type Params<N extends OperationName> = Operations[N]["params"];
export type Result<N extends OperationName> = Operations[N]["result"];

export type Fetch = (input: string, init?: RequestInit) => Promise<Response>;

export interface CallOptions {
  /** Austauschbar für Tests; Standard ist das globale `fetch`. */
  fetch?: Fetch;
  /** Präfix vor `/api`, z. B. für eine andere Herkunft. */
  baseUrl?: string;
}

/** Stabile Fehlercodes des Servers (`ErrorCode` in `crates/core/src/error.rs`). */
export const SERVER_ERROR_CODES = [
  "not_found",
  "unauthenticated",
  "unknown_operation",
  "invalid_origin",
  "unknown_route",
  "method_not_allowed",
  "payload_too_large",
  "invalid_params",
  "validation_error",
  "read_only",
  "test_principal_forbidden",
  "database",
  "internal",
] as const;

/** Code für Fehler, die nicht vom Server kommen (Netz, unlesbare Antwort). */
export const CLIENT_ERROR_CODES = {
  network: "network",
  invalidResponse: "invalid_response",
} as const;

export type ServerErrorCode = (typeof SERVER_ERROR_CODES)[number];
export type ClientErrorCode = (typeof CLIENT_ERROR_CODES)[keyof typeof CLIENT_ERROR_CODES];
// `string & {}` erhält die Autovervollständigung; ein neuerer Server darf Codes senden, die
// dieser Client noch nicht auflistet.
export type ApiErrorCode = ServerErrorCode | ClientErrorCode | (string & {});

export interface ApiErrorDetails {
  /** Parameter des Fehlers, z. B. `field` und `reason` bei `validation_error`. */
  params?: Readonly<Record<string, string>>;
  /** Korrelations-ID, die der Server für diese Anfrage vergeben hat. */
  correlationId?: string;
}

export class ApiError extends Error {
  readonly params: Readonly<Record<string, string>>;
  readonly correlationId?: string;

  constructor(
    /** Stabiler Fehlercode des Servers, sonst einer aus `CLIENT_ERROR_CODES`. */
    readonly code: ApiErrorCode,
    readonly status?: number,
    details: ApiErrorDetails = {},
  ) {
    super(code);
    this.name = "ApiError";
    this.params = details.params ?? {};
    this.correlationId = details.correlationId;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function stringParams(value: unknown): Record<string, string> {
  if (!isRecord(value)) return {};
  return Object.fromEntries(
    Object.entries(value).filter((entry): entry is [string, string] => typeof entry[1] === "string"),
  );
}

/** Liest den Fehlerkörper `{ code, params, correlation_id }`; ohne `code` bleibt nur der Status. */
export async function apiError(response: Response): Promise<ApiError> {
  try {
    const body: unknown = await response.json();
    if (isRecord(body) && typeof body.code === "string") {
      return new ApiError(body.code, response.status, {
        params: stringParams(body.params),
        correlationId: typeof body.correlation_id === "string" ? body.correlation_id : undefined,
      });
    }
  } catch {
    // Antwort ohne JSON: der Statuscode bleibt als einzige Angabe.
  }
  return new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
}

export type UnauthenticatedHandler = (error: ApiError) => void;

let unauthenticatedHandler: UnauthenticatedHandler | undefined;

/**
 * Meldet jeden Operationsaufruf, den der Server mit `unauthenticated` beantwortet, an `handler`
 * (die Oberfläche leitet dann zur Anmeldung). Der Aufruf wirft den Fehler trotzdem. Ohne Argument
 * wird der Handler entfernt. Das Paket bleibt ohne Browser- und Svelte-Bezug (V-1).
 */
export function setUnauthenticatedHandler(handler: UnauthenticatedHandler | undefined): void {
  unauthenticatedHandler = handler;
}

export function createCall<M extends OperationMap<M>>() {
  return async function call<N extends keyof M & string>(
    name: N,
    params: M[N]["params"],
    options: CallOptions = {},
  ): Promise<M[N]["result"]> {
    const doFetch: Fetch = options.fetch ?? ((input, init) => fetch(input, init));
    let response: Response;
    try {
      response = await doFetch(`${options.baseUrl ?? ""}/api/v1/operations/${name}`, {
        method: "POST",
        headers: { "content-type": "application/json", accept: "application/json" },
        body: JSON.stringify(params),
      });
    } catch {
      throw new ApiError(CLIENT_ERROR_CODES.network);
    }
    if (!response.ok) {
      const error = await apiError(response);
      if (error.code === "unauthenticated") unauthenticatedHandler?.(error);
      throw error;
    }
    try {
      return (await response.json()) as M[N]["result"];
    } catch {
      throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
    }
  };
}

export const call = createCall<Operations>();

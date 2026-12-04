// Platzhalter bis #96: Pfad `/api/<name>` und Fehlerformat (`{ "code": ... }`) sind Annahmen.
// #96 legt beides fest; dann wird dieser Client angeglichen.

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

/** Code für Fehler, die nicht vom Server kommen (Netz, unlesbare Antwort). */
export const CLIENT_ERROR_CODES = {
  network: "network",
  invalidResponse: "invalid_response",
} as const;

export class ApiError extends Error {
  constructor(
    /** Stabiler Fehlercode des Servers, sonst einer aus `CLIENT_ERROR_CODES`. */
    readonly code: string,
    readonly status?: number,
  ) {
    super(code);
    this.name = "ApiError";
  }
}

async function errorCode(response: Response): Promise<string> {
  try {
    const body: unknown = await response.json();
    if (typeof body === "object" && body !== null && "code" in body && typeof body.code === "string") {
      return body.code;
    }
  } catch {
    // Antwort ohne JSON: der Statuscode bleibt als einzige Angabe.
  }
  return CLIENT_ERROR_CODES.invalidResponse;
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
      response = await doFetch(`${options.baseUrl ?? ""}/api/${name}`, {
        method: "POST",
        headers: { "content-type": "application/json", accept: "application/json" },
        body: JSON.stringify(params),
      });
    } catch {
      throw new ApiError(CLIENT_ERROR_CODES.network);
    }
    if (!response.ok) {
      throw new ApiError(await errorCode(response), response.status);
    }
    try {
      return (await response.json()) as M[N]["result"];
    } catch {
      throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
    }
  };
}

export const call = createCall<Operations>();

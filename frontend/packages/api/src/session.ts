import { apiError, CLIENT_ERROR_CODES, ApiError, type CallOptions } from "./client.js";

export interface Session {
  authenticated: boolean;
}

/** Fragt `GET /api/v1/session`; der Server antwortet immer mit 200 und zeigt nur die Sitzung, nie den Test-Principal. */
export async function getSession(options: CallOptions = {}): Promise<Session> {
  const doFetch = options.fetch ?? ((input, init) => fetch(input, init));
  let response: Response;
  try {
    response = await doFetch(`${options.baseUrl ?? ""}/api/v1/session`, { headers: { accept: "application/json" } });
  } catch {
    throw new ApiError(CLIENT_ERROR_CODES.network);
  }
  if (!response.ok) {
    throw await apiError(response);
  }
  try {
    const body: unknown = await response.json();
    if (typeof body === "object" && body !== null && typeof (body as { authenticated?: unknown }).authenticated === "boolean") {
      return { authenticated: (body as { authenticated: boolean }).authenticated };
    }
  } catch {
    // unlesbarer Körper: wie jede andere ungültige Antwort behandelt
  }
  throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
}

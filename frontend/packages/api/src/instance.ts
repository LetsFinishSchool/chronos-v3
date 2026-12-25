import { apiError, CLIENT_ERROR_CODES, ApiError, type CallOptions } from "./client.js";

export interface Instance {
  /** `staging` auf einer Vorab-Instanz, sonst `null`. */
  label: "staging" | null;
  /** Öffentlicher VAPID-Schlüssel (base64url); `null`, solange der Server Push nicht eingerichtet hat. */
  vapidPublicKey: string | null;
}

/** Öffentlich: braucht keine Sitzung. Unbekannte Namen gelten als ungültige Antwort. */
export async function getInstance(options: CallOptions = {}): Promise<Instance> {
  const doFetch = options.fetch ?? ((input, init) => fetch(input, init));
  let response: Response;
  try {
    response = await doFetch(`${options.baseUrl ?? ""}/api/v1/instance`, { headers: { accept: "application/json" } });
  } catch {
    throw new ApiError(CLIENT_ERROR_CODES.network);
  }
  if (!response.ok) {
    throw await apiError(response);
  }
  try {
    const body = (await response.json()) as { label?: unknown; vapidPublicKey?: unknown } | null;
    const label = body?.label;
    const key = body?.vapidPublicKey;
    // Ein unbrauchbarer Schlüssel zählt als „Push nicht eingerichtet“ und darf das Staging-Band nicht mitreißen.
    const vapidPublicKey = typeof key === "string" && key !== "" ? key : null;
    if (label === null || label === "staging") {
      return { label, vapidPublicKey };
    }
  } catch {
    // unlesbarer Körper: wie jede andere ungültige Antwort behandelt
  }
  throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
}

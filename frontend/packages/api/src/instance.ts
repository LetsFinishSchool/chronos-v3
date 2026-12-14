import { apiError, CLIENT_ERROR_CODES, ApiError, type CallOptions } from "./client.js";

export interface Instance {
  /** `staging` auf einer Vorab-Instanz, sonst `null`. */
  label: "staging" | null;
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
    const label: unknown = ((await response.json()) as { label?: unknown } | null)?.label;
    if (label === null || label === "staging") {
      return { label };
    }
  } catch {
    // unlesbarer Körper: wie jede andere ungültige Antwort behandelt
  }
  throw new ApiError(CLIENT_ERROR_CODES.invalidResponse, response.status);
}

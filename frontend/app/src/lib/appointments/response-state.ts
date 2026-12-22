import type { ResponseStatus } from "@chronos/api";
import type { AppointmentDetail } from "./api";

export type ClosedReason = "started" | "cancelled";

export type BlockView =
  | { kind: "hidden" }
  // Nur lesbar: Das Badge zeigt die gegebene Antwort, `null` heißt „Nicht geantwortet“.
  | { kind: "readonly"; reason: ClosedReason; response: ResponseStatus | null }
  | { kind: "editable" };

type Input = Pick<AppointmentDetail, "kind" | "status" | "starts_at">;

/** Was der Antwortblock zeigt. Die Uhr des Browsers entscheidet über „begonnen“; der Server prüft beim Speichern noch einmal. */
export function blockView(appointment: Input, response: ResponseStatus | null, now: number): BlockView {
  if (appointment.kind === "deadline") return { kind: "hidden" };
  if (appointment.status === "cancelled") return { kind: "readonly", reason: "cancelled", response };
  if (Date.parse(appointment.starts_at) <= now) return { kind: "readonly", reason: "started", response };
  return { kind: "editable" };
}

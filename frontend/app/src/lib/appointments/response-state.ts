import type { ResponseStatus } from "@chronos/api";
import type { MessageKey } from "#lib/message-keys";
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

export type AnswerBadge = { variant: "warning" | "success" | "danger" | "neutral"; key: MessageKey };

const OPEN_BADGE: AnswerBadge = { variant: "warning", key: "response-status-open" };

/** Das Badge für eine gegebene Antwort; `null` heißt „Nicht geantwortet“ (nach Beginn). */
export function givenBadge(response: ResponseStatus | null): AnswerBadge {
  if (response === "accepted") return { variant: "success", key: "response-status-yes" };
  if (response === "declined") return { variant: "danger", key: "response-status-no" };
  return { variant: "neutral", key: "response-status-none" };
}

/** Das Badge für den Block: offen vor Beginn ohne Antwort, nur lesbar mit der gegebenen Antwort, sonst keins (die Buttons zeigen die Wahl). */
export function blockBadge(view: BlockView, response: ResponseStatus | null): AnswerBadge | undefined {
  if (view.kind === "editable" && response === null) return OPEN_BADGE;
  if (view.kind === "readonly") return givenBadge(view.response);
  return undefined;
}

type RowInput = Input & { my_response: ResponseStatus | null };

/** Das Antwortbadge der Terminzeile; beim abgesagten Termin steht dort nur „Termin abgesagt“, bei „Nur Zeitpunkt“ nichts. */
export function rowBadge(appointment: RowInput, now: number): AnswerBadge | undefined {
  const view = blockView(appointment, appointment.my_response, now);
  if (view.kind === "hidden" || (view.kind === "readonly" && view.reason === "cancelled")) return undefined;
  if (view.kind === "editable" && appointment.my_response === null) return OPEN_BADGE;
  return givenBadge(appointment.my_response);
}

import { ApiError, call } from "@chronos/api";
import type { AppointmentEntry, AppointmentGetResult, CallOptions, ResponseStatus, ResponseSummaryResult } from "@chronos/api";

export type Appointment = AppointmentEntry;
export type AppointmentDetail = AppointmentGetResult;

export type AppointmentList = { appointments: Appointment[]; truncated: boolean };

/** `past = false`: Termine, die noch nicht zu Ende sind, der nächste zuerst; `past = true`: vorbei, der jüngste zuerst. */
export async function listAppointments(past: boolean, options?: CallOptions): Promise<AppointmentList> {
  const { appointments, truncated } = await call("appointment.list", { past }, options);
  return { appointments, truncated };
}

export type GetAppointmentResult = { kind: "found"; appointment: AppointmentDetail } | { kind: "not-found" };

// Unbekannter Termin, fehlende Mitgliedschaft und gelöschtes Team beantwortet der Server gleich mit `not_found` (#243);
// jeder andere Fehler bleibt ein Fehler beim Laden.
export async function getAppointment(id: string, options?: CallOptions): Promise<GetAppointmentResult> {
  try {
    return { kind: "found", appointment: await call("appointment.get", { id }, options) };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-found" };
    throw error;
  }
}

export type AppointmentKindChoice = "ranged" | "point";

/** Felder des Formulars, die der Server mit `validation_error` beanstanden kann. */
export type CreateField = "title" | "location" | "description" | "starts" | "ends";
export type CreateFieldReason = "empty" | "too-long" | "invalid" | "not-after-start";

export type NewAppointment = {
  teamId: string;
  kind: AppointmentKindChoice;
  title: string;
  /** Ortszeit `YYYY-MM-DDTHH:MM`; die Umrechnung macht der Server. */
  startsLocal: string;
  /** Nur bei „Mit Ende“. */
  endsLocal?: string;
  location: string;
  description: string;
};

export type CreateAppointmentResult =
  | { kind: "created"; appointment: AppointmentDetail }
  | { kind: "invalid"; field: CreateField; reason: CreateFieldReason }
  | { kind: "not-permitted" }
  | { kind: "failed" };

// Der Server nennt seine Feldnamen (`starts_local`), das Formular seine eigenen.
const SERVER_FIELDS = new Map<string, CreateField>([
  ["title", "title"],
  ["location", "location"],
  ["description", "description"],
  ["starts_local", "starts"],
  ["ends_local", "ends"],
]);

const SERVER_REASONS = new Map<string, CreateFieldReason>([
  ["empty", "empty"],
  ["too_long", "too-long"],
  ["invalid", "invalid"],
  ["not_after_start", "not-after-start"],
]);

type Invalid = { kind: "invalid"; field: CreateField; reason: CreateFieldReason };

/** Übersetzt `validation_error` des Servers in ein Formularfeld; `undefined`, wenn Feld oder Grund unbekannt sind. */
function toInvalid(error: ApiError): Invalid | undefined {
  if (error.code !== "validation_error") return undefined;
  const field = SERVER_FIELDS.get(error.params.field ?? "");
  const reason = SERVER_REASONS.get(error.params.reason ?? "");
  return field && reason ? { kind: "invalid", field, reason } : undefined;
}

// `not_found` heißt: unbekanntes Team, keine Mitgliedschaft oder gelöschtes Team (#244), der Server unterscheidet es absichtlich nicht.
export async function createAppointment(input: NewAppointment, options?: CallOptions): Promise<CreateAppointmentResult> {
  try {
    const ranged = input.kind === "ranged";
    const appointment = await call(
      "appointment.create",
      {
        team_id: input.teamId,
        kind: ranged ? "meeting" : "deadline",
        title: input.title.trim(),
        starts_local: input.startsLocal,
        ...(ranged && input.endsLocal ? { ends_local: input.endsLocal } : {}),
        location: input.location.trim(),
        description: input.description.trim(),
      },
      options,
    );
    return { kind: "created", appointment };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "not-permitted" };
      const invalid = toInvalid(error);
      if (invalid) return invalid;
    }
    return { kind: "failed" };
  }
}

/** Nur die geänderten Felder; was fehlt, bleibt am Termin, wie es ist. Zeiten als Ortszeit `YYYY-MM-DDTHH:MM`. */
export type AppointmentChanges = {
  title?: string;
  startsLocal?: string;
  endsLocal?: string;
  location?: string;
  description?: string;
};

export type UpdateAppointmentResult =
  | { kind: "updated"; appointment: AppointmentDetail }
  | Invalid
  // `validation_error` mit `field = status`, `reason = cancelled` (#248): Der Termin wurde inzwischen abgesagt.
  | { kind: "cancelled" }
  // Unbekannt, keine Mitgliedschaft oder gelöschtes Team: der Server antwortet in allen Fällen mit `not_found`.
  | { kind: "gone" }
  | { kind: "failed" };

export async function updateAppointment(id: string, changes: AppointmentChanges, options?: CallOptions): Promise<UpdateAppointmentResult> {
  try {
    const appointment = await call(
      "appointment.update",
      {
        id,
        ...(changes.title !== undefined ? { title: changes.title.trim() } : {}),
        ...(changes.startsLocal !== undefined ? { starts_local: changes.startsLocal } : {}),
        ...(changes.endsLocal !== undefined ? { ends_local: changes.endsLocal } : {}),
        ...(changes.location !== undefined ? { location: changes.location.trim() } : {}),
        ...(changes.description !== undefined ? { description: changes.description.trim() } : {}),
      },
      options,
    );
    return { kind: "updated", appointment };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "gone" };
      if (error.code === "validation_error" && error.params.field === "status" && error.params.reason === "cancelled") return { kind: "cancelled" };
      const invalid = toInvalid(error);
      if (invalid) return invalid;
    }
    return { kind: "failed" };
  }
}

export type CancelAppointmentResult = { kind: "cancelled"; appointment: AppointmentDetail } | { kind: "gone" } | { kind: "failed" };

// Ist der Termin schon abgesagt, liefert der Server ihn unverändert zurück (#249); das ist hier kein Fehler.
export async function cancelAppointment(id: string, options?: CallOptions): Promise<CancelAppointmentResult> {
  try {
    return { kind: "cancelled", appointment: await call("appointment.cancel", { id }, options) };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "gone" };
    return { kind: "failed" };
  }
}

export type ReinstateAppointmentResult = { kind: "reinstated"; appointment: AppointmentDetail } | { kind: "gone" } | { kind: "failed" };

// Ist der Termin schon geplant, liefert der Server ihn unverändert zurück (#357) und sagt nicht, ob sich etwas geändert hat.
export async function reinstateAppointment(id: string, options?: CallOptions): Promise<ReinstateAppointmentResult> {
  try {
    return { kind: "reinstated", appointment: await call("appointment.reinstate", { id }, options) };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "gone" };
    return { kind: "failed" };
  }
}

export type DeleteAppointmentResult = { kind: "deleted" } | { kind: "gone" } | { kind: "failed" };

// `not_found` heißt: unbekannt, keine Mitgliedschaft, gelöschtes Team oder schon gelöscht; der Server unterscheidet es absichtlich nicht.
export async function deleteAppointment(id: string, options?: CallOptions): Promise<DeleteAppointmentResult> {
  try {
    await call("appointment.delete", { id }, options);
    return { kind: "deleted" };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "gone" };
    return { kind: "failed" };
  }
}

export type SetResponseResult =
  | { kind: "saved"; status: ResponseStatus }
  // `validation_error` mit `field = appointment` (#301): Der Termin hat inzwischen begonnen oder ist abgesagt.
  | { kind: "closed"; reason: "started" | "cancelled" }
  // Unbekannt, keine Mitgliedschaft oder gelöschter Termin: der Server antwortet in allen Fällen mit `not_found`.
  | { kind: "gone" }
  | { kind: "failed" };

// `reason = no_response` (Nur Zeitpunkt) bleibt `failed`: Die Oberfläche zeigt den Block dort nicht.
export async function setResponse(appointmentId: string, status: ResponseStatus, options?: CallOptions): Promise<SetResponseResult> {
  try {
    const result = await call("response.set", { appointment_id: appointmentId, status }, options);
    return { kind: "saved", status: result.status };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "gone" };
      if (error.code === "validation_error" && error.params.field === "appointment" && (error.params.reason === "started" || error.params.reason === "cancelled")) {
        return { kind: "closed", reason: error.params.reason };
      }
    }
    return { kind: "failed" };
  }
}

export type ResponseSummary = ResponseSummaryResult;

export type GetResponseSummaryResult = { kind: "found"; summary: ResponseSummary } | { kind: "not-found" };

// `not_found` heißt: unbekannt, keine Mitgliedschaft oder gelöschter Termin; jeder andere Fehler bleibt ein Fehler beim Laden.
export async function getResponseSummary(appointmentId: string, options?: CallOptions): Promise<GetResponseSummaryResult> {
  try {
    return { kind: "found", summary: await call("response.summary", { appointment_id: appointmentId }, options) };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-found" };
    throw error;
  }
}

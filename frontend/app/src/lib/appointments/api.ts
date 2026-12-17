import { ApiError, call } from "@chronos/api";
import type { AppointmentEntry, AppointmentGetResult, CallOptions } from "@chronos/api";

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
      if (error.code === "validation_error") {
        const field = SERVER_FIELDS.get(error.params.field ?? "");
        const reason = SERVER_REASONS.get(error.params.reason ?? "");
        if (field && reason) return { kind: "invalid", field, reason };
      }
    }
    return { kind: "failed" };
  }
}

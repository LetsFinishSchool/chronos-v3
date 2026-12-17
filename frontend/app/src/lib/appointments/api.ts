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

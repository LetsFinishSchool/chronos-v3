import type { TeamEntry } from "@chronos/api";
import { buildTree, type TeamNode } from "#lib/teams/tree";
import { personPreview } from "./format";
import { instantFromLocal } from "./zone";
import type { AppointmentChanges, AppointmentDetail, AppointmentKindChoice, CreateField, CreateFieldReason } from "./api";

// Spiegel von `TITLE_MAX_CHARS`, `LOCATION_MAX_CHARS` und `DESCRIPTION_MAX_CHARS` im Server (#241); verbindlich bleibt dessen Prüfung.
export const TITLE_MAX_CHARS = 100;
export const LOCATION_MAX_CHARS = 100;
export const DESCRIPTION_MAX_CHARS = 2000;

// Neue Termine entstehen in dieser Zone, wie es der Hinweis im Dialog sagt (`appointment-timezone-hint`).
export const CREATE_TIME_ZONE = "Europe/Berlin";

export type FormValues = {
  kind: AppointmentKindChoice;
  title: string;
  teamId: string;
  startDate: string;
  startTime: string;
  endDate: string;
  endTime: string;
  location: string;
  description: string;
};

export type FormField = "title" | "team" | "start" | "end" | "location" | "description";
export type FieldError = "required" | "too-long" | "not-after-start";
export type FormErrors = Partial<Record<FormField, FieldError>>;

/** Die Reihenfolge, in der die Felder im Dialog stehen; das erste mit Fehler bekommt den Fokus. */
export const FIELD_ORDER: readonly FormField[] = ["title", "team", "start", "end", "location", "description"];

/** Zählt Unicode-Zeichen wie der Server (`maxlength` zählt UTF-16-Einheiten). */
function length(text: string): number {
  return [...text.trim()].length;
}

/** Ortszeit im Format des Servers; leer, solange Datum oder Uhrzeit fehlen (native Felder liefern dann `""`). */
export function localTime(date: string, time: string): string | undefined {
  return date && time ? `${date}T${time}` : undefined;
}

export function validate(values: FormValues): FormErrors {
  const errors: FormErrors = {};
  const title = length(values.title);
  if (title === 0) errors.title = "required";
  else if (title > TITLE_MAX_CHARS) errors.title = "too-long";
  if (!values.teamId) errors.team = "required";

  const start = localTime(values.startDate, values.startTime);
  if (!start) errors.start = "required";
  if (values.kind === "ranged") {
    const end = localTime(values.endDate, values.endTime);
    if (!end) errors.end = "required";
    // Beide Zeiten haben dieselbe feste Form, der Textvergleich entspricht dem Zeitvergleich in der Zone des Termins.
    else if (start && end <= start) errors.end = "not-after-start";
  }

  if (length(values.location) > LOCATION_MAX_CHARS) errors.location = "too-long";
  if (length(values.description) > DESCRIPTION_MAX_CHARS) errors.description = "too-long";
  return errors;
}

/** „Bei dir: …“: die eingegebene Zeit in der Zone der Person; leer, solange die Eingabe unvollständig ist oder nichts umzurechnen bleibt. */
export function zonePreview(values: FormValues, zone: string): string | undefined {
  const start = localTime(values.startDate, values.startTime);
  const startsAt = start && instantFromLocal(start, zone);
  if (!startsAt) return undefined;
  let endsAt: Date | null = null;
  if (values.kind === "ranged") {
    const end = localTime(values.endDate, values.endTime);
    const parsed = end && instantFromLocal(end, zone);
    if (!parsed || parsed <= startsAt) return undefined;
    endsAt = parsed;
  }
  return personPreview({ starts_at: startsAt.toISOString(), ends_at: endsAt?.toISOString() ?? null, time_zone: zone });
}

export function firstError(errors: FormErrors): FormField | undefined {
  return FIELD_ORDER.find((field) => errors[field]);
}

export type TeamOption = { value: string; label: string };

/** Nur Teams mit Mitgliedschaft (auch geerbt, vom Server geliefert), Unter-Teams mit Pfad „Oberteam › Unter-Team“, in Reihenfolge des Baums. */
export function teamOptions(teams: readonly TeamEntry[]): TeamOption[] {
  const options: TeamOption[] = [];
  const visit = (nodes: readonly TeamNode[]) => {
    for (const node of nodes) {
      if (node.team.member) options.push({ value: node.team.id, label: [...node.ancestors, node.team.name].join(" › ") });
      visit(node.children);
    }
  };
  visit(buildTree(teams));
  return options;
}

/** Ortszeit des Servers (`YYYY-MM-DDTHH:MM:SS`) als Wert für die nativen Felder; Sekunden bleiben nur, wenn sie nicht null sind. */
function splitLocal(local: string | null): { date: string; time: string } {
  if (!local) return { date: "", time: "" };
  const [date = "", time = ""] = local.split("T");
  return { date, time: time.endsWith(":00") && time.length === 8 ? time.slice(0, 5) : time };
}

/** Startwerte des Bearbeitens aus dem gespeicherten Termin. */
export function valuesFromAppointment(appointment: AppointmentDetail): FormValues {
  const start = splitLocal(appointment.starts_local);
  const end = splitLocal(appointment.ends_local);
  return {
    kind: appointment.kind === "deadline" ? "point" : "ranged",
    title: appointment.title,
    teamId: appointment.team_id,
    startDate: start.date,
    startTime: start.time,
    endDate: end.date,
    endTime: end.time,
    location: appointment.location,
    description: appointment.description,
  };
}

/** Was sich gegenüber dem Stand beim Öffnen geändert hat; Texte zählen getrimmt, wie der Server sie speichert. */
export function changesOf(initial: FormValues, current: FormValues): AppointmentChanges {
  const changes: AppointmentChanges = {};
  if (current.title.trim() !== initial.title.trim()) changes.title = current.title;
  if (current.location.trim() !== initial.location.trim()) changes.location = current.location;
  if (current.description.trim() !== initial.description.trim()) changes.description = current.description;

  const start = localTime(current.startDate, current.startTime);
  if (start !== localTime(initial.startDate, initial.startTime)) changes.startsLocal = start;
  if (current.kind === "ranged") {
    const end = localTime(current.endDate, current.endTime);
    if (end !== localTime(initial.endDate, initial.endTime)) changes.endsLocal = end;
  }
  return changes;
}

const SERVER_FIELDS: Record<CreateField, FormField> = {
  title: "title",
  location: "location",
  description: "description",
  starts: "start",
  ends: "end",
};

/** Das Feld des Formulars und der Fehler, den eine Ablehnung des Servers dort auslöst. */
export function formError(field: CreateField, reason: CreateFieldReason): { field: FormField; error: FieldError } {
  return { field: SERVER_FIELDS[field], error: reason === "too-long" || reason === "not-after-start" ? reason : "required" };
}

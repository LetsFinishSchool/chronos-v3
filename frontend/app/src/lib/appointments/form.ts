import type { TeamEntry } from "@chronos/api";
import { buildTree, type TeamNode } from "#lib/teams/tree";
import type { AppointmentKindChoice } from "./api";

// Spiegel von `TITLE_MAX_CHARS`, `LOCATION_MAX_CHARS` und `DESCRIPTION_MAX_CHARS` im Server (#241); verbindlich bleibt dessen Prüfung.
export const TITLE_MAX_CHARS = 100;
export const LOCATION_MAX_CHARS = 100;
export const DESCRIPTION_MAX_CHARS = 2000;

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

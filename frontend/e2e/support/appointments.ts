import type { APIRequestContext } from "@playwright/test";
import { queryRows } from "./db";

type NewAppointment = {
  team_id: string;
  title: string;
  kind: "meeting" | "deadline";
  starts_local: string;
  ends_local?: string;
  location?: string;
  description?: string;
  time_zone?: string;
};

/** Legt einen Termin über die HTTP-Schnittstelle an (Test-Principal). Schreibende Anfragen verlangen `Origin`. */
export async function createAppointmentViaApi(request: APIRequestContext, baseURL: string, data: NewAppointment): Promise<{ id: string }> {
  const response = await request.post("/api/v1/operations/appointment.create", { data, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`appointment.create ${response.status()}: ${await response.text()}`);
  return response.json();
}

export async function cancelAppointmentViaApi(request: APIRequestContext, baseURL: string, id: string): Promise<void> {
  const response = await request.post("/api/v1/operations/appointment.cancel", { data: { id }, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`appointment.cancel ${response.status()}: ${await response.text()}`);
}

export async function reinstateAppointmentViaApi(request: APIRequestContext, baseURL: string, id: string): Promise<void> {
  const response = await request.post("/api/v1/operations/appointment.reinstate", { data: { id }, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`appointment.reinstate ${response.status()}: ${await response.text()}`);
}

/** Ortszeit in `days` Tagen (UTC-Datum genügt, die Tests meiden die Tagesgrenze), `time` als `HH:MM`. */
export function inDays(days: number, time = "19:00"): string {
  return `${new Date(Date.now() + days * 86_400_000).toISOString().slice(0, 10)}T${time}:00`;
}

/** Die Person des Test-Principals, bestimmt über die Mitgliedschaft in einem Team, das sie gerade angelegt hat. */
export function personOf(teamId: string): string {
  const [[person = ""] = []] = queryRows("SELECT person_id FROM membership WHERE team_id = :'team'", { team: teamId });
  if (!person) throw new Error("Keine Mitgliedschaft für das Team gefunden");
  return person;
}

/** Team ohne jede Mitgliedschaft (direkt in der Datenbank, die Oberfläche kennt nur Teams der Person). */
export function insertTeam(name: string, parentId?: string): string {
  const [[id = ""] = []] = queryRows("INSERT INTO team (name, parent_team_id) VALUES (:'name', NULLIF(:'parent', '')::uuid) RETURNING id", {
    name,
    parent: parentId ?? "",
  });
  return id;
}

export function addMember(personId: string, teamId: string): void {
  queryRows("INSERT INTO membership (person_id, team_id) VALUES (:'person', :'team')", { person: personId, team: teamId });
}

/** Termin direkt in der Datenbank; `startsIn` und `lasts` als PostgreSQL-Intervalle, z. B. `-2 days`. */
export function insertAppointment(teamId: string, title: string, startsIn: string, lasts = "1 hour"): string {
  const [[id = ""] = []] = queryRows(
    `INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone)
     VALUES (:'team', 'meeting', :'title', now() + :'startsIn'::interval, now() + :'startsIn'::interval + :'lasts'::interval, 'Europe/Berlin')
     RETURNING id`,
    { team: teamId, title, startsIn, lasts },
  );
  return id;
}

/** Räumt die Termine eines Tests auf: Die Datenbank wächst sonst mit jedem Lauf, und die Listen kürzen bei 200. */
export function deleteAppointments(prefix: string): void {
  // `response` verweist ohne Kaskade auf den Termin.
  queryRows("DELETE FROM message WHERE appointment_id IN (SELECT id FROM appointment WHERE title LIKE :'pattern')", { pattern: `${prefix}%` });
  queryRows("DELETE FROM response WHERE appointment_id IN (SELECT id FROM appointment WHERE title LIKE :'pattern')", { pattern: `${prefix}%` });
  queryRows("DELETE FROM appointment WHERE title LIKE :'pattern'", { pattern: `${prefix}%` });
}

/** Weitere Person mit Anzeigename, optional Mitglied eines Teams. */
export function insertPerson(displayName: string, teamId?: string): string {
  const [[id = ""] = []] = queryRows("INSERT INTO person (kind, display_name) VALUES ('person', :'name') RETURNING id", { name: displayName });
  if (teamId) addMember(id, teamId);
  return id;
}

export function insertResponse(appointmentId: string, personId: string, status: "accepted" | "declined"): void {
  queryRows("INSERT INTO response (appointment_id, person_id, status) VALUES (:'appointment', :'person', :'status')", { appointment: appointmentId, person: personId, status });
}

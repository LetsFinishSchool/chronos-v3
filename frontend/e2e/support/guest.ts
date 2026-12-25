import type { APIRequestContext } from "@playwright/test";
import { createAppointmentViaApi, inDays } from "./appointments";
import { createTeamViaApi, uniqueName } from "./teams";

export type InviteLink = { id: string; path: string; token: string; url: string };

/** Erzeugt einen Einladungslink über die HTTP-Schnittstelle (Test-Principal); `url` ist Pfad plus `#` plus Token. */
export async function createInviteLinkViaApi(request: APIRequestContext, baseURL: string, target: { team_id: string } | { appointment_id: string }): Promise<InviteLink> {
  const response = await request.post("/api/v1/operations/invite_link.create", { data: target, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`invite_link.create ${response.status()}: ${await response.text()}`);
  const link = (await response.json()) as { id: string; path: string; token: string };
  return { ...link, url: `${link.path}#${link.token}` };
}

export async function revokeInviteLinkViaApi(request: APIRequestContext, baseURL: string, id: string): Promise<void> {
  const response = await request.post("/api/v1/operations/invite_link.revoke", { data: { link_id: id }, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`invite_link.revoke ${response.status()}: ${await response.text()}`);
}

/** Ein Termin mit Gastlink in einem frischen Team; `title` erscheint auf der Gastseite. */
export async function appointmentGuestLink(request: APIRequestContext, baseURL: string, title = `Runde ${uniqueName(8)}`): Promise<{ title: string; link: InviteLink }> {
  const team = await createTeamViaApi(request, baseURL, uniqueName());
  const appointment = await createAppointmentViaApi(request, baseURL, { team_id: team.id, title, kind: "meeting", starts_local: inDays(10), ends_local: inDays(10, "21:00") });
  return { title, link: await createInviteLinkViaApi(request, baseURL, { appointment_id: appointment.id }) };
}

/** Ein Team-Link; mit `parent` ist das Team ein Unter-Team (nur Gäste). */
export async function teamGuestLink(request: APIRequestContext, baseURL: string, parent = false): Promise<{ name: string; teamId: string; link: InviteLink }> {
  const root = await createTeamViaApi(request, baseURL, uniqueName());
  const team = parent ? await createTeamViaApi(request, baseURL, uniqueName(), root.id) : root;
  return { name: team.name, teamId: team.id, link: await createInviteLinkViaApi(request, baseURL, { team_id: team.id }) };
}

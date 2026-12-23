const ZONE = "Europe/Berlin";

export const TEAM_ID = "0190a1b2-0000-7000-8000-000000000042";

function local(at: Date): string {
  const parts = Object.fromEntries(
    new Intl.DateTimeFormat("en-CA", { timeZone: ZONE, year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23" })
      .formatToParts(at)
      .map((part) => [part.type, part.value]),
  );
  return `${parts.year}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}:${parts.second}`;
}

let counter = 0;

/** Eintrag der Antwort von `appointment.list` für Mocks, relativ zu jetzt: `days` bis zum Beginn (negativ: schon begonnen), `hours` Dauer, 0 für „Nur Zeitpunkt“. */
export function appointmentEntry(over: { days: number; hours?: number; title: string; location?: string; team?: string; status?: "planned" | "cancelled"; my_response?: "accepted" | "declined" | null }) {
  counter += 1;
  const start = new Date(Date.now() + over.days * 86_400_000);
  const end = over.hours === 0 ? null : new Date(start.getTime() + (over.hours ?? 2) * 3_600_000);
  return {
    id: `0190a1b2-0000-7000-8000-${String(900 + counter).padStart(12, "0")}`,
    team_id: TEAM_ID,
    team_name: over.team ?? "Leitungsteam",
    title: over.title,
    description: "",
    location: over.location ?? "",
    kind: end ? "meeting" : "deadline",
    status: over.status ?? "planned",
    starts_at: start.toISOString(),
    ends_at: end?.toISOString() ?? null,
    starts_local: local(start),
    ends_local: end ? local(end) : null,
    time_zone: ZONE,
    my_response: over.my_response ?? null,
  };
}

import type { Page, Route } from "@playwright/test";
import { entry, type TeamEntry } from "./teams";

type Handler = (route: Route) => unknown;

export type FakeMember = { person_id: string; name: string | null; guest: boolean; self: boolean };

const OPS = "**/api/v1/operations/";

export function person(number: number, name: string | null, flags: Partial<Pick<FakeMember, "guest" | "self">> = {}): FakeMember {
  return { person_id: `0190a1b2-1111-7000-8000-${String(number).padStart(12, "0")}`, name, guest: false, self: false, ...flags };
}

/**
 * Team, Mitglieder und die drei Operationen der Team-Seite. Wie bei `FakeProfile` ändern die Tests nicht die Daten des
 * festen Test-Principals, denn er gilt für alle parallel laufenden Dateien.
 */
export class FakeMembers {
  calls: { op: string; body: Record<string, unknown> }[] = [];
  /** Antworten je Operation; jede wird einmal verbraucht, danach gilt der normale Ablauf. */
  next = new Map<string, Handler[]>();
  loadFails = false;
  loadHangs = false;
  /** `team.members` antwortet mit `not_found` (Nichtmitglied oder Team weg). */
  denied = false;
  truncated = false;
  /** Nach `team.leave` führt `team.list` das Team nicht mehr. */
  left = false;
  /** Personen des Oberteams, die `team.add_candidates` anbietet; `team.add_member` nimmt sie in `members` auf. */
  candidates: Pick<FakeMember, "person_id" | "name">[] = [];
  candidatesHang = false;

  constructor(
    public team: TeamEntry,
    public members: FakeMember[],
    public otherTeams: TeamEntry[] = [],
  ) {}

  failNext(op: string, handler: Handler): void {
    this.next.set(op, [...(this.next.get(op) ?? []), handler]);
  }

  callsOf(op: string): Record<string, unknown>[] {
    return this.calls.filter((call) => call.op === op).map((call) => call.body);
  }

  async install(page: Page): Promise<void> {
    const reply = (op: string, make: (body: Record<string, unknown>) => { status?: number; json: unknown } | "hang") =>
      page.route(OPS + op, (route) => {
        const body = (route.request().postDataJSON() ?? {}) as Record<string, unknown>;
        this.calls.push({ op, body });
        const override = this.next.get(op)?.shift();
        if (override) return override(route);
        const answer = make(body);
        return answer === "hang" ? undefined : route.fulfill(answer);
      });

    await reply("team.list", () => ({ json: { teams: this.left ? this.otherTeams : [this.team, ...this.otherTeams] } }));
    await reply("team.members", () => {
      if (this.loadHangs) return "hang";
      if (this.loadFails) return { status: 500, json: { code: "internal", params: {} } };
      if (this.denied) return { status: 404, json: { code: "not_found", params: {} } };
      return { json: { members: this.members, truncated: this.truncated } };
    });
    await reply("team.remove_member", (body) => {
      this.members = this.members.filter((member) => member.person_id !== body.person_id);
      return { json: { team_id: this.team.id, person_id: body.person_id } };
    });
    await reply("team.add_candidates", (body) => {
      if (this.candidatesHang) return "hang";
      const query = String(body.query ?? "").toLowerCase();
      const found = this.candidates.filter((candidate) => (candidate.name ?? "").toLowerCase().includes(query));
      return { json: { candidates: found, truncated: false } };
    });
    await reply("team.add_member", (body) => {
      const index = this.candidates.findIndex((candidate) => candidate.person_id === body.person_id);
      if (index >= 0) {
        const [candidate] = this.candidates.splice(index, 1);
        this.members = [...this.members, { ...candidate!, guest: false, self: false }].sort((a, b) => (a.name ?? "~").localeCompare(b.name ?? "~"));
      }
      return { json: { team_id: this.team.id, person_id: body.person_id, added: index >= 0 } };
    });
    await reply("team.leave", () => {
      this.members = this.members.filter((member) => !member.self);
      this.left = true;
      return { json: { team_id: this.team.id } };
    });
  }
}

import { t } from "#lib/i18n";
import type { Member } from "#lib/teams/api";

export function memberName(member: Pick<Member, "name">): string {
  return member.name?.trim() || t("team-members-unnamed");
}

/** Gäste zählen nicht als Ersatz: Das Team braucht mindestens eine Person mit Konto (wie `team.leave` auf dem Server). */
export function isOnlyPerson(members: readonly Member[]): boolean {
  return !members.some((member) => !member.self && !member.guest);
}

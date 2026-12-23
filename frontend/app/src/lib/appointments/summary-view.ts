import type { MessageKey } from "#lib/message-keys";
import type { ResponseSummary } from "./api";

export type GroupKey = "accepted" | "declined" | "open";

export type GroupView = {
  key: GroupKey;
  label: MessageKey;
  /** Immer die volle Zahl des Servers, auch wenn `people` gekürzt ist. */
  count: number;
  people: { id: string; name: string }[];
  /** Personen, die der Server nicht mehr aufführt („und N weitere“). */
  more: number;
};

const GROUPS: { key: GroupKey; label: MessageKey }[] = [
  { key: "accepted", label: "answers-group-yes" },
  { key: "declined", label: "answers-group-no" },
  { key: "open", label: "answers-group-open" },
];

/** Die drei Gruppen in fester Reihenfolge; `unnamed` ersetzt fehlende Anzeigenamen. */
export function groupViews(summary: ResponseSummary, unnamed: string): GroupView[] {
  return GROUPS.map(({ key, label }) => {
    const { count, people } = summary[key];
    return {
      key,
      label,
      count,
      people: people.map((person) => ({ id: person.id, name: person.display_name || unnamed })),
      more: Math.max(0, count - people.length),
    };
  });
}

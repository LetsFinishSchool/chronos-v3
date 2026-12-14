import { getInstance } from "@chronos/api";

export const instance = $state<{ label: "staging" | null }>({ label: null });

/** Einmal beim Start: Ein Fehler heißt „kein Band“, damit eine Störung die Oberfläche nicht verändert. */
export function initInstance(): void {
  getInstance().then(
    (answer) => {
      instance.label = answer.label;
    },
    () => {
      instance.label = null;
    },
  );
}

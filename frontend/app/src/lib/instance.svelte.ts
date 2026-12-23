import { getInstance } from "@chronos/api";

export const instance = $state<{ label: "staging" | null; vapidPublicKey: string | null }>({ label: null, vapidPublicKey: null });

/** Einmal beim Start: Ein Fehler heißt „kein Band“, damit eine Störung die Oberfläche nicht verändert. */
export function initInstance(): void {
  getInstance().then(
    (answer) => {
      instance.label = answer.label;
      instance.vapidPublicKey = answer.vapidPublicKey;
    },
    () => {
      instance.label = null;
      instance.vapidPublicKey = null;
    },
  );
}

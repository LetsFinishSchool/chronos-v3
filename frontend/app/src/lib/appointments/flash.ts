// Meldung, die eine Seite der nächsten mitgibt (z. B. „Termin gelöscht“): Die Seite, die sie auslöst, gibt es danach nicht mehr.
let pending: string | undefined;

export function flash(message: string): void {
  pending = message;
}

/** Gibt die Meldung genau einmal heraus. */
export function takeFlash(): string | undefined {
  const message = pending;
  pending = undefined;
  return message;
}

import { expect, type Locator, type Page } from "@playwright/test";
import { queryRows } from "./db";

export const MESSAGE_LIST = "**/api/v1/operations/message.list";
export const MESSAGE_POST = "**/api/v1/operations/message.post";

/** Der Bereich „Nachrichten“ im Termin-Detail. */
export const section = (page: Page): Locator => page.getByRole("region", { name: "Nachrichten" });

export const input = (page: Page): Locator => section(page).getByRole("textbox", { name: "Nachricht" });

const LOCKED = "Zu diesem Termin kann nichts mehr geschrieben werden";
export const locked = (page: Page): Locator => section(page).getByText(LOCKED);

/** Nutzernachricht `minutesAgo` Minuten vor jetzt; `body` darf Text beliebiger Länge bis 2000 Zeichen sein. */
export function insertMessage(appointmentId: string, authorId: string, body: string, minutesAgo = 1): void {
  queryRows(
    "INSERT INTO message (appointment_id, author_id, kind, body, created_at) VALUES (:'appointment', :'author', 'user', :'body', now() - (:'ago' || ' minutes')::interval)",
    { appointment: appointmentId, author: authorId, body, ago: String(minutesAgo) },
  );
}

/** `count` Nachrichten „Verlauf n“ mit aufsteigender Zeit; Nummer 1 ist die älteste. */
export function insertHistory(appointmentId: string, authorId: string, count: number): void {
  queryRows(
    `INSERT INTO message (appointment_id, author_id, kind, body, created_at)
     SELECT :'appointment', :'author', 'user', 'Verlauf ' || n, now() - ((:'count')::int - n + 1 || ' minutes')::interval
     FROM generate_series(1, (:'count')::int) AS n`,
    { appointment: appointmentId, author: authorId, count: String(count) },
  );
}

export function insertDeleted(appointmentId: string, authorId: string, minutesAgo = 1): void {
  queryRows(
    "INSERT INTO message (appointment_id, author_id, kind, body, deleted_at, created_at) VALUES (:'appointment', :'author', 'user', NULL, now(), now() - (:'ago' || ' minutes')::interval)",
    { appointment: appointmentId, author: authorId, ago: String(minutesAgo) },
  );
}

export function insertSystem(appointmentId: string, authorId: string, params: Record<string, unknown>, minutesAgo = 1): void {
  queryRows(
    "INSERT INTO message (appointment_id, author_id, kind, params, created_at) VALUES (:'appointment', :'author', 'system', :'params'::jsonb, now() - (:'ago' || ' minutes')::interval)",
    { appointment: appointmentId, author: authorId, params: JSON.stringify(params), ago: String(minutesAgo) },
  );
}

/** Wartet, bis der Verlauf geladen ist (kein Ladehinweis mehr im Bereich). */
export async function waitForLoaded(page: Page): Promise<void> {
  await expect(section(page).getByRole("heading", { level: 2, name: "Nachrichten" })).toBeVisible();
  await expect(section(page).getByText("Lädt …")).toHaveCount(0);
}

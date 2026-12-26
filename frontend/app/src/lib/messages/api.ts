import { ApiError, call } from "@chronos/api";
import type { CallOptions, MessageEntry } from "@chronos/api";

export type Message = MessageEntry;

/** Seitengröße des Verlaufs (Wireframe S73: 50). */
export const PAGE_SIZE = 50;

export type MessagePage = { messages: Message[]; hasOlder: boolean; older: string | null };

export type ListMessagesResult = { kind: "found"; page: MessagePage } | { kind: "not-found" };

// `not_found` heißt: unbekannter Termin, keine Mitgliedschaft oder gelöschter Termin; jeder andere Fehler bleibt ein Fehler beim Laden.
export async function listMessages(appointmentId: string, before?: string | null, options?: CallOptions): Promise<ListMessagesResult> {
  try {
    const result = await call("message.list", { appointment_id: appointmentId, ...(before ? { before } : {}), limit: PAGE_SIZE }, options);
    return { kind: "found", page: { messages: result.messages, hasOlder: result.has_older, older: result.older } };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-found" };
    throw error;
  }
}

export type PostMessageResult =
  | { kind: "posted"; message: Message }
  | { kind: "invalid"; reason: "empty" | "too-long" }
  // `validation_error` mit `field = appointment` (#423): Der Termin entfällt inzwischen oder ist vorbei.
  | { kind: "locked"; reason: "cancelled" | "ended" }
  | { kind: "gone" }
  | { kind: "failed" };

export async function postMessage(appointmentId: string, body: string, options?: CallOptions): Promise<PostMessageResult> {
  try {
    return { kind: "posted", message: await call("message.post", { appointment_id: appointmentId, body }, options) };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "gone" };
      if (error.code === "validation_error") {
        const { field, reason } = error.params;
        if (field === "body" && reason === "empty") return { kind: "invalid", reason: "empty" };
        if (field === "body" && reason === "too_long") return { kind: "invalid", reason: "too-long" };
        if (field === "appointment" && (reason === "cancelled" || reason === "ended")) return { kind: "locked", reason };
      }
    }
    return { kind: "failed" };
  }
}

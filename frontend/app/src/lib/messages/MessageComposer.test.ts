import { render } from "svelte/server";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "#lib/i18n";
import MessageComposer from "./MessageComposer.svelte";

beforeEach(() => setLanguage("de"));

const future = new Date(Date.now() + 86_400_000).toISOString();
const appointment = { id: "a1", status: "planned", starts_at: future, ends_at: future };

function html(over: Record<string, unknown>): string {
  return render(MessageComposer, { props: { appointment: { ...appointment, ...over }, onstale: () => {}, onposted: () => {} } } as never).body;
}

describe("MessageComposer", () => {
  it("zeigt bei einem geplanten Termin Feld mit Zähler und Senden", () => {
    const out = html({});
    expect(out).toContain("<textarea");
    expect(out).toContain("0 / 2000");
    expect(out).toContain("Senden");
    expect(out).not.toContain("kann nichts mehr geschrieben werden");
  });

  it("ersetzt die Eingabe bei einem entfallenden Termin durch den Hinweis", () => {
    const out = html({ status: "cancelled" });
    expect(out).toContain("Zu diesem Termin kann nichts mehr geschrieben werden");
    expect(out).not.toContain("<textarea");
    expect(out).not.toContain("Senden");
  });

  it("ersetzt die Eingabe bei einem vergangenen Termin durch den Hinweis", () => {
    const past = new Date(Date.now() - 86_400_000).toISOString();
    const out = html({ starts_at: past, ends_at: past });
    expect(out).toContain("Zu diesem Termin kann nichts mehr geschrieben werden");
    expect(out).not.toContain("<textarea");
  });
});

import { render } from "svelte/server";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "#lib/i18n";
import ResponseSummary from "./ResponseSummary.svelte";

beforeEach(() => setLanguage("de"));

describe("ResponseSummary", () => {
  it("zeigt beim ersten Rendern Titel, Ladehinweis und Skelett, noch keine Gruppen", () => {
    const out = render(ResponseSummary, { props: { appointmentId: "0190a1b2-0000-7000-8000-000000000042", onstale: () => {} } } as never).body;
    expect(out).toContain("<h2");
    expect(out).toContain("Antworten");
    expect(out).toMatch(/role="status"[^>]*>Lädt …/);
    expect(out).toContain('aria-hidden="true"');
    expect(out).not.toContain("aria-expanded");
  });
});

import { render } from "svelte/server";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "#lib/i18n";
import ResponseBlock from "./ResponseBlock.svelte";

const future = new Date(Date.now() + 86_400_000).toISOString();
const past = new Date(Date.now() - 3_600_000).toISOString();
const base = { id: "0190a1b2-0000-7000-8000-000000000042", kind: "meeting", status: "planned", starts_at: future, my_response: null } as const;

function html(over: Record<string, unknown> = {}, compact = false): string {
  return render(ResponseBlock, { props: { appointment: { ...base, ...over }, onsaved: () => {}, onstale: () => {}, compact } } as never).body;
}

const pressed = (out: string, status: string) => new RegExp(`<button[^>]*data-response="${status}"[^>]*aria-pressed="true"`).test(out) || new RegExp(`<button[^>]*aria-pressed="true"[^>]*data-response="${status}"`).test(out);

// Die Startsprache folgt der Locale des Rechners; die Erwartungen sind deutsch.
beforeEach(() => setLanguage("de"));

describe("ResponseBlock", () => {
  it("zeigt ohne Antwort das Badge „Noch nicht geantwortet“, die Karte hervorgehoben und beide Buttons ungewählt", () => {
    const out = html();
    expect(out).toContain("Deine Antwort");
    expect(out).toContain("Noch nicht geantwortet");
    expect(out).toMatch(/class="[^"]*\bopen\b/);
    expect(out).toContain("Zusage");
    expect(out).toContain("Absage");
    expect(out).not.toContain('aria-pressed="true"');
    expect(out.match(/button secondary/g)).toHaveLength(2);
  });

  it("markiert die Zusage als gewählt: kein Badge, Zusage primär, Absage sekundär", () => {
    const out = html({ my_response: "accepted" });
    expect(pressed(out, "accepted")).toBe(true);
    expect(pressed(out, "declined")).toBe(false);
    expect(out).toContain("button primary");
    expect(out).toContain("button secondary");
    expect(out).not.toContain("Noch nicht geantwortet");
    expect(out).not.toMatch(/class="[^"]*\bopen\b/);
  });

  it("markiert die Absage als gewählt: Absage als Gefahr, Zusage sekundär", () => {
    const out = html({ my_response: "declined" });
    expect(pressed(out, "declined")).toBe(true);
    expect(pressed(out, "accepted")).toBe(false);
    expect(out).toContain("button danger");
    expect(out).not.toContain("button primary");
  });

  it("ist nach Beginn nur lesbar, mit Badge je Antwort", () => {
    for (const [my_response, text] of [["accepted", "Zugesagt"], ["declined", "Abgesagt"], [null, "Nicht geantwortet"]] as const) {
      const out = html({ starts_at: past, my_response });
      expect(out).toContain("Der Termin hat begonnen.");
      expect(out).toContain(text);
      expect(out).not.toContain("<button");
    }
  });

  it("ist beim abgesagten Termin nur lesbar", () => {
    const out = html({ status: "cancelled", my_response: "accepted" });
    expect(out).toContain("Der Termin ist abgesagt.");
    expect(out).toContain("Zugesagt");
    expect(out).not.toContain("<button");
  });

  it("zeigt bei „Nur Zeitpunkt“ nichts", () => {
    expect(html({ kind: "deadline" }).replace(/<!--.*?-->/g, "").trim()).toBe("");
  });

  it("zeigt kompakt dieselben Zustände, aber ohne Überschrift im Dokument und ohne Hervorhebung", () => {
    const out = html({}, true);
    expect(out).not.toContain("<h2");
    expect(out).not.toContain("<section");
    expect(out).toMatch(/class="[^"]*\bcompact\b/);
    expect(out).not.toMatch(/class="[^"]*\bopen\b/);
    expect(out).toContain("Deine Antwort");
    expect(out).toContain("Noch nicht geantwortet");
    expect(out).toContain("Zusage");
    expect(pressed(html({ my_response: "declined" }, true), "declined")).toBe(true);
    expect(html({ starts_at: past, my_response: "accepted" }, true)).toContain("Zugesagt");
    expect(html({ kind: "deadline" }, true).replace(/<!--.*?-->/g, "").trim()).toBe("");
  });
});

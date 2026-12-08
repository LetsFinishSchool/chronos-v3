import { describe, expect, it } from "vitest";
import { TEAM_NAME_MAX_CHARS, validateTeamName } from "#lib/teams/name";

describe("validateTeamName", () => {
  it("nimmt 32 Zeichen an und lehnt 33 ab", () => {
    expect(validateTeamName("a".repeat(TEAM_NAME_MAX_CHARS))).toBeUndefined();
    expect(validateTeamName("a".repeat(TEAM_NAME_MAX_CHARS + 1))).toBe("too-long");
  });

  it("zählt Unicode-Zeichen, nicht UTF-16-Einheiten", () => {
    const emoji = "😀".repeat(TEAM_NAME_MAX_CHARS);
    expect(emoji.length).toBe(2 * TEAM_NAME_MAX_CHARS);
    expect(validateTeamName(emoji)).toBeUndefined();
    expect(validateTeamName(emoji + "😀")).toBe("too-long");
  });

  it("trimmt vor dem Zählen wie der Server", () => {
    expect(validateTeamName(`  ${"a".repeat(TEAM_NAME_MAX_CHARS)}  `)).toBeUndefined();
  });

  it("verlangt einen Namen", () => {
    expect(validateTeamName("")).toBe("required");
    expect(validateTeamName("   ")).toBe("required");
  });
});

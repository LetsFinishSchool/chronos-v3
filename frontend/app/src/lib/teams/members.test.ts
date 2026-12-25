import { beforeAll, describe, expect, it } from "vitest";
import { setLanguage } from "#lib/i18n";
import type { Member } from "#lib/teams/api";
import { isOnlyPerson, memberName } from "#lib/teams/members";

const self: Member = { personId: "a", name: "Anna", guest: false, self: true };
const guest: Member = { personId: "g", name: "Paul", guest: true, self: false };
const other: Member = { personId: "o", name: "Emma", guest: false, self: false };

describe("isOnlyPerson", () => {
  it("gilt für die eigene Person allein", () => expect(isOnlyPerson([self])).toBe(true));
  it("ignoriert Gäste", () => expect(isOnlyPerson([self, guest])).toBe(true));
  it("endet, sobald eine zweite Person da ist", () => expect(isOnlyPerson([self, guest, other])).toBe(false));
});

describe("memberName", () => {
  beforeAll(() => setLanguage("de"));

  it("nennt den Namen", () => expect(memberName(self)).toBe("Anna"));
  it("ersetzt fehlende und leere Namen", () => {
    expect(memberName({ name: null })).toBe("Ohne Namen");
    expect(memberName({ name: "  " })).toBe("Ohne Namen");
  });
});

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { SERVER_ERROR_CODES } from "../src/client.js";

const errorSource = new URL("../../../../crates/core/src/error.rs", import.meta.url);

/** Die Codes stehen in `ErrorCode::as_str`, eine Zeile je Variante: `Self::NotFound => "not_found"`. */
function serverCodes(): string[] {
  const source = readFileSync(errorSource, "utf8");
  return [...source.matchAll(/Self::\w+\s*=>\s*"([a-z_]+)"/g)].map((match) => match[1]!);
}

describe("SERVER_ERROR_CODES", () => {
  it("entspricht den Fehlercodes des Servers", () => {
    const codes = serverCodes();
    expect(codes.length).toBeGreaterThan(0);
    expect([...SERVER_ERROR_CODES].sort()).toEqual(codes.sort());
  });
});

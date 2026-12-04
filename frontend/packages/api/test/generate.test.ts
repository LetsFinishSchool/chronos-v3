import { describe, expect, it } from "vitest";
// @ts-expect-error: Skript ohne Typdeklaration
import { generate } from "../scripts/generate.mjs";
import example from "./fixtures/schema.json";

describe("generate", () => {
  // Die Dateien in fixtures/generated werden auch von tsc geprüft (Typtests).
  it("erzeugt Typen aus dem Beispielschema", async () => {
    const { types } = await generate(example);
    await expect(types).toMatchFileSnapshot("./fixtures/generated/types.ts");
  });

  it("erzeugt die Abbildung Operationsname -> Parameter und Ergebnis", async () => {
    const { operations } = await generate(example);
    await expect(operations).toMatchFileSnapshot("./fixtures/generated/operations.ts");
  });

  it("sortiert nach Name, auch bei unsortierter Eingabe", async () => {
    const reversed = { operations: [...example.operations].reverse() };
    expect(await generate(reversed)).toEqual(await generate(example));
  });

  it("erzeugt für ein Schema ohne Operationen gültige leere Dateien", async () => {
    const { types, operations } = await generate({ operations: [] });
    expect(types).toContain("export {};");
    expect(operations).toContain("export interface Operations {}");
  });

  it("lehnt gleichnamige, aber verschiedene Definitionen ab", async () => {
    const operation = (name: string, format: string) => ({
      name,
      params: { type: "object", $defs: { Id: { type: "string", format } }, properties: { id: { $ref: "#/$defs/Id" } } },
      result: { type: "object" },
    });
    await expect(
      generate({ operations: [operation("a.one", "uuid"), operation("b.two", "date")] }),
    ).rejects.toThrow(/Id/);
  });
});

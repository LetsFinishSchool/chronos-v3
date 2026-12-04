import { describe, expect, it } from "vitest";
import { colorTokenPaths, parseHex, resolveColor, resolveRgb, type TokenTree } from "./resolve";

const tree: TokenTree = {
  primitive: { white: { $type: "color", $value: "#FFFFFF" } },
  semantic: {
    a: { $type: "color", $value: "{primitive.white}" },
    b: { $type: "color", $value: "{semantic.a}" },
    loop1: { $type: "color", $value: "{semantic.loop2}" },
    loop2: { $type: "color", $value: "{semantic.loop1}" },
    group: { x: { $type: "color", $value: "#000000", $description: "x" } },
  },
};

describe("resolve", () => {
  it("löst verkettete Aliase auf", () => {
    expect(resolveColor(tree, "{semantic.b}")).toBe("#FFFFFF");
    expect(resolveRgb(tree, "semantic.b")).toEqual([255, 255, 255]);
  });

  it("lässt Hex-Werte unverändert", () => {
    expect(resolveColor(tree, "#123456")).toBe("#123456");
    expect(parseHex("#0000FF")).toEqual([0, 0, 255]);
  });

  it("meldet unbekannte Aliase und Zyklen", () => {
    expect(() => resolveColor(tree, "{primitive.nope}")).toThrow("Token not found");
    expect(() => resolveRgb(tree, "semantic.loop1")).toThrow("Alias cycle");
  });

  it("lehnt Nicht-Hex-Werte ab", () => {
    expect(() => parseHex("red")).toThrow("Not a #RRGGBB");
  });

  it("listet Farb-Tokens rekursiv", () => {
    expect(colorTokenPaths(tree, "semantic.group")).toEqual(["semantic.group.x"]);
  });
});

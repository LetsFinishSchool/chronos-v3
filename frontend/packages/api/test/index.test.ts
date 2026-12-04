import { describe, expect, it } from "vitest";
import * as api from "../src/index.js";

describe("Einstiegspunkt", () => {
  it("exportiert Client und Fehlertyp", () => {
    expect(api.call).toBeTypeOf("function");
    expect(api.createCall).toBeTypeOf("function");
    expect(new api.ApiError("x")).toBeInstanceOf(Error);
  });
});

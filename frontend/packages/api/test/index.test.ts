import { describe, expect, it } from "vitest";
import * as api from "../src/index.js";

describe("Einstiegspunkt", () => {
  it("exportiert Client und Fehlertyp", () => {
    expect(api.call).toBeTypeOf("function");
    expect(api.createCall).toBeTypeOf("function");
    expect(api.getSession).toBeTypeOf("function");
    expect(api.getInstance).toBeTypeOf("function");
    expect(api.setUnauthenticatedHandler).toBeTypeOf("function");
    expect(new api.ApiError("x")).toBeInstanceOf(Error);
  });
});

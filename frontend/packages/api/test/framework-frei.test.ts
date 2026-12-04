import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

// V-1 (ADR-007): Das Paket bleibt ohne Svelte nutzbar. Geprüft werden Quelltext, Skripte
// und die Abhängigkeiten in package.json.
const root = new URL("..", import.meta.url).pathname;
const FORBIDDEN = /(?:from|import|require\()\s*["'](?:svelte|@sveltejs\/)/;

function sourceFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === "node_modules" ? [] : sourceFiles(path);
    return /\.(?:ts|mjs|js|svelte)$/.test(entry.name) ? [path] : [];
  });
}

describe("@chronos/api ohne Svelte", () => {
  it("importiert nichts aus svelte oder @sveltejs/*", () => {
    const files = [...sourceFiles(join(root, "src")), ...sourceFiles(join(root, "scripts"))];
    expect(files.length).toBeGreaterThan(0);
    const offenders = files.filter((file) => FORBIDDEN.test(readFileSync(file, "utf8")));
    expect(offenders).toEqual([]);
  });

  it("erkennt einen verbotenen Import (Gegenprobe der Regel)", () => {
    expect(FORBIDDEN.test('import { onMount } from "svelte";')).toBe(true);
    expect(FORBIDDEN.test("import kit from '@sveltejs/kit'")).toBe(true);
    expect(FORBIDDEN.test('import { ApiError } from "./client.js";')).toBe(false);
  });

  it("deklariert keine Abhängigkeit auf svelte oder @sveltejs/*", () => {
    const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
    const names = ["dependencies", "devDependencies", "peerDependencies"].flatMap((key) =>
      Object.keys(manifest[key] ?? {}),
    );
    expect(names.filter((name) => name === "svelte" || name.startsWith("@sveltejs/"))).toEqual([]);
  });
});

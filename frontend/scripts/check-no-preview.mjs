import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const buildDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "app", "build");
const MARKER = "Vorschau Basiskomponenten";

function* files(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) yield* files(full);
    else yield full;
  }
}

const offenders = [...files(buildDir)].filter(
  (file) => /(^|[\\/])(build-)?preview([\\/]|$)/i.test(path.relative(buildDir, file)) || readFileSync(file, "utf8").includes(MARKER),
);

if (offenders.length > 0) {
  console.error(`Der Produktions-Build enthält Vorschau-Dateien:\n${offenders.join("\n")}`);
  process.exit(1);
}
console.log("Produktions-Build enthält nichts aus preview/.");

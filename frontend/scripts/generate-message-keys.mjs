import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "@fluent/syntax";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const source = readFileSync(path.join(root, "i18n", "de", "ui.ftl"), "utf8");
const target = path.join(root, "frontend", "app", "src", "lib", "message-keys.ts");

const resource = parse(source, { withSpans: false });
const junk = resource.body.filter((entry) => entry.type === "Junk");
if (junk.length > 0) {
  console.error(`i18n/de/ui.ftl enthält Syntaxfehler: ${junk.map((j) => j.content.trim()).join(" | ")}`);
  process.exit(1);
}

const keys = resource.body.filter((entry) => entry.type === "Message").map((entry) => entry.id.name);
const union = keys.map((key) => `  | ${JSON.stringify(key)}`).join("\n");
writeFileSync(
  target,
  `// Generated, do not edit. Quelle: i18n/de/ui.ftl, erzeugt mit \`npm run i18n:keys\`.\nexport type MessageKey =\n${union};\n`,
);

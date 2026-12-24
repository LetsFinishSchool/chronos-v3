import { appendFileSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const buildDir = fileURLToPath(new URL("../app/build", import.meta.url));

function* walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) yield* walk(full);
    else yield full;
  }
}

const files = [...walk(buildDir)]
  .filter((file) => /\.(js|css)$/.test(file))
  .map((file) => ({
    name: path.relative(buildDir, file),
    bytes: gzipSync(readFileSync(file)).length,
  }))
  .sort((a, b) => b.bytes - a.bytes || a.name.localeCompare(b.name));

const kb = (bytes) => (bytes / 1024).toFixed(2);
const total = files.reduce((sum, file) => sum + file.bytes, 0);

const lines = [
  "### Bundle-Größe (gzip, JS und CSS)",
  "",
  "| Datei | KB |",
  "|---|---:|",
  ...files.map((file) => `| \`${file.name}\` | ${kb(file.bytes)} |`),
  `| **Gesamt** | **${kb(total)}** |`,
  "",
];
// G-5 (ADR-007): Der Einstieg der Gastseiten darf höchstens 60 KB komprimiert übertragen. Gezählt wird, was jede Gastseite lädt: HTML, JS, CSS.
// Das Logo (SVG) und Schriften zählen nicht mit; der Einstieg lädt keine Webschriften.
const GUEST_BUDGET_BYTES = 60 * 1024;
const GUEST_PAGES = ["gast/index.html", "gast/zurueck/index.html", "beitreten/index.html"];

function guestPageBytes(page) {
  const html = readFileSync(path.join(buildDir, page), "utf8");
  const refs = [...html.matchAll(/(?:src|href)="(\/_app\/[^"]+\.(?:js|css))"/g)].map((match) => match[1]);
  if (refs.length === 0) throw new Error(`${page} verweist auf keine Datei unter /_app/; das Budget wäre sonst leer erfüllt.`);
  const parts = [{ name: page, bytes: gzipSync(html).length }];
  for (const ref of new Set(refs)) {
    parts.push({ name: ref.slice(1), bytes: gzipSync(readFileSync(path.join(buildDir, ref))).length });
  }
  return { page, parts, total: parts.reduce((sum, part) => sum + part.bytes, 0) };
}

const guest = GUEST_PAGES.map(guestPageBytes);
const overBudget = guest.filter((entry) => entry.total > GUEST_BUDGET_BYTES);
lines.push(
  "### Einstieg der Gastseiten (G-5, Budget 60 KB gzip)",
  "",
  "| Seite | KB | Budget |",
  "|---|---:|---|",
  ...guest.map((entry) => `| \`${entry.page}\` | ${kb(entry.total)} | ${entry.total > GUEST_BUDGET_BYTES ? "überschritten" : "eingehalten"} |`),
  "",
);
const output = lines.join("\n");

console.log(output);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, output);

if (overBudget.length > 0) {
  console.error(`Größenbudget G-5 überschritten: ${overBudget.map((entry) => `${entry.page} (${kb(entry.total)} KB)`).join(", ")}`);
  process.exit(1);
}

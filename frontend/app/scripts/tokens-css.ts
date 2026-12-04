import { readFileSync, writeFileSync } from "node:fs";
import { generateCss } from "../src/lib/tokens/generate-css.ts";

const source = new URL("../../../designs/tokens/tokens.json", import.meta.url);
const target = new URL("../src/lib/tokens/tokens.css", import.meta.url);

writeFileSync(target, generateCss(JSON.parse(readFileSync(source, "utf8"))));

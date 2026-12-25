import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Zweiter Build nach dem SvelteKit-Build: der Einstieg der Gastseiten (ADR-007 Variante A) ohne SvelteKit und ohne Router.
// Er schreibt in dasselbe Verzeichnis `build/` (nicht leeren); der Server liefert `gast/index.html` für `/gast/`.
const page = (path: string) => fileURLToPath(new URL(`./src/guest/${path}`, import.meta.url));

export default defineConfig({
  root: "src/guest",
  publicDir: false,
  plugins: [svelte()],
  build: {
    outDir: "../../build",
    emptyOutDir: false,
    // Unter `_app/immutable/` liefert der Server die Dateien mit langem Cache (Dateinamen tragen den Hash).
    assetsDir: "_app/immutable/gast",
    rollupOptions: {
      input: { gast: page("gast/index.html"), zurueck: page("gast/zurueck/index.html"), beitreten: page("beitreten/index.html") },
    },
  },
});

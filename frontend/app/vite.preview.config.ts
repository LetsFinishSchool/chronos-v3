import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Eigener Build ohne SvelteKit: Die Vorschau gehört nicht zum Produktions-Build (`npm run build`).
export default defineConfig({
  root: "preview",
  // Die Logos der Kopfzeile liegen in static/, wie im Produktions-Build.
  publicDir: fileURLToPath(new URL("./static", import.meta.url)),
  plugins: [svelte()],
  build: {
    outDir: "../build-preview",
    emptyOutDir: true,
    // session.html trägt die Hülle aus dem Wurzel-Layout mit einer Seite, die einen Operationsaufruf macht (Tests zu #161).
    rollupOptions: {
      input: {
        index: fileURLToPath(new URL("./preview/index.html", import.meta.url)),
        session: fileURLToPath(new URL("./preview/session.html", import.meta.url)),
      },
    },
  },
  preview: { host: "127.0.0.1", port: 4319, strictPort: true },
});

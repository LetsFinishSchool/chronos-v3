import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Eigener Build ohne SvelteKit: Die Vorschau gehört nicht zum Produktions-Build (`npm run build`).
export default defineConfig({
  root: "preview",
  plugins: [svelte()],
  build: { outDir: "../build-preview", emptyOutDir: true },
  preview: { host: "127.0.0.1", port: 4319, strictPort: true },
});

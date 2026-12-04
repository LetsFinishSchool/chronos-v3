import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
  // Die Kataloge liegen im Repo-Wurzelverzeichnis (ADR-010); nur i18n/ freigeben, damit der Dev-Server dort keine lokalen Geheimdateien ausliefert.
  server: { fs: { allow: ["..", "../../i18n"] } },
  test: {
    include: ["src/**/*.test.ts", "src/**/*.test.svelte.ts"],
    // Ohne dies liefert Vitest CSS auch bei ?raw als leeren Text (Aktualitätstest für tokens.css).
    css: { include: [/tokens\.css/] },
  },
});

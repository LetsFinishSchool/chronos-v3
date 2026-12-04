import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
  // Die Kataloge liegen im Repo-Wurzelverzeichnis, außerhalb des Vite-Projekts (ADR-010).
  server: { fs: { allow: ["../.."] } },
  test: {
    include: ["src/**/*.test.ts", "src/**/*.test.svelte.ts"],
  },
});

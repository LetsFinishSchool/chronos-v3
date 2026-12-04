import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
  test: {
    include: ["src/**/*.test.ts"],
    // Ohne dies liefert Vitest CSS auch bei ?raw als leeren Text (Aktualitätstest für tokens.css).
    css: { include: [/tokens\.css/] },
  },
});

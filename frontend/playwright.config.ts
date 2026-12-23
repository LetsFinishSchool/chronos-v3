import path from "node:path";
import { defineConfig, devices } from "@playwright/test";

const port = 4318;
const previewPort = 4319;
const repoRoot = path.resolve(__dirname, "..");
const buildDir = path.join(__dirname, "app", "build");

export default defineConfig({
  testDir: "./e2e",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: `http://127.0.0.1:${port}`,
    locale: "de-DE",
    // Playwright fängt Anfragen aus einem Service Worker nicht ab; `page.route` griffe bei Navigationen ins Leere. Nur service-worker.spec.ts schaltet ihn ein.
    serviceWorkers: "block",
    // Die Oberfläche zeigt Zeiten in der Zone des Browsers; die Tests erwarten Berliner Zeit, solange sie nichts anderes setzen.
    timezoneId: "Europe/Berlin",
  },
  projects: [
    { name: "chromium", testIgnore: "components/**", use: { ...devices["Desktop Chrome"] } },
    {
      name: "components",
      testMatch: "components/**/*.spec.ts",
      use: { ...devices["Desktop Chrome"], baseURL: `http://127.0.0.1:${previewPort}` },
    },
  ],
  webServer: webServers(),
});

// Playwright startet alle webServer, auch bei `--project`. Die Komponententests sollen ohne Rust-Binary und Datenbank laufen,
// deshalb wird nur gestartet, was die gewählten Projekte brauchen.
function webServers() {
  const argv = process.argv;
  const selected = argv.flatMap((arg, i) => (arg === "--project" ? [argv[i + 1]] : arg.startsWith("--project=") ? [arg.slice(10)] : []));
  const wants = (name: string) => selected.length === 0 || selected.includes(name);

  const servers = [];
  if (wants("chromium")) {
    // Das Binary braucht migrierte Datenbank und DATABASE_URL_APP aus der Umgebung des Aufrufers.
    servers.push({
      command: "cargo run --locked -p chronos -- serve",
      cwd: repoRoot,
      url: `http://127.0.0.1:${port}/healthz`,
      reuseExistingServer: !process.env.CI,
      timeout: 300_000,
      env: {
        CHRONOS_LISTEN: `127.0.0.1:${port}`,
        CHRONOS_FRONTEND_DIR: buildDir,
        // Ohne Sitzung gilt im Testmodus der feste Test-Principal; Produktion lehnt die Anfragen mit 401 ab.
        CHRONOS_ENV: "test",
        // Auch im Testmodus verlangt `serve` die Anmeldekonfiguration. Die Werte sind Wegwerfwerte: Der
        // Identitätsdienst wird nie gefragt, die Tests melden niemanden an.
        CHRONOS_PUBLIC_URL: `http://127.0.0.1:${port}`,
        CHRONOS_OIDC_ISSUER: "http://127.0.0.1:9/realms/chronos",
        CHRONOS_OIDC_CLIENT_ID: "chronos-e2e",
        CHRONOS_OIDC_CLIENT_SECRET: "e2e-not-a-secret",
        CHRONOS_SESSION_KEYS: "e2e:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
      },
    });
  }
  if (wants("components")) {
    servers.push({
      command: "npx vite preview --config vite.preview.config.ts",
      cwd: path.join(__dirname, "app"),
      url: `http://127.0.0.1:${previewPort}/`,
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
    });
  }
  return servers;
}

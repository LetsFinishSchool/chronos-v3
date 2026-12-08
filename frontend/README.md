# Frontend

Svelte 5 mit SvelteKit als statischer Build (ADR-007). Die Anwendung liegt in `app/`, `frontend/` ist die npm-Workspace-Wurzel.

```sh
npm --prefix frontend ci
npm --prefix frontend run build   # Ausgabe: frontend/app/build
npm --prefix frontend run check   # svelte-check
cargo run -p chronos -- serve     # liefert den Build aus (CHRONOS_FRONTEND_DIR, Standard frontend/app/build)
```

`serve` braucht `DATABASE_URL_APP` und eine migrierte Datenbank. Ohne `CHRONOS_ENV` läuft es als Produktion und verlangt die Konfiguration der Anmeldung (`CHRONOS_PUBLIC_URL`, `CHRONOS_OIDC_*`, `CHRONOS_SESSION_KEYS`); lokal also `CHRONOS_ENV=development` setzen, dann entfällt sie.

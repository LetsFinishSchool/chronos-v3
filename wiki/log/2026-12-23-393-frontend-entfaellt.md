# [2026-12-23] ingest | #393 Frontend: Texte und Tests auf „entfällt“ umstellen

`i18n/de/ui.ftl` und E2E-/Unit-Tests auf die Wortwahl aus Story #391 umgestellt (Schlüssel unverändert, `i18n:keys` ohne Änderung). `code/frontend.md` um die Wortwahl ergänzt. Stolperstein: E2E lokal braucht `SQLX_OFFLINE=true cargo run -- migrate` und `npm run preview:build` vor `playwright test`.

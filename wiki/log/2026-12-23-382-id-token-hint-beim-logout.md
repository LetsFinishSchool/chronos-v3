# [2026-12-23] ingest | issue:#382

`logout` schickt das gespeicherte ID-Token als `id_token_hint` (`end_session_url` mit `Option`), Weiterleitung `no-store` und `no-referrer`; Mock-Logout-Endpunkt. Seiten `code/identity-adapter.md`, `code/anmeldung-und-sitzung-web.md` ergänzt, Stolperstein doppelte Migrationsversion.

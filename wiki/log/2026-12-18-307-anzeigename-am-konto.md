# [2026-12-18] ingest | #307 Anzeigename am Konto

Spalte `person.display_name`, Scope `profile`, `Login.display_name`; `find_or_create_by_subject`/`sign_in` belegen den Namen nur vor, solange er `NULL` ist. Wiki-Seiten Sitzungen/Konten, Identity-Adapter und Anmeldung im Web nachgeführt; Stolperstein geteilter lokaler Postgres bei parallelen Zweigen.

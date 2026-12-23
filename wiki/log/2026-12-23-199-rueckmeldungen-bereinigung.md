# [2026-12-23] ingest | #199 Soft-Delete für Rückmeldungen anbinden
`purge_appointments` löscht Rückmeldungen und deren Verlauf vor den Terminen (vorher `23503`, Bereinigung blockiert). Keine Löschspalten an `response` (PO). Wiki: Bereinigung, Antworten, Termine, Test-Postgres im RAM als Stolperstein.

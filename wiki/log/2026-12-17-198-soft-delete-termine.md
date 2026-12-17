# [2026-12-17] ingest | Issue #198 Soft-Delete für Termine

Migration `appointment_soft_delete`, Filter `deleted_at IS NULL` in allen Terminabfragen, `delete_appointment` und `delete_appointments_of_teams`, `purge_appointments` entfernt einzeln gelöschte Termine nach 30 Tagen (`purged_appointments`). Seiten: `code/termine.md`, `code/bereinigung-geloeschter-teams.md`, `code/worker-and-outbox.md`.

-- Der Verlauf speichert keinen Vorher-Zustand (K-004, Entscheidung des Product Owners
-- 2026-12-06). Eine neue Migration statt Änderung von 20261125010000: sqlx prüft die
-- Prüfsumme angewandter Migrationen.
ALTER TABLE history DROP COLUMN previous_state;

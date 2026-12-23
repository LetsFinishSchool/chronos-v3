-- Zustelllauf (#323): Wann ein Versand begonnen hat, damit eine hängende Zeile nach einer Frist
-- erkannt wird, und die Zeitzone der Person für die Formatierung von Zeitangaben (K-007).
ALTER TABLE notification ADD COLUMN claimed_at timestamptz;

ALTER TABLE person ADD COLUMN time_zone text
    CONSTRAINT person_time_zone_not_empty CHECK (time_zone <> '');

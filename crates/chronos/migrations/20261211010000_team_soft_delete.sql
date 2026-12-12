-- Löschzustand für Teams (K-004, #33): ein gelöschtes Team samt Unter-Teams trägt dieselbe
-- Gruppenkennung und denselben Zeitpunkt, damit es später als Ganzes wiederherstellbar ist.
-- Mitgliedschaften bleiben unverändert bestehen.
ALTER TABLE team
    ADD COLUMN deleted_at timestamptz,
    ADD COLUMN deletion_group_id uuid,
    ADD CONSTRAINT team_deletion_state CHECK ((deleted_at IS NULL) = (deletion_group_id IS NULL));

-- Für den Bereinigungslauf nach 30 Tagen (#193); lebende Teams sind nicht im Index.
CREATE INDEX team_deleted_at ON team (deleted_at) WHERE deleted_at IS NOT NULL;

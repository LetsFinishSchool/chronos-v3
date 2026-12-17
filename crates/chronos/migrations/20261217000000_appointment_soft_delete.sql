-- Löschzustand für Termine (K-004, #198), wie bei Teams (#33): Ein Termin, der mit seinem Team
-- gelöscht wird, trägt dessen Gruppenkennung, damit er später mit dem Team zurückkommt.
ALTER TABLE appointment
    ADD COLUMN deleted_at timestamptz,
    ADD COLUMN deletion_group_id uuid,
    ADD CONSTRAINT appointment_deletion_state CHECK ((deleted_at IS NULL) = (deletion_group_id IS NULL));

-- Für den Bereinigungslauf nach 30 Tagen; lebende Termine sind nicht im Index.
CREATE INDEX appointment_deleted_at ON appointment (deleted_at) WHERE deleted_at IS NOT NULL;

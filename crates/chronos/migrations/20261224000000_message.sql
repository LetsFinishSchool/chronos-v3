-- Terminnachricht (M-001, #138). Nutzernachrichten tragen Text, Systemnachrichten Parameter für
-- eine übersetzbare Vorlage. Löschen entfernt den Text, der Platzhalter bleibt. Keine eigenen
-- Löschgruppen-Spalten: Die Bereinigung entfernt die Zeilen mit dem Termin (wie bei `response`).

CREATE TABLE message (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    appointment_id uuid NOT NULL REFERENCES appointment (id),
    author_id uuid NOT NULL REFERENCES person (id),
    kind text NOT NULL CONSTRAINT message_kind_known CHECK (kind IN ('user', 'system')),
    body text,
    params jsonb,
    -- Ereignis in `outbox` ohne Fremdschlüssel wie bei `notification`; die Eindeutigkeit sorgt
    -- dafür, dass die Systemnachricht je Ereignis nur einmal entsteht. Importierte Nachrichten
    -- (#45) haben keins.
    event_id bigint,
    created_at timestamptz NOT NULL DEFAULT now(),
    deleted_at timestamptz,
    -- Jeweils ausdrücklich `IS NOT NULL`: Ein CHECK verwirft nur FALSE, nicht NULL.
    CONSTRAINT message_body_length CHECK (
        kind <> 'user'
        OR (deleted_at IS NULL AND body IS NOT NULL AND char_length(body) BETWEEN 1 AND 2000)
        OR (deleted_at IS NOT NULL AND body IS NULL)
    ),
    CONSTRAINT message_system_shape CHECK (
        kind <> 'system'
        OR (body IS NULL AND params IS NOT NULL AND jsonb_typeof(params) = 'object')
    ),
    CONSTRAINT message_deleted_only_user CHECK (deleted_at IS NULL OR kind = 'user')
);

CREATE INDEX message_appointment_created ON message (appointment_id, created_at, id);
CREATE UNIQUE INDEX message_event_id_key ON message (event_id) WHERE event_id IS NOT NULL;

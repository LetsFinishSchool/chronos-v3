-- Termin (M-001, M-003, K-007, #241). „Vergangen“ wird nicht gespeichert, es ergibt sich aus dem
-- Ende. Löschzustand (#198) und Veranstaltung (F-004) kommen mit eigenen Migrationen.

CREATE TABLE appointment (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id uuid NOT NULL REFERENCES team (id),
    kind text NOT NULL CONSTRAINT appointment_kind_known CHECK (kind IN ('meeting', 'deadline')),
    -- char_length zählt Unicode-Zeichen, nicht Bytes (wie bei team.name).
    title text NOT NULL
        CONSTRAINT appointment_title_length CHECK (char_length(title) BETWEEN 1 AND 100),
    description text NOT NULL DEFAULT ''
        CONSTRAINT appointment_description_length CHECK (char_length(description) <= 2000),
    location text NOT NULL DEFAULT ''
        CONSTRAINT appointment_location_length CHECK (char_length(location) <= 100),
    starts_at timestamptz NOT NULL,
    -- Eine Frist oder Marke hat nur einen Zeitpunkt.
    ends_at timestamptz,
    time_zone text NOT NULL CONSTRAINT appointment_time_zone_not_empty CHECK (time_zone <> ''),
    status text NOT NULL DEFAULT 'planned'
        CONSTRAINT appointment_status_known CHECK (status IN ('planned', 'cancelled')),
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT appointment_kind_ends_at CHECK (
        (kind = 'meeting' AND ends_at IS NOT NULL AND ends_at > starts_at) OR (kind = 'deadline' AND ends_at IS NULL)
    )
);

CREATE INDEX appointment_team_starts_at ON appointment (team_id, starts_at);

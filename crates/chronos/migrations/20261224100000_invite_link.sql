-- Einladungslink (K-002, ADR-008, #443): Termin-Gastlink oder Team-Link. Der Link steht nur beim
-- Erzeugen im Klartext vor Augen; in der Datenbank liegt allein der SHA-256 des Tokens.
-- Die Gültigkeit bestimmt `chronos_domain::invite_links`: Bei Team-Links gilt `expires_at`, bei
-- Termin-Links Terminende + 30 Tage, berechnet aus `appointment.ends_at` (ein Verschieben des
-- Termins verschiebt damit den Ablauf).

CREATE TABLE invite_link (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    kind text NOT NULL CONSTRAINT invite_link_kind_known CHECK (kind IN ('team', 'appointment')),
    team_id uuid REFERENCES team (id),
    appointment_id uuid REFERENCES appointment (id),
    token_hash bytea NOT NULL UNIQUE
        CONSTRAINT invite_link_token_hash_length CHECK (octet_length(token_hash) = 32),
    created_by uuid NOT NULL REFERENCES person (id),
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz,
    revoked_at timestamptz,
    -- Jeweils ausdrücklich `IS NOT NULL`/`IS NULL`: Ein CHECK verwirft nur FALSE, nicht NULL.
    CONSTRAINT invite_link_target CHECK (
        (kind = 'team' AND team_id IS NOT NULL AND appointment_id IS NULL)
        OR (kind = 'appointment' AND appointment_id IS NOT NULL AND team_id IS NULL)
    ),
    CONSTRAINT invite_link_expiry CHECK (
        (kind = 'team' AND expires_at IS NOT NULL)
        OR (kind = 'appointment' AND expires_at IS NULL)
    )
);

CREATE INDEX invite_link_team ON invite_link (team_id) WHERE team_id IS NOT NULL;
CREATE INDEX invite_link_appointment ON invite_link (appointment_id) WHERE appointment_id IS NOT NULL;

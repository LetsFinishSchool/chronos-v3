-- Sitzungen und Zuordnung zur Keycloak-Person (ADR-008 Abschnitt 1, #156).

-- Gäste haben keine Keycloak-Kennung; UNIQUE erlaubt mehrere NULL. Ein leeres `sub` würde
-- alle fehlerhaften Logins auf ein Konto abbilden.
ALTER TABLE person ADD COLUMN oidc_subject text UNIQUE CHECK (oidc_subject <> '');

CREATE TABLE session (
    -- SHA-256 des Cookie-Werts; der Klartext wird nie gespeichert.
    token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    person_id uuid NOT NULL REFERENCES person (id) ON DELETE CASCADE,
    -- Claim `sid` von Keycloak, Schlüssel für den Back-Channel-Logout.
    oidc_session_id text,
    -- AES-256-GCM; `key_id` nennt den Schlüssel für die Rotation.
    refresh_token_ciphertext bytea NOT NULL,
    refresh_token_nonce bytea NOT NULL CHECK (octet_length(refresh_token_nonce) = 12),
    key_id text NOT NULL,
    created_at timestamptz NOT NULL,
    last_seen_at timestamptz NOT NULL,
    next_refresh_at timestamptz NOT NULL,
    -- Beginn der aktuellen Fehlschlagserie des Heartbeats (Alarm nach einer Stunde, ADR-008).
    refresh_failed_since timestamptz
);

CREATE INDEX session_person ON session (person_id);
CREATE INDEX session_oidc_session_id ON session (oidc_session_id) WHERE oidc_session_id IS NOT NULL;
CREATE INDEX session_next_refresh_at ON session (next_refresh_at);
CREATE INDEX session_last_seen_at ON session (last_seen_at);

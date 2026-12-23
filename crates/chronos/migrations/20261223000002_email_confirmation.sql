-- Bestätigung der Benachrichtigungsadresse (#329). Das Token steht nur als Hash in der Tabelle.
-- Die Adresse wird mitgespeichert, damit eine Bestätigung ungültig wird, sobald die Person
-- die Adresse zwischen Anfrage und Bestätigung geändert hat.

CREATE TABLE email_confirmation (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    person uuid NOT NULL REFERENCES person (id),
    email text NOT NULL CONSTRAINT email_confirmation_email_not_empty CHECK (email <> ''),
    token_hash bytea NOT NULL CONSTRAINT email_confirmation_token_hash_unique UNIQUE
        CONSTRAINT email_confirmation_token_hash_length CHECK (length(token_hash) = 32),
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Für die Begrenzung je Person und Stunde.
CREATE INDEX email_confirmation_person_created_at ON email_confirmation (person, created_at);

-- Zustellziele einer Person (#328): E-Mail-Adresse für Benachrichtigungen und Push-Abos.
-- Die Bestätigung der Adresse (Token, Mail) folgt mit #329.

ALTER TABLE person
    ADD COLUMN notify_email text,
    ADD COLUMN notify_email_confirmed_at timestamptz,
    -- Ein Gast oder eine Regel hat nie eine Adresse; die Länge prüft der Code vorab, die
    -- Datenbank hält nur die Grenze aus RFC 5321.
    ADD CONSTRAINT person_notify_email_length CHECK (char_length(notify_email) BETWEEN 1 AND 254),
    -- NULL im CHECK lässt durch: Ohne Adresse darf es keine Bestätigung geben.
    ADD CONSTRAINT person_notify_email_confirmed_needs_address
        CHECK (notify_email_confirmed_at IS NULL OR notify_email IS NOT NULL);

CREATE TABLE push_subscription (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    person uuid NOT NULL REFERENCES person (id),
    endpoint text NOT NULL CONSTRAINT push_subscription_endpoint_unique UNIQUE
        CONSTRAINT push_subscription_endpoint_https CHECK (endpoint LIKE 'https://%'),
    p256dh text NOT NULL CONSTRAINT push_subscription_p256dh_not_empty CHECK (p256dh <> ''),
    auth text NOT NULL CONSTRAINT push_subscription_auth_not_empty CHECK (auth <> ''),
    user_agent text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    last_used_at timestamptz
);

CREATE INDEX push_subscription_person ON push_subscription (person);

-- Gast (ADR-008 Abschnitt 4, #447): Zu jeder Gast-Person (`person.kind = 'guest'`) gehört
-- genau eine Zeile mit dem Link, über den sie beigetreten ist, und den Hashes ihres Cookie-
-- Tokens und ihres Rückkehr-Tokens. Im Klartext steht keines der beiden Token in der Datenbank.
-- Ob ein Gast noch Zugriff hat, entscheidet allein die Gültigkeit seines Links
-- (`chronos_core::invite_links`), geprüft bei jedem Zugriff; ein eigener Ablauf fehlt deshalb.

CREATE TABLE guest (
    person_id uuid PRIMARY KEY REFERENCES person (id),
    link_id uuid NOT NULL REFERENCES invite_link (id),
    session_hash bytea NOT NULL UNIQUE
        CONSTRAINT guest_session_hash_length CHECK (octet_length(session_hash) = 32),
    return_hash bytea NOT NULL UNIQUE
        CONSTRAINT guest_return_hash_length CHECK (octet_length(return_hash) = 32),
    created_at timestamptz NOT NULL DEFAULT now(),
    last_seen_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX guest_link ON guest (link_id);

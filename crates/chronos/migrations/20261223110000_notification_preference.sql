-- Benachrichtigungseinstellungen je Person, Ereignisart und Kanal (#394).
-- Gespeichert werden nur Abweichungen vom Standard „an“; `chronos_app` bekommt die Rechte über
-- die Standardrechte der ersten Migration.

CREATE TABLE notification_preference (
    person uuid NOT NULL REFERENCES person (id),
    event text NOT NULL
        CONSTRAINT notification_preference_event_length CHECK (char_length(event) BETWEEN 1 AND 100),
    channel text NOT NULL
        CONSTRAINT notification_preference_channel_known CHECK (channel IN ('push', 'email')),
    enabled boolean NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (person, event, channel)
);

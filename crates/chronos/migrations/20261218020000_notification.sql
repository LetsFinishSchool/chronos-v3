-- Protokoll und Warteschlange der Zustellung (K-003 Punkt 2 bis 4, QA-004, #315). Eine Zeile je
-- Ereignis, Empfänger und Kanal; der Unique-Schlüssel macht das Planen wiederholbar, ohne dass
-- doppelt zugestellt wird.

CREATE TABLE notification (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    event_id bigint NOT NULL REFERENCES outbox (id),
    -- Benachrichtigungsart, zum Beispiel `appointment.created`.
    kind text NOT NULL CONSTRAINT notification_kind_not_empty CHECK (kind <> ''),
    recipient uuid NOT NULL REFERENCES person (id),
    channel text NOT NULL CONSTRAINT notification_channel_known CHECK (channel IN ('push', 'email')),
    -- Auslöser des Ereignisses, nicht der Empfänger (K-003 Punkt 2).
    trigger_actor uuid NOT NULL REFERENCES person (id),
    correlation_id uuid NOT NULL,
    -- Parameter für den Text, ohne Geheimnisse.
    params jsonb NOT NULL,
    status text NOT NULL
        CONSTRAINT notification_status_known CHECK (status IN ('pending', 'sending', 'sent', 'failed', 'skipped')),
    attempts int NOT NULL DEFAULT 0 CONSTRAINT notification_attempts_not_negative CHECK (attempts >= 0),
    next_attempt_at timestamptz,
    last_error text,
    -- Die Zeile, deren Zustellung diese als Ersatzkanal ersetzt.
    fallback_of bigint REFERENCES notification (id),
    created_at timestamptz NOT NULL DEFAULT now(),
    sent_at timestamptz,
    CONSTRAINT notification_sent_at_iff_sent CHECK ((status = 'sent') = (sent_at IS NOT NULL)),
    CONSTRAINT notification_once_per_event_recipient_channel UNIQUE (event_id, recipient, channel)
);

CREATE INDEX notification_due ON notification (next_attempt_at) WHERE status = 'pending';

-- Für die spätere Auswertung je Person (#27).
CREATE INDEX notification_recipient_created_at ON notification (recipient, created_at);

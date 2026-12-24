-- Meldung einer Nutzernachricht (M-001, #427). Ausgewertet wird sie noch nirgends; die Tabelle
-- hält fest, wer welche Nachricht aus welchem Grund gemeldet hat.
--
-- `body_copy` ist der Text zum Zeitpunkt der Meldung: Löschen entfernt den Text aus `message`,
-- die Meldung soll ihn behalten. `reason` bleibt wie `body_copy` unverändert, deshalb nimmt die
-- Rolle der Anwendung keine UPDATEs. DELETE bleibt, weil die Bereinigung (#198) als `chronos_app`
-- läuft und die Meldungen mit ihrem Termin entfernt.

CREATE TABLE message_report (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    message_id uuid NOT NULL REFERENCES message (id),
    reporter_id uuid NOT NULL REFERENCES person (id),
    reason text NOT NULL CONSTRAINT message_report_reason_length CHECK (
        char_length(reason) BETWEEN 1 AND 500
    ),
    body_copy text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT message_report_message_reporter_key UNIQUE (message_id, reporter_id)
);

CREATE INDEX message_report_message ON message_report (message_id);

REVOKE UPDATE ON message_report FROM chronos_app;

-- Termin-Zugang einer Person (Story #54, #531): Ein Konto, das Antworten über einen
-- Termin-Gastlink übernommen hat, behält Zugang zu diesem einen Termin, ohne Mitglied des Teams
-- zu werden. Die Zeile entsteht nur in `guest.claim` (#463). Ein eigener Ablauf fehlt: Der
-- Zugang gilt wie der Gastlink bis Terminende + 30 Tage und liest das Ende aus dem Termin, damit
-- ein verschobener Termin den Zugang mitnimmt.

CREATE TABLE appointment_access (
    person_id uuid NOT NULL REFERENCES person (id),
    -- CASCADE: Die Bereinigung entfernt den Termin, der Zugang hat danach keinen Sinn mehr.
    appointment_id uuid NOT NULL REFERENCES appointment (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (person_id, appointment_id)
);

CREATE INDEX appointment_access_appointment ON appointment_access (appointment_id);

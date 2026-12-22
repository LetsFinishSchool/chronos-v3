-- Rückmeldung einer Person zu einem Termin (M-001, M-003, #300). Nur gegebene Antworten haben
-- eine Zeile; „offen“ ist die Differenz zu den Mitgliedern des Teams und wird nicht gespeichert.
-- Löschzustand (#199) und Gast-Schlüssel (#51) kommen mit eigenen Migrationen, deshalb der
-- Surrogat-Schlüssel neben dem eindeutigen Paar.

CREATE TABLE response (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    appointment_id uuid NOT NULL REFERENCES appointment (id),
    person_id uuid NOT NULL REFERENCES person (id),
    status text NOT NULL CONSTRAINT response_status_known CHECK (status IN ('accepted', 'declined')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT response_appointment_person_key UNIQUE (appointment_id, person_id)
);

CREATE INDEX response_person ON response (person_id);

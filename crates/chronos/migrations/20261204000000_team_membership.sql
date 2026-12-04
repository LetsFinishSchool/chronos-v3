-- Teams und Mitgliedschaften (M-001, K-001, #92).

CREATE TABLE team (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- char_length zählt Unicode-Zeichen, nicht Bytes (Entscheidung Product Owner).
    name text NOT NULL CONSTRAINT team_name_length CHECK (char_length(name) BETWEEN 1 AND 32),
    -- Wird erst mit #10 (Unter-Teams) befüllt; die Spalte steht schon hier, damit #10
    -- keine Umbau-Migration braucht.
    parent_team_id uuid REFERENCES team (id),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE membership (
    person_id uuid NOT NULL REFERENCES person (id),
    team_id uuid NOT NULL REFERENCES team (id),
    PRIMARY KEY (person_id, team_id)
);

-- Der Primärschlüssel deckt Abfragen nach Person ab; Mitglieder eines Teams braucht einen eigenen Index.
CREATE INDEX membership_team ON membership (team_id);

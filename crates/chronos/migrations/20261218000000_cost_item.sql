-- Kostenposten (K-005, RB-010, QA-009): ein Einzelposten je kostenverursachendem Aufruf.

CREATE TABLE cost_item (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    person_id uuid,
    team_id uuid,
    trigger_name text NOT NULL,
    correlation_id uuid NOT NULL,
    provider text NOT NULL,
    unit text NOT NULL,
    quantity bigint NOT NULL CHECK (quantity >= 0),
    -- Mikro-Euro: 1 € = 1.000.000. Nur EUR, Fremdwährungen rechnet der Aufrufer vorher um.
    amount_micro_eur bigint NOT NULL CHECK (amount_micro_eur >= 0),
    outcome text NOT NULL CHECK (outcome IN ('succeeded', 'failed')),
    occurred_at timestamptz NOT NULL,
    -- Zuordnung: Benutzer; ist das unmöglich, Team. Unzuordenbare Posten gibt es nicht.
    CONSTRAINT cost_item_attribution CHECK (num_nonnulls(person_id, team_id) = 1)
);

CREATE INDEX cost_item_person ON cost_item (person_id, occurred_at);
CREATE INDEX cost_item_team ON cost_item (team_id, occurred_at);
CREATE INDEX cost_item_correlation ON cost_item (correlation_id);

-- Bewusst kein Fremdschlüssel auf person und team: Posten belegen die Anbieterrechnung auch
-- dann, wenn `team.purge_expired` das Team endgültig entfernt hat; ein Fremdschlüssel würde
-- die Bereinigung blockieren oder die Posten löschen.

-- Posten sind unveränderlich: die Anwendung darf nur anhängen und lesen.
REVOKE UPDATE, DELETE ON cost_item FROM chronos_app;

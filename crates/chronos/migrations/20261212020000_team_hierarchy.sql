-- Team-Baum: Index, Selbstverweis und Zyklenschutz für team.parent_team_id (K-001, #186).

CREATE INDEX team_parent ON team (parent_team_id);

ALTER TABLE team
    ADD CONSTRAINT team_not_own_parent CHECK (parent_team_id <> id);

-- Beim Anlegen entsteht kein Zyklus, denn ein neues Team hat keine Kinder. Das Umhängen gibt es in
-- F-001 nicht; der Trigger sichert spätere Änderungen von parent_team_id ab. Der Selbstverweis
-- bleibt bewusst Sache von team_not_own_parent: Der Aufstieg beginnt beim Elternteil des neuen
-- Elternteils.
CREATE FUNCTION team_check_acyclic() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.parent_team_id IS NULL THEN
        RETURN NEW;
    END IF;

    -- Zwei gleichzeitige Umhängungen sehen die Änderung der anderen sonst nicht und könnten
    -- gemeinsam einen Zyklus schließen.
    PERFORM pg_advisory_xact_lock(hashtext('team_hierarchy'));

    IF EXISTS (
        WITH RECURSIVE ancestor (id) AS (
            SELECT parent_team_id FROM team WHERE id = NEW.parent_team_id
            UNION
            SELECT team.parent_team_id FROM team JOIN ancestor ON team.id = ancestor.id
        )
        SELECT 1 FROM ancestor WHERE id = NEW.id
    ) THEN
        RAISE EXCEPTION 'team % cannot be placed below its own subtree', NEW.id
            USING ERRCODE = '23514', CONSTRAINT = 'team_acyclic', TABLE = 'team';
    END IF;

    RETURN NEW;
END;
$$;

CREATE TRIGGER team_acyclic
    BEFORE UPDATE OF parent_team_id ON team
    FOR EACH ROW EXECUTE FUNCTION team_check_acyclic();

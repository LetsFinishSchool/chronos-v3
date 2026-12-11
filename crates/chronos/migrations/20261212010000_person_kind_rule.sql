-- Akteur-Art „Regel“ (K-004): Hintergrundarbeit des Workers läuft als Operation und braucht
-- eine `person`-Zeile, damit die Fremdschlüssel von `history.actor` und `outbox.actor` greifen.
-- Die Kennung steht auch als `RULE_ID` in `crates/core/src/actor.rs`.
ALTER TABLE person DROP CONSTRAINT person_kind_check;
ALTER TABLE person ADD CONSTRAINT person_kind_check CHECK (kind IN ('person', 'guest', 'rule'));

INSERT INTO person (id, kind) VALUES ('00000000-0000-0000-0000-000000000002', 'rule');

-- Verlaufsabfragen je Objekt (`history.list`) und je Bündel einer Handlung (Löschung,
-- Wiederherstellung). Der Teilindex lässt die Einzeleinträge ohne Bündel-ID aus.
CREATE INDEX history_object_idx ON history (object_kind, object_id, id);
CREATE INDEX history_bundle_idx ON history (bundle_id) WHERE bundle_id IS NOT NULL;

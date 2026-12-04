-- Gewählte Sprache einer Person (BCP-47-Tag, K-007, #150). NULL heißt: noch nicht gewählt.
-- Bewusst ohne CHECK: Gültige Werte prüft der Code gegen die Kataloge, damit eine neue Sprache
-- keine Migration braucht.
ALTER TABLE person ADD COLUMN language text;

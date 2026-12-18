-- Anzeigename einer Person (#307). Beim ersten Login aus Keycloak vorbelegt, danach in Chronos
-- gepflegt. NULL heißt: noch kein Name. Bewusst ohne CHECK: Gültigkeit prüft der Code.
ALTER TABLE person ADD COLUMN display_name text;

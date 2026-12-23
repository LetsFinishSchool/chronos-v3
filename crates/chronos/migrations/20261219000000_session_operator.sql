-- Betreiber-Merkmal der Sitzung (#320). Wird beim Anmelden aus der Keycloak-Rolle gesetzt und bei
-- jeder Erneuerung nachgezogen, die Rollen mitbringt.
ALTER TABLE session ADD COLUMN operator boolean NOT NULL DEFAULT false;

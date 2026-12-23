-- ID-Token der Keycloak-Sitzung, verschlüsselt wie das Refresh-Token (gleicher Schlüssel `key_id`,
-- gleiche zugehörigen Daten). Dient später als `id_token_hint` beim Logout (#381). Bestehende
-- Sitzungen behalten NULL.
ALTER TABLE session
    ADD COLUMN id_token_ciphertext bytea,
    ADD COLUMN id_token_nonce bytea,
    ADD CONSTRAINT session_id_token_complete CHECK (
        (id_token_ciphertext IS NULL AND id_token_nonce IS NULL)
        OR (id_token_ciphertext IS NOT NULL AND id_token_nonce IS NOT NULL
            AND octet_length(id_token_nonce) = 12)
    );

# [2026-12-23] ingest | #334 VAPID-Schlüssel für staging
VAPID-Paar (P-256) erzeugt, privater Schlüssel als Secret `chronos-vapid` (Schlüssel `privateKey`) in `chronos-staging`, `push.publicKey` und `push.subject` (staging-URL) in `values-staging.yaml`. Offene Teile von #334: SMTP, Offline-Kopie des privaten Schlüssels, Hinweis zum Schlüsselwechsel in `docs/`. Kein Wiki-Seitenbedarf.

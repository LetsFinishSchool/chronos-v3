# [2026-12-04] ingest | #144 TLS auf staging
Ursache für „staging.chronos-live.de nicht erreichbar“ (Firefox, HSTS): Ingress ohne `tls` und cert-manager-Annotation, Traefik lieferte sein Standardzertifikat. `code/image-und-deployment.md` um TLS ergänzt (`ingress.clusterIssuer`, Klasse `nginx` ist Traefik). Rollout und Zertifikat erst nach Merge und Deploy prüfbar.

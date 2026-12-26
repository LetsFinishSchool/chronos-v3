---
title: Image, Helm-Chart und Deployment auf staging
type: code
description: "Dockerfile, Helm-Chart `deploy/helm/chronos`, Migrationsjob, TLS, Anmeldung, SMTP und Mailpit auf staging."
sources:
  - issue:#104
  - issue:#144
  - issue:#162
  - issue:#224
  - issue:#362
  - issue:#325
  - issue:#388
  - issue:#326
  - issue:#389
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - docs/arc42/09-entscheidungen/ADR-013-build-ci-lieferkette.md
  - docs/arc42/09-entscheidungen/ADR-011-migrationswerkzeug.md
  - docs/arc42/07-verteilung/01-verteilungssicht.md
  - Dockerfile
  - deploy/helm/chronos/
  - .github/workflows/ci.yml
confidence: mittel
last-verified: 2026-12-23
---

# Image, Helm-Chart und Deployment auf staging

- **Image:** `Dockerfile` mit einer Node-Stage für den Frontend-Build (`CHRONOS_FRONTEND_DIR` im Image gesetzt, siehe `code/frontend.md`) und `cargo-chef` (`0.1.78-rust-1.100.0-slim-trixie`, Rust muss zu `rust-toolchain.toml` passen), Laufzeit `gcr.io/distroless/cc-debian13:nonroot`, `ENTRYPOINT chronos`, Standard-Unterbefehl `serve`. `SQLX_OFFLINE=true` im Build. `.dockerignore` schließt `.env`/`.envrc` aus (Worktrees enthalten sie, sie dürfen in keine Schicht, RB-008). Kalter Build ca. 2 Minuten. Tags von `cargo-chef` vorher auf Docker Hub prüfen, es gibt nicht zu jeder Rust-Version alle Varianten.
- **Chart** `deploy/helm/chronos/`: `web.yaml` (Deployment, Service, Ingress), `worker.yaml`, `postgres.yaml` (StatefulSet, Service `chronos-postgres`, Init-Skript als ConfigMap), `migrate-job.yaml`. `image.tag` hat absichtlich keinen Standard (Commit-SHA von CI). `ingress.host` kommt aus `values-staging.yaml`.
- **TLS (#144):** `ingress.clusterIssuer` (staging: `letsencrypt-prod`) setzt am Ingress die Annotation `cert-manager.io/cluster-issuer` und einen `tls`-Block mit Secret `ingress.tlsSecretName`; leer heißt weder Annotation noch Zertifikat. Ohne beides liefert Traefik sein selbstsigniertes `TRAEFIK DEFAULT CERT`, und Browser mit HSTS lassen keine Ausnahme zu (Befund vom 2026-12-04). `ingressClassName: nginx` ist richtig: die IngressClass `nginx` gehört im k3s-Cluster dem Traefik-Controller. Prod (`chronos-ingress`) ist die Referenz. Bei Fehlern `kubectl -n chronos-staging describe certificate,challenge`.
- **Migrationsjob, Stolperstein:** Ein `pre-install`-Hook läuft *vor* den Ressourcen des Releases, also vor dem PostgreSQL-StatefulSet. Deshalb ist der Job beim Upgrade ein `pre-upgrade`-Hook (blockiert das Rollout, alte Version läuft weiter), bei der Erstinstallation eine normale Ressource (`chronos-migrate-install`; Helm wartet nur mit `--wait-for-jobs` darauf, Web/Worker warten auf das Schema). Abweichung vom Ticketwortlaut „pre-install/pre-upgrade“, Begründung als Kommentar in `migrate-job.yaml`.
- **Rollen:** Init-Skript des PostgreSQL-Containers (`/docker-entrypoint-initdb.d`, läuft nur bei leerem Datenverzeichnis) legt `chronos_migrate` und `chronos_app` mit Passwörtern aus dem Secret an, über `psql -v` und `:'var'` (kein Quoting-Problem bei Sonderzeichen; lokal mit `'`, `$`, Leerzeichen getestet). Spätere Passwortwechsel im Secret wirken **nicht** auf eine bestehende Datenbank.
- **Limits:** Summe 1 vCPU / 1 GiB je Umgebung: Web 400m/384Mi, Worker 200m/128Mi, PostgreSQL 400m/512Mi (Staging mit Mailpit: Web 350m/352Mi, Worker 150m/112Mi, Mailpit 100m/48Mi, siehe unten). Aufteilung vorläufig, bis der Lasttest sie belegt (Kapitel 7: „zu bestimmen“).
- **Startup-Probe** im Web: der Port öffnet erst nach dem Schema-Warten (bis 60 s), die Liveness-Probe allein würde den Pod dabei töten. Der Workflow bricht nur bei Pull Requests ältere Läufe ab, sonst bliebe ein abgebrochenes `helm upgrade` als `pending-upgrade` hängen. Limit-Spitzen beim Rolling Update und Migrationsjob liegen kurz über 1 vCPU/1 GiB; im PR-Messwert erwähnen.
- **Worker** hat keine Probes (kein HTTP-Port). „staging“ ist kein gültiger Wert für `CHRONOS_ENV`; die Umgebung heißt Produktion (siehe Anmeldung).
- **CI:** Jobs `chart` (lint und `template` im Install- und Upgrade-Modus), `image` (PR: nur bauen; `main`: push nach `ghcr.io/letsfinishschool/chronos-v3:<sha>`), `deploy` (nur Push auf `main`, Environment `staging`, `concurrency` ohne Abbruch, `helm upgrade --install --atomic --wait --wait-for-jobs --timeout 5m`). Actions auf Commit-Hash.
- **Prüfstand:** `kubeconform` war lokal nicht installiert (nicht installiert, Binary-Download wurde abgelehnt); nur `helm lint`/`helm template` geprüft. Rollout, Ingress, Gegenprobe und Leerlaufmesswert waren ohne Clusterzugang nicht prüfbar und stehen im PR als offen.

## Anmeldung: Konfiguration und Secrets (#162)
- **Chart:** Abschnitt `oidc` in `values.yaml` (`issuer`, `clientId`, `publicUrl`, `existingSecret`, optional `operatorRole`), Werte für staging in `values-staging.yaml` (Issuer `https://auth.chronos-live.de/realms/chronos`, Client `chronos-v3-staging`, öffentliche URL `https://staging.chronos-live.de`, Secret `chronos-oidc`; Festlegung in den Kommentaren von #162, dev dort: Client `chronos-v3-dev`). Die Hilfsvorlage `chronos.oidcEnv` (`_helpers.tpl`) setzt in **Web und Worker** `CHRONOS_ENV=production` (ausdrücklich, damit der Testmodus nie anspringt), `CHRONOS_PUBLIC_URL`, `CHRONOS_OIDC_ISSUER`, `CHRONOS_OIDC_CLIENT_ID` als Werte sowie `CHRONOS_OIDC_CLIENT_SECRET` und `CHRONOS_SESSION_KEYS` per `secretKeyRef`. Namen und Format: [Anmeldung im Web](anmeldung-und-sitzung-web.md), Heartbeat im Worker: [Sitzungs-Heartbeat](session-heartbeat.md).
- **`oidc.operatorRole` (#320):** Leer (Standard) setzt `CHRONOS_OPERATOR_ROLE` gar nicht, der Standard `chronos-operator` gilt; nur bei abweichendem Rollennamen setzen. Die Vorlage `chronos.oidcEnv` reicht es an Web und Worker (der Heartbeat braucht den Namen ebenfalls).
- **Staging-Wert (#362):** `values-staging.yaml` setzt `oidc.operatorRole: OPERATOR` (Festlegung PO 2026-12-22, Rolle in Keycloak heißt `OPERATOR`, siehe #318). `helm template` mit den staging-Values rendert `CHRONOS_OPERATOR_ROLE="OPERATOR"` in Web und Worker. Es gibt bewusst keine prod-Values-Datei (noch kein Prod-Deployment), `values.yaml` bleibt bei leerem Standard.
- **`required`:** Fehlt `oidc.issuer`, `clientId`, `publicUrl` oder `existingSecret`, scheitert schon `helm template`/`helm upgrade` mit Meldung, nicht erst der Pod (Gegenproben in #162 gezeigt). Das Chart legt das Secret nie an (RB-008).
- **Von Hand anzulegen (Namespace `chronos-staging`):** Secret `chronos-oidc` mit den Schlüsseln `client-secret` (das Client-Secret des Keycloak-Clients `chronos-v3-staging` aus #139) und `session-keys` (Format `kennung:base64`, mehrere kommagetrennt, der **erste** Eintrag ist aktuell). Erzeugung des Schlüssels: 32 Byte Zufall, etwa `openssl rand -base64 32`, mit Kennung davor, zum Beispiel `k1:<ausgabe>`. Rotation: neuen Eintrag **vorn** ergänzen, den alten dahinter lassen, bis keine Sitzung mehr mit ihm verschlüsselt ist. Anlegen ohne Werte im Verlauf, etwa `kubectl -n chronos-staging create secret generic chronos-oidc --from-file=client-secret=… --from-file=session-keys=…`; die Dateien dürfen **keinen Zeilenumbruch am Ende** haben (`printf %s`, nicht `echo`): `secretKeyRef` reicht den Wert unverändert als `CHRONOS_OIDC_CLIENT_SECRET` weiter, und nur der Weg über `…_SECRET_FILE` kürzt Zeilenenden. Fehlt `chronos-oidc` im Cluster, rendert das Chart (der Name steht in den Werten), aber die Pods starten nicht (`CreateContainerConfigError`) und `--atomic` rollt zurück.
- **Prüfstand:** `helm lint` und `helm template` (Install, `--is-upgrade`) grün; Rollout auf staging ohne Clusterzugang nicht geprüft.

## Instanzkennzeichnung (#224)
- Wert `instanceLabel` in `values.yaml` (leer) und `values-staging.yaml` (`staging`); `web.yaml` setzt `CHRONOS_INSTANCE_LABEL` per `with` **nur bei nicht leerem Wert**, nur im Web-Deployment (der Worker liefert nichts aus). Leer heißt: Variable fehlt ganz, denn ein leerer Wert wäre für `serve` ein Startfehler. Unabhängig von `CHRONOS_ENV` (bleibt überall `production`). Server und Endpunkt: [Anmeldung im Web](anmeldung-und-sitzung-web.md).
- **Prüfstand:** `helm lint` und `helm template` mit `values-staging.yaml` grün (Variable genau einmal, im Web); mit `--set instanceLabel=` nicht vorhanden. Der Kommentar im Template ist ein Helm-Kommentar (`{{- /* … */ -}}`), ein YAML-Kommentar würde mitgerendert.

## SMTP für den E-Mail-Kanal (#325)
- **Werte:** `smtp.host` (leer: kein SMTP-Env, Kanal aus), `port` (587), `user`, `from` (Pflicht mit Host, `required`), `tls` (`starttls`|`implicit`), `existingSecret` (Standard `chronos-smtp`). Nur der **Worker** bekommt sie (`chronos.smtpEnv` in `_helpers.tpl`, eingebunden in `worker.yaml`).
- **Secret:** `chronos-smtp` mit Schlüssel `password`, von Hand anzulegen (wie `chronos-oidc`, ohne Zeilenumbruch am Ende). Es wird nur gelesen, wenn `smtp.user` gesetzt ist; ohne Benutzer entsteht keine Passwort-Variable. Betrieb des Zugangs: #334.

## Web-Push im Worker (#326)
- Werte `push.subject` (leer) und `push.existingSecret` (`chronos-vapid`) neben `push.publicKey`. `worker.yaml` setzt `CHRONOS_VAPID_SUBJECT` und `CHRONOS_VAPID_PRIVATE_KEY` (`secretKeyRef`, Schlüssel `privateKey`) **nur bei nicht leerem `push.subject`**. Leer heißt: kein Push im Worker (Warnung beim Start). Der öffentliche Schlüssel bleibt getrennt gesetzt und wird nicht aus dem privaten abgeleitet.
- **Von Hand anzulegen:** Secret `chronos-vapid` mit `privateKey` (32 Byte, base64url, ohne Zeilenumbruch am Ende, `printf %s`). Schlüsselpaar erzeugen ist Betrieb (#334). In `values-staging.yaml` ist bewusst kein Subject gesetzt (Kontaktadresse offen).
- **Prüfstand:** `helm lint` und `helm template` (Install, `--is-upgrade`) grün, mit und ohne `--set push.subject=mailto:…` (Variablen nur im Worker).
- **Eigene CA für SMTP (#388):** `smtp.caSecret` (Name eines vorhandenen Secrets, Standard leer) und `smtp.caKey` (Standard `ca.crt`). Nur bei gesetztem `smtp.host` **und** `caSecret` mountet `worker.yaml` das Secret schreibgeschützt nach `/etc/chronos/smtp-ca` (nur der eine Schlüssel) und `chronos.smtpEnv` setzt `CHRONOS_SMTP_CA_FILE` auf den Pfad; sonst weder Volume noch Mount noch Variable. Das Chart legt das Secret nie an (RB-008), es ist von Hand anzulegen, etwa `kubectl -n chronos-staging create secret generic chronos-mail-ca --from-file=ca.crt=…`. Die CA gilt zusätzlich zu den Standard-Wurzeln, die Prüfung bleibt an. Hintergrund: Mailpit auf Staging (eigener Task). `helm template` braucht `--set image.tag=…`, die Prüfzeile des Issues nennt es nicht.

## Mailpit als Mail-Mock auf Staging (#389)
- **Entscheidung PO 2026-12-23:** Staging verschickt keine echten Mails; Mailpit nimmt sie verschlüsselt an. `mailpit.enabled` (Standard `false`, in `values-staging.yaml` `true`) erzeugt aus `templates/mailpit.yaml`: Deployment und Service `chronos-mailpit` (SMTP 1025, UI/API 8025, `emptyDir`, `MP_MAX_MESSAGES`, Image mit festem Tag) und die cert-manager-Kette `Issuer` (selfSigned) → CA-`Certificate` (`isCA`, Secret `chronos-mailpit-ca`) → `Issuer` (CA) → Zertifikat `chronos-mailpit` (Secret `chronos-mailpit-tls`, Namen `chronos-mailpit` und `chronos-mailpit.<namespace>.svc`). Mailpit bekommt Zertifikat und Schlüssel per Mount, `MP_SMTP_REQUIRE_STARTTLS=true`.
- **Worker:** `values-staging.yaml` setzt `smtp.host: chronos-mailpit`, `port: 1025`, `tls: starttls`, `from`, `user: chronos`, `existingSecret: chronos-mailpit` und `caSecret: chronos-mailpit-ca` (Mount nur von `ca.crt`, siehe #388). Das CA-Secret enthält auch den CA-Schlüssel; der Worker sieht nur `ca.crt`.
- **Limits:** Mailpit zählt zum Budget von 1 vCPU / 1 GiB. Auf Staging gekürzt: Web 350m/352Mi, Worker 150m/112Mi, PostgreSQL 400m/512Mi, Mailpit 100m/48Mi (Summe 1000m/1024Mi). Vorläufig wie die übrige Aufteilung.
- **Von Hand anzulegen (Betrieb, #334):** Secret `chronos-mailpit` im Namespace `chronos-staging` mit den Schlüsseln `smtp-auth` und `ui-auth` (Dateiinhalt je `benutzer:passwort`, gelesen über `MP_SMTP_AUTH_FILE` und `MP_UI_AUTH_FILE`) sowie `password` (nur das Passwort, ohne Zeilenumbruch am Ende, für `CHRONOS_SMTP_PASSWORD`). Benutzer SMTP und Worker müssen übereinstimmen (`chronos`). Das Chart legt es nie an; Zugangsdaten gehören nie ins Repository.
- **Zugriff auf die Oberfläche:** kein Ingress. `kubectl -n chronos-staging port-forward svc/chronos-mailpit 8025:8025`, dann `http://localhost:8025` mit dem Benutzer aus `ui-auth` (Basic Auth). Ein Ingress wäre ein eigener Task.
- **Prüfung auf Staging:** Zertifikate `kubectl -n chronos-staging get certificate` (alle `Ready`), Pod `chronos-mailpit` läuft, dann eine E-Mail auslösen (zum Beispiel Adresse bestätigen) und in der Oberfläche prüfen; Worker-Log ohne TLS-Fehler.
- **Prüfstand:** `helm lint` und `helm template` (Install, `--is-upgrade`) grün; ohne `mailpit.enabled` entstehen weder Mailpit noch Zertifikate. Die Prüfzeile `grep -ci mailpit` des Issues liefert dann trotzdem 3, weil `smtp.host`, `smtp.existingSecret` und `smtp.caSecret` aus den Staging-Werten im Worker stehen bleiben (so im Issue vorgegeben); geprüft wurde stattdessen, dass keine Mailpit-Ressource und kein `Certificate` entsteht. Mailpit-Variablen (`MP_*`) und das Image-Tag `v1.27.0` ohne Clusterzugang nicht ausprobiert; auf Staging prüfen.

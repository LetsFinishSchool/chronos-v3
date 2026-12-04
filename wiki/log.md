# Wiki-Log

Nur anhängen. Format: `## [YYYY-MM-DD] <ingest|query|lint|promote> | <Quelle>` und darunter ein bis drei Zeilen.

## [2026-11-19] ingest | Aufbau der Struktur
Gerüst von `docs/` und `wiki/` angelegt (Vorschlag, noch nicht gemergt).
## [2026-11-20] ingest | Session: Projektkontext und Gedächtnis-Verbot
Seiten `concepts/projektkontext-chronos-v3.md` und `lessons/wissen-nur-im-wiki.md` angelegt; Konvention in `wiki/README.md` ergänzt.
## [2026-11-20] ingest | Session: arc42 geleert
Auf Wunsch des Nutzers wurde `docs/arc42/` bis auf die `00-kapitelbeschreibung.md` je Kapitel geleert (Neuanfang, Lösungen werden neu betrachtet); alte Inhalte nur in der Git-Historie. Verweise darauf in `docs/README.md`, `docs/req42/` und `wiki/README.md` wurden bereinigt (Einträge entfallen bzw. "noch zu erstellen").
## [2026-11-20] ingest | Session: req42-Neuaufbau, Runde 1-3
Key Learnings und Eckpunkte vom Product Owner erfasst (`concepts/key-learnings-chronos-root.md`); Alt-req42 wird neu geschrieben.
## [2026-11-20] ingest | Session: req42 neu geschrieben
Alt-req42 verworfen, req42 für chronos-v3 komplett neu (Z, SH, SC, F/FA, M, QA, RB, Glossar, BM, TS, RM, RA); Entscheidungen in key-learnings-chronos-root. Freigabe durch Menschen steht aus.
## [2026-11-20] ingest | Session: req42 Runde 5
RB-001 neu, RB-007 entfallen, RB-010/011, F-014..F-018, Z-008, QA-009, RA-010 ergänzt.
## [2026-11-20] ingest | Session: RA-008 Runde 6
Offene Fragen mit dem Product Owner geklärt; Vorschlag `proposals/2026-11-20-ra-008-offene-fragen-runde-6.md` (docs/ unverändert, Freigabe steht aus).
## [2026-11-20] ingest | Session: Runde 6 übernommen, Runde 7
Proposal Runde 6 vom Product Owner freigegeben und in docs/req42 eingearbeitet (Freigabe liegt vor). Neue Ziele Z-009 (Benachrichtigungsbudget, QA-010) und Z-010 (Rückmeldungen automatisch einholen), F-005/F-008/M-004/FA-005/FA-008 ergänzt. RA-008 aktualisiert.
## [2026-11-20] ingest | Session: Runde 8
Leitungsmeldung bei ausbleibender Rückmeldung (2 Tage vorher) und Backup-Ziel (S3-kompatibler EU-Objektspeicher) in docs/req42 übernommen (vom Product Owner in der Session entschieden).
## [2026-11-20] ingest | Session: Runde 9
Mindestbreite 320 px (QA-005) und Antwortquote >= 80 % (Z-001) vom Product Owner entschieden und in docs/req42 übernommen.
## [2026-11-20] ingest | Session: Runde 10
Zeitplan (Meilensteine ohne Termine), Budget (Cluster-Budget, geringe Zusatzkosten) und Vertretung (keine) vom Product Owner entschieden; RM-*, RA-003, RA-008, RA-009 angepasst.
## [2026-11-20] ingest | Session: Runde 11
Kostenobergrenze 10 Euro/Monat mit KI-Pause bei Erreichen vom Product Owner entschieden; RA-009, F-018, RA-008 angepasst.
## [2026-11-20] ingest | Session: arc42 befüllt
Alle zwölf arc42-Kapitel als Entwurf aus req42 abgeleitet, ohne Entscheidungen (Kapitel 9 listet E-000..E-017 offen). Vorschlag `proposals/2026-11-20-sc-001-kontext-ergaenzen.md`; Konzeptseite `concepts/arc42-entwurf-stand.md`.
## [2026-11-20] promote | Proposal SC-001/QA-008
Vorschlag auf Anweisung des Nutzers in docs/req42 übernommen (SC-001: KI-Anbieter, Ferien-API; QA-008: Satz korrigiert).
## [2026-11-20] ingest | Session: E-000 entschieden
ADR-001 (Rangfolge der Qualitätsziele) im Entwurf angelegt; arc42 1.2, 9, 10 angepasst.
## [2026-11-20] ingest | Session: E-001 entschieden
ADR-002 (Monolith plus Worker) im Entwurf; arc42 Kapitel 4, 5, 7, 9 angepasst.
## [2026-11-20] ingest | Session: E-003 entschieden, E-002 Analyse
ADR-003 (PostgreSQL, eigene Instanz) im Entwurf. E-002-sprachwahl-analyse.md mit Pro/Contra und Bibliotheken je Sprache (inkl. Rust); Bibliotheksstand nicht geprüft (▲), Spike vorgeschlagen.
## [2026-11-20] ingest | Session: E-002 Spike-Kriterien
Python und Java/Kotlin ausgeschieden (Product Owner); Vorschlag E-002-spike-kriterien.md (K.-o., Metriken M-1..M-15, Q-1..Q-5, Gewichtung aus ADR-001). Bestätigung steht aus.
## [2026-11-20] ingest | Session: E-002 Spike-Kriterien festgelegt
Offene Fragen beantwortet (Schwellen wie vorgeschlagen, 8 h parallel durch Agenten, amd64, lokales Keycloak, Rank-Order-Centroid, Frontend-Brücke zählt). Abschnitt 2a Vorbereitung V-1..V-6 ergänzt.
## [2026-11-20] ingest | Session: Spike-Vorbereitung V-1, V-2
spikes/e-002/common angelegt: V-1 Aufgabenbeschreibung (HTTP-Verträge), V-2 Abnahmesuite (Python-Standardbibliothek, 65 Tests, Golden-RRULE-Katalog mit dateutil), bridge-check. Ungetestet gegen einen Dienst; Annahmen (Mailpit-API, Keycloak-Formular) in acceptance/README.md. K5-Semantik präzisiert (Idempotenzschlüssel).
## [2026-11-20] ingest | Session: Spike-Vorbereitung V-3..V-6 komplett
V-4 Umgebung (compose, Keycloak-Realm, Mailpit, Mock-Kanal, stack.sh, Push-Testseite), Referenzattrappe (Python/PostgreSQL), V-3 Mess- und Auswertungsskripte, V-5 Briefing/Arbeitsbereiche/Phase 2, V-6 Schlüsselhandhabung und Geheimnisprüfung. Suite gegen die Attrappe validiert (Phase 1 und 2 grün, außer K6/K3). Funde: rootless Docker braucht lesbare Mounts; Keycloak-Secure-Cookies; E-Mail-Header RFC 2047; Attrappe-Rekursionsfehler. Offen: V-6 Schlüssel und Ausgabenlimit (Product Owner).
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 1
Product Owner: ADR-001..003 freigegeben; E-006 Outbox, E-010 S3 austauschbar/Schlüssel beim Betreiber, E-011 generisches SMTP, E-012 Cluster-Bestand, E-013 materialisieren, E-014 vorausberechnen, E-015 occasion. E-007 zurückgestellt (Vorschlag FA-017 offen), E-008 zurückgestellt. Noch offen: E-004, E-005, E-009, E-016, E-017, Detailfragen in K-005/K-007/K-008/K-010, Kapitel 7.
## [2026-11-20] ingest | Session: V-6 und Arbeitsbereiche
Anthropic-Schlüssel vom Product Owner in .env (git-ignoriert) bereitgestellt; Zeile nach ~/.config/chronos-spike/anthropic.env kopiert (Modus 600), .env auf 600 gesetzt. K6 gegen die Attrappe bestanden. Arbeitsbereiche typescript/go/rust unter ~/spikes/e-002 angelegt. Offen: Ausgabenlimit in der Konsole bestätigen, K3 manuell, Start der Agenten.
## [2026-11-20] ingest | Session: V-6 Kostenlimit technisch
KI-Schutz-Proxy (common/env/ai-guard) eingebaut: hält den echten Schlüssel, erzwingt Obergrenzen (150 Anfragen, 600k/60k Tokens, ein Modell, kein Streaming, max_tokens 1024). Anwendungen sehen den Schlüssel nie. Mit Fake-Upstream getestet, K6 über den Proxy bestanden. Arbeitsbereiche neu erzeugt.
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 2
Product Owner: K-005 Preise aus Anbieterantwort; K-007 UTC plus Terminzone; K-008 Backups im Zyklus, Offenlegung in Datenschutzerklärung; K-010 Termin je Team duplizieren; E-017 eigenes Import-Werkzeug über Operationsschicht; Kapitel 7: zwei Images, je Umgebung eigene PostgreSQL-Instanz. Noch offen: E-009, E-016, K-010 (Rolle→Label, Einstellungen), E-017 Probelauf, Rest Kap. 7, K-007 Übersetzungsformat, K-008 KI-Datenschutz, K-005 Rundung.
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 3
Product Owner: K-010 Rollen und Einstellungen verwerfen; E-017 Probelauf in staging mit echten Altdaten; K-006 KI-Daten unverändert, Offenlegung. Vorschlag zu M-005 angelegt. E-009 und E-016 hängen von E-005/E-002 ab und sind zurückgestellt.
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 4
Product Owner: K-005 nur EUR ganzzahlig; K-007 Übersetzungen als Dateien im Repo; Kap. 7 staging eigene Testdaten (Altdaten nur im Migrationsprobelauf), Deployment per Manifeste/kustomize via CI.
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 5
Product Owner: Importmodus markiert Ereignisse als importiert und stellt nicht zu; K-005 Pauschaltarife für Anbieter ohne Preisangabe; K-007 Plural/Datum nach E-002. E-004, E-005, E-008, E-009, E-016 bewusst bis nach E-002 zurückgestellt (PO-Entscheidung); E-007 wartet auf Annahme des Vorschlags FA-017.
## [2026-11-20] ingest | Session: Agenten in Vagrant-VM
Vagrant-VM (VirtualBox, Ubuntu 24.04, 12 GB/8 CPU) unter spikes/e-002/vm gebaut: kein geteilter Ordner, Benutzer agent ohne sudo, Netzsperre für Host und Heimnetz, Docker/Node/Go/Rust/Claude Code, Arbeitsbereiche und K6-Schlüssel hineinkopiert. Modell claude-opus-5-5; Anmeldung von Claude Code durch den Product Owner in der VM. Erste Netzsperre brach SSH (Antwortpakete an Gateway blockiert) und wurde korrigiert.
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 6
Product Owner: Vorschläge Glossar (occasion), M-005, FA-017 (Soft-Delete) angenommen und in docs/req42 übernommen; E-007 damit erledigt. Kap. 7: prod und staging je 1 vCPU/1 GiB. K-005 kein Rechnungsabgleich. Neuer Vorschlag RB-003. Folgearbeit: weitere Rückgängig-Verweise in req42/arc42, K-004 überarbeiten.
## [2026-11-20] ingest | Session: Agenten gestartet
Product Owner meldete Claude Code in der VM an; Wächter startete um 16:27:52 UTC drei Agenten (claude-opus-5-5, je 8 h Zeitbox, tmux spike-typescript/go/rust). Phase 2 und Abnahme stehen aus (spikes/e-002/vm/README.md, RUNBOOK.md).
## [2026-11-20] ingest | Session: offene arc42-Fragen Runde 7
Product Owner: RB-003 (Budget je Umgebung) angenommen und umgesetzt (RB-003, QA-001); Ressourcenaufteilung je Umgebung wartet auf E-002. Folgeänderungen zu FA-017 als Block-Vorschlag angelegt, Freigabe offen.
## [2026-11-20] ingest | Session: Rückgängig-Folgeänderungen umgesetzt
Block-Vorschlag vom Product Owner freigegeben; req42 (FA-001, FA-014, FA-015, F-001, SC-002, RA-004, RA-010, RM-001, M-004) und arc42 (K-002, K-004, K-006, Kap. 1.2, 4, 6 L-6, 11, 12, ADR-001/002) angepasst.
## [2026-11-23] ingest | Session: E-002 Spikes abgeschlossen, ADR-004 Entwurf
Abnahme und Messung aller drei Spikes in der VM; Product Owner bewertete Q-1 bis Q-5 und K3 (alle bestanden). Rust vorn (90,8 gegen 87,0 und 86,1), Entscheidungsregel nicht erfüllt. Experimente E-002a (jiff statt rrule: Eigenbau 12,5 %) und E-002b (web-push-native, läuft). Entwurf docs/arc42/09-entscheidungen/ADR-004-sprache-und-laufzeit.md mit Liste der abhängigen Entscheidungen (E-004, E-005, E-008, E-009, E-016, ADR-003-Migrationswerkzeug, K-007). Wiki: concepts/e-002-spike-ergebnisse.md.
## [2026-11-23] query | Folgeentscheidungen von E-002 unter Rust
Zusammenstellung der offenen Entscheidungen, die an ADR-004 hängen (E-004, E-005, E-008, E-009, E-016, Migrationswerkzeug, K-007), plus zwei neue aus Rust (Zeitbibliothek, Build/Lieferkette), je mit Optionen, Vor-/Nachteilen und unverbindlichem Vorschlag. Geprüft gegen Rust-Spike-Code und Claude-Doku (weiterhin kein offizielles Rust-SDK; neue API-Version 2026-10-21, Spike sendet 2023-06-01). Wiki: concepts/e-002-folgeentscheidungen-rust.md. docs/ unverändert.
## [2026-11-23] query | E-005 Entscheidungsgrundlage
Auf Wunsch des Nutzers Entwurf docs/arc42/09-entscheidungen/E-005-operationsschicht-analyse.md angelegt (neue Datei, Freigabe offen; Kapitel 9 nicht verlinkt). Befund aus dem Rust-Spike: Berechtigung in jeder Operation (require_member, 19 Stellen), Verlauf/Ereignis von Hand (commit_change), Bündel-ID je Eintrag, Vorschau bei 4 von 10 schreibenden Operationen, Freigabe nur im Client. Vorschlag V2: Rahmen trägt Querschnitt, Vorschau per Probelauf, Freigabe-Beleg im Server, Stapel atomar, RPC.
## [2026-11-23] ingest | Session: Python-Spike und Experimente
Python-Spike (FastAPI/Pydantic/SQLAlchemy/psycopg) gebaut, abgenommen und gemessen; Code-Prüfung mit drei Befunden; Python-Spalte in der Ergebnisseite; E-002a (jiff statt rrule) und E-002b (web-push-native) abgeschlossen. ADR-004 (Entwurf) um Python, E-002a und E-002b ergänzt. Python steht vorläufig bei höchstens 79 Punkten, Rust weiter vorn.
## [2026-11-23] ingest | Session: E-002 entschieden, ADR-004 freigegeben
Product Owner entschied E-002 (Rust, rrule behalten und isolieren, web-push-native nach bestandenem K3, Pipeline-Prüfung der Sicherheitsmeldungen, Python ausgeschieden, kein Opus-Wiederholungslauf) und gab ADR-004 frei. K3 für web-push-native in Firefox und Chrome bestanden. Offen: Differenztest RRULE (Umsetzung), VAPID-Schlüssel-Endpunkt in FA ergänzen (E-004), nächste Entscheidung E-005.
## [2026-11-23] ingest | Session: E-005 entschieden, ADR-005
Product Owner entschied E-005 als Gesamtvariante V2 (Rahmen trägt Querschnitt, Vorschau per Probelauf, Freigabe-Beleg im Server, Stapel atomar, RPC). Neu: docs/arc42/09-entscheidungen/ADR-005-operationsschicht.md (freigegeben); Kapitel 9 (Stand, Zeile E-005), K-006 (Offen → Entschieden) und E-005-Analyse nachgezogen. Offen: Spike-Erweiterung E-005a (schemars statt utoipa, Probelauf unter Last), Stapel-Obergrenze, Beleg-Ablauf, Sprache der Operationsbeschreibungen, Folgeänderungen K-002, K-004, Kap. 5, Kap. 11 R-A2. E-009 jetzt entscheidbar.
## [2026-11-23] query | E-009 Entscheidungsgrundlage
Analyse docs/arc42/09-entscheidungen/E-009-ki-anbindung-analyse.md (Entwurf) mit T1 bis T8 und Varianten V1 bis V3; Vorschlag V2 (eigener Client hinter AiProvider, Schleife im Server, Gespräch 24 h, Limit vorab + Deckel + Caching, Start Haiku 5.5 mit Prüfkatalog, Anthropic direkt). Claude-Doku 2026-11-23: kein EU-`inference_geo` (nur global/us), Preise Haiku/Sonnet/Opus 5.5, API-Version 2026-10-21 ohne temperature. Antwort enthält keinen Preis → Tarif im System (K-005). Spike-Befund: ai.ask als Operation mit Adapter widerspricht ADR-005, Assistent wird eigener Baustein.
## [2026-11-23] query | E-009: LiteLLM-Gateway
Product Owner möchte Modell und Anbieter zur Laufzeit wechseln und hat bereits einen LiteLLM-Proxy. Analyse um T1-E und Variante V2-G ergänzt. LiteLLM-Doku 2026-11-23: Kosten im Kopf x-litellm-response-cost (nur ohne Streaming aufgeschlüsselt), Alias änderbar ohne Neustart nur mit STORE_MODEL_IN_DB, Inhalte standardmäßig nicht gespeichert, Budgets je virtuellem Schlüssel, tatsächliches Modell über x-litellm-model-id (Feld model im Body unzuverlässig), Caching unter Mindestlänge still ausgelassen, Werkzeug-Übersetzung auf Nicht-Anthropic-Modelle nicht belegt.
## [2026-11-23] query | E-009: Europäische KI-Anbieter
Preise und Bedingungen von Mistral (Small 4 0,15/0,60 USD, Large 4 0,70/2,10 USD, EU-Endpunkt +10 %, Caching 10 %, ZDR auf Antrag), IONOS (nur DE, keine Speicherung, kein Training, offene Modelle, z. B. gpt-oss-120b 0,15/0,65 EUR netto, LiteLLM nur über custom_openai) und STACKIT (Preise, sonst kaum belegbar) in die E-009-Analyse übernommen, mit Kosten je Aufgabe. Scaleway und OVHcloud blockieren automatische Abrufe (403 bzw. Weiterleitungsschleife); nur LiteLLM-Unterstützung belegt. Wiederholung lohnt nicht ohne Browser.
## [2026-11-23] ingest | Session: E-009 entschieden, ADR-006
Product Owner entschied V2-G (LiteLLM-Gateway) und nur Anbieter mit garantiertem EU-Datenstandort. Neu: docs/arc42/09-entscheidungen/ADR-006-ki-anbindung.md (freigegeben). Nachgezogen: Kapitel 9, K-006, Kapitel 3.1/3.2 (Gateway als Nachbar), Veränderlichkeit, Kapitel 5 (Assistent im Web-Prozess), E-009-Analyse. Widerspruch zu req42 (F-015, SC-001 „Start mit Claude“) als Vorschlag proposals/2026-11-23-ki-anbieter-eu.md. Offen: Prüfkatalog, Standardmodell, KI-Anteil am Budget, Kapitel 11 (neue Risiken Gateway-Fehlkonfiguration, Modellqualität), Ort/Version des Gateways.
## [2026-11-23] promote | Vorschlag KI-Anbieter nur EU angenommen
Product Owner nahm proposals/2026-11-23-ki-anbieter-eu.md an; F-015 (Entscheidung, Offen) und SC-001 (Diagramm, Zeile KI-Anbieter, neue Zeile KI-Gateway) angepasst. RA-008 bleibt als Protokoll unverändert.
## [2026-11-23] query | E-004 und E-008 Entscheidungsgrundlage
Gemeinsame Analyse docs/arc42/09-entscheidungen/E-004-E-008-frontend-und-zugang-analyse.md (Entwurf): T1 Sitzung, T2 Gast, T3 Link-Token, T4 Rendering, T5 Framework, T6 PWA/Push, T7 Übersetzungen, T8 Barrierefreiheit; Varianten V1 SPA mit eigener Sitzung (Vorschlag), V2 Server-Rendering, V3 Refresh-Token. Spike-Befund: Sitzungs-Token im Klartext ohne Ablauf, Keycloak-Tokens nach Anmeldung verworfen. Termin-Gastlink ist geteilt, also keine Person; Gast entsteht mit der ersten Antwort. Ungeprüft (▲): Web Push auf iOS nur in installierter PWA, OIDC-Weiterleitung aus installierter PWA auf iOS.
## [2026-11-23] query | E-004 Auswahlliste und Spike-Plan F-1
PO empfand V1 (SPA) als unsauber und verlangt Framework-Wahl nach technischer Eignung. Neu: docs/arc42/09-entscheidungen/E-004-frontend-auswahl.md: Ursachenprüfung (echte Nachteile: Gastseite, Werkzeug größer als Aufgabe, Barrierefreiheit nachbauen, zwei Kataloge; keine Nachteile von V1: Sitzung, Fragment-Token, Gast-Mechanik), Kriterien G0 bis G10, Auswahlliste in fünf Stilen (Versionen aus npm/crates.io 2026-11-23), Shortlist Svelte/SvelteKit, askama + htmx, Leptos (SSR + Inseln), Spike-Plan F-1 auf Basis des Rust-Spikes. VM-Stand: 5,9 GB frei (80 % belegt), Claude Code 2.1.329 mit Anmeldedaten; für drei Rust-lastige Kandidaten vorher aufräumen (rust-wpn 2,2 GB, rust:1-bookworm 2,2 GB, alte Images).
## [2026-11-24] ingest | Session: V1-Nachteile und VM-Platte für Spike F-1
Auf Wunsch des Product Owners (Favorit V1) alle Nachteile von V1 in docs/arc42/09-entscheidungen/E-004-E-008-frontend-und-zugang-analyse.md zusammengestellt (N1 bis N8 echte Nachteile mit Gegenmaßnahmen, G1 bis G6 geteilte; Entwurf, Freigabe offen). VM chronos-spike-agents: VMDK von 64 auf 160 GB vergrößert (VBoxManage modifymedium, dann growpart, pvresize, lvextend -r), Wurzeldateisystem jetzt 156 GB, 126 GB frei. VM läuft, Spike F-1 noch nicht gestartet (Basis-Erweiterung, Abnahmesuite und Anmeldung von Claude Code in der VM offen).
## [2026-11-24] ingest | Session: E-004 mündlich entschieden, ADR-007 Entwurf
Product Owner entschied E-004: V1 (SPA als PWA), Svelte ohne Spike, Gastseite Variante A (eigener Einstieg, Token im Fragment, Token im Pfad nicht zulässig, Gastseite ohne JavaScript ist keine Anforderung), UI-Schicht mit begrenztem Preis austauschbar und Gastseite später auf Server-Rendering (B) umstellbar. Niederschrift als docs/arc42/09-entscheidungen/ADR-007-frontend-spa-svelte.md (Entwurf, Freigabe offen; Kapitel 9 und Analyse noch nicht nachgezogen). E-008 bleibt offen (Fragen 3 bis 6). Spike F-1 entfällt.
## [2026-11-24] ingest | Session: E-008 Sitzungsmodell entschieden, ADR-008 Entwurf
Product Owner betreibt Keycloak selbst (Back-Channel-Logout, Sitzungsdauern einstellbar), entschied BFF mit Refresh-Heartbeat (Intervall 6 Stunden, weicher Ausfall) plus Back-Channel-Logout, eigene Höchstdauer entfällt (Keycloak setzt sie), WCAG 2.2 AA als Maßstab der DoD. Niederschrift docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md (Entwurf, Freigabe offen). Gast-Identität (T2-B Rückkehr-Link), Sitzungsdauern (30/180 Tage) und T6/T7 stehen dort als Vorschlag. Kapitel 9 noch nicht nachgezogen. Offen: DoD-Text in req42 braucht Vorschlag (proposals/).
## [2026-11-24] ingest | Session: Kapitel 9 nachgezogen, DoD-Vorschlag
Kapitel 9 (Stand, Zeilen E-004 und E-008, Links auf Analyse, Auswahlliste, ADR-007 und ADR-008) und K-002 (Offen → Entschieden, Gast offen) angepasst. ADR-007 und ADR-008 bleiben `entwurf`: Das Setzen von Status und Freigabe wurde blockiert und gehört dem Product Owner. Vorschlag proposals/2026-11-24-dod-wcag-2-2-aa.md (ticket-typen.md, Task- und Feature-DoD, optional QA) angelegt, status offen. Index ergänzt.
## [2026-11-24] ingest | ADR-007 und ADR-008 freigegeben
Product Owner gab ADR-007 (Frontend) und ADR-008 (Sitzung und Gast) am 2026-11-24 frei; Status, Datum und Freigeber eingetragen, Kapitel 9 und K-002 angepasst. Offen in ADR-008: Gast-Identität, Sitzungsdauern, T6, T7.
## [2026-11-24] ingest | Session: Gast-Identität und E-016 entschieden
Product Owner entschied die Gast-Identität (T2-B: Cookie plus persönlicher Rückkehr-Link) und E-016 (Option A: Cargo-Workspace, ein Crate je Baustein; Testebenen wie vorgeschlagen). ADR-008 Abschnitt 4 nachgetragen (Hinweis dort), neu ADR-009-teststrategie-und-architekturregeln.md (Entwurf, Freigabe offen), Kapitel 9 (E-008, E-016) und K-002 angepasst. Offen in ADR-008: Sitzungsdauern, T6, T7. Weiter einzeln: Übersetzungsformat (T7/K-007).
## [2026-11-24] ingest | Session: Übersetzungsformat entschieden (Fluent), ADR-010 Entwurf
Product Owner entschied Option B (Fluent auf beiden Seiten) und strich die Vorgabe „JSON oder PO“ (war nie seine Anforderung). Neu: ADR-010-uebersetzungen-fluent.md (Entwurf, Freigabe offen), Kapitel 9 (neue Zeile E-018, Stand), K-007 (Format, Datum/Zahl noch offen), ADR-007 V-3 und G-4 (Änderungsvermerk, Fluent statt JSON/ICU), ADR-008 (T7 erledigt), Analyse T7 als überholt markiert. Offen in ADR-008: Sitzungsdauern, T6. Ungeprüft (▲): Pflegestand fluent-rs und @fluent/bundle, Weblate-Unterstützung, DATETIME in fluent-rs.
## [2026-11-24] ingest | Session: Fluent geprüft (Pflegestand, DATETIME)
Prüfung der ▲-Punkte aus ADR-010: fluent-bundle 0.16.0 (2025-05) und @fluent/bundle 0.19.1 (2025-04) stabil, Repos nicht archiviert, JS-Seite aktiver; kein 1.0 auf der Rust-Seite. DATETIME: im Browser eingebaut, in fluent-rs nicht (Issue 181 offen seit 2020), Zusatzcrate fluent-datetime 0.2.0 (ICU4X 2 + jiff, Einzelpflege). Weblate kann .ftl (ohne Plural-Flags). Ergebnis: ADR-010 tragfähig, Punkt 3 (Server formatiert vorab) bestätigt. Neu: concepts/fluent-pflegestand-und-datetime.md. docs/ unverändert; ADR-010 bleibt Entwurf, Entscheidung zu den ▲-Texten beim PO.
## [2026-11-24] ingest | Session: T6 entschieden
Product Owner entschied T6-C (eigener Service Worker als Plain-JS-Datei, ohne Cache, mit Offline-Rückfallseite) und den Abo-Lebenszyklus (Klick, Erneuerung, Löschen bei 404/410). ADR-008 Abschnitt 5 nachgetragen, Kapitel 9 (E-008) angepasst. Offen in ADR-008: Sitzungsdauern.
## [2026-11-24] ingest | ADR-010 freigegeben, Prüfergebnis eingetragen
Product Owner gab ADR-010 (Übersetzungen mit Fluent) am 2026-11-24 frei. In docs/arc42/09-entscheidungen/ADR-010 Status und Freigabe gesetzt, neuer Abschnitt „Prüfergebnis“ (Pflegestand, DATETIME, Weblate), ▲-Markierungen aufgelöst, CI-Prüfung als Eigencode unter Risiken ergänzt; Kapitel 9 (Stand, E-018) nachgezogen. Quelle der Befunde: concepts/fluent-pflegestand-und-datetime.md.
## [2026-11-24] ingest | Session: Sitzungsdauern entschieden, E-008 abgeschlossen
Product Owner entschied Option A (30 Tage Leerlauf in Chronos, 180 Tage Höchstdauer in Keycloak) und 7 Tage Leerlauf in Keycloak (bestimmt die Ausfalltoleranz des Heartbeats). ADR-008 Abschnitt 1 und Hinweis, Kapitel 9 (E-008 entschieden) und K-002 angepasst.
## [2026-11-24] ingest | Session: Migrationswerkzeug entschieden, ADR-011 Entwurf
Product Owner entschied Option 2: sqlx-Migrationen, ausgeführt über den Unterbefehl `chronos migrate` als Job vor dem Rollout; Web und Worker prüfen nur die Schemaversion. Neu: ADR-011-migrationswerkzeug.md (Entwurf, Freigabe offen), Kapitel 9 (Zeile E-019, Stand), ADR-003 (Verweis). Als Vorschlag offen: getrennte Datenbankbenutzer für Migration und Anwendung.
## [2026-11-24] ingest | Session: Zeitbibliothek entschieden, ADR-012 Entwurf
Product Owner entschied Option C: jiff im Fachkern, chrono nur an den Rändern (rrule, sqlx) mit einem Adapter-Modul. Neu: ADR-012-zeitbibliothek.md (Entwurf, Freigabe offen), Kapitel 9 (Zeile E-020, Stand). Offen: Quelle und Aktualisierung der Zeitzonendaten bei der Umsetzung.
## [2026-11-24] ingest | Session: Build und Lieferkette entschieden, ADR-013 Entwurf
Product Owner entschied Option A (cargo-deny als harte CI-Prüfung) mit Ablaufdatum für jede Ausnahme, auch die dauerhaft gedachten (Standard 90 Tage als Vorschlag). Neu: ADR-013-build-ci-lieferkette.md (Entwurf, Freigabe offen), Kapitel 9 (Zeile E-021, Stand). Als Vorschlag offen: Toolchain-Datei, Build-Cache, cargo-chef, Renovate/Dependabot, Image-Basis.
## [2026-11-24] ingest | ADR-009, ADR-011, ADR-012, ADR-013 freigegeben
Product Owner gab die vier ADRs am 2026-11-24 frei; Status, Datum, Freigeber und Hinweise eingetragen, Kapitel 9 (Stand: dreizehn Entscheidungen angenommen, Zeilen E-016, E-019, E-020, E-021). Offene Werte und Teilfragen aus ADR-004 bis ADR-013 als Tabelle mit Vorschlägen dem Product Owner vorgelegt.
## [2026-11-24] ingest | Offene Werte festgelegt
Product Owner übernahm die Vorschläge Nr. 1 bis 16 und 18 der Werte-Tabelle: ADR-005 (Stapel 50/500, Beleg 10 min, Beschreibungen Englisch, E-005a als Durchstich), ADR-006 (Budget 5 €/Team 1 €, Mistral Small 4 vorläufig, Prüfkatalog, Gäste ohne Assistent, Gateway-Eckwerte; Ort und Version offen), ADR-007 (Größenbudgets 60 KB/200 KB), ADR-008 (Ausfall-Alarm nach 1 h, Wiederholabstände), ADR-010, ADR-011 (getrennte DB-Benutzer, Helm-Hook), ADR-013 (90 Tage, 14 Tage Vorwarnung) in je einem Abschnitt „Festgelegte Werte“. Nr. 17 (Zeitzonendaten, ADR-012) und 19 (Standard-Bausteine, ADR-013) zurückgestellt: Rückfragen des PO. Fakten: crate `jiff-tz` existiert nicht (vermutlich `jiff-tzdb`, 1.0.0 vom 2026-11-15; jiff-Feature `tzdb-bundle-always`); Spike nutzt reqwest mit rustls, OpenSSL kam nur über `web-push` (E-002b: web-push-native entfernt es), `lettre` im Spike ohne TLS-Feature.
## [2026-11-24] ingest | Zeitzonendaten und Image festgelegt
Product Owner übernahm die revidierten Vorschläge Nr. 17 und 19: ADR-012 (jiff mit eingebetteter jiff-tzdb, Feature tzdb-bundle-always, chrono-tz an den Rändern mit Vergleichstest der Sommerzeit-Übergänge) und ADR-013 (Toolchain-Datei, Build-Cache, cargo-chef, Renovate/Dependabot, Image distroless/cc, rustls überall inkl. lettre und sqlx, cargo-deny-Ban auf openssl-sys und native-tls). Alle offenen Werte aus der Tabelle sind damit festgelegt; offen bleiben Ort und Version des Gateways (Betreiber trägt ein), Pflegestand jiff-tzdb (▲) und die Aufgaben (Kapitel 11, K-002/K-004/Kapitel 5, Crate-Zuschnitt, DoD-Vorschlag).
## [2026-11-24] promote | DoD-Vorschlag angenommen, Folgeänderungen in arc42
Product Owner nahm proposals/2026-11-24-dod-wcag-2-2-aa.md an (ohne die optionale QA); Änderung 1 und 2 in docs/req42/04-product-backlog/ticket-typen.md übernommen, Vorschlag auf angenommen. ADR-006: Gateway im selben Cluster, aktuelle LiteLLM-Version (Nummer beim Pin eintragen, EU-Standort des Clusters ▲ bestätigen). Folgeänderungen in arc42: K-002 (Geltungsbereich als Ort der Prüfung, Link-Token), K-004 (Umsetzung durch den Rahmen, Akteur-Arten, Stapel mit Bündel-ID), K-007 (Zeitbibliothek), Kapitel 5 (Stand, Diagramm, Tabelle, Regeln 5 und 6, Zuordnung, neue Ebene 2 „Rahmen“; Zeile Änderungsverlauf an FA-017 angeglichen), Kapitel 11 (R-A2, R-A6, neue R-A9 bis R-A20).
## [2026-11-24] query | Pflegestand jiff-tzdb und Fluent geprüft
Commit 5cebf3f (alle Dokumente dieser Sitzung auf freigegeben gesetzt, ADR-006: Gateway in der EU bestätigt). Pflegestand: jiff/jiff-tzdb aktiv (jiff 1.0.3, jiff-tzdb 1.0.0), Verzug gegenüber IANA 1 bis 70 Tage (2026b erst nach 70 Tagen, 2026f nach 17; Versionen 0.1.7, 0.1.9, 0.1.10, 1.0.0 gegen den Quelltext geprüft). Befund: `jiff::tz::db()` sucht zuerst die Systemdatenbank, die eingebettete ist nur Rückfall (distroless/cc enthält tzdata) → im Fachkern `TimeZoneDatabase::bundled()` verwenden, `jiff_tzdb::VERSION` loggen. ADR-012 und Kapitel 11 (R-A16, R-A20) ergänzt, Wiki-Seite concepts/jiff-tzdb-pflegestand.md. Fluent-Prüfung (bereits vorhanden in concepts/fluent-pflegestand-und-datetime.md) stichprobenartig gegen crates.io, npm und fluent-rs#181 bestätigt.
## [2026-11-24] ingest | Alle Dokumente in req42 und arc42 freigegeben
Product Owner nahm ausdrücklich alle Dokumente in docs/req42 und docs/arc42 an. 143 Dateien von `status: entwurf` auf `freigegeben` gesetzt (freigegeben-am 2026-11-24, freigegeben-von Product Owner). Ausgenommen: die Vorlage `_vorlage-adr.md` (bleibt Entwurf, Vorlage), `status: entfallen` (1), `status: angenommen` (3, ADR-001 bis ADR-003 und eine weitere). docs/vision/product-vision.md liegt außerhalb des genannten Umfangs und blieb unverändert (Entwurf).
## [2026-11-24] ingest | Produktvision freigegeben
Product Owner gab docs/vision/product-vision.md frei (status freigegeben, 2026-11-24). Damit sind alle Dokumente in docs/ freigegeben, außer der Vorlage `_vorlage-adr.md`.
## [2026-11-24] ingest | arc42-Pflegeänderungen direkt in docs/
Product Owner wies an, die Pflegeänderungen direkt in `docs/` vorzunehmen (kein Vorschlag nach `wiki/proposals/`). Veraltete „offen“/„Entwurf“-Aussagen angepasst in arc42 README, Kapitel 3 (technischer Kontext), 4 (Lösungsstrategie, Spalte „Entscheidung“), 5, 6, 7 sowie K-001, K-003, K-007, K-008, K-009, K-011 und Glossar; Inhalte nur nach dem Stand von Kapitel 9 und den ADRs, keine neuen Entscheidungen. Wiki-Seite `concepts/arc42-entwurf-stand.md` auf Stand 2026-11-24 gebracht.

## [2026-11-24] ingest | C4-Diagramme zu arc42
Auftrag (Ziel der Session): C4-Diagramme in Excalidraw zu den arc42-Sichten. Erzeugt in `wiki/diagramme/` (nicht in `docs/`, da dort Freigabe nötig): Systemkontext, Container, Komponenten (Bausteine und Operationsrahmen), Dynamik (L-1, L-2, L-4), Deployment; Generator `generate.py`/`c4lib.py`. Quellen: arc42 Kap. 3, 5, 6, 7 und ADR-002 bis ADR-013. Seite `concepts/c4-diagramme-arc42.md`. Keine Widersprüche zu `docs/` gefunden.

## [2026-11-24] ingest | C4-Diagramme nach docs/arc42/diagramme
PO wies an, die Diagramme im arc42 abzulegen. Dateien nach `docs/arc42/diagramme/` verschoben (README mit `status: entwurf`, Verweis in `docs/arc42/README.md`); Generator bleibt in `wiki/diagramme/`. Freigabe steht aus.
Product Owner gab die Diagramme in docs/arc42/diagramme frei (2026-11-24).

## [2026-11-24] ingest | Spike-Ergebnisse E-002 ausgelagert
Die vier Ergebnis-Repos (`spikes/e-002/ergebnisse/{go,python,rust,typescript}`, gitignored) liegen mit Historie im Orphan-Branch `spikes/e-002-ergebnisse` (je Sprachordner, ohne `node_modules`/`target`/`.stack`). Auschecken: `git worktree add ../chronos-spikes spikes/e-002-ergebnisse`. Werkzeuge und Referenz bleiben in `main` unter `spikes/e-002/`. Kein Widerspruch zu `docs/`.

## [2026-11-24] lint | Redundanz zu docs/ entfernt
Auftrag: Redundanz zwischen Wiki und `docs/` löschen. Gelöscht: `concepts/arc42-entwurf-stand.md`, `concepts/projektkontext-chronos-v3.md` (Kern in key-learnings), sieben angenommene Vorschläge unter `proposals/` (FA-017, M-005, RA-008 Runde 6, RB-003, Rückgängig-Folgeänderungen, SC-001, DoD WCAG). Gekürzt: `key-learnings-chronos-root.md` (nur Kontext und Warum), `e-002-spike-ergebnisse.md` (nur Lehren, Rest in ADR-004), `e-002-folgeentscheidungen-rust.md` (Abschnitte 1 bis 4 entfernt, Analysen und ADR-005 bis ADR-008 führen sie). Behalten, weil `docs/` darauf verweist: die Seite Folgeentscheidungen (ADR-009 bis ADR-013 nennen Abschnitte 5 bis 9), zwei Vorschläge (ADR-006, E-015), Fluent- und jiff-Prüfprotokolle. Verweise in `docs/` nicht geändert (freigabepflichtig).

## [2026-11-24] lint | Redundanz zu docs/ entfernt (zweiter Durchgang)
Gelöscht: Vorschläge `2026-11-23-ki-anbieter-eu.md` und `2026-11-20-glossar-occasion.md` (beide übernommen). **Offen, braucht Freigabe des Product Owners:** zwei Verweise in `docs/` zeigen nun ins Leere (ADR-006, Abschnitt „Widerspruch zu req42“; `01-offene-entscheidungen.md`, Zeile E-015). Gekürzt auf Rohdaten: `fluent-pflegestand-und-datetime.md`, `jiff-tzdb-pflegestand.md` (Ergebnisse, Empfehlung, Folgerungen stehen in ADR-010 und ADR-012). In `e-002-folgeentscheidungen-rust.md` Testebenen und Build-Nebenpunkte entfernt (ADR-009, ADR-013).

## [2026-11-24] lint | Redundanz zu docs/ entfernt (dritter Durchgang)
Geprüft: `key-learnings-chronos-root.md` steht vollständig in `docs/arc42/01-einfuehrung/01-aufgabenstellung.md` („Warum der Neuanfang“) und `docs/req42/` und ist gelöscht. In `e-002-folgeentscheidungen-rust.md` die „Rust-Folge“-Absätze entfernt (stehen im Kontext von ADR-009 bis ADR-013). Verbleibend und nicht in `docs/`: Vor-/Nachteile der abgelehnten Optionen (Abschnitte 5 bis 9), Rohdaten der Prüfprotokolle (Versionstabellen, Verzug je IANA-Release), Lehren aus dem Spike, C4-Lücken, Lektion. Weitere tote Verweise in `docs/` auf `wiki/concepts/key-learnings-chronos-root.md` (arc42 Kapitel 1.1 und 1.2, Quellenangaben) brauchen Freigabe des Product Owners.

## [2026-11-24] lint | Redundanz zu docs/ entfernt (vierter Durchgang, Abgleich mit ADR-009 bis ADR-013)
Befund: ADR-009 führt Vor-/Nachteile seiner Optionen selbst (Abschnitt 5 der Wiki-Seite entfallen). ADR-010 bis ADR-013 führen nur die Optionen und die Folgen der gewählten; im Wiki bleiben nur die Zeilen der abgelehnten Optionen. Fluent-Seite: Zeilen, die ADR-010 „Prüfergebnis“ wiederholt, entfernt; es bleiben Fakten, die ADR-010 nicht nennt (Issues, Release-Daten, `fluent-datetime`, `icu`). jiff-Seite: Konstante `VERSION` (steht in ADR-012) entfernt; die Verzugstabelle mit Versionen und Daten steht nur hier (ADR-012 nennt 1/70/17 Tage).

## [2026-11-24] ingest | docs/ ohne Wiki-Verweise
Auftrag des Product Owners: Vorschlag `ki-anbieter-eu` in `docs/` übernehmen und festschreiben, dass `docs/` nie auf `wiki/` verweist. F-015 und SC-001 waren bereits angepasst; ADR-006 meldet den Widerspruch jetzt als aufgelöst. Alle Wiki-Verweise aus `docs/` entfernt (ADR-006, ADR-009 bis ADR-013, arc42 Kapitel 1 und 3, Kapitel 9 E-015/E-009, ticket-typen, README, E-002-spike-kriterien). Die Vor-/Nachteile abgelehnter Optionen und die Pflegestand-Daten (Fluent, jiff-tzdb) stehen jetzt in ADR-010 bis ADR-013; die Wiki-Seiten `e-002-folgeentscheidungen-rust`, `fluent-pflegestand-und-datetime`, `jiff-tzdb-pflegestand` sind gelöscht. Der Diagramm-Generator liegt unter `docs/arc42/diagramme/generator/`. Regel in `AGENTS.md`, `docs/README.md`, `wiki/README.md` und `wiki-lint` ergänzt. Offen: RB-009 und Randbedingungen-Zeile in arc42 Kapitel 2, TS-001, BM-003, RA-003, RA-008, Kapitel 11 nennen das Wiki inhaltlich als Arbeitsweise (kein Link).

## [2026-11-24] ingest | RB-009 und Nachbarn ohne Wiki-Nennung
Auf Anweisung des Product Owners RB-009 umbenannt (`RB-009-wissen-im-projekt.md`, „Wissen im Projekt“) und die Wiki-Nennungen in arc42 Kapitel 2 und 11, TS-001, BM-003, RA-003, RA-008 umformuliert. `grep -rni wiki docs` trifft nur noch die Regel selbst (`docs/README.md`, Regel 7) und den Generator-Hinweis.

## [2026-11-24] ingest | req42: Anforderung vs. Feature, Ticket-Abbildung
Analyse auf Anfrage des Nutzers. Neue Seite `concepts/req42-anforderung-vs-feature-und-tickets.md`. Offen, braucht Freigabe des Product Owners: Linkfehler und falsches Beispiel in `docs/req42/04-product-backlog/ticket-typen.md` (RB-011/RB-010-Beschriftungen, RM-006 statt RM-003); `docs/` unverändert.

## [2026-11-24] ingest | req42-Backlog nach GitHub-Issues überführt
Auf Anweisung des Nutzers: 91 Issues (Epics, Features, Stories, Tasks, 1 Option) mit Labels und Sub-Issue-Hierarchie angelegt; `docs/req42/04-product-backlog/features/` und `anforderungen/` gelöscht, Kapitel 4 verweist auf die Issues (README mit Zuordnung früherer Kennungen); Links in `docs/` auf Issues umgestellt; `ticket-typen.md` korrigiert (RB-Labels, RM-003-Beispiel), `needs-po` entfernt, Option und Einzel-Story ergänzt; Issue-Vorlagen angepasst. Neuer Vorschlag `proposals/2026-11-24-neue-definition-of-done.md` (offen). Offen: `area:java` und `./mvnw` in Vorlagen und ticket-typen, Backend ist Rust (ADR-004).

## [2026-11-24] ingest | Vorschlag neue DoD übernommen, area-Labels und Java-Bezüge entfernt
Auf Anweisung des Nutzers: Vorschlag `2026-11-24-neue-definition-of-done.md` in `docs/req42/04-product-backlog/ticket-typen.md` (Abschnitt 3) übernommen und gelöscht. Alle `area:*`-Verweise und `./mvnw`/Java-Prüfbefehle aus `ticket-typen.md` und `.github/ISSUE_TEMPLATE/task.md` entfernt, `wiki/README.md` ohne Java. Unverändert: historische Vergleiche in ADR/E-002-Analyse und `docs/vision` (Quellenpfade des Altsystems).

## [2026-11-24] ingest | Story #9 in Tasks zerlegt
Auf Anweisung des Nutzers: Tasks #92 bis #98 (Datenmodell, `team.create`, `team.rename`, `team.list`, HTTP-Endpunkte, Frontend Anlegen, Frontend Umbenennen) unter Story #9 angelegt, als Sub-Issues verknüpft, Task-Liste in #9 ergänzt. Keiner ist `ready-for-agent`: Voraussetzungen fehlen (Walking Skeleton ohne Ticket, Verlaufsmechanismus #34, Anmeldung #29, Personen-Tabelle ungeklärt). Kein neues Wiki-Wissen außer diesem Eintrag.

## [2026-11-24] ingest | Walking Skeleton als Tasks #99 bis #104 unter Epic #1
Auf Anweisung des Nutzers: Walking Skeleton in sechs Tasks geteilt (Workspace/CI, Datenbank/Migration, Operationsrahmen, Worker/Outbox, Frontend-Gerüst, Image/Deployment), als Sub-Issues von #1 verknüpft. Tasks #92 bis #98 auf die neuen Nummern umgestellt. Entscheidung des Nutzers: Teamname höchstens 32 Zeichen (in #92, #93, #94, #97 eingetragen; Zählung nach Unicode-Zeichen, Backend und Frontend gleich). Neuer Vorschlag `proposals/2026-11-24-image-und-deployment-widerspruch.md`: Kapitel 7/ADR-002 (zwei Images, kustomize) gegen ADR-011 (ein Image, Helm-Hook). Offen: Schemaquelle `schemars` oder `utoipa` (E-005a).

## [2026-11-24] ingest | Entscheidung „ein Image mit Unterbefehlen“, #99 ausgearbeitet
Auf Anweisung des Nutzers (Product Owner): Kapitel 7 und ADR-002 auf „ein Image, `chronos` startet per Unterbefehl“ angepasst (Branch `docs/image-mit-unterbefehlen`, Commit b740687). Fehler dabei: Der Commit enthält zusätzlich die zuvor gestagten Löschungen der FA-/F-Dateien (38 Dateien); Korrektur vom Berechtigungssystem abgelehnt, Entscheidung beim Nutzer. Vorschlag `2026-11-24-image-und-deployment-widerspruch.md` auf Helm oder kustomize verkürzt. #99 ausgearbeitet (sechs Crates mit Positivliste der Kanten, Architekturtest gegen Manifest-Änderungen, `cargo-deny` mit Ablaufprüfung, CI, Dependabot). Lehre: `cargo-deny` kennt vermutlich kein Ablaufdatum für Ausnahmen, ADR-013 Punkt 2 braucht daher ein Zusatzskript (im Task vor dem Start zu prüfen). Label `ready-for-agent` existiert im Repository noch nicht.

## [2026-11-24] ingest | Diagramm zum Crate-Zuschnitt
Auf Anweisung des Nutzers: `wiki/diagramme/crate-zuschnitt.excalidraw` und `.svg` (Skript `crate-zuschnitt.py`, nutzt `c4lib` aus `docs/arc42/diagramme/generator` nur lesend) zeigen die Kanten des in #99 vorgeschlagenen Zuschnitts, verbotene Kanten rot gestrichelt. Im Wiki statt in `docs/`, weil der Zuschnitt noch nicht freigegeben ist. Geprüft: Bindungen konsistent, SVG gerendert; im Excalidraw-Editor nicht geöffnet.

## [2026-11-24] ingest | Farb- und Token-System aus chronos-root, Vorschlag Definition of Ready
Auf Anweisung des Nutzers: pen.dev verworfen. `~/Projects/chronos-root/frontend/theme.ts` (Aura/Indigo, Inter) und verstreute Tailwind-Statusfarben ausgewertet, als DTCG-Entwurf `design/tokens/tokens.json` abgelegt (neuer Ordner `design/`, nicht `docs/`). Kontraste gemessen: chronos-root unterschreitet AA bei Weiß auf Indigo 500 (4,47) und Statustext 500/600; Entwurf nutzt 600/700 und 950-Flächen. Wiki-Seite `concepts/farb-und-token-system.md`, Vorschlag `proposals/2026-11-24-definition-of-ready.md`. Nicht geprüft: Aura-Flächenwerte (node_modules fehlt), Dunkelmodus-Umschaltung.

## [2026-11-24] ingest | Figma-Export ersetzt chronos-root-Tokens, Excalidraw in DoR
Auf Anweisung des Nutzers: Werkzeug für Wireframes = Excalidraw in `designs/` (Ordner von `design/` umbenannt). Figma-Variablen-Export (Primitives, Color Light/Dark, Spacing & Radius) nach `designs/figma-export/`, `designs/tokens/tokens.json` per `aus-figma.py` neu erzeugt; frühere Werte aus chronos-root verworfen (dort Indigo, im Design Purple). Wiki-Seite neu geschrieben, Kontrast gemessen (Lücken: Dunkelmodus `brand.primary`/`status.*` und fehlende Status-Tönung). DoR-Vorschlag auf Excalidraw-Wireframes angepasst.

## [2026-11-24] ingest | Verantwortung je Crate, Branch bereinigt
Auf Anweisung des Nutzers: Branch `docs/image-mit-unterbefehlen` (fehlerhafter Commit b740687) lokal und remote gelöscht; die Änderungen liegen seit `ad5b7e7` sauber auf `main`. Neue Seite `concepts/crate-zuschnitt.md` mit „zuständig / nicht zuständig“ je Crate, Diagramm um die offene Adapter-Frage ergänzt, #99 verweist darauf und verlangt Modulkommentare je Crate. Befund: Identität (Keycloak), KI-Gateway, Ferien-Quelle und Backup haben im Zuschnitt aus fünf Spike-Bausteinen keinen Platz; Empfehlung siebtes Crate `chronos-adapters`, Entscheidung beim Product Owner (ohne Wirkung auf #99). Nicht committet.

## [2026-11-24] ingest | Figma-Datei per MCP gelesen
Auf Anweisung des Nutzers: Figma-MCP verbunden, Datei `Chronos – App Screens (reduced Color Set)` (Foundations, Components, vier Screen-Seiten) ausgewertet. Abgelegt: `designs/figma-export/Foundations.json` (Textstile, Schatten, Verläufe, von Hand übertragen), `inventar.md` (Komponenten, Screens); `aus-figma.py` erzeugt jetzt auch Typografie und Schatten. Funde: weiße Schrift auf pink/orange Verlauf unter AA, Checkbox 16 px, uneinheitliche Button-Höhen, keine Screens für Neuanfang-Funktionen und keine 320-px-/Desktop-Entwürfe. Nicht gelesen: Komponentenmaße im Detail, Cover-Seite. Lehre: `get_metadata` auf ganze Seiten liefert >50 KB, nur Section-Ebene abfragen.

## [2026-11-24] ingest | Figma-Export aus dem Repo entfernt, DoR dreifache Breite, Vorschlag Farbschema AA
Auf Anweisung des Nutzers: `designs/figma-export/` und `aus-figma.py` gelöscht; `designs/tokens/tokens.json` ist jetzt von Hand gepflegte Quelle (um Verläufe, Overlay, Entwurfsbreiten ergänzt). DoR-Vorschlag: immer Wireframe für Mobil 320 px, Tablet und Desktop (Breiten 768/1280 als Vorschlag, noch festzulegen), Figma-Verweis entfernt. Neu: `proposals/2026-11-24-farbschema-wcag-aa.md`; Kontrast aller Text-/Hintergrund- und Nicht-Text-Paare beider Modi gerechnet (Funde: dunkel `text.danger` auf `bg.muted`/`bg.brand-subtle`, dunkel `brand.primary` 2,81, Verläufe 3,53 und 2,26). Korrektur zum vorigen Eintrag: dunkle `status.*` bestehen 3 : 1 knapp (3,01 bis 3,13), nur `brand.primary` fällt durch. Nicht gelaufen: Tokentest in CI (nur Vorschlag).

## [2026-11-24] ingest | Crate-Zuschnitt in arc42 aufgenommen
Auf Anweisung des Nutzers (Product Owner): neue Seite `docs/arc42/05-bausteine/02-crate-zuschnitt.md` (Status `entwurf`) mit sieben Crates (chronos, core, domain, channels, adapters, web, worker), Positivliste der Kanten und „Zuständig / Nicht zuständig“ je Crate; Verweise in Kapitel 5, ADR-009 und `docs/arc42/diagramme/README.md` ergänzt. Entscheidung des Nutzers: Adapter (Keycloak, KI, Ferien, Backup) in einem Crate `chronos-adapters` mit einem Modul je Adapter; Herauslösen eines Moduls bei konkretem Bedarf. Wiki-Seite `concepts/crate-zuschnitt.md` gelöscht (Redundanz zu `docs/`), Diagramm auf sieben Crates umgestellt. #99 auf sieben Crates angepasst. Offen: Kante Zeitraumsregeln zur Ferien-Quelle in Kapitel 5 Ebene 1 widerspricht `domain` kennt keine Adapter (Ferien als Daten in der Datenbank; bei F-016 bestätigen). Der Product Owner hat den Zuschnitt am selben Tag freigegeben (Status `freigegeben`); committet und gepusht.

## [2026-11-24] ingest | Vorschläge DoR und Farbschema AA übernommen
Auf Anweisung des Nutzers (Product Owner): Definition of Ready (Story 8 Punkte, Task 5 Punkte, Wireframe immer für Mobil 320, Tablet 768, Desktop 1280 px als Excalidraw in `designs/wireframes/`) in `docs/req42/04-product-backlog/ticket-typen.md` übernommen, Figma-Verweis ersetzt; Vorlagen `story.md` und `task.md` um „Bereit?“-Checkliste ergänzt. Farbschema-Anpassungen in `designs/tokens/tokens.json` umgesetzt (Option „Tokenänderung“ für dunkles `brand.primary`); 160 Paare ohne Verstoß. Beide Vorschläge nach Übernahme gelöscht. Bewusst nicht in `docs/`: Barrierefreiheits-Regeln des Farbschemas (kein Konzepttext freigegeben).

## [2026-11-24] ingest | Feature #105, Task #106, Vorschlag K-012
Auf Anweisung des Nutzers („Ja“): Feature #105 „Design-System: Tokens und Basiskomponenten“ (Sub-Issue von Epic #1, in dessen Liste eingetragen) und Task #106 „Tokentest: Kontrast der Design-Tokens nach WCAG 2.2 AA“ (Sub-Issue von #105) angelegt; Feature existierte vorher nicht und wurde mit angelegt. #106 nicht `ready-for-agent` (Prüfbefehl hängt an #103). Vorschlag `proposals/2026-11-24-konzept-design-system-und-barrierefreiheit.md` für neues `docs/arc42/08-konzepte/K-012`. Beobachtung: Frontend ist Svelte (ADR-007), die früheren PrimeVue/Tailwind-Bezüge aus chronos-root gelten im Neuanfang nicht.

## [2026-11-24] ingest | K-012 freigegeben und in docs/ eingetragen
Auf Anweisung des Nutzers (Product Owner): Vorschlag als `docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md` mit `status: freigegeben` übernommen und gelöscht. Kein Eintrag in `00-kapitelbeschreibung.md`: Das ist die unveränderte arc42-Vorlage, und kein anderes Konzept (K-001 bis K-011) wird dort oder sonst wo aufgelistet; die Angabe im Vorschlag war falsch. Commit auf Branch `docs/k-012-design-system`, nur diese Datei.

## [2026-11-24] ingest | #99 geteilt, DoR geprüft
Auf Anweisung des Nutzers: #99 auf „Cargo-Workspace mit sieben Crates und Architekturtest“ gekürzt (Task A), neuer Task #107 „CI und Lieferkettenprüfung“ (Task B, Sub-Issue von #1, hängt von #99 ab). Abhängige Issues #96, #100, #103, #104 auf die neuen Nummern umgestellt. Ablaufprüfung für `cargo-deny`-Ausnahmen ist ein Pflicht-Skript (ADR-013 verlangt Vorwarnung 14 Tage vorher). DoR (Task, `ticket-typen.md`): #99 erfüllt alle Punkte, Label `ready-for-agent` angelegt und gesetzt; #107 nicht bereit, weil der Vorgänger #99 noch nicht gemergt ist (Punkt 2). Lehre: Tasks, die ein Gerüst bauen und zugleich dessen Prüfung (CI) einführen, früh teilen; Punkt 2 der DoR macht die Reihenfolge sichtbar.

## [2026-11-24] ingest | Worktrees: Umgebungsdateien per post-checkout-Hook
Auf Anweisung des Nutzers: herdr übernimmt `.worktreekeep` nicht (kennt die Datei nicht). Hook `.githooks/post-checkout` gebaut (kopiert, `core.hooksPath` gesetzt), mit Wegwerf-Worktree getestet. Fehler dabei: Hook las die Liste aus dem neuen Worktree (committete Fassung ohne `.envrc`); jetzt Liste aus dem Haupt-Worktree. Seite `concepts/worktree-dateien-uebernehmen.md`. Kein Widerspruch zu `docs/`.

## [2026-11-24] ingest | #99 Cargo-Workspace mit sieben Crates und Architekturtest
Umsetzung von #99 auf Branch `issue/99`: Workspace (resolver 3, edition 2024, Lints), sieben Crates nach dem Crate-Zuschnitt mit Modulkommentar, Binary `chronos` (clap, Exit-Code 2), Architekturtest über `cargo_metadata`. Neue Seite `code/cargo-workspace.md`. Gegenproben: `domain → channels` und Kanten gegen die Richtung scheitern im Test mit Kante und ADR-Verweis; `use chronos_channels` in `domain` ohne Eintrag scheitert beim Übersetzen (E0432). Funde: Normale Zyklen lehnt Cargo selbst ab, Zyklen über Dev-Abhängigkeiten nur der Test; clap nutzt Exit-Code 2 auch für Bedienfehler. Kein Widerspruch zu `docs/`.

## [2026-11-24] ingest | #99 Toolchain auf 1.100.0
Auf Anweisung des Nutzers (Product Owner): Toolchain in #99 und PR #108 von 1.95.0 auf 1.100.0 (Release 2026-11-09). `Cargo.lock` blieb unverändert. Fund: Cargo 1.100 meldet ungenutzte Abhängigkeiten als Warnung im Manifest, die `clippy -D warnings` nicht zum Fehler macht; leere Crates binden ihre Kanten deshalb mit `use … as _;` ein. Ticket #99 angepasst. `docs/` nennt keine Toolchain-Version, kein Vorschlag nötig. Lehre: Vorgegebene Versionen aus Tickets beim Start gegen das aktuelle Release prüfen und eine Abweichung im PR nennen.

## [2026-11-24] ingest | #99 Exit-Code 69 statt 2
Auf Anweisung des Nutzers (Product Owner): Nicht implementierte Unterbefehle enden mit 69 (`EX_UNAVAILABLE`) statt 2, weil clap 2 für Bedienfehler nutzt. Test für Bedienfehler ergänzt, Ticket #99 und PR #108 angepasst. `cargo-deny` bleibt bewusst in #107 (Entscheidung des Product Owners). Lehre: Ticketvorgaben für Exit-Codes gegen die Konventionen der genutzten Bibliothek prüfen (clap: 2 = Bedienfehler) und eine Kollision vor der Umsetzung melden.

## [2026-11-24] ingest | #99 Kommentare gekürzt
Auf Anweisung des Nutzers: Kommentar-Review des PR. Crate-Kopfkommentare auf Zweck plus Verweis gekürzt (Zuständigkeitslisten doppelten `docs/` ohne Absicherung), `use … as _`-Kommentare vereinheitlicht, Funktions-Docs im Architekturtest entfernt, die den Namen wiederholten. Lehre: Kommentare, die `docs/` oder einen Test doppeln, nicht schreiben; ein Verweis genügt. Kein Widerspruch zu `docs/`.

## [2026-11-24] ingest | Regel zu Code-Kommentaren
Auf Anweisung des Nutzers: Abschnitt „Kommentare im Code“ in `AGENTS.md` (Kommentar nur, wenn er erklärt, was Code nicht kann, sich nicht durch besseren Code ersetzen lässt und mehr Nutzen als Pflegeaufwand bringt). `docs/` unverändert; kein Wiki-Bedarf über diesen Eintrag hinaus.

## [2026-11-24] ingest | #107 CI und Lieferkette
CI, cargo-deny, Ablaufskript, Dependabot umgesetzt; Seite `code/ci-und-lieferkette.md`.

## [2026-11-25] ingest | #100 konkretisiert
Auf Anweisung des Nutzers (Product Owner): Ticket #100 mit Prüfbefehlen, lokalem PostgreSQL, CI-Änderungen und vier Festlegungen (Migrationsverzeichnis, Pool in `core`, Schemaversionsprüfung mit Exit-Code 75, sqlx 0.9) konkretisiert. Kapitel 5 direkt geändert (ein Migrationsverzeichnis in `crates/chronos/migrations/`), Freigabe durch den Product Owner im Gespräch. Seite `concepts/sqlx-und-rsa-advisory.md`. Lehre: Abhängigkeitsfragen zu Advisories im Wegwerf-Crate mit `cargo generate-lockfile` und `cargo deny` prüfen, statt zu raten.

## [2026-11-25] ingest | PostgreSQL-Version 19 in ADR-003
Auf Anweisung des Nutzers (Product Owner): Version „PostgreSQL 19“ direkt in `docs/arc42/09-entscheidungen/ADR-003-datenbank-postgresql.md` (Abschnitt Folgen) festgehalten, Freigabe im Gespräch. Ticket #100 nennt `postgres:19` für `compose.yaml` und CI. Kein weiterer Wiki-Bedarf.

## [2026-11-25] ingest | #100 Datenbankanbindung und Migrationswerkzeug
Umgesetzt: sqlx 0.9, `core::db`, `chronos migrate`, Schemaprüfung in `serve`/`worker` (Exit-Code 75), `compose.yaml`, Rollen-Skript, Datenbanktests, `.sqlx`, CI-Job `sqlx-offline`. Seite `code/datenbank-und-migrationen.md`. Lehren: Healthcheck-Falle am Init-Socket, Lizenz `CDLA-Permissive-2.0`, `install-action` ohne `sqlx-cli`. Nicht geprüft: Gegenprobe der CI auf Wegwerf-Branch und CI-Lauf selbst. Kein Widerspruch zu `docs/`.

## [2026-11-25] ingest | #102 konkretisiert
Auf Anweisung des Nutzers (Product Owner): Ticket #102 mit Prüfbefehlen, Fehlerverhalten der Verbraucher (Rollback, erneuter Versuch, bewusst kein Wiederholungslimit bis #23), Polling (2 s, Charge 50), Umfang des Worker-Gerüsts und zusätzlichen Tests ergänzt. Datenbankdienst, Compose und Schemaprüfung stammen aus #100. `ready-for-agent` noch nicht vergeben (Eltern ist Epic #1, #101 offen). `docs/` unverändert; kein weiterer Wiki-Bedarf.

## [2026-11-27] ingest | Ticketprüfung: englische Code-Namen
Alle 107 Tickets auf deutsche Code-Namen geprüft (Vorgabe in `docs/arc42/02-randbedingungen/01-randbedingungen.md`: Code-Namen englisch). Gefunden und korrigiert: #92 (`mitgliedschaft` → `membership`, Spalten englisch), #101 (`bereich.verb` → `area.verb`, Spalten von `person` und Verlauf englisch, Testfilter `operation_framework`). Beide mit Benennungshinweis. Offen: ADR-005 und E-005 in `docs/` schreiben weiterhin „bereich.verb“ (nur Musterbezeichnung, `docs/` unverändert). Alle übrigen Tickets verlangen keine deutschen Code-Namen.

Nachprüfung (alle Umsetzungsabschnitte gelesen): zusätzlich #101 (Akteur-Arten `Person`/`Guest`), #99 (stderr-Meldung englisch „not implemented yet“) und #107 (Ablaufformat `until YYYY-MM-DD`) angepasst. Der bereits gemergte Code folgt noch den alten Formulierungen (`crates/chronos/src/main.rs`, `crates/chronos/tests/cli.rs`, `deny.toml`, `tools/check-deny-expiry.sh`) und ist als Folgearbeit offen.

## [2026-11-27] ingest | Code auf englische Meldungen umgestellt
Auf Anweisung des Nutzers: `crates/chronos/src/main.rs`, `crates/chronos/tests/cli.rs`, `deny.toml`, `tools/check-deny-expiry.sh` (Format `until YYYY-MM-DD`, Meldungen `ERROR`/`WARNING` englisch) und Wiki-Seiten zu Code angepasst; `cargo check --workspace --tests` grün, Skript mit Beispielen geprüft. Alle 107 Tickets (1 bis 107) per Skript auf die alten deutschen Muster durchsucht: keine Treffer. Vorschlag für ADR-005/E-005 unter `wiki/proposals/` (`docs/` unverändert).

## [2026-11-27] promote | Operationsnamen `area.verb`
Product Owner hat die Änderung freigegeben: ADR-005 (Festlegung 7) und E-005 nennen das Muster jetzt `area.verb`. Vorschlag auf „angenommen“. Verweisrichtung beachtet (kein Wiki-Link in `docs/`).

## [2026-11-27] ingest | Vollständige Ticketlesung, Migrationsname
Alle Abschnitte aller 107 Tickets (Ziel, Umfang, Akzeptanzkriterien, Umsetzung, Fertig-wenn, Hinweise) vollständig gelesen, nicht nur per Muster. Weitere Anpassungen: #99 (Modulkommentar „Responsible for / Not responsible for“, englische Kommentar- und Ausgabetexte), #106 („tight“ statt „knapp“). Migrationsdatei `schema_grundlage` → `schema_foundation` (nur der Beschreibungsteil des Dateinamens, Version unverändert). Bewusst unverändert: deutsche Kommentare und Hilfetexte im bestehenden Code (kein Ticket verlangt sie); Oberflächentexte und Produktbegriffe der Tickets bleiben deutsch, Zuordnung zu englischen Code-Namen im Glossar.

## [2026-11-27] ingest | #102 Teilindex aus PR #112
Auf Anweisung des Nutzers geprüft: PR #112 (#101) legt den Teilindex `outbox_pending` (`ON outbox (id) WHERE processed_at IS NULL`) an. Ticket #102 verweist darauf statt eine Migration vorzusehen und nennt die Outbox-Spalten. Kein weiterer Wiki-Bedarf.

## [2026-11-27] ingest | Code vollständig englisch
Auf Anweisung des Nutzers (Product Owner): Kommentare, CLI-Hilfetexte, Fehlermeldungen, Testmeldungen, Testdaten und Paketbeschreibungen im Code ins Englische übersetzt (`crates/`, `tools/`, `deny.toml`, `compose.yaml`, `rust-toolchain.toml`, `.github/workflows/ci.yml`, `.envrc.example`). Ticket-Vorlagen und `docs/` bleiben deutsch. Geprüft: `cargo fmt --check`, `clippy -D warnings`, 23 Tests gegen echtes PostgreSQL grün (Unix-Socket-Notlösung wegen rootless Docker), `tools/check-deny-expiry.sh` Exit 0.

## [2026-11-27] ingest | Festgelegte Ausnahmen von „alles englisch“
Product Owner hat entschieden: Deutsch bleiben (1) Produkttexte der Tickets (Beschreibungen, Stories, Akzeptanzkriterien), (2) `docs/` und die Ticket-Vorlagen unter `.github/ISSUE_TEMPLATE/`, (3) das wörtliche Zitat „Erlaubte Kanten“ in `crates/chronos/tests/architecture.rs`. Alles andere im Code (Namen, Kommentare, Meldungen, Testdaten, Konfiguration) und alle Code-Anforderungen in Tickets sind englisch. Prüfung: alle 107 Tickets geladen, 487 Code-Elemente einzeln geprüft, keine deutschen Treffer; Tests, fmt und clippy grün.

## [2026-11-25] ingest | #101 Operationsrahmen im Minimalstand
Umgesetzt in `crates/core`: `Operation`-Trait mit `inventory`, `Frame` (Transaktion, Geltungsprüfung, Verlauf, Outbox, Probelauf), `Context` nur vom Rahmen erzeugbar, Akteur-Arten Person und Gast, Fehlercodes, Test-Principal mit Umgebungssperre; Migration `person`/`verlauf`/`outbox`; Tests mit Beispieloperationen, `insta`-Snapshot, zwei Architekturregeln, CI-Schritt `cargo insta`. Seite `code/operationsrahmen.md`, Ergänzungen in `ci-und-lieferkette.md` und `datenbank-und-migrationen.md`. Offen für den Product Owner: `schemars` ist als gekapselte Schemaquelle gesetzt, die Entscheidung gegen `utoipa` (E-005a) steht aus. Kein Widerspruch zu `docs/`.

## [2026-11-27] ingest | #101 auf englische Code-Namen umgestellt
Auf Anweisung des Nutzers: Tabellen, Spalten und Testdaten englisch (`history`, `actor_id`, `bundle_id`, `kind = 'guest'` usw.), Migration in `operation_frame.sql` umbenannt. Grundlage: `docs/README.md` Regel 4 („Code-Namen bleiben englisch“). Lehre: Ticket-Texte vor der Umsetzung gegen diese Regel prüfen. Vorschlag für Glossar-Einträge in `proposals/2026-11-27-code-namen-im-glossar.md`. Seite `code/operationsrahmen.md` angepasst.

## [2026-11-27] ingest | #101 Fehlermeldungen auf Englisch, Spalten an Ticket angeglichen
Auf Anweisung des Nutzers: alle Fehler- und Statusmeldungen (`chronos`, `chronos-core::db`, Tests, Architekturtest) auf Englisch; `clap`-Hilfetexte blieben deutsch. Ticket #101 war am selben Tag schon auf englische Namen umgestellt (kein weiterer Ticket-Eingriff nötig; Suche in allen Tickets fand keine deutschen Code-Namen). Spalten an das Ticket angeglichen: `actor`, `previous_state`; `Change` hat `previous_state`/`new_state`. Seiten `code/operationsrahmen.md`, `cargo-workspace.md`, `datenbank-und-migrationen.md`, Vorschlag zum Glossar angepasst.

## [2026-11-27] ingest | #101 Review umgesetzt
Auf Anweisung des Nutzers (Review): `Principal`-Konstruktoren nur `pub(crate)`, Tests holen Akteure über `Frame::test_actor`; Probelauf schreibt Verlauf und Outbox vor dem Rollback mit; Fehlercode `internal`; doppelte Operationsnamen brechen `Frame::new` ab; Architekturtest ignoriert Kommentare und erkennt mehr Wege; CI mit `--unreferenced=reject`; überflüssige Doc-Kommentare entfernt. Seite `code/operationsrahmen.md` aktualisiert (last-verified 2026-11-27). Offen: Gast-`person`-Zeile (E-008).

## [2026-11-27] ingest | #101 CI: Suite läuft nur einmal
Auf Anweisung des Nutzers (Product Owner), abweichend vom Ticket: `cargo insta test` mit `--test-runner nextest` ersetzt den Schritt `cargo nextest run`, damit die Testsuite nicht doppelt läuft. Seiten `code/ci-und-lieferkette.md` und `code/operationsrahmen.md` angepasst. Nicht geprüft: CI-Lauf auf GitHub.

## [2026-11-27] query | #103 Einplanungsvorschlag (DoR-Prüfung)
Auf Anweisung des Nutzers: DoR von #103 geprüft, Vorschlag zur Aufteilung und Konkretisierung erstellt (nur im Gespräch, Ticket unverändert). Befund: `chronos serve` ist ein Platzhalter und `crates/web` enthält keinen HTTP-Server (kein axum); #99 hat nur den Workspace geliefert. Kein Ticket legt das HTTP-Grundgerüst an, und kein Ticket schreibt die Schemabeschreibung als Datei (ADR-007). Kein Wiki-Seitenbedarf.

## [2026-11-27] query | #104 Konkretisierung (DoR-Prüfung)
Auf Anweisung des Nutzers (Product Owner): Deployment-Form **Helm** entschieden, Zuschnitt bleibt ein Task. Ticket #104 umgeschrieben (Image, Chart, CI-Deploy, Zugänge, Prüfbefehle), umbenannt in „Image, Helm-Chart und Deployment auf staging“, nicht `ready-for-agent`. Befund: `serve` und `worker` in `crates/chronos/src/main.rs` sind Platzhalter, kein HTTP-Server; kein Ticket legt das Grundgerüst an (#96, #102, #103 decken es nicht ab). Vorschlag `proposals/2026-11-24-image-und-deployment-widerspruch.md` mit Entscheidung ergänzt; `docs/` unverändert.

## [2026-11-27] ingest | Kapitel 7 auf Helm angepasst
Auf Anweisung des Nutzers (Product Owner): `docs/arc42/07-verteilung/01-verteilungssicht.md` nennt Helm-Chart statt kubectl/kustomize. Vorschlag `proposals/2026-11-24-image-und-deployment-widerspruch.md` auf „umgesetzt“ gesetzt.

## [2026-11-27] ingest | #113 HTTP-Grundgerüst
`wiki/code/cargo-workspace.md` um `serve`, `crates/web` und `CHRONOS_LISTEN` ergänzt. Stolperstein: Rootless Docker erreichte Port 54329 per TCP nicht, Socket-Notlösung aus `datenbank-und-migrationen.md` funktionierte. Kein Vorschlag an `docs/`.

## [2026-11-27] query | #105 DoR-Prüfung
Auf Frage des Nutzers: Was fehlt #105 (Feature Design-System) laut DoR? Befund: `ticket-typen.md` definiert eine DoR nur für Story und Task, nicht für Feature. Offene Punkte: Abhängigkeit auf #103 veraltet (Playwright/axe-core seit Aufteilung in #116, auch in #106), Hell/Dunkel-Umschaltung offen (K-012), nur ein Task (#106) angelegt, #106 ohne Prüfbefehl, Wireframe-Regel für Basiskomponenten ohne Story ungeklärt. Ticket unverändert, kein Wiki-Seitenbedarf.

## [2026-11-27] ingest | #104 Cluster-Vorbereitung und Ticket
Auf Anweisung des Nutzers: im Namespace `chronos-staging` (vom Nutzer geleert, Vorgängersystem abgebaut) Secret `chronos-db`, ServiceAccount/Role/RoleBinding `chronos-deployer` und Token-Secret angelegt; Kubeconfig als Secret `KUBECONFIG` im GitHub-Environment `staging`. Ticket #104 angepasst (Secret-Schlüssel, Rollen legt das Chart an, Helm braucht Schreibrechte auf Secrets, Host `staging.chronos-live.de`). Offen: Pull-Zugriff auf ghcr.io, HTTP-Grundgerüst. Keine Geheimnisse im Wiki.

## [2026-11-27] query | #105 Abhängigkeiten und Entscheidungen
Auf Anweisung des Nutzers (Product Owner): Verweise in #105 und #106 von #103 auf #103 und #116 korrigiert (#103 wurde geteilt, Playwright/axe-core/CI-Job in #116). Entscheidungen: Hell/Dunkel folgt nur dem System, ohne Schalter; Punkt „Wireframe-Konvention“ aus #105 gestrichen (steht in DoR-Punkt 4, `designs/README.md` und #114); ein gemeinsames Wireframe `S105-basiskomponenten` als eigener Task vor den Komponenten-Tasks; Tokentest #106 mit Vitest (Modul `frontend/app/src/lib/tokens/resolve.ts` zur Wiederverwendung für die CSS-Variablen); Nutzen in #105 aus Sicht Mitglied/Gast statt Entwickler. Vorschläge `proposals/2026-11-27-hell-dunkel-nur-system.md` und `proposals/2026-11-27-vitest-fuer-frontend-unit-tests.md` angelegt; `docs/` unverändert.

## [2026-11-27] ingest | K-012 und ADR-009 nach Entscheidungen zu #105
Auf Anweisung des Nutzers (Product Owner): Vorschläge `proposals/2026-11-27-hell-dunkel-nur-system.md` und `proposals/2026-11-27-vitest-fuer-frontend-unit-tests.md` angenommen. K-012 Abschnitt 1: Modus folgt nur dem System. ADR-009 Testebene 1: Vitest im Frontend.

## [2026-11-27] query | #105 Tasks angelegt
Auf Anweisung des Nutzers (Product Owner): Tasks unter #105 angelegt und als Sub-Issues verknüpft: #119 Wireframe `S105-basiskomponenten` (nach #114), #120 `tokens.css` aus `tokens.json` (nutzt `resolve.ts` aus #106, Datei committet, Primitives und Breakpoints nicht ausgegeben), #121 Button/Badge/Alert/Karte/Liste mit Vorschau-Build `frontend/app/preview/` und Playwright-Projekt `components` (ohne Rust-Binary), #122 Eingabefelder und Dialog (natives `<dialog>`). Entscheidungen: zwei Komponenten-Tasks statt vier, eigener Vorschau-Build statt Route im Produkt. Keins `ready-for-agent` (Vorgänger offen). Kein Wiki-Seitenbedarf.

## [2026-11-27] ingest | #102 Worker-Gerüst mit Outbox-Abarbeitung
Umgesetzt: `Outbox::process_batch` und `Consumer`-Trait in `chronos-core`, `run`, `WorkerConfig`, `LogConsumer` in `chronos-worker`, `chronos worker` mit Logging und SIGTERM. Abweichung von Kapitel 5: Die SQL-Abarbeitung liegt in `core`, weil `sqlx` im Worker laut ADR-009/`deny.toml` verboten ist; Vorschlag in `proposals/2026-11-27-outbox-processing-in-core.md`. Neue Seite `code/worker-and-outbox.md`. Nicht geprüft: CI-Lauf auf GitHub; Postgres lokal nur über den Socket-Weg.

## [2026-11-27] ingest | #102 Review umgesetzt (Runde 1)
Panic im Verbraucher zählt wie ein Fehler (eigene Task, Subscriber per `with_current_subscriber` weitergereicht); `CHRONOS_WORKER_POLL_MS=0` wird abgelehnt; Test-`Worker` mit `Drop` und `join` statt `sleep`; Abbruch-Test ehrlich als Rollback beim Drop beschrieben. Bewusst nicht geändert: `LogConsumer` bleibt im Prozess unverdrahtet (keine Fachereignisse), SIGTERM-Handler erst nach der Schemaprüfung (Wartezeit nicht abbrechbar, Kubernetes beendet sonst per Default-Aktion).

## [2026-11-27] ingest | #102 LogConsumer im Prozess verdrahtet
Auf Rückmeldung des Stop-Hooks: `CHRONOS_WORKER_LOG_EVENTS` (kommagetrennt) registriert den `LogConsumer` in `chronos worker`; `tests/cli.rs` belegt im echten Prozess „outbox event received“ mit derselben Korrelations-ID. Die frühere Notiz „LogConsumer bewusst unverdrahtet“ ist damit überholt.

## [2026-11-27] ingest | #102 Review Runde 4 und Merge mit #113
`main` (axum-`serve`, #113) in den Branch gemergt; `shutdown_signal()` dient `serve` und `worker`. Exit-Code 69 wird nicht mehr vergeben, Wiki-Seiten (`cargo-workspace`, `datenbank-und-migrationen`, Index) angepasst. Deutsche Altkommentare in `main.rs` bleiben, sie stammen von `main`.

## [2026-11-27] ingest | #104 ready-for-agent
Auf Anweisung des Nutzers (Product Owner): Kriterium „Startseite“ ersetzt durch `GET /healthz` über den Ingress; Chart-Hinweise (`CHRONOS_LISTEN`, Probes, `ghcr-pull`) und Abhängigkeiten im Ticket aktualisiert, Label `ready-for-agent` gesetzt. Vorgänger #102 und #113 gemergt, Pull-Secret `ghcr-pull` und Environment `staging` (nur `main`) vorhanden.

## [2026-11-27] ingest | #104 Image, Helm-Chart und Deployment
Dockerfile, Chart unter `deploy/helm/chronos/` und CI-Jobs `chart`, `image`, `deploy` umgesetzt; Seite `code/image-und-deployment.md`. Migrationsjob bei Erstinstallation als normale Ressource statt `pre-install`-Hook (Hooks laufen vor der Datenbank). Lokal geprüft: Image-Build, `migrate --help`, Init-Skript und Migration gegen `postgres:19`. Nicht geprüft: `kubeconform`, Rollout auf staging.

## [2026-11-27] ingest | #104 Review Runde 1
Befunde behoben: Workflow-`concurrency` bricht nur Pull Requests ab (sonst `pending-upgrade`), Startup-Probe im Web (Schema-Warten), `--wait-for-jobs`, `--set-string`, Kommentare gekürzt.
## [2026-11-27] ingest | #114 Wireframe Startseite (S103)
Auf Anweisung des Nutzers (Product Owner): drei Layout-Varianten vorgelegt, Variante A (schlicht) gewählt; Detailfragen nach Empfehlung (nur Statustext, Schlüssel der Ladehülle mit Hinweis auf `index.html`, Token-Farben hell, eigene `wirelib.py`). Generator, `check.py` und `designs/wireframes/S103-startseite.{excalidraw,svg}` angelegt, `.gitkeep` entfernt. Neue Seite `code/wireframes.md`. Nicht geprüft: Öffnen im Excalidraw-Editor.

## [2026-11-27] ingest | #114 fehlende Tokens festgelegt
Auf Anweisung des Nutzers (Product Owner), abweichend vom Ticket („Nicht Teil: neue Tokens“) im selben PR: `breakpoint.tablet` 768 und `breakpoint.desktop` 1280 px (min-width, Mobil Basis ab 320), `breakpoint.mobile-design`/`desktop-design` entfernt (Herkunft in `$description`), `size.text-max` 576 px. Wireframe S103 nutzt die Tokens. Seiten `concepts/farb-und-token-system.md` und `code/wireframes.md` aktualisiert; Vorschlag `proposals/2026-11-27-breakpoints-und-textbreite.md` für K-012 angelegt; `docs/` unverändert.

## [2026-11-27] ingest | K-012: Breakpoints und Textbreite
Auf Anweisung des Nutzers (Product Owner): Vorschlag `proposals/2026-11-27-breakpoints-und-textbreite.md` angenommen; K-012 Abschnitt 1 nennt `size.text-max` und die Layoutstufen `breakpoint.tablet`/`breakpoint.desktop`. Kommentar mit Wireframe-Pfad und Hinweis zur Ladehülle in #103.

## [2026-11-27] ingest | #103 Frontend-Gerüst
Seite `code/frontend.md` angelegt; `cargo-workspace.md` verweist darauf. Abweichung vom Ticket: SvelteKit 3 statt 2 (Advisories), im PR begründet.

## [2026-11-27] ingest | #119 Wireframe Basiskomponenten (S105)
Auf Anweisung des Nutzers umgesetzt (Branch issue/119): `S105-basiskomponenten.{excalidraw,svg}` mit Generator, `wirelib.py` um Ellipse, Linienstärke und `measure_text` erweitert. Fehlende Tokens im Wireframe vermerkt (Seite `code/wireframes.md`). Nicht geprüft: Öffnen im Excalidraw-Editor; PO-Review im PR steht aus.

## [2026-11-27] ingest | #103 Frontend im Image
Auf Anweisung des Nutzers im PR zu #103: Node-Stage im `Dockerfile`, `CHRONOS_FRONTEND_DIR` per `ENV`, `.dockerignore`; sonst startete `serve` im Image aus #104 nicht. `code/frontend.md` ergänzt.

## [2026-11-27] query | „blocked by“ für #105 gesetzt
Auf Anweisung des Nutzers: GitHub-Beziehungen „blocked by“ nur für direkte Kanten gesetzt: #103 ← #114, #119 ← #114, #116 ← #103, #106 ← #116, #120 ← #106, #121 ← #119 und #120, #122 ← #121. Indirekte Abhängigkeiten aus den Tickets (z. B. #120 ← #103/#114/#116) ergeben sich aus der Kette. API: `POST /repos/{owner}/{repo}/issues/{n}/dependencies/blocked_by` mit der numerischen `issue_id` (nicht der Nummer) des Blockers; die Antwort enthält das blockierte Issue, nicht den Blocker. Kein Wiki-Seitenbedarf.

## [2026-11-27] ingest | DoR: „blocked by“ statt „Vorgänger gemergt“
Auf Anweisung des Nutzers (Product Owner): In `docs/req42/04-product-backlog/ticket-typen.md` entfällt aus der DoR von Story (Punkt 5) und Task (Punkt 2) die Bedingung „Abhängigkeiten erledigt/gemergt“. Stattdessen muss jedes Ticket, von dem ein Ticket abhängt, in GitHub als „blocked by“ eingetragen sein. Checklisten in `.github/ISSUE_TEMPLATE/story.md` und `task.md` angepasst. Epic und Feature haben keine eigene DoR. Kein Wiki-Seitenbedarf.

## [2026-11-27] query | „blocked by“ für alle offenen Tickets unter #1
Auf Anweisung des Nutzers: offene Tasks und Stories unter #1 gegen ihre Abhängigkeiten geprüft und „blocked by“ ergänzt (Tasks: #97, #98, #96, #33, #43–#46; Stories: #10–#12, #14–#16, #18–#21, #23–#27, #30, #31, #35–#38, #40, #41). Nur direkte Kanten, aus Ticket- und Story-Texten abgeleitet. Lücken ohne Ticket (Wireframe zu #9, Termin löschen, Terminnachrichten-Datenmodell u. a.) dem Nutzer als Liste übergeben. Kein Wiki-Seitenbedarf.

## [2026-11-27] query | Vorarbeits-Tickets zu den Abhängigkeiten angelegt
Auf Anweisung des Nutzers: Tickets #128–#135 (Wireframes S9, S10, S14, S18, S19, S25, S30, S31), #136 (Importmodus), #137 (Zugang chronos-root und Altschema), #138 (Datenmodell Nachrichten und Geräteabos, Zuschnitt offen), #139 (Keycloak-Client), #140 (Rechtstexte), #141 (Backup-Anbieter), #142 (API-Client an #96 angleichen) und Story #143 (Termin löschen) angelegt, als Sub-Issues und mit „blocks“ zu den abhängigen Tickets verknüpft. Keines ist `ready-for-agent`. Kein Wiki-Seitenbedarf.

## [2026-11-27] ingest | Entscheidungen zur Abhängigkeitsprüfung
Auf Anweisung des Nutzers (Product Owner): Entscheidungen 1–10 übernommen und in die Tickets #23, #30, #43, #45, #47, #48, #138, #141 eingearbeitet (Geräteabos verworfen, Nachrichten nur Tabelle, #47 auf Gerüst verengt, Sprache je Person nach #30, Benachrichtigungssprache nach #23, Backup Hetzner/restic/Cluster-Secret). Vorschlag `proposals/2026-11-27-entscheidungen-abhaengigkeitspruefung.md` für `docs/` angelegt (offen); `docs/` unverändert.

## [2026-11-27] ingest | #116 Frontend-Tests
`code/frontend.md` um Router-Wrapper, Playwright, axe-Baustein, Bundle-Skript und CI-Job ergänzt. Lokaler Lauf nutzt den Socket-Workaround für Postgres.

## [2026-12-04] ingest | #144 TLS auf staging
Ursache für „staging.chronos-live.de nicht erreichbar“ (Firefox, HSTS): Ingress ohne `tls` und cert-manager-Annotation, Traefik lieferte sein Standardzertifikat. `code/image-und-deployment.md` um TLS ergänzt (`ingress.clusterIssuer`, Klasse `nginx` ist Traefik). Rollout und Zertifikat erst nach Merge und Deploy prüfbar.

## [2026-12-04] ingest | #144 Lockdatei: yanked Crates
`cargo deny` scheiterte auf `main` an yanked `sha2 0.11.2` und `pin-project-lite 0.2.18`. Behoben mit `cargo update -p <crate>` (Patch-Updates), auf Wunsch des Nutzers im PR zu #144. Yanked-Meldungen nennen den Befehl selbst; nach dem Update erneut `cargo deny check`, weil danach die nächste yanked Crate auftauchen kann.

## [2026-12-04] ingest | #92 Team-Datenmodell
Neue Seite `code/teams-und-mitgliedschaften.md`: Migration, Namensregel (`char_length` 1 bis 32), Modul `chronos_domain::teams`, Tests. Review: eine Runde, keine Findings. Lokaler Lauf nutzte wieder den Socket-Workaround.

## [2026-12-04] ingest | #117 API-Client aus Schemabeschreibung
`chronos schema` (Dokument `{"operations": [...]}`), Paket `frontend/packages/api` mit Generator (`json-schema-to-typescript`), typisiertem `call` (Platzhalter bis #96), vitest-Tests und CI-Gegenprobe. `code/frontend.md` und `code/operationsrahmen.md` ergänzt. Stolperstein: gleiche `$defs`-Namen mehrerer Operationen müssen zusammengeführt werden, sonst doppelte Typen; die echte Operationsliste ist leer, daher Tests über `createCall<M>()` mit Beispielschema.

## [2026-12-04] ingest | #106 Tokentest (Vitest)
Kontrasttest für `tokens.json` (WCAG 2.2 AA, 2 Modi, 2 Verläufe) mit Vitest, Aliasauflösung als Modul `resolve.ts`, CI-Schritt `test:unit`. `code/frontend.md` und `concepts/farb-und-token-system.md` aktualisiert. Stolperstein: `node:fs` im Test scheitert in `svelte-check` ohne `@types/node`, JSON-Import löst es.

## [2026-12-04] ingest | #47 Mehrsprachigkeit: Entscheidungen und Crate `chronos-i18n`
Auf Anweisung des Nutzers (Product Owner): #47 wird geteilt (Frontend-Katalog in #47, Backend-Katalog mit Sprachspalte als neuer Task). Entschieden: `.ftl`-Dateien im Repo-Root `i18n/<sprache>/`; `person.language` als nullable Text ohne CHECK (Werte prüft der Code gegen die Kataloge); Server-Übersetzung in eigenem Crate `chronos-i18n` statt Modul in `core` (Fluent nur dort, `cargo-deny`-`wrappers`). Freigegebene Änderungen in `docs/`: `docs/arc42/05-bausteine/02-crate-zuschnitt.md` (achtes Crate, Kanten `web` und `worker` nach `i18n`, Abschnitt) und `docs/arc42/09-entscheidungen/ADR-010-uebersetzungen-fluent.md` (Ablage, Sprachwert). Code, Architekturtest, `deny.toml` und das Wiki-Diagramm `diagramme/crate-zuschnitt.*` ziehen mit dem Backend-Task nach.

## [2026-12-04] ingest | #120 tokens.css aus tokens.json
Generator `generate-css.ts` und Skript `tokens:css`, committete `tokens.css`, Einbindung im Wurzel-Layout, Tests (Vitest, Playwright hell/dunkel). `code/frontend.md` ergänzt. Stolpersteine: Vitest leert CSS auch bei `?raw` (Option `css.include`); `#lib/*` kannte keine `.css`-Dateien.

## [2026-12-04] ingest | #47 Mehrsprachigkeit im Frontend
Fluent-Kataloge `i18n/{de,en}/ui.ftl`, `i18n.svelte.ts` mit `$state`, erzeugter `MessageKey`, Vitest- und Playwright-Prüfungen, CI-Schritt, Dockerfile. `code/frontend.md` um Abschnitt „Mehrsprachigkeit“ ergänzt. Stolperstein: der Fluent-Laufzeit-Parser überspringt Syntaxfehler still.

## [2026-12-04] query | #47 und #150 delegiert, Festlegungen für #96
Auf Anweisung des Nutzers (Product Owner): #47 (Frontend) auf `ready-for-agent` gesetzt und delegiert, neuer Task #150 (Server-Übersetzungen, `chronos-i18n`, `person.language`) angelegt, als Sub-Issue von #1, blockiert #30 und #23, delegiert. In #96 festgelegt: Pfad `POST /api/v1/operations/{name}`, Fehler als `{code, params, correlation_id}`, Korrelations-ID nur vom Server, bis #29 nur fester Test-Principal ohne Kopf (Szenariotest „fremdes Team“ über den Rahmen angelegt); #142 verweist darauf. Kein Wiki-Seitenbedarf.

## [2026-12-04] query | Story #29 in Tasks geschnitten
Auf Anweisung des Nutzers (Product Owner): Anmeldung vorgezogen, damit das Team-Feature auf staging abnehmbar wird. Entscheidungen: alles in #29 (Anmeldung, Heartbeat, Back-Channel-Logout), Tests gegen Mock-Identitätsdienst, minimale Oberfläche mit Wireframe, Selbstregistrierung für jede Person des Realms. Tasks #155 (Wireframe S29), #156 (Sitzungs- und Kontospeicher in `core`, weil nur dort `sqlx` erlaubt ist), #157 (OIDC-Client und Mock im Adapter `identity`), #158 (Web: Anmelden, Abmelden, Principal-Quelle), #159 (Worker-Heartbeat), #160 (Back-Channel-Logout), #161 (Frontend), #162 (Helm). Als Sub-Issues von #29 und mit „blocked by“ verknüpft, alle `ready-for-agent`; #155, #156, #157 delegiert. #139 (Keycloak-Client) bleibt Betriebsarbeit und blockiert #29 und #162. Kein Wiki-Seitenbedarf.

## [2026-12-04] ingest | #128 Wireframe S9 Team anlegen und umbenennen
`code/wireframes.md` um S9 ergänzt: Wiederverwendung der S105-Bausteine per `importlib`, elf Bildschirme je Rahmen, fehlende Komponenten (Listenzeile mit Aktion, Seitenkopf, Leerzustand mit Aktion, Dialog mit Formular), PO-Entscheidungen offen.

## [2026-12-04] ingest | #128 Wireframe S9 nach PO-Rückfrage
Auf Wunsch des Nutzers: Icon-Buttons, Bottom Sheet auf Mobil, Kopf-Button in allen Zuständen, deaktivierte Bedienelemente beim Speichern. Fehlende Bausteine wurden in S105 ergänzt statt nur vermerkt (Abweichung von „Nicht Teil: neue Komponenten“ im Ticket, ausdrücklich beauftragt). `code/wireframes.md` aktualisiert.

## [2026-12-04] ingest | #150 Übersetzungen im Server: Crate chronos-i18n und Sprache am Konto
Neues Crate `crates/i18n` mit `Catalog`, `Language`, `Args`, Paritätstest und Fixtures, leere `i18n/{de,en}/notifications.ftl`, Migration `person.language`, Architekturtest und `deny.toml` (`wrappers`). Neue Seite `code/uebersetzungen-server.md` mit Pflegestand von `fluent-bundle` und Verwandten (unkritisch), `cargo-workspace.md` und Diagramm `crate-zuschnitt.*` nachgezogen. Stolpersteine: `fluent-langneg` 0.14 passt nicht zu `fluent-bundle` 0.16 (0.13.1 gewählt), `sqlx::migrate!` baut bei neuer Migration nicht neu, rootless Docker ohne TCP-Port. Kein Vorschlag an `docs/`.

## [2026-12-04] ingest | #93 Operation team.create
Operation `team.create` in `chronos_domain::teams`, neuer Rahmen-Fehlercode `validation_error` (`field`, `reason`), Tests und Snapshot, `schema.json` und generierte Frontend-Typen neu erzeugt (CI prüft das). `code/teams-und-mitgliedschaften.md` ergänzt. Lokaler Lauf nutzte wieder den Socket-Workaround.

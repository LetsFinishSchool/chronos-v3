---
id: M-005
title: Migrationsabbildung chronos-root → chronos-v3
status: freigegeben
freigegeben-am: 2026-11-24
freigegeben-von: Product Owner
typ: modell
quellen: [Gespräch mit dem Product Owner 2026-11-20]
verknuepft: [F-012]
---

# M-005: Migrationsabbildung chronos-root → chronos-v3

Ziel: [Z-006](../01-ziele/Z-006-bestandsdaten-verlustfrei-uebernehmen.md). Das Altschema wird bei der Umsetzung gegen die Datenbank von chronos-root geprüft (?). Probelauf der Migration in staging mit echten Altdaten.

| Altsystem | Neusystem | Bemerkung |
|---|---|---|
| Person (Keycloak-Kennung, Name, E-Mail) | Person (Konto) | Kennung bleibt gleich, Logins bleiben gültig |
| Termin | Termin der Art Treffen | Gehört der Termin mehreren Teams, wird er je Team dupliziert (Rückmeldungen laufen je Kopie getrennt) |
| Teilnahme (PENDING / APPROVED / REJECTED) | Rückmeldung (offen / zugesagt / abgesagt) | „zeitweise“ gibt es im Altsystem nicht |
| Teilnahme-Rolle (RESPONSIBLE, ATTENDANT, HELPER, GUEST) | entfällt | Rollen werden verworfen; Rollenrechte entfallen (gleichberechtigt) |
| Gruppe (+ Mitgliedschaft) | Team (+ Mitgliedschaft) | flach, Besitzer wird Mitglied |
| Gruppenteilnahme an Termin | Termin gehört dem Team | Termin je beteiligtem Team dupliziert |
| Mindestteilnehmerzahl, abgeleiteter Terminstatus | entfällt | [F-003](https://github.com/LetsFinishSchool/chronos-v3/issues/13) |
| Freundschaft | entfällt | |
| Nachricht | Terminnachricht | bleibt; Tabelle und Migration in RM-001, Operationen und Oberfläche mit F-010 in RM-005 |
| Geräteabo (Push) | entfällt | Geräteabos werden verworfen; Benutzer melden sich auf ihren Geräten neu an (PO 2026-11-27) |
| Benachrichtigungseinstellungen | entfällt | Einstellungen werden verworfen, Standardwerte gelten; Benutzer setzen sie neu |

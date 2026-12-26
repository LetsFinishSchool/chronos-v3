---
description: Neues Wissen (Ticket, Session, Code-Änderung, Dokument) ins Wiki übernehmen
argument-hint: <Quelle, z. B. Ticket #123, Dateipfad oder "diese Session">
---
Führe nach Skill `chronos-wiki` und `wiki/README.md` einen **Ingest** für `$ARGUMENTS` durch:
relevante Seiten in `wiki/` anlegen oder aktualisieren (mit `sources`, `confidence`, `last-verified`), `description` im Frontmatter der Seite pflegen (`wiki/index.md` wird erzeugt, nicht von Hand ändern), neuen Eintrag als Datei in `wiki/log/` anlegen (Format: `wiki/log/README.md`).
`docs/` nicht ändern; Widersprüche als Vorschlag nach `wiki/proposals/`.

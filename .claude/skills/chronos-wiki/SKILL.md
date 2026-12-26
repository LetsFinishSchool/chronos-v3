---
name: chronos-wiki
description: Pflegt und nutzt das LLM-Wiki in wiki/ (Ingest, Query, Lint, Promote). Verwenden, wenn Wissen aus Tickets, Sessions, Code oder docs/ gelernt, nachgeschlagen oder als Vorschlag für docs/ gemeldet werden soll.
---

# chronos-wiki

Regeln und Seitenformat stehen in `wiki/README.md`; **dort zuerst lesen**.

1. **Vor der Arbeit:** `wiki/index.md` lesen, passende Seiten laden. Hängt die Aufgabe von Code ab und ist `last-verified` alt, gegen den Code prüfen.
2. **Nach der Arbeit:** Gelerntes verdichten (Seite anlegen/ändern, `sources` und `last-verified` setzen), `description` im Frontmatter der Seite pflegen (der Index `wiki/index.md` wird erzeugt, nie von Hand ändern) und einen neuen Eintrag als eigene Datei in `wiki/log/` anlegen (Format: `wiki/log/README.md`; nie eine bestehende Logdatei ändern).
3. **`docs/` ist tabu.** Dort nie schreiben. Widerspruch oder neue verbindliche Erkenntnis: `wiki/proposals/_vorlage.md` kopieren und ausfüllen.
4. Keine Geheimnisse, Tokens, personenbezogenen Daten oder Rohverläufe von Sessions ins Wiki.

# Wiki-Log

Ein Eintrag = eine Datei. Das vermeidet Merge-Konflikte, weil parallele Branches nur neue Dateien anlegen und nie dieselbe Datei ändern.

- **Dateiname:** `YYYY-MM-DD-<kurzer-slug>.md`, Slug aus der Quelle (zum Beispiel `2026-12-04-47-mehrsprachigkeit-im-frontend.md`). Der Slug muss eindeutig sein, bei Kollision eine Ticketnummer oder Zahl anhängen.
- **Inhalt:** Überschrift `# [YYYY-MM-DD] <ingest|query|lint|promote> | <Quelle>`, darunter ein bis drei Zeilen.
- **Nur neue Dateien anlegen.** Bestehende Einträge nicht ändern (Korrekturen als neuer Eintrag).
- **Gesamtansicht:** `cat wiki/log/2*.md` (Dateinamen sortieren chronologisch nach Tag) oder `git log -- wiki/log`.
- Dieses README ist die einzige Datei ohne Datumspräfix.

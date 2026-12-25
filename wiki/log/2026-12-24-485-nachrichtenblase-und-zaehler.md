# [2026-12-24] ingest | #485 Frontend: Nachrichtenblase und Textbereich mit Zähler (S105)

`MessageBubble` und `CounterTextArea` (mit `aside`-Slot in `Field`) angelegt, Vorschau und E2E ergänzt; `wiki/code/frontend.md` um den Abschnitt zu #485 erweitert. Entscheidung: eigene Komponente statt `TextArea` zu erweitern, weil bestehende Aufrufer natives `maxlength` nutzen.

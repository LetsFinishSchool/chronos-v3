# [2026-12-22] ingest | #310 Frontend: Profilseite mit Anzeigename und Sprache, Name im Konto-Menü

`/profil`, Profilzustand, Sprache beim Start und Konto-Menü umgesetzt; Wireframe S30 geht dem Ticketwortlaut vor („Browsersprache“). Gefunden: Das erzeugte Schema von `person.update_profile` verliert die Null bei `language`. E2E bildet das Profil nach, weil der Test-Principal von allen Dateien geteilt wird. Details in `wiki/code/frontend.md`, Abschnitt „Profilseite und Sprache (#310)“.

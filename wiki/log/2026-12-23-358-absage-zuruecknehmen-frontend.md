# [2026-12-23] ingest | #358 Frontend: Absage zurücknehmen
Menü, `AppointmentReinstateDialog`, Texte de/en, E2E (Ablauf, Fehler, Nichtmitglied, psql, axe). Gelernt: Der Server meldet bei `appointment.reinstate` nicht, ob der Termin schon geplant war; der Dialog prüft vorab per `appointment.get`. Details in `wiki/code/frontend.md`.

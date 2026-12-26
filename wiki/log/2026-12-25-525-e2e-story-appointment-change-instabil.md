# [2026-12-25] ingest | #525 E2E-Test story-appointment-change (Tastatur) instabil

Ursache: zweiter `Enter` vor dem Fokus auf den ersten Menüeintrag (`tick()` in `AppointmentActions.toggle()`). Test wartet jetzt auf `toBeFocused()`. Seite `code/frontend.md` ergänzt.

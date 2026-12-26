# [2026-12-25] ingest | Issue #522

Operationen `guest.set_email|clear_email|push_subscription_add|remove` umgesetzt, Logik mit den Konto-Operationen geteilt. Gelernt: Gast-Prüfung in der Operation (Link, `guest`-Zeile), Tests mit Gästen aus dem `GuestStore`; offene Lücke: Gast kann `person.confirm_email` nicht aufrufen.

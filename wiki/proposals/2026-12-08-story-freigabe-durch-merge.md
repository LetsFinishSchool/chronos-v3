---
title: Story-Freigabe durch Merge des Wireframe-PRs
datum: 2026-12-08
betrifft: docs/req42/04-product-backlog/ticket-typen.md
art: änderung
status: angenommen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Die Story-DoR verlangt unter Punkt 8, dass der Product Owner die Story bestätigt (Kommentar oder Label `ready`). Bei Stories mit Oberfläche prüft und mergt der Product Owner zugleich den PR mit dem Wireframe (Punkt 4). Die Stories #9 und #29 trugen nach dem Merge der Wireframe-PRs (#149, #163) weder `ready` noch einen Kommentar. Der Product Owner hat am 2026-12-08 im Gespräch entschieden: Das Mergen der PRs zählt als seine Freigabe, eine weitere Freigabe ist nicht nötig.

## Vorschlag
Punkt 8 der Story-DoR ersetzen durch:

> 8. Der Product Owner sie bestätigt hat (Kommentar oder Label `ready`). Hat die Story sichtbare UI, gilt das Mergen des Wireframe-PRs (Punkt 4) durch den Product Owner als Bestätigung; eine zusätzliche Freigabe entfällt. Stories ohne UI behalten Kommentar oder Label.

Offen für den Product Owner: Soll das auch für Stories ohne UI gelten (dann würde der Merge des ersten Task-PRs zählen)? Der Vorschlag lässt es bewusst aus, weil dort kein PR die Story selbst prüft.

## Wirkung
Task-DoR Punkt 2 („Eltern-Story bereit“) gilt für UI-Stories, sobald der Wireframe-PR gemergt ist. Agenten dürfen dann Tasks starten, ohne auf ein Label zu warten. Keine Auswirkung auf Code oder Tests.

## Entscheidung (Mensch)
Angenommen vom Product Owner am 2026-12-08 und in `docs/req42/04-product-backlog/ticket-typen.md` (Story-DoR, Punkt 8) übernommen. Die offene Frage zu Stories ohne UI bleibt wie im Vorschlag: dort gilt weiter Kommentar oder Label.

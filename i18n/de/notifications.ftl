# Benachrichtigungstexte des Servers (de). Schlüssel: notification-<art>-title|body, die Art mit
# `-` statt `.` und `_`. Zeiten stehen in der Zone des Termins mit Zonenkürzel (siehe Renderer);
# `actor_known` ist `true`, wenn der Auslöser einen Anzeigenamen hat.

notification-appointment-created-title = Neuer Termin: { $title }
notification-appointment-created-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Jemand
    } hat im Team { $team } den Termin „{ $title }“ angelegt. Beginn: { $starts_at }.

notification-appointment-updated-title = Termin geändert: { $title }
notification-appointment-updated-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Jemand
    } hat den Termin „{ $title }“ im Team { $team } geändert.
    { $time_changed ->
        [true] Neuer Beginn: { $starts_at } (bisher { $previous_starts_at }).
       *[other] Beginn: { $starts_at }.
    }

notification-appointment-cancelled-title = Termin abgesagt: { $title }
notification-appointment-cancelled-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Jemand
    } hat den Termin „{ $title }“ im Team { $team } abgesagt. Er hätte am { $starts_at } stattgefunden.

notification-message-posted-title = Neue Nachricht zu „{ $title }“
notification-message-posted-body =
    { $author_known ->
        [true] { $author }
       *[other] Jemand
    } hat im Team { $team } zum Termin „{ $title }“ geschrieben.

notification-person-email-confirmation-requested-title = E-Mail-Adresse bestätigen
notification-person-email-confirmation-requested-body =
    Bitte bestätige deine E-Mail-Adresse für Chronos über diesen Link. Er ist 24 Stunden gültig:

    { $public_url }{ $url }

    Wenn du das nicht angefordert hast, kannst du diese Nachricht ignorieren.

notification-team-member-added-title = Du bist jetzt im Team { $team }
notification-team-member-added-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Jemand
    } hat dich zum Team { $team } hinzugefügt.

notification-team-member-removed-title = Mitglied aus dem Team { $team } entfernt
notification-team-member-removed-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Jemand
    } hat { $person_known ->
        [true] { $person }
       *[other] ein Mitglied
    } aus dem Team { $team } entfernt.

notification-team-member-left-title = Mitglied hat das Team { $team } verlassen
notification-team-member-left-body =
    { $person_known ->
        [true] { $person }
       *[other] Jemand
    } hat das Team { $team } verlassen.

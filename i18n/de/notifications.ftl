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

# Erinnerung an offene Rückmeldungen. Fluent kennt keine Listen: `count` Termine, die ersten drei
# als `title_1` bis `title_3` und `starts_at_1` bis `starts_at_3`, weitere nur als Anzahl `more`.
# `stage` ist `days3` (Beginn in höchstens drei Tagen) oder `week` (höchstens sieben Tage).
notification-response-reminder-title =
    { $count ->
        [1] Bitte antworten: { $title_1 }
       *[other] { $count } Termine warten auf deine Antwort
    }
notification-response-reminder-body =
    { $count ->
        [1] Bitte gib Bescheid, ob du bei „{ $title_1 }“ dabei bist. Der Termin beginnt am { $starts_at_1 }.
        [2] Bitte gib Bescheid, ob du dabei bist: „{ $title_1 }“ ({ $starts_at_1 }) und „{ $title_2 }“ ({ $starts_at_2 }).
        [3] Bitte gib Bescheid, ob du dabei bist: „{ $title_1 }“ ({ $starts_at_1 }), „{ $title_2 }“ ({ $starts_at_2 }) und „{ $title_3 }“ ({ $starts_at_3 }).
       *[other] Bitte gib Bescheid, ob du dabei bist: „{ $title_1 }“ ({ $starts_at_1 }), „{ $title_2 }“ ({ $starts_at_2 }), „{ $title_3 }“ ({ $starts_at_3 }) und { $more ->
            [1] ein weiterer Termin
           *[other] { $more } weitere Termine
        }.
    }
    { $stage ->
        [days3] Die Termine beginnen in den nächsten drei Tagen. Antworten ist bis zum Beginn möglich.
       *[other] Die Termine beginnen innerhalb der nächsten Woche. Antworten ist bis zum Beginn möglich.
    }

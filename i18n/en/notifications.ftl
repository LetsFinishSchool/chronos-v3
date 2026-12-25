# Server notification texts (en). Keys: notification-<kind>-title|body, the kind with `-` instead
# of `.` and `_`. Times are in the time zone of the appointment with its abbreviation (see the
# renderer); `actor_known` is `true` when the trigger has a display name.

notification-appointment-created-title = New appointment: { $title }
notification-appointment-created-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Someone
    } created the appointment "{ $title }" in team { $team }. Starts: { $starts_at }.

notification-appointment-updated-title = Appointment changed: { $title }
notification-appointment-updated-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Someone
    } changed the appointment "{ $title }" in team { $team }.
    { $time_changed ->
        [true] New start: { $starts_at } (was { $previous_starts_at }).
       *[other] Starts: { $starts_at }.
    }

notification-appointment-cancelled-title = Appointment cancelled: { $title }
notification-appointment-cancelled-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Someone
    } cancelled the appointment "{ $title }" in team { $team }. It would have taken place on { $starts_at }.

notification-message-posted-title = New message on "{ $title }"
notification-message-posted-body =
    { $author_known ->
        [true] { $author }
       *[other] Someone
    } wrote on the appointment "{ $title }" in team { $team }.

notification-person-email-confirmation-requested-title = Confirm your email address
notification-person-email-confirmation-requested-body =
    Please confirm your email address for Chronos using this link. It is valid for 24 hours:

    { $public_url }{ $url }

    If you did not request this, you can ignore this message.

# Reminder for open responses. Fluent has no lists: `count` appointments, the first three as
# `title_1` to `title_3` and `starts_at_1` to `starts_at_3`, further ones only as the number `more`.
# `stage` is `days3` (starts within three days) or `week` (within seven days).
notification-response-reminder-title =
    { $count ->
        [1] Please reply: { $title_1 }
       *[other] { $count } appointments are waiting for your reply
    }
notification-response-reminder-body =
    { $count ->
        [1] Please let us know whether you will be at "{ $title_1 }". It starts on { $starts_at_1 }.
        [2] Please let us know whether you will be there: "{ $title_1 }" ({ $starts_at_1 }) and "{ $title_2 }" ({ $starts_at_2 }).
        [3] Please let us know whether you will be there: "{ $title_1 }" ({ $starts_at_1 }), "{ $title_2 }" ({ $starts_at_2 }) and "{ $title_3 }" ({ $starts_at_3 }).
       *[other] Please let us know whether you will be there: "{ $title_1 }" ({ $starts_at_1 }), "{ $title_2 }" ({ $starts_at_2 }), "{ $title_3 }" ({ $starts_at_3 }) and { $more ->
            [1] one more appointment
           *[other] { $more } more appointments
        }.
    }
    { $stage ->
        [days3] They start within the next three days. You can reply until the start.
       *[other] They start within the next week. You can reply until the start.
    }

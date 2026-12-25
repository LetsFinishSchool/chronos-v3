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

notification-team-member-added-title = You are now in team { $team }
notification-team-member-added-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Someone
    } added you to team { $team }.

notification-team-member-removed-title = Member removed from team { $team }
notification-team-member-removed-body =
    { $actor_known ->
        [true] { $actor }
       *[other] Someone
    } removed { $person_known ->
        [true] { $person }
       *[other] a member
    } from team { $team }.

notification-team-member-left-title = A member left team { $team }
notification-team-member-left-body =
    { $person_known ->
        [true] { $person }
       *[other] Someone
    } left team { $team }.

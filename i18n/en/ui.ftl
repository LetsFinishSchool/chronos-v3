app-name = Chronos
env-staging = Staging
app-loading = Loading …
start-title = Chronos
start-intro = Plan appointments with your leadership team and collect responses.
home-title = Home
home-document-title = Home – { app-name }
home-appointments-all = All appointments
home-next-error = The next appointment could not be loaded.
home-next = Up next
home-next-empty-title = No appointments yet
home-next-empty-text = As soon as your team plans appointments, you will see here what is coming up next.
home-teams-all = All teams
error-not-found-title = Page not found
error-not-found-text = This address does not exist in Chronos.
error-not-found-home = Back to the start page
error-generic-title = Something went wrong
error-generic-text = The page could not be displayed. Please try again.
alert-close = Close
list-loading = Loading …
dialog-close = Close

button-cancel = Cancel
button-loading = Loading …
teams-title = My teams
teams-create = Create team
teams-empty-text = You are not in any team yet.
teams-empty-create = Create your first team
teams-error = The teams could not be loaded.
teams-retry = Try again
team-create-title = Create team
team-create-submit = Create
team-create-error = The team could not be created. Please try again.
team-name-label = Name
team-name-hint = At most { $max } characters.
team-name-error-required = Please enter a name.
team-name-error-too-long = The name must be at most { $max } characters long.
team-rename-action = Rename team { $name }
team-rename-title = Rename team
team-rename-submit = Save
team-rename-error = The team could not be saved. Please try again.
team-rename-not-permitted = You are not a member of this team or it no longer exists. You cannot rename it.
team-renamed = Team renamed
team-delete-action = Delete team “{ $name }”
team-delete-title = Delete team “{ $name }”?
team-delete-text =
    { $appointments ->
        [0] { $children ->
            [0] The team “{ $name }” has no sub-teams and will be deleted.
            [one] The team “{ $name }” and its sub-team will be deleted. This also applies to sub-teams you are not a member of.
           *[other] The team “{ $name }” and its { $children } sub-teams will be deleted. This also applies to sub-teams you are not a member of.
        }
        [one] { $children ->
            [0] The team “{ $name }” has no sub-teams and will be deleted with its appointment.
            [one] The team “{ $name }”, its sub-team and 1 appointment will be deleted. This also applies to sub-teams you are not a member of.
           *[other] The team “{ $name }”, its { $children } sub-teams and 1 appointment will be deleted. This also applies to sub-teams you are not a member of.
        }
       *[other] { $children ->
            [0] The team “{ $name }” has no sub-teams and will be deleted with its { $appointments } appointments.
            [one] The team “{ $name }”, its sub-team and { $appointments } appointments will be deleted. This also applies to sub-teams you are not a member of.
           *[other] The team “{ $name }”, its { $children } sub-teams and { $appointments } appointments will be deleted. This also applies to sub-teams you are not a member of.
        }
    }
team-delete-children = Sub-teams
team-delete-appointments = Appointments
team-delete-submit =
    { $appointments ->
        [0] { $children ->
            [0] Delete team
            [one] Delete team and 1 sub-team
           *[other] Delete team and { $children } sub-teams
        }
        [one] { $children ->
            [0] Delete team and 1 appointment
            [one] Delete team, 1 sub-team and 1 appointment
           *[other] Delete team, { $children } sub-teams and 1 appointment
        }
       *[other] { $children ->
            [0] Delete team and { $appointments } appointments
            [one] Delete team, 1 sub-team and { $appointments } appointments
           *[other] Delete team, { $children } sub-teams and { $appointments } appointments
        }
    }
team-delete-counting = Counting the affected teams and appointments …
team-delete-count-error = The affected teams and appointments could not be counted.
team-delete-count-retry = Try again
team-delete-error = The team could not be deleted. Please try again.
team-delete-denied = The team no longer exists, or you are no longer a member. The teams are being reloaded.
team-deleted = Team deleted
team-tree-not-member = Not a member
team-tree-collapse = Collapse { $name }
team-tree-expand = Expand { $name }
team-tree-descendants =
    { $count ->
        [one] { $count } sub-team
       *[other] { $count } sub-teams
    }
auth-login = Sign in
auth-relogin = Sign in again
auth-logout = Sign out
auth-menu = Account
auth-redirecting = Redirecting to sign-in …
auth-failed = Signing in failed. Please try again.
auth-denied = Sign-in was refused. You do not have access to Chronos.
auth-signed-out = You have been signed out.
team-child-create-action = Create sub-team of { $name }
team-child-create-title = Create sub-team of “{ $parent }”
team-child-create-error = The sub-team could not be created. Please try again.
team-child-create-not-permitted = The team “{ $parent }” is no longer available or you are no longer a member. You cannot create a sub-team in it.
team-child-created = Sub-team “{ $name }” of “{ $parent }” created.
team-page-back = My teams
team-page-title = Team
team-page-parent = Sub-team of { $parent }
team-page-error = The members could not be loaded.
team-page-retry = Try again
team-page-not-found-title = Team not found
team-page-not-found-text = Check the link or pick a team from the list.
team-members-title = Members
team-members-count = ({ $count })
team-members-count-more = ({ $count }+)
team-members-hint = New members join through an invite link.
team-members-truncated = Showing the first { $count } members.
team-members-self = You
team-members-guest = Guest
team-members-unnamed = No name
team-members-remove = Remove
team-members-remove-aria = Remove { $name } from the team
team-members-leave = Leave team
team-members-last = You are the last member and cannot leave the team. If you no longer need it, delete the team in the team list.
team-member-remove-title = Remove “{ $name }”?
team-member-remove-text = “{ $name }” will no longer see the team and will be notified. The other members will be notified as well.
team-member-remove-text-guest = The guest loses access to the team. The members of the team will be notified.
team-member-remove-error = “{ $name }” could not be removed. Please try again.
team-member-remove-last = The last member cannot be removed.
team-member-remove-gone = “{ $name }” is no longer in the team. The list is being reloaded.
team-member-removed = “{ $name }” was removed from the team.
team-member-add-action = Add member
team-member-add-title = Add member to “{ $team }”
team-member-add-text = Choose a person from “{ $parent }”. They will be notified.
team-member-add-text-unnamed-parent = Choose a person from the parent team. They will be notified.
team-member-add-search = Search for a person
team-member-add-placeholder = Enter a name
team-member-add-choice = Choose a person
team-member-add-none = No person found.
team-member-add-empty = All members of the parent team are already in this team.
team-member-add-truncated = Showing the first { $count } people. Narrow your search.
team-member-add-load-error = The members of the parent team could not be loaded.
team-member-add-load-error-named = The members of “{ $parent }” could not be loaded.
team-member-add-submit = Add
team-member-add-error = The person could not be added. Please try again.
team-member-add-already = “{ $name }” is already in the team. The list was reloaded.
team-member-add-gone = The team no longer exists, or you are no longer a member. The page will reload.
team-member-added = “{ $name }” was added to the team.
team-leave-title = Leave team “{ $name }”?
team-leave-text = You will no longer see the team afterwards, nor its appointments. The other members will be notified.
team-leave-submit = Leave team
team-leave-error = You could not leave the team. Please try again.
team-leave-last = You are now the last member and cannot leave the team.
team-leave-gone = The team no longer exists, or you are no longer a member. The page is being reloaded.
team-left = You left the team “{ $name }”.
nav-main = Main navigation
nav-appointments = Appointments
nav-teams = Teams
nav-group-plan = Plan
nav-group-together = Together
skip-to-content = Skip to content
appointments-title = Appointments
appointments-upcoming = Coming up
appointments-upcoming-none = Nothing else is planned.
appointments-past-link = Past
appointments-past-link-long = Past appointments
appointments-past-title = Past appointments
appointments-past-empty = There are no past appointments.
appointments-back = Appointments
appointments-group-this-week = This week
appointments-group-next-week = Next week
appointments-group-last-week = Last week
appointments-group-week-before = The week before
appointments-empty-no-team = Appointments belong to teams. You are not in any team yet.
appointments-empty-teams = Go to teams
appointments-error = The appointments could not be loaded.
appointments-retry = Try again
appointments-truncated-upcoming = Only the next 200 appointments are shown.
appointments-truncated-past = Only the 200 most recent past appointments are shown.
appointment-cancelled = Appointment cancelled
appointment-cancelled-notice = This appointment has been cancelled. You can take back the cancellation.
appointment-time-point = { $time }
appointment-time-span = { $start } – { $end }
appointment-time-span-days = { $start } – { $endDate }, { $end }
appointment-time-span-weekdays = { $startDay } { $start } – { $endDay } { $end }
appointment-time-in-zone = { $time } ({ $zone })
appointment-time-dated = { $date }, { $time }
appointment-zone-preview = For you: { $time } ({ $zone })
appointments-zone-unknown = The time zone of your device is not known. All times are shown in the time zone of the appointments.
appointment-date = Date
appointment-time = Time
appointment-place = Place
appointment-error = The appointment could not be loaded.
appointment-not-found-title = Appointment not found
appointment-not-found-text = Check the link or choose an appointment from the list.
appointments-create = Create appointment
appointments-created = Appointment “{ $title }” created.
appointment-create-title = Create appointment
appointment-create-submit = Create
appointment-create-error = The appointment could not be created. Please try again.
appointment-create-denied = You can no longer create appointments in this team. Choose another team.
appointment-kind-label = Type
appointment-kind-ranged = With end
appointment-kind-ranged-hint = Start and end, members accept or decline.
appointment-kind-point = Point in time only
appointment-kind-point-hint = A single point in time, without an end and without responses, for example a registration deadline.
appointment-kind-announce-ranged = With end: start and end
appointment-kind-announce-point = Point in time only: one point in time
appointment-title-label = Title
appointment-title-hint = At most { $max } characters.
appointment-title-error-required = Please enter a title.
appointment-title-error-too-long = The title must be at most { $max } characters long.
appointment-team-label = Team
appointment-team-placeholder = Please choose
appointment-team-loading = Loading …
appointment-team-error-required = Please choose a team.
appointment-team-error-load = The teams could not be loaded.
appointment-teams-retry = Try again
appointment-teams-empty = You are not in a team yet. Appointments always belong to a team. Create a team first.
appointment-teams-go = Go to teams
appointment-start-label = Start
appointment-end-label = End
appointment-point-label = Point in time
appointment-date-label = Date
appointment-time-label = Time
appointment-start-error-required = Please enter a date and a time.
appointment-point-error-required = Please enter a date and a time.
appointment-end-error-required = Please enter a date and a time.
appointment-end-error-before-start = The end must be after the start.
appointment-timezone-hint = All times are in Europe/Berlin.
appointment-location-label = Place (optional)
appointment-location-hint = At most { $max } characters.
appointment-location-error-too-long = The place must be at most { $max } characters long.
appointment-description-label = Description (optional)
appointment-description-hint = At most { $max } characters.
appointment-description-error-too-long = The description must be at most { $max } characters long.
appointment-edit = Edit
appointment-edit-named = Edit appointment “{ $title }”
appointment-more = More actions
appointment-more-named = More actions for appointment “{ $title }”
appointment-edit-title = Edit appointment
appointment-edit-submit = Save
appointment-edit-readonly = This cannot be changed.
appointment-edit-loading = Loading the appointment …
appointment-edit-load-error = The appointment could not be loaded.
appointment-edit-error = The appointment could not be saved. Please try again.
appointment-edit-cancelled = This appointment has been cancelled in the meantime and can no longer be changed.
appointment-gone = This appointment is no longer available.
appointment-updated = Appointment “{ $title }” saved.
appointment-menu-cancel = Cancel
appointment-menu-cancel-hint = Stays visible, invitees are notified.
appointment-cancel-title = Cancel appointment “{ $title }”?
appointment-cancel-text = The appointment stays visible in the list and is marked as cancelled. All invitees are notified.
appointment-cancel-note = You can take back the cancellation later. This is different from deleting: deleted appointments disappear from all lists.
appointment-cancel-keep = Keep appointment
appointment-cancel-submit = Cancel appointment
appointment-cancel-error = The appointment could not be cancelled. Please try again.
appointment-cancel-done = Appointment “{ $title }” cancelled.
appointment-menu-reinstate = Take back cancellation
appointment-menu-reinstate-hint = The appointment is planned again, those informed will be told.
appointment-reinstate-title = Take back the cancellation of “{ $title }”?
appointment-reinstate-text = The appointment “{ $title }” will then be planned again and can be edited, moved, cancelled and deleted again. Everyone who was told about the cancellation will be notified.
appointment-reinstate-note = This is different from cancelling and deleting: cancelling leaves the appointment in the list as cancelled, deleting removes it from all lists. Taking back only undoes the cancellation.
appointment-reinstate-submit = Take back cancellation
appointment-reinstate-error = The cancellation could not be taken back. Please try again.
appointment-reinstate-already = This appointment is already planned again. The page has been reloaded.
appointment-reinstated = Cancellation of “{ $title }” taken back. The appointment is planned again.
appointment-menu-delete = Delete
appointment-menu-delete-hint = Removes the appointment from all lists.
appointment-delete-title = Delete appointment “{ $title }”?
appointment-delete-when = { $date } · { $time }
appointment-delete-text = The appointment is removed from all lists and nobody can see it any more.
appointment-delete-text-cancelled = This appointment is already cancelled. Deleting also removes it from the list: afterwards it is not visible anywhere.
appointment-delete-instead = If the appointment should stay visible, cancel it instead: it then appears as cancelled in the list.
appointment-delete-cancel = Cancel instead
appointment-delete-submit = Delete appointment
appointment-delete-error = The appointment could not be deleted. Please try again.
appointment-deleted = Appointment deleted
appointment-edit-timezone = All times are in { $zone }.
nav-profile = Profile
profile-title = Profile
profile-saved = Profile saved
profile-name-label = Display name
profile-name-placeholder = Your display name
profile-name-hint = At most { $max } characters.
profile-name-error-required = Enter a display name.
profile-name-error-too-long = The name must be at most { $max } characters long.
profile-language-label = Language
profile-language-hint = Applies after saving on every device you sign in on.
profile-language-browser = Browser language
profile-save = Save
profile-privacy = Chronos only stores your display name and your language here. It does not take over other data from the sign-in, such as your email address.
profile-save-error = The profile could not be saved. Please try again.
profile-load-error = The profile could not be loaded.
profile-retry = Try again
response-title = Your response
response-yes = Accept
response-no = Decline
response-status-open = Not responded yet
response-status-yes = Accepted
response-status-no = Declined
response-status-none = No response
response-saving = Saving your response …
response-error = Your response could not be saved. Please try again.
response-gone = This appointment is no longer available.
response-closed-started = The appointment has started.
response-closed-cancelled = The appointment is cancelled.
answers-title = Responses
answers-group-yes = Accepted
answers-group-no = Declined
answers-group-open = Open
answers-nobody = Nobody
answers-more = and { $count } more
answers-unnamed = Unnamed
answers-error = The responses could not be loaded.
email-confirm-title = Confirm email address
email-confirm-loading = Confirming your address …
email-confirm-done = Your email address is confirmed. Notifications now go there as well.
email-confirm-invalid = The link has expired or is invalid.
email-confirm-invalid-hint = Request a new email in your profile with “Send again”.
email-confirm-error = The address could not be confirmed. Please try again.
email-confirm-to-profile = Go to profile
email-confirm-retry = Try again
notify-title = Notifications
notify-intro = Set up how Chronos can reach you.
notify-loading = Loading notifications.
notify-load-error = The notifications could not be loaded.
notify-load-retry = Try again
notify-email-title = Email address
notify-email-label = Email address
notify-email-placeholder = name@example.org
notify-email-hint = We will send you an email with a confirmation link.
notify-email-badge-none = No address
notify-email-badge-pending = Confirmation pending
notify-email-badge-confirmed = Confirmed
notify-email-none = You will not get notifications by email until an address is confirmed.
notify-email-pending-text = We sent an email to { $email }. Click the link in it. Until then you will not get notifications by email.
notify-email-confirmed-text = Notifications by email go to this address.
notify-email-change-hint = The new address only applies once you have confirmed it. After saving, you will not get notifications by email until then.
notify-email-save = Save address
notify-email-resend = Send again
notify-email-remove = Remove address
notify-email-resent = We sent the email again.
notify-email-error-empty = Enter an email address.
notify-email-error-invalid = Enter a valid email address.
notify-email-error-too-long = The address can be at most { $max } characters long.
notify-email-error-resend = The email could not be sent. Please try again.
notify-email-error-rate = You requested too many emails. Try again in an hour.
notify-email-error-save = The address could not be saved. Please try again.
notify-email-remove-title = Remove address?
notify-email-remove-text = Chronos will no longer send you notifications by email. You can add and confirm a new address at any time.
notify-email-remove-pending = The link in the confirmation email will become invalid.
notify-email-remove-confirm = Remove address
notify-email-remove-error = The address could not be removed. Please try again.
notify-email-removed = The address was removed.
notify-push-title = Push on this device
notify-push-intro = Chronos sends notifications straight to this device, even when Chronos is not open.
notify-push-badge-off = Not active
notify-push-badge-on = Active on this device
notify-push-off = Notifications are off on this device.
notify-push-on = Notifications arrive on this device. You set up other devices on those devices.
notify-push-enable = Turn on for this device
notify-push-remove = Remove device
notify-push-reload = Reload page
notify-push-unsupported = This browser cannot receive push notifications.
notify-push-ios-install = On iPhone and iPad, push only works in the installed app. Tap “Share” and “Add to Home Screen”, open Chronos from there, and turn on push here.
notify-push-denied = Notifications are blocked for Chronos. Allow them in your browser settings and reload this page.
notify-push-error = Push could not be turned on. Please try again.
notify-push-error-limit = You already set up 10 devices. Remove push on another device to add this one.
notify-push-error-detect = Whether push is active on this device could not be checked.
notify-push-retry = Check again
notify-push-removed = The device was removed.
notify-push-remove-title = Remove device?
notify-push-remove-text = This device will no longer receive push notifications. You can turn push back on here at any time.
notify-push-remove-confirm = Remove device
notify-push-remove-error = The device could not be removed. Please try again.
notify-pref-title = Notifications per event
notify-pref-intro = Choose how you get each event. A change applies immediately, including to notifications that are already planned but not yet sent.
notify-pref-loading = The settings are loading.
notify-pref-load-error = The settings could not be loaded.
notify-pref-empty = There are no events to set up yet.
notify-pref-retry = Try again
notify-pref-push = Web push
notify-pref-email = Email
notify-pref-checkbox = { $channel }: { $kind }
notify-pref-saving = Saving …
notify-pref-saved = Saved
notify-pref-error = The setting could not be saved. It is back to the old value.
notify-pref-none = You will not get any notification for this event.
notify-pref-push-missing = Web push is not set up on any of your devices yet. Your choice applies as soon as you set up push.
notify-pref-email-missing = An email address needs to be confirmed. Your choice applies as soon as you have confirmed an address.
notify-pref-both-missing = Neither web push nor email is set up. Your choice applies as soon as you have set up a way to be reached.
notify-pref-setup = Set up ways above
notification-kind-appointment-created = Invitation to an appointment
notification-kind-appointment-created-hint = An appointment is created and you are invited.
notification-kind-appointment-updated = Appointment changed or moved
notification-kind-appointment-updated-hint = The time, place or title of an appointment changes.
notification-kind-appointment-cancelled = Appointment cancelled
notification-kind-appointment-cancelled-hint = An appointment you are invited to is cancelled.

counter-over-limit = At most { $max } characters allowed.
counter-remaining = { $remaining ->
    [one] 1 character left
   *[other] { $remaining } characters left
}
counter-excess = { $excess ->
    [one] 1 character too many
   *[other] { $excess } characters too many
}
message-own = You
message-unknown = Unknown
message-deleted = Message deleted
message-reported = Reported by you

messages-title = Messages
messages-empty = No messages yet
messages-empty-hint = Write the first message to your team.
messages-older = Load older
messages-error = The messages could not be loaded.
messages-retry = Try again
messages-older-error = Older messages could not be loaded.
messages-locked = Nothing more can be written for this appointment
messages-system-moved = Appointment moved: { $before } → { $after } ({ $zone })
messages-system-place = Location changed: { $before } → { $after }
messages-system-place-new = Location changed: { $after }
messages-system-place-removed = Location removed (was: { $before })
messages-system-cancelled = Appointment cancelled
messages-system-reinstated = Appointment is back on
message-input-label = Message
message-input-placeholder = Write a message …
message-send = Send
message-input-error-empty = Please enter a message.
message-input-error-too-long = The message must be at most { $max } characters long.
message-send-error = The message could not be sent. Your text has been kept.
message-sent-status = Message sent

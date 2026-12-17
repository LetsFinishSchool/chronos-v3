app-name = Chronos
env-staging = Staging
app-loading = Loading …
start-title = Chronos
start-intro = Plan appointments with your leadership team and collect responses.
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
team-delete-text = The team “{ $name }” has no sub-teams and will be deleted.
team-delete-text-children =
    The team “{ $name }” and { $count ->
        [one] its sub-team
       *[other] its { $count } sub-teams
    } will be deleted. This also applies to sub-teams you are not a member of.
team-delete-children = Sub-teams
team-delete-submit = Delete team
team-delete-submit-children =
    Delete team and { $count } { $count ->
        [one] sub-team
       *[other] sub-teams
    }
team-delete-counting = Counting the affected teams …
team-delete-count-error = The affected teams could not be counted.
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
appointment-cancelled-notice = This appointment has been cancelled.
appointment-time-point = { $time }
appointment-time-span = { $start } – { $end }
appointment-time-span-days = { $start } – { $endDate }, { $end }
appointment-time-span-weekdays = { $startDay } { $start } – { $endDay } { $end }
appointment-date = Date
appointment-time = Time
appointment-place = Place
appointment-error = The appointment could not be loaded.
appointment-not-found-title = Appointment not found
appointment-not-found-text = Check the link or choose an appointment from the list.

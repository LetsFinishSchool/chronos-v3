app-name = Chronos
env-staging = Staging
app-loading = Wird geladen …
start-title = Chronos
start-intro = Termine im Leitungsteam planen und Rückmeldungen einholen.
home-title = Startseite
home-document-title = Startseite – { app-name }
home-appointments-all = Alle Termine
home-next-error = Der nächste Termin konnte nicht geladen werden.
home-next = Als Nächstes
home-next-empty-title = Noch keine Termine
home-next-empty-text = Sobald dein Team Termine plant, siehst du hier, was als Nächstes ansteht.
home-teams-all = Alle Teams
error-not-found-title = Seite nicht gefunden
error-not-found-text = Diese Adresse gibt es in Chronos nicht.
error-not-found-home = Zur Startseite
error-generic-title = Etwas ist schiefgegangen
error-generic-text = Die Seite konnte nicht angezeigt werden. Bitte versuche es erneut.
alert-close = Schließen
list-loading = Lädt …
dialog-close = Schließen

button-cancel = Abbrechen
button-loading = Lädt …
teams-title = Meine Teams
teams-create = Team anlegen
teams-empty-text = Du bist noch in keinem Team.
teams-empty-create = Erstes Team anlegen
teams-error = Die Teams konnten nicht geladen werden.
teams-retry = Erneut versuchen
team-create-title = Team anlegen
team-create-submit = Anlegen
team-create-error = Das Team konnte nicht angelegt werden. Bitte versuche es erneut.
team-name-label = Name
team-name-hint = Höchstens { $max } Zeichen.
team-name-error-required = Bitte einen Namen eingeben.
team-name-error-too-long = Der Name darf höchstens { $max } Zeichen lang sein.
team-rename-action = Team { $name } umbenennen
team-rename-title = Team umbenennen
team-rename-submit = Speichern
team-rename-error = Das Team konnte nicht gespeichert werden. Bitte versuche es erneut.
team-rename-not-permitted = Du bist nicht Mitglied dieses Teams oder das Team gibt es nicht mehr. Du kannst es nicht umbenennen.
team-renamed = Team umbenannt
team-delete-action = Team „{ $name }“ löschen
team-delete-title = Team „{ $name }“ löschen?
team-delete-text =
    { $appointments ->
        [0] { $children ->
            [0] Das Team „{ $name }“ hat keine Unter-Teams und wird gelöscht.
            [one] Das Team „{ $name }“ und sein Unter-Team werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
           *[other] Das Team „{ $name }“ und seine { $children } Unter-Teams werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
        }
        [one] { $children ->
            [0] Das Team „{ $name }“ hat keine Unter-Teams und wird mit seinem Termin gelöscht.
            [one] Das Team „{ $name }“, sein Unter-Team und 1 Termin werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
           *[other] Das Team „{ $name }“, seine { $children } Unter-Teams und 1 Termin werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
        }
       *[other] { $children ->
            [0] Das Team „{ $name }“ hat keine Unter-Teams und wird mit seinen { $appointments } Terminen gelöscht.
            [one] Das Team „{ $name }“, sein Unter-Team und { $appointments } Termine werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
           *[other] Das Team „{ $name }“, seine { $children } Unter-Teams und { $appointments } Termine werden gelöscht. Das gilt auch für Unter-Teams, in denen du nicht Mitglied bist.
        }
    }
team-delete-children = Unter-Teams
team-delete-appointments = Termine
team-delete-submit =
    { $appointments ->
        [0] { $children ->
            [0] Team löschen
            [one] Team und 1 Unter-Team löschen
           *[other] Team und { $children } Unter-Teams löschen
        }
        [one] { $children ->
            [0] Team und 1 Termin löschen
            [one] Team, 1 Unter-Team und 1 Termin löschen
           *[other] Team, { $children } Unter-Teams und 1 Termin löschen
        }
       *[other] { $children ->
            [0] Team und { $appointments } Termine löschen
            [one] Team, 1 Unter-Team und { $appointments } Termine löschen
           *[other] Team, { $children } Unter-Teams und { $appointments } Termine löschen
        }
    }
team-delete-counting = Betroffene Teams und Termine werden gezählt …
team-delete-count-error = Die betroffenen Teams und Termine konnten nicht gezählt werden.
team-delete-count-retry = Erneut versuchen
team-delete-error = Das Team konnte nicht gelöscht werden. Bitte erneut versuchen.
team-delete-denied = Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Teams werden neu geladen.
team-deleted = Team gelöscht
team-tree-not-member = Nicht Mitglied
team-tree-collapse = { $name } einklappen
team-tree-expand = { $name } ausklappen
team-tree-descendants =
    { $count ->
        [one] { $count } Unter-Team
       *[other] { $count } Unter-Teams
    }
auth-login = Anmelden
auth-relogin = Erneut anmelden
auth-logout = Abmelden
auth-menu = Konto
auth-redirecting = Weiterleitung zur Anmeldung …
auth-failed = Die Anmeldung ist fehlgeschlagen. Bitte versuche es erneut.
auth-denied = Die Anmeldung wurde abgelehnt. Du hast keinen Zugang zu Chronos.
auth-signed-out = Du wurdest abgemeldet.
team-child-create-action = Unter-Team von { $name } anlegen
team-child-create-title = Unter-Team von „{ $parent }“ anlegen
team-child-create-error = Das Unter-Team konnte nicht angelegt werden. Bitte versuche es erneut.
team-child-create-not-permitted = Das Team „{ $parent }“ ist nicht mehr verfügbar oder du bist nicht mehr Mitglied. Du kannst darin kein Unter-Team anlegen.
team-child-created = Unter-Team „{ $name }“ von „{ $parent }“ angelegt.
team-page-back = Meine Teams
team-page-title = Team
team-page-parent = Unter-Team von { $parent }
team-page-error = Die Mitglieder konnten nicht geladen werden.
team-page-retry = Erneut versuchen
team-page-not-found-title = Team nicht gefunden
team-page-not-found-text = Prüfe den Link oder wähle ein Team aus der Liste.
team-members-title = Mitglieder
team-members-count = ({ $count })
team-members-count-more = ({ $count }+)
team-members-hint = Neue Mitglieder kommen über einen Einladungslink dazu.
team-members-truncated = Angezeigt werden die ersten { $count } Mitglieder.
team-members-self = Du
team-members-guest = Gast
team-members-unnamed = Ohne Namen
team-members-remove = Entfernen
team-members-remove-aria = { $name } aus dem Team entfernen
team-members-leave = Team verlassen
team-members-last = Du bist das letzte Mitglied und kannst das Team nicht verlassen. Wenn du es nicht mehr brauchst, lösche das Team in der Teamliste.
team-member-remove-title = „{ $name }“ entfernen?
team-member-remove-text = „{ $name }“ sieht das Team danach nicht mehr und wird benachrichtigt. Die übrigen Mitglieder werden ebenfalls benachrichtigt.
team-member-remove-text-guest = Der Gast verliert den Zugang zum Team. Die Mitglieder des Teams werden benachrichtigt.
team-member-remove-error = „{ $name }“ konnte nicht entfernt werden. Bitte erneut versuchen.
team-member-remove-last = Das letzte Mitglied kann nicht entfernt werden.
team-member-remove-gone = „{ $name }“ ist nicht mehr im Team. Die Liste wird neu geladen.
team-member-removed = „{ $name }“ wurde aus dem Team entfernt.
team-member-add-action = Mitglied hinzufügen
team-member-add-title = Mitglied zu „{ $team }“ hinzufügen
team-member-add-text = Wähle eine Person aus „{ $parent }“. Sie wird benachrichtigt.
team-member-add-text-unnamed-parent = Wähle eine Person aus dem Oberteam. Sie wird benachrichtigt.
team-member-add-search = Person suchen
team-member-add-placeholder = Name eingeben
team-member-add-choice = Person auswählen
team-member-add-none = Keine Person gefunden.
team-member-add-empty = Alle Mitglieder des Oberteams sind schon dabei.
team-member-add-truncated = Angezeigt werden die ersten { $count } Personen. Grenze die Suche ein.
team-member-add-load-error = Die Mitglieder des Oberteams konnten nicht geladen werden.
team-member-add-load-error-named = Die Mitglieder von „{ $parent }“ konnten nicht geladen werden.
team-member-add-submit = Hinzufügen
team-member-add-error = Die Person konnte nicht hinzugefügt werden. Bitte erneut versuchen.
team-member-add-already = „{ $name }“ ist inzwischen schon im Team. Die Auswahl wurde neu geladen.
team-member-add-gone = Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Seite wird neu geladen.
team-member-added = „{ $name }“ wurde zum Team hinzugefügt.
team-leave-title = Team „{ $name }“ verlassen?
team-leave-text = Du siehst das Team danach nicht mehr, auch nicht seine Termine. Die übrigen Mitglieder werden benachrichtigt.
team-leave-submit = Team verlassen
team-leave-error = Du konntest das Team nicht verlassen. Bitte erneut versuchen.
team-leave-last = Du bist inzwischen das letzte Mitglied und kannst das Team nicht verlassen.
team-leave-gone = Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied. Die Seite wird neu geladen.
team-left = Du hast das Team „{ $name }“ verlassen.
nav-main = Hauptnavigation
nav-appointments = Termine
nav-teams = Teams
nav-group-plan = Planen
nav-group-together = Gemeinsam
skip-to-content = Zum Inhalt
appointments-title = Termine
appointments-upcoming = Demnächst
appointments-upcoming-none = Danach steht nichts an.
appointments-past-link = Vergangene
appointments-past-link-long = Vergangene Termine
appointments-past-title = Vergangene Termine
appointments-past-empty = Es gibt keine vergangenen Termine.
appointments-back = Termine
appointments-group-this-week = Diese Woche
appointments-group-next-week = Nächste Woche
appointments-group-last-week = Letzte Woche
appointments-group-week-before = Vorletzte Woche
appointments-empty-no-team = Termine gehören zu Teams. Du bist noch in keinem Team.
appointments-empty-teams = Zu den Teams
appointments-error = Die Termine konnten nicht geladen werden.
appointments-retry = Erneut versuchen
appointments-truncated-upcoming = Es werden nur die 200 nächsten Termine angezeigt.
appointments-truncated-past = Es werden nur die 200 jüngsten vergangenen Termine angezeigt.
appointment-cancelled = Entfällt
appointment-cancelled-notice = Dieser Termin entfällt. Du kannst ihn wieder stattfinden lassen.
appointment-time-point = { $time } Uhr
appointment-time-span = { $start } – { $end } Uhr
appointment-time-span-days = { $start } Uhr – { $endDate }, { $end } Uhr
appointment-time-span-weekdays = { $startDay } { $start } – { $endDay } { $end } Uhr
appointment-time-in-zone = { $time } ({ $zone })
appointment-time-dated = { $date }, { $time }
appointment-zone-preview = Bei dir: { $time } ({ $zone })
appointments-zone-unknown = Die Zeitzone deines Geräts ist nicht bekannt. Alle Zeiten stehen in der Zeitzone der Termine.
appointment-date = Datum
appointment-time = Zeit
appointment-place = Ort
appointment-error = Der Termin konnte nicht geladen werden.
appointment-not-found-title = Termin nicht gefunden
appointment-not-found-text = Prüfe den Link oder wähle einen Termin aus der Liste.
appointments-create = Termin anlegen
appointments-created = Termin „{ $title }“ angelegt.
appointment-create-title = Termin anlegen
appointment-create-submit = Anlegen
appointment-create-error = Der Termin konnte nicht angelegt werden. Bitte erneut versuchen.
appointment-create-denied = Du darfst in diesem Team keine Termine mehr anlegen. Wähle ein anderes Team.
appointment-kind-label = Art
appointment-kind-ranged = Mit Ende
appointment-kind-ranged-hint = Beginn und Ende, Mitglieder sagen zu oder ab.
appointment-kind-point = Nur Zeitpunkt
appointment-kind-point-hint = Ein Zeitpunkt, ohne Ende und ohne Rückmeldung, zum Beispiel ein Anmeldeschluss.
appointment-kind-announce-ranged = Mit Ende: Beginn und Ende
appointment-kind-announce-point = Nur Zeitpunkt: ein Zeitpunkt
appointment-title-label = Titel
appointment-title-hint = Höchstens { $max } Zeichen.
appointment-title-error-required = Bitte einen Titel eingeben.
appointment-title-error-too-long = Der Titel darf höchstens { $max } Zeichen lang sein.
appointment-team-label = Team
appointment-team-placeholder = Bitte wählen
appointment-team-loading = Lädt …
appointment-team-error-required = Bitte ein Team wählen.
appointment-team-error-load = Die Teams konnten nicht geladen werden.
appointment-teams-retry = Erneut versuchen
appointment-teams-empty = Du bist noch in keinem Team. Termine gehören immer zu einem Team. Lege zuerst ein Team an.
appointment-teams-go = Zu den Teams
appointment-start-label = Beginn
appointment-end-label = Ende
appointment-point-label = Zeitpunkt
appointment-date-label = Datum
appointment-time-label = Uhrzeit
appointment-start-error-required = Bitte Datum und Uhrzeit angeben.
appointment-point-error-required = Bitte Datum und Uhrzeit angeben.
appointment-end-error-required = Bitte Datum und Uhrzeit angeben.
appointment-end-error-before-start = Das Ende muss nach dem Beginn liegen.
appointment-timezone-hint = Alle Zeiten gelten in Europe/Berlin.
appointment-location-label = Ort (optional)
appointment-location-hint = Höchstens { $max } Zeichen.
appointment-location-error-too-long = Der Ort darf höchstens { $max } Zeichen lang sein.
appointment-description-label = Beschreibung (optional)
appointment-description-hint = Höchstens { $max } Zeichen.
appointment-description-error-too-long = Die Beschreibung darf höchstens { $max } Zeichen lang sein.
appointment-edit = Bearbeiten
appointment-edit-named = Termin „{ $title }“ bearbeiten
appointment-more = Weitere Aktionen
appointment-more-named = Weitere Aktionen für Termin „{ $title }“
appointment-edit-title = Termin bearbeiten
appointment-edit-submit = Speichern
appointment-edit-readonly = Lässt sich nicht ändern.
appointment-edit-loading = Der Termin wird geladen …
appointment-edit-load-error = Der Termin konnte nicht geladen werden.
appointment-edit-error = Der Termin konnte nicht gespeichert werden. Bitte erneut versuchen.
appointment-edit-cancelled = Dieser Termin entfällt inzwischen und lässt sich nicht mehr ändern.
appointment-gone = Dieser Termin ist nicht mehr verfügbar.
appointment-updated = Termin „{ $title }“ gespeichert.
appointment-menu-cancel = Entfallen lassen
appointment-menu-cancel-hint = Bleibt sichtbar, Eingeladene werden benachrichtigt.
appointment-cancel-title = Termin „{ $title }“ entfallen lassen?
appointment-cancel-text = Der Termin bleibt in der Liste sichtbar und steht dort als „Entfällt“. Alle Eingeladenen werden benachrichtigt.
appointment-cancel-note = Du kannst den Termin später wieder stattfinden lassen. Das ist etwas anderes als Löschen: Gelöschte Termine verschwinden aus allen Listen.
appointment-cancel-keep = Termin behalten
appointment-cancel-submit = Termin entfallen lassen
appointment-cancel-error = Das Entfallen des Termins konnte nicht gespeichert werden. Bitte erneut versuchen.
appointment-cancel-done = Termin „{ $title }“ entfällt.
appointment-menu-reinstate = Wieder stattfinden lassen
appointment-menu-reinstate-hint = Der Termin gilt wieder als geplant, die Informierten erfahren es.
appointment-reinstate-title = Soll „{ $title }“ wieder stattfinden?
appointment-reinstate-text = Der Termin „{ $title }“ gilt danach wieder als geplant und lässt sich wieder bearbeiten, verschieben, entfallen lassen und löschen. Alle, die über das Entfallen informiert wurden, werden benachrichtigt.
appointment-reinstate-note = Das ist etwas anderes als Entfallen lassen und Löschen: Entfallen lassen zeigt den Termin als „Entfällt“ in der Liste, Löschen entfernt ihn aus allen Listen. Wieder stattfinden lassen macht nur das Entfallen rückgängig.
appointment-reinstate-submit = Wieder stattfinden lassen
appointment-reinstate-error = Die Änderung konnte nicht gespeichert werden. Bitte erneut versuchen.
appointment-reinstate-already = Dieser Termin ist inzwischen wieder geplant. Die Seite wurde neu geladen.
appointment-reinstated = Termin „{ $title }“ findet wieder statt.
appointment-menu-delete = Löschen
appointment-menu-delete-hint = Entfernt den Termin aus allen Listen.
appointment-delete-title = Termin „{ $title }“ löschen?
appointment-delete-when = { $date } · { $time }
appointment-delete-text = Der Termin wird aus allen Listen entfernt und ist für niemanden mehr zu sehen.
appointment-delete-text-cancelled = Dieser Termin entfällt bereits. Löschen entfernt ihn auch aus der Liste: Danach ist er nirgends mehr zu sehen.
appointment-delete-instead = Soll der Termin sichtbar bleiben, lass ihn stattdessen entfallen: Er steht dann als „Entfällt“ in der Liste.
appointment-delete-cancel = Stattdessen entfallen lassen
appointment-delete-submit = Termin löschen
appointment-delete-error = Der Termin konnte nicht gelöscht werden. Bitte erneut versuchen.
appointment-deleted = Termin gelöscht
appointment-edit-timezone = Alle Zeiten gelten in { $zone }.
nav-profile = Profil
profile-title = Profil
profile-saved = Profil gespeichert
profile-name-label = Anzeigename
profile-name-placeholder = Dein Anzeigename
profile-name-hint = Höchstens { $max } Zeichen.
profile-name-error-required = Gib einen Anzeigenamen ein.
profile-name-error-too-long = Der Name darf höchstens { $max } Zeichen lang sein.
profile-language-label = Sprache
profile-language-hint = Gilt nach dem Speichern auf jedem Gerät, auf dem du dich anmeldest.
profile-language-browser = Browsersprache
profile-save = Speichern
profile-privacy = Chronos speichert hier nur deinen Anzeigenamen und deine Sprache. Weitere Daten aus der Anmeldung, etwa die E-Mail-Adresse, übernimmt Chronos nicht.
profile-save-error = Das Profil konnte nicht gespeichert werden. Bitte versuche es erneut.
profile-load-error = Das Profil konnte nicht geladen werden.
profile-retry = Erneut versuchen
response-title = Deine Antwort
response-yes = Zusage
response-no = Absage
response-status-open = Noch nicht geantwortet
response-status-yes = Zugesagt
response-status-no = Abgesagt
response-status-none = Nicht geantwortet
response-saving = Antwort wird gespeichert …
response-error = Die Antwort konnte nicht gespeichert werden. Bitte erneut versuchen.
response-gone = Dieser Termin ist nicht mehr verfügbar.
response-closed-started = Der Termin hat begonnen.
response-closed-cancelled = Der Termin entfällt.
answers-title = Antworten
answers-group-yes = Zugesagt
answers-group-no = Abgesagt
answers-group-open = Offen
answers-nobody = Niemand
answers-more = und { $count } weitere
answers-unnamed = Ohne Namen
answers-error = Die Antworten konnten nicht geladen werden.
email-confirm-title = E-Mail-Adresse bestätigen
email-confirm-loading = Deine Adresse wird bestätigt …
email-confirm-done = Deine E-Mail-Adresse ist bestätigt. Benachrichtigungen gehen ab jetzt auch dorthin.
email-confirm-invalid = Der Link ist abgelaufen oder ungültig.
email-confirm-invalid-hint = Fordere im Profil mit „Erneut senden“ eine neue Mail an.
email-confirm-error = Die Adresse konnte nicht bestätigt werden. Bitte versuche es erneut.
email-confirm-to-profile = Zum Profil
email-confirm-retry = Erneut versuchen
notify-title = Benachrichtigungen
notify-intro = Hier richtest du ein, auf welchen Wegen Chronos dich erreichen kann.
notify-loading = Die Benachrichtigungen werden geladen.
notify-load-error = Die Benachrichtigungen konnten nicht geladen werden.
notify-load-retry = Erneut versuchen
notify-email-title = E-Mail-Adresse
notify-email-label = E-Mail-Adresse
notify-email-placeholder = name@example.org
notify-email-hint = Wir schicken dir eine Mail mit einem Bestätigungslink.
notify-email-badge-none = Keine Adresse
notify-email-badge-pending = Bestätigung ausstehend
notify-email-badge-confirmed = Bestätigt
notify-email-none = Es gehen keine Benachrichtigungen per E-Mail raus, solange keine Adresse bestätigt ist.
notify-email-pending-text = Wir haben eine Mail an { $email } geschickt. Klicke auf den Link darin. Bis dahin bekommst du keine Benachrichtigungen per E-Mail.
notify-email-confirmed-text = Benachrichtigungen per E-Mail gehen an diese Adresse.
notify-email-change-hint = Die neue Adresse gilt erst, wenn du sie bestätigt hast. Nach dem Speichern bekommst du bis dahin keine Benachrichtigungen per E-Mail.
notify-email-save = Adresse speichern
notify-email-resend = Erneut senden
notify-email-remove = Adresse entfernen
notify-email-resent = Wir haben die Mail erneut geschickt.
notify-email-error-empty = Gib eine E-Mail-Adresse ein.
notify-email-error-invalid = Gib eine gültige E-Mail-Adresse ein.
notify-email-error-too-long = Die Adresse darf höchstens { $max } Zeichen lang sein.
notify-email-error-resend = Die Mail konnte nicht gesendet werden. Bitte versuche es erneut.
notify-email-error-rate = Du hast zu viele Mails angefordert. Versuche es in einer Stunde noch einmal.
notify-email-error-save = Die Adresse konnte nicht gespeichert werden. Bitte versuche es erneut.
notify-email-remove-title = Adresse entfernen?
notify-email-remove-text = Chronos schickt dir danach keine Benachrichtigungen mehr per E-Mail. Du kannst jederzeit eine neue Adresse eintragen und bestätigen.
notify-email-remove-pending = Der Link in der Bestätigungsmail wird ungültig.
notify-email-remove-confirm = Adresse entfernen
notify-email-remove-error = Die Adresse konnte nicht entfernt werden. Bitte versuche es erneut.
notify-email-removed = Die Adresse wurde entfernt.
notify-push-title = Push auf diesem Gerät
notify-push-intro = Chronos schickt dir Benachrichtigungen direkt auf dieses Gerät, auch wenn Chronos gerade nicht geöffnet ist.
notify-push-badge-off = Nicht aktiv
notify-push-badge-on = Auf diesem Gerät aktiv
notify-push-off = Auf diesem Gerät sind Benachrichtigungen aus.
notify-push-on = Benachrichtigungen kommen auf diesem Gerät an. Andere Geräte richtest du dort selbst ein.
notify-push-enable = Auf diesem Gerät aktivieren
notify-push-remove = Gerät entfernen
notify-push-reload = Seite neu laden
notify-push-unsupported = Dieser Browser kann keine Push-Benachrichtigungen empfangen.
notify-push-ios-install = Auf iPhone und iPad geht Push nur in der installierten App. Tippe auf „Teilen“ und „Zum Home-Bildschirm“, öffne Chronos von dort und aktiviere Push dann hier.
notify-push-denied = Benachrichtigungen sind für Chronos blockiert. Erlaube sie in den Einstellungen deines Browsers und lade diese Seite neu.
notify-push-error = Push konnte nicht aktiviert werden. Bitte versuche es erneut.
notify-push-error-limit = Du hast schon 10 Geräte eingerichtet. Entferne Push auf einem anderen Gerät, um dieses hinzuzufügen.
notify-push-error-detect = Ob Push auf diesem Gerät aktiv ist, konnte nicht geprüft werden.
notify-push-retry = Erneut prüfen
notify-push-removed = Das Gerät wurde entfernt.
notify-push-remove-title = Gerät entfernen?
notify-push-remove-text = Dieses Gerät bekommt danach keine Push-Benachrichtigungen mehr. Du kannst Push hier jederzeit wieder aktivieren.
notify-push-remove-confirm = Gerät entfernen
notify-push-remove-error = Das Gerät konnte nicht entfernt werden. Bitte versuche es erneut.
notify-pref-title = Meldungen je Ereignis
notify-pref-intro = Lege fest, auf welchen Wegen du jedes Ereignis bekommst. Eine Änderung gilt sofort, auch für Meldungen, die schon geplant, aber noch nicht verschickt sind.
notify-pref-loading = Die Einstellungen werden geladen.
notify-pref-load-error = Die Einstellungen konnten nicht geladen werden.
notify-pref-empty = Es gibt noch keine Ereignisse, die du einstellen kannst.
notify-pref-retry = Erneut versuchen
notify-pref-push = Web Push
notify-pref-email = E-Mail
notify-pref-checkbox = { $channel }: { $kind }
notify-pref-saving = Speichert …
notify-pref-saved = Gespeichert
notify-pref-error = Die Einstellung konnte nicht gespeichert werden. Sie steht wieder auf dem alten Wert.
notify-pref-none = Du bekommst keine Meldung zu diesem Ereignis.
notify-pref-push-missing = Web Push ist noch auf keinem deiner Geräte eingerichtet. Deine Wahl gilt, sobald du Push einrichtest.
notify-pref-email-missing = Für E-Mail fehlt eine bestätigte Adresse. Deine Wahl gilt, sobald du eine Adresse bestätigt hast.
notify-pref-both-missing = Weder Web Push noch E-Mail sind eingerichtet. Deine Wahl gilt, sobald du einen Weg eingerichtet hast.
notify-pref-setup = Wege oben einrichten
notification-kind-appointment-created = Einladung zu einem Termin
notification-kind-appointment-created-hint = Ein Termin wird angelegt und du bist eingeladen.
notification-kind-appointment-updated = Termin geändert oder verschoben
notification-kind-appointment-updated-hint = Zeit, Ort oder Titel eines Termins ändern sich.
notification-kind-appointment-cancelled = Termin abgesagt
notification-kind-appointment-cancelled-hint = Ein Termin, zu dem du eingeladen bist, fällt aus.

counter-over-limit = Höchstens { $max } Zeichen erlaubt.
counter-remaining = { $remaining ->
    [one] Noch 1 Zeichen
   *[other] Noch { $remaining } Zeichen
}
counter-excess = { $excess ->
    [one] 1 Zeichen zu viel
   *[other] { $excess } Zeichen zu viel
}
message-own = Du
message-unknown = Unbekannt
message-deleted = Nachricht gelöscht
message-reported = Von dir gemeldet

messages-title = Nachrichten
messages-empty = Noch keine Nachrichten
messages-empty-hint = Schreibe die erste Nachricht an dein Team.
messages-older = Ältere laden
messages-error = Die Nachrichten konnten nicht geladen werden.
messages-retry = Erneut versuchen
messages-older-error = Ältere Nachrichten konnten nicht geladen werden.
messages-locked = Zu diesem Termin kann nichts mehr geschrieben werden
messages-system-moved = Termin verschoben: { $before } → { $after } ({ $zone })
messages-system-place = Ort geändert: { $before } → { $after }
messages-system-place-new = Ort geändert: { $after }
messages-system-place-removed = Ort entfernt (vorher: { $before })
messages-system-cancelled = Termin entfällt
messages-system-reinstated = Termin findet wieder statt
message-input-label = Nachricht
message-input-placeholder = Nachricht schreiben …
message-send = Senden
message-input-error-empty = Bitte eine Nachricht eingeben.
message-input-error-too-long = Die Nachricht darf höchstens { $max } Zeichen lang sein.
message-send-error = Die Nachricht konnte nicht gesendet werden. Dein Text bleibt erhalten.
message-sent-status = Nachricht gesendet

//! Gast-Sitzungsspeicher (#447) gegen echtes PostgreSQL: Beitritt zu Termin- und Team-Link,
//! Mitgliedschaft nur im konkreten Team, Token nur als Hash, Wirkung von Widerruf und Ablauf bei
//! jedem Zugriff, Rückkehr-Token und Rotation, Namensregel. Die Zeit stellt die Datenbank; die
//! Tests verschieben Ablaufdaten in den Zeilen statt zu warten.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::guest::{GuestError, GuestStore, GuestToken};
use chronos_core::invite_links::{InviteLink, InviteLinkId, InviteLinkTarget, find_valid};
use chronos_core::invite_token::InviteToken;
use chronos_core::time::Timestamp;
use chronos_core::{ActorKind, ErrorCode, PersonId};
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
};
use chronos_domain::teams::{self, TeamId, create_team};
use sqlx::PgPool;
use uuid::Uuid;

struct World {
    parent: TeamId,
    child: TeamId,
    appointment: AppointmentId,
    creator: PersonId,
}

async fn world(pool: &PgPool) -> World {
    let mut conn = pool.acquire().await.unwrap();
    let parent = create_team(&mut conn, "Chor", None).await.unwrap().id;
    let child = create_team(&mut conn, "Sopran", Some(parent))
        .await
        .unwrap()
        .id;
    let appointment = insert_appointment(
        &mut conn,
        &NewAppointment {
            team_id: parent,
            kind: AppointmentKind::Meeting,
            title: "Probe".to_owned(),
            description: String::new(),
            location: String::new(),
            starts_at: Timestamp::new(4_000_000_000, 0).unwrap(),
            ends_at: Some(Timestamp::new(4_000_003_600, 0).unwrap()),
            time_zone: DEFAULT_TIME_ZONE.to_owned(),
        },
    )
    .await
    .unwrap()
    .id;
    let creator = PersonId::new(
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(&mut *conn)
            .await
            .unwrap(),
    );
    World {
        parent,
        child,
        appointment,
        creator,
    }
}

/// Legt einen Link an und gibt ihn so zurück, wie `find_valid` ihn liefert.
async fn link(pool: &PgPool, w: &World, target: InviteLinkTarget) -> (InviteLink, InviteToken) {
    let token = InviteToken::generate().unwrap();
    let (kind, team, appointment) = match target {
        InviteLinkTarget::Team(team) => ("team", Some(team), None),
        InviteLinkTarget::Appointment(appointment) => ("appointment", None, Some(appointment)),
    };
    // Team-Links laufen weit nach jedem Datum ab, an dem der Test läuft (Jahr 2096).
    sqlx::query(
        "INSERT INTO invite_link (kind, team_id, appointment_id, token_hash, created_by, \
                                  expires_at) \
         VALUES ($1, $2, $3, $4, $5, \
                 CASE WHEN $1 = 'team' THEN '2096-01-01T00:00:00Z'::timestamptz END)",
    )
    .bind(kind)
    .bind(team)
    .bind(appointment)
    .bind(token.hash().as_slice())
    .bind(w.creator.uuid())
    .execute(pool)
    .await
    .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let link = find_valid(&mut conn, &token).await.unwrap().unwrap();
    (link, token)
}

async fn team_link(pool: &PgPool, w: &World, team: TeamId) -> InviteLink {
    link(pool, w, InviteLinkTarget::Team(team.uuid())).await.0
}

async fn appointment_link(pool: &PgPool, w: &World) -> InviteLink {
    link(pool, w, InviteLinkTarget::Appointment(w.appointment.uuid()))
        .await
        .0
}

async fn revoke(pool: &PgPool, link: &InviteLink) {
    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(link.id.uuid())
        .execute(pool)
        .await
        .unwrap();
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn memberships(pool: &PgPool, person: PersonId) -> Vec<Uuid> {
    sqlx::query_scalar("SELECT team_id FROM membership WHERE person_id = $1 ORDER BY team_id")
        .bind(person.uuid())
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn resolved(store: &GuestStore, cookie: &GuestToken) -> Option<chronos_core::Principal> {
    store.resolve(cookie).await.unwrap()
}

#[sqlx::test]
async fn joining_an_appointment_link_creates_a_guest_without_membership(pool: PgPool) {
    let w = world(&pool).await;
    let link = appointment_link(&pool, &w).await;
    let store = GuestStore::new(pool.clone());

    let (cookie, return_token) = store.join(&link, "  Anna  ").await.unwrap();

    let principal = resolved(&store, &cookie).await.unwrap();
    assert_eq!(principal.kind(), ActorKind::Guest);
    assert_eq!(principal.guest_link(), Some(link.id));
    assert!(!principal.is_operator());
    assert_ne!(cookie, return_token);
    let (kind, name): (String, Option<String>) =
        sqlx::query_as("SELECT kind, display_name FROM person WHERE id = $1")
            .bind(principal.id().uuid())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((kind.as_str(), name.as_deref()), ("guest", Some("Anna")));
    assert!(memberships(&pool, principal.id()).await.is_empty());
}

#[sqlx::test]
async fn joining_a_team_link_makes_the_guest_a_member_of_exactly_that_team(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());

    let (cookie, _) = store
        .join(&team_link(&pool, &w, w.child).await, "Ben")
        .await
        .unwrap();

    let guest = resolved(&store, &cookie).await.unwrap().id();
    assert_eq!(memberships(&pool, guest).await, vec![w.child.uuid()]);
    let mut conn = pool.acquire().await.unwrap();
    assert!(teams::is_member(&mut conn, guest, w.child).await.unwrap());
    assert!(!teams::is_member(&mut conn, guest, w.parent).await.unwrap());
    let teams_of: Vec<TeamId> = teams::teams_of(&mut conn, guest)
        .await
        .unwrap()
        .into_iter()
        .map(|team| team.id)
        .collect();
    assert_eq!(teams_of, vec![w.child]);
}

#[sqlx::test]
async fn a_root_team_link_does_not_reach_the_sub_teams(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());

    let (cookie, _) = store
        .join(&team_link(&pool, &w, w.parent).await, "Cora")
        .await
        .unwrap();

    let guest = resolved(&store, &cookie).await.unwrap().id();
    let mut conn = pool.acquire().await.unwrap();
    assert!(teams::is_member(&mut conn, guest, w.parent).await.unwrap());
    assert!(!teams::is_member(&mut conn, guest, w.child).await.unwrap());
}

#[sqlx::test]
async fn cookie_and_return_token_are_stored_only_as_hashes(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());

    let (cookie, return_token) = store
        .join(&appointment_link(&pool, &w).await, "Dora")
        .await
        .unwrap();

    let (session_hash, return_hash): (Vec<u8>, Vec<u8>) =
        sqlx::query_as("SELECT session_hash, return_hash FROM guest")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(session_hash, cookie.hash().as_slice());
    assert_eq!(return_hash, return_token.hash().as_slice());
    for dump in [
        "SELECT string_agg(row_to_json(t)::text, ' ') FROM guest t",
        "SELECT string_agg(row_to_json(t)::text, ' ') FROM person t",
    ] {
        let dump: String = sqlx::query_scalar(dump).fetch_one(&pool).await.unwrap();
        assert!(!dump.contains(cookie.as_str()) && !dump.contains(return_token.as_str()));
    }
    assert!(!format!("{cookie:?}{return_token:?}").contains(cookie.as_str()));
}

#[sqlx::test]
async fn person_session_and_membership_are_created_in_one_transaction(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    // Die Mitgliedschaft entsteht als Letztes; scheitert sie, dürfen Person und Sitzung nicht
    // bleiben.
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_membership() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'refused'; END $$; \
         CREATE TRIGGER refuse BEFORE INSERT ON membership \
         FOR EACH ROW EXECUTE FUNCTION refuse_membership();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let error = store
        .join(&team_link(&pool, &w, w.parent).await, "Emil")
        .await
        .unwrap_err();

    assert!(matches!(error, GuestError::Database(_)));
    assert_eq!(
        count(&pool, "SELECT count(*) FROM person WHERE kind = 'guest'").await,
        0
    );
    assert_eq!(count(&pool, "SELECT count(*) FROM guest").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM membership").await, 0);
}

#[sqlx::test]
async fn a_manipulated_target_does_not_choose_the_team(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let mut tampered = team_link(&pool, &w, w.parent).await;
    tampered.target = InviteLinkTarget::Team(w.child.uuid());

    let (cookie, _) = store.join(&tampered, "Fynn").await.unwrap();

    let guest = resolved(&store, &cookie).await.unwrap().id();
    assert_eq!(memberships(&pool, guest).await, vec![w.parent.uuid()]);
}

#[sqlx::test]
async fn joining_with_a_revoked_link_fails_even_with_a_stale_link_value(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = team_link(&pool, &w, w.parent).await;
    revoke(&pool, &link).await;

    let error = store.join(&link, "Fritz").await.unwrap_err();

    assert!(matches!(error, GuestError::LinkInvalid));
    assert_eq!(count(&pool, "SELECT count(*) FROM guest").await, 0);
}

#[sqlx::test]
async fn an_unknown_cookie_resolves_to_nothing(pool: PgPool) {
    let store = GuestStore::new(pool);
    assert!(
        store
            .resolve(&GuestToken::from_value("nope"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .resolve(&GuestToken::from_value(""))
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn the_return_token_is_no_cookie_and_the_cookie_is_no_return_token(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let (cookie, return_token) = store
        .join(&appointment_link(&pool, &w).await, "Gabi")
        .await
        .unwrap();

    assert!(resolved(&store, &return_token).await.is_none());
    assert!(store.exchange_return(&cookie).await.unwrap().is_none());
}

#[sqlx::test]
async fn revoking_the_link_makes_the_cookie_useless_at_once(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = team_link(&pool, &w, w.parent).await;
    let (cookie, return_token) = store.join(&link, "Hans").await.unwrap();
    assert!(resolved(&store, &cookie).await.is_some());

    revoke(&pool, &link).await;

    assert!(resolved(&store, &cookie).await.is_none());
    assert!(
        store
            .exchange_return(&return_token)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn exchange_return_gives_nothing_after_revocation_and_expiry(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = team_link(&pool, &w, w.parent).await;
    let (_, return_token) = store.join(&link, "Tom").await.unwrap();
    assert!(
        store
            .exchange_return(&return_token)
            .await
            .unwrap()
            .is_some()
    );

    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(link.id.uuid())
        .execute(&pool)
        .await
        .unwrap();

    assert!(
        store
            .exchange_return(&return_token)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn an_expired_team_link_makes_the_cookie_useless(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = team_link(&pool, &w, w.parent).await;
    let (cookie, _) = store.join(&link, "Ida").await.unwrap();

    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(link.id.uuid())
        .execute(&pool)
        .await
        .unwrap();

    assert!(resolved(&store, &cookie).await.is_none());
}

#[sqlx::test]
async fn an_appointment_link_expires_thirty_days_after_the_end(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = appointment_link(&pool, &w).await;
    let (cookie, _) = store.join(&link, "Jan").await.unwrap();
    assert!(resolved(&store, &cookie).await.is_some());

    sqlx::query(
        "UPDATE appointment SET starts_at = now() - interval '31 days 2 hours', \
                                ends_at = now() - interval '31 days' WHERE id = $1",
    )
    .bind(w.appointment.uuid())
    .execute(&pool)
    .await
    .unwrap();

    assert!(resolved(&store, &cookie).await.is_none());
}

#[sqlx::test]
async fn a_deleted_target_makes_the_cookie_useless(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let (cookie, _) = store
        .join(&team_link(&pool, &w, w.child).await, "Kai")
        .await
        .unwrap();

    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(w.child.uuid())
    .execute(&pool)
    .await
    .unwrap();

    assert!(resolved(&store, &cookie).await.is_none());
}

#[sqlx::test]
async fn resolve_updates_last_seen(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let (cookie, _) = store
        .join(&appointment_link(&pool, &w).await, "Lea")
        .await
        .unwrap();
    sqlx::query("UPDATE guest SET last_seen_at = now() - interval '2 days'")
        .execute(&pool)
        .await
        .unwrap();

    resolved(&store, &cookie).await.unwrap();

    let recent: bool =
        sqlx::query_scalar("SELECT last_seen_at > now() - interval '1 minute' FROM guest")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(recent);
}

#[sqlx::test]
async fn the_return_token_exchanges_the_cookie(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let (old_cookie, return_token) = store
        .join(&appointment_link(&pool, &w).await, "Max")
        .await
        .unwrap();
    let guest = resolved(&store, &old_cookie).await.unwrap();

    let new_cookie = store.exchange_return(&return_token).await.unwrap().unwrap();

    assert_ne!(new_cookie, old_cookie);
    assert!(resolved(&store, &old_cookie).await.is_none());
    assert_eq!(resolved(&store, &new_cookie).await, Some(guest));
    // Der Rückkehr-Token bleibt gültig, bis er rotiert wird.
    assert!(
        store
            .exchange_return(&return_token)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .exchange_return(&GuestToken::from_value("nope"))
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn rotating_makes_the_old_return_token_invalid(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let (cookie, old_return) = store
        .join(&appointment_link(&pool, &w).await, "Nina")
        .await
        .unwrap();
    let guest = resolved(&store, &cookie).await.unwrap();

    let new_return = store.rotate_return(guest.id()).await.unwrap().unwrap();

    assert_ne!(new_return, old_return);
    assert!(resolved(&store, &cookie).await.is_some());
    assert!(store.exchange_return(&old_return).await.unwrap().is_none());
    assert!(store.exchange_return(&new_return).await.unwrap().is_some());
}

#[sqlx::test]
async fn rotating_leaves_other_guests_alone_and_ignores_non_guests(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = appointment_link(&pool, &w).await;
    let (_, first_return) = store.join(&link, "Ole").await.unwrap();
    let (second_cookie, _) = store.join(&link, "Pia").await.unwrap();
    let second = resolved(&store, &second_cookie).await.unwrap();

    store.rotate_return(second.id()).await.unwrap().unwrap();

    assert!(
        store
            .exchange_return(&first_return)
            .await
            .unwrap()
            .is_some()
    );
    assert!(store.rotate_return(w.creator).await.unwrap().is_none());
    assert!(
        store
            .rotate_return(PersonId::new(Uuid::new_v4()))
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn rotating_with_a_revoked_link_gives_nothing(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = appointment_link(&pool, &w).await;
    let (cookie, _) = store.join(&link, "Quint").await.unwrap();
    let guest = resolved(&store, &cookie).await.unwrap();
    revoke(&pool, &link).await;

    assert!(store.rotate_return(guest.id()).await.unwrap().is_none());
}

#[sqlx::test]
async fn names_that_are_empty_or_too_long_are_rejected_at_the_field_name(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = appointment_link(&pool, &w).await;

    for (name, reason) in [
        ("", "empty"),
        ("  \t ", "empty"),
        (&"x".repeat(65), "too_long"),
    ] {
        let GuestError::Validation(error) = store.join(&link, name).await.unwrap_err() else {
            panic!("expected a validation error for {name:?}");
        };
        assert_eq!(error.code, ErrorCode::ValidationError);
        assert_eq!(error.params["field"], "name");
        assert_eq!(error.params["reason"], reason);
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM guest").await, 0);
    store.join(&link, &"ä".repeat(64)).await.unwrap();
}

#[sqlx::test]
async fn two_guests_with_the_same_name_stay_different_people(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let link = appointment_link(&pool, &w).await;

    let (first, _) = store.join(&link, "Rosa").await.unwrap();
    let (second, _) = store.join(&link, "Rosa").await.unwrap();

    let first = resolved(&store, &first).await.unwrap();
    let second = resolved(&store, &second).await.unwrap();
    assert_ne!(first.id(), second.id());
    assert_eq!(first.guest_link(), second.guest_link());
}

#[sqlx::test]
async fn a_guest_stays_bound_to_the_link_it_joined_through(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let first = team_link(&pool, &w, w.parent).await;
    let second = team_link(&pool, &w, w.parent).await;
    let (cookie, _) = store.join(&first, "Sven").await.unwrap();

    assert_eq!(
        resolved(&store, &cookie).await.unwrap().guest_link(),
        Some(first.id)
    );
    revoke(&pool, &second).await;
    assert!(resolved(&store, &cookie).await.is_some());
}

#[sqlx::test]
async fn find_link_shows_only_title_and_whether_guests_only(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let cases = [
        (InviteLinkTarget::Team(w.parent.uuid()), "Chor", false),
        (InviteLinkTarget::Team(w.child.uuid()), "Sopran", true),
        (
            InviteLinkTarget::Appointment(w.appointment.uuid()),
            "Probe",
            true,
        ),
    ];
    for (target, title, guests_only) in cases {
        let (link, token) = link(&pool, &w, target).await;
        let preview = store.find_link(&token).await.unwrap().unwrap();
        assert_eq!(preview.link, link);
        assert_eq!(preview.title, title);
        assert_eq!(preview.guests_only, guests_only);
    }
}

#[sqlx::test]
async fn find_link_is_none_for_unknown_revoked_and_expired_links(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let unknown = InviteToken::generate().unwrap();
    assert!(store.find_link(&unknown).await.unwrap().is_none());

    let (revoked, revoked_token) = link(&pool, &w, InviteLinkTarget::Team(w.parent.uuid())).await;
    revoke(&pool, &revoked).await;
    assert!(store.find_link(&revoked_token).await.unwrap().is_none());

    let (expired, expired_token) = link(&pool, &w, InviteLinkTarget::Team(w.parent.uuid())).await;
    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(expired.id.uuid())
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.find_link(&expired_token).await.unwrap().is_none());
}

#[sqlx::test]
async fn cookie_lifetime_follows_the_end_of_the_link(pool: PgPool) {
    let w = world(&pool).await;
    let store = GuestStore::new(pool.clone());
    let team = team_link(&pool, &w, w.parent).await;
    sqlx::query("UPDATE invite_link SET expires_at = now() + interval '90 seconds' WHERE id = $1")
        .bind(team.id.uuid())
        .execute(&pool)
        .await
        .unwrap();
    let lifetime = store.cookie_lifetime(team.id).await.unwrap().as_secs();
    assert!((88..=90).contains(&lifetime), "{lifetime}");

    let appointment = appointment_link(&pool, &w).await;
    sqlx::query("UPDATE appointment SET starts_at = now(), ends_at = now() + interval '1 hour' WHERE id = $1")
        .bind(w.appointment.uuid())
        .execute(&pool)
        .await
        .unwrap();
    let lifetime = store
        .cookie_lifetime(appointment.id)
        .await
        .unwrap()
        .as_secs();
    let expected = (30 * 24 + 1) * 3600;
    assert!((expected - 5..=expected).contains(&lifetime), "{lifetime}");

    let unknown = InviteLinkId::new(Uuid::new_v4());
    assert_eq!(store.cookie_lifetime(unknown).await.unwrap().as_secs(), 0);
}

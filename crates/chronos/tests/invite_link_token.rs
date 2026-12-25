//! Sicherheitstest der Einladungslink-Token (QA-007, #443) gegen echtes PostgreSQL: Token sind
//! nicht erratbar, in der Datenbank steht nur der Hash, und `find_valid`/`is_valid` setzen die
//! Ablaufregeln beider Linkarten durch. Zeit kommt als Parameter, nie über `sleep`.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use std::collections::HashSet;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chronos_core::PersonId;
use chronos_core::invite_links::{
    InviteLinkId, InviteLinkTarget, LINK_LIFETIME_DAYS, find_valid, find_valid_at, is_valid,
    is_valid_at,
};
use chronos_core::invite_token::InviteToken;
use chronos_core::time::{self, Timestamp};
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
};

use chronos_domain::teams::{TeamId, create_team};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

const HOUR_MICROS: i64 = 3_600_000_000;
const LIFETIME_MICROS: i64 = LINK_LIFETIME_DAYS * 24 * HOUR_MICROS;
/// Weit nach jedem Datum, an dem der Test läuft (Jahr 2096), damit `now()` der Datenbank nie dahinter liegt.
const FAR_FUTURE: i64 = 4_000_000_000_000_000;
const STARTS: i64 = 1_800_000_000;
const ENDS: i64 = STARTS + 3600;

fn at(micros: i64) -> Option<Timestamp> {
    Some(time::from_micros(micros).unwrap())
}

fn secs(seconds: i64) -> i64 {
    seconds * 1_000_000
}

struct World {
    team: TeamId,
    appointment: AppointmentId,
    person: PersonId,
}

async fn world(pool: &PgPool) -> World {
    let mut connection = pool.acquire().await.unwrap();
    let team = create_team(&mut connection, "Jugendchor", None)
        .await
        .unwrap()
        .id;
    let appointment = new_appointment(&mut connection, team, AppointmentKind::Meeting).await;
    let person = PersonId::new(
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(&mut *connection)
            .await
            .unwrap(),
    );
    World {
        team,
        appointment,
        person,
    }
}

async fn new_appointment(
    connection: &mut PgConnection,
    team: TeamId,
    kind: AppointmentKind,
) -> AppointmentId {
    insert_appointment(
        connection,
        &NewAppointment {
            team_id: team,
            kind,
            title: "Probe".to_owned(),
            description: String::new(),
            location: String::new(),
            starts_at: Timestamp::new(STARTS, 0).unwrap(),
            ends_at: match kind {
                AppointmentKind::Meeting => Some(Timestamp::new(ENDS, 0).unwrap()),
                AppointmentKind::Deadline => None,
            },
            time_zone: DEFAULT_TIME_ZONE.to_owned(),
        },
    )
    .await
    .unwrap()
    .id
}

/// Legt einen Link an und gibt Token und Kennung zurück. Team-Links laufen `expires_at` Mikro-
/// sekunden nach der Epoche ab; Termin-Links speichern keinen Ablauf.
async fn link(
    pool: &PgPool,
    person: PersonId,
    target: InviteLinkTarget,
    expires_at_micros: i64,
) -> (InviteToken, InviteLinkId) {
    let token = InviteToken::generate().unwrap();
    let (kind, team, appointment) = match target {
        InviteLinkTarget::Team(team) => ("team", Some(team), None),
        InviteLinkTarget::Appointment(appointment) => ("appointment", None, Some(appointment)),
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, appointment_id, token_hash, created_by, expires_at) \
         VALUES ($1, $2, $3, $4, $5, \
                 CASE WHEN $1 = 'team' THEN 'epoch'::timestamptz \
                      + $6::bigint / 1000000 * interval '1 second' END) \
         RETURNING id",
    )
    .bind(kind)
    .bind(team)
    .bind(appointment)
    .bind(token.hash().as_slice())
    .bind(person.uuid())
    .bind(expires_at_micros)
    .fetch_one(pool)
    .await
    .unwrap();
    (token, InviteLinkId::new(id))
}

#[test]
fn tokens_are_url_safe_with_at_least_128_bit_and_pairwise_distinct() {
    let mut seen = HashSet::new();
    for _ in 0..10_000 {
        let token = InviteToken::generate().unwrap();
        assert!(
            token
                .as_str()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        );
        assert!(URL_SAFE_NO_PAD.decode(token.as_str()).unwrap().len() * 8 >= 128);
        assert!(seen.insert(token.as_str().to_owned()), "Token doppelt");
    }
}

#[test]
fn debug_does_not_reveal_the_token() {
    let token = InviteToken::generate().unwrap();
    assert!(!format!("{token:?}").contains(token.as_str()));
    assert!(!format!("{:?}", Some(&token)).contains(token.as_str()));
}

#[sqlx::test]
async fn the_database_never_holds_the_plaintext(pool: PgPool) {
    let w = world(&pool).await;
    let (token, _) = link(&pool, w.person, InviteLinkTarget::Team(w.team.uuid()), 0).await;

    let mut columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_name = 'invite_link' AND table_schema = 'public' ORDER BY column_name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    columns.sort();
    assert_eq!(
        columns,
        [
            "appointment_id",
            "created_at",
            "created_by",
            "expires_at",
            "id",
            "kind",
            "revoked_at",
            "team_id",
            "token_hash"
        ]
    );

    let row: String = sqlx::query_scalar("SELECT row_to_json(l)::text FROM invite_link l")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!row.contains(token.as_str()));
    let stored: Vec<u8> = sqlx::query_scalar("SELECT token_hash FROM invite_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, token.hash());
    assert_ne!(stored, token.as_str().as_bytes());
}

#[sqlx::test]
async fn finds_the_link_only_for_its_own_token(pool: PgPool) {
    let w = world(&pool).await;
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Team(w.team.uuid()),
        FAR_FUTURE,
    )
    .await;
    let (other, other_id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Team(w.team.uuid()),
        FAR_FUTURE,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();

    let found = find_valid(&mut connection, &token).await.unwrap().unwrap();
    assert_eq!(found.id, id);
    assert_eq!(found.target, InviteLinkTarget::Team(w.team.uuid()));
    assert_eq!(found.created_by, w.person);
    assert_eq!(
        find_valid(&mut connection, &other)
            .await
            .unwrap()
            .unwrap()
            .id,
        other_id
    );

    for wrong in [
        InviteToken::generate().unwrap(),
        InviteToken::from_fragment(""),
        InviteToken::from_fragment("x"),
        InviteToken::from_fragment(format!("{}x", token.as_str())),
        InviteToken::from_fragment(token.as_str().to_uppercase()),
        InviteToken::from_fragment(URL_SAFE_NO_PAD.encode(token.hash())),
    ] {
        assert!(find_valid(&mut connection, &wrong).await.unwrap().is_none());
    }
    assert!(is_valid(&mut connection, id).await.unwrap());
    assert!(
        !is_valid(&mut connection, InviteLinkId::new(Uuid::new_v4()))
            .await
            .unwrap()
    );
}

#[sqlx::test]
async fn revoked_links_are_not_found(pool: PgPool) {
    let w = world(&pool).await;
    let team_link = link(
        &pool,
        w.person,
        InviteLinkTarget::Team(w.team.uuid()),
        FAR_FUTURE,
    )
    .await;
    let appointment_link = link(
        &pool,
        w.person,
        InviteLinkTarget::Appointment(w.appointment.uuid()),
        0,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();
    for (token, id) in [&team_link, &appointment_link] {
        assert!(
            find_valid_at(&mut connection, token, at(secs(STARTS)))
                .await
                .unwrap()
                .is_some()
        );
        sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
            .bind(id.uuid())
            .execute(&mut *connection)
            .await
            .unwrap();
        assert!(
            find_valid_at(&mut connection, token, at(secs(STARTS)))
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            !is_valid_at(&mut connection, *id, at(secs(STARTS)))
                .await
                .unwrap()
        );
    }
}

#[sqlx::test]
async fn team_link_is_valid_until_its_expiry(pool: PgPool) {
    let w = world(&pool).await;
    let expiry = secs(1_000_000_000);
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Team(w.team.uuid()),
        expiry,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();

    assert!(
        find_valid_at(&mut connection, &token, at(expiry - 1))
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        is_valid_at(&mut connection, id, at(expiry - 1))
            .await
            .unwrap()
    );
    assert!(
        find_valid_at(&mut connection, &token, at(expiry))
            .await
            .unwrap()
            .is_none()
    );
    assert!(!is_valid_at(&mut connection, id, at(expiry)).await.unwrap());
    // Ohne übergebene Zeit gilt die der Datenbank; das Ablaufdatum liegt im Jahr 2001.
    assert!(find_valid(&mut connection, &token).await.unwrap().is_none());
}

#[sqlx::test]
async fn team_link_ends_with_a_deleted_team(pool: PgPool) {
    let w = world(&pool).await;
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Team(w.team.uuid()),
        secs(STARTS * 2),
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();
    let now = at(secs(STARTS));
    assert!(
        find_valid_at(&mut connection, &token, now)
            .await
            .unwrap()
            .is_some()
    );
    sqlx::query("UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid()")
        .execute(&mut *connection)
        .await
        .unwrap();
    assert!(
        find_valid_at(&mut connection, &token, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(!is_valid_at(&mut connection, id, now).await.unwrap());
}

#[sqlx::test]
async fn appointment_link_is_valid_until_the_end_plus_30_days(pool: PgPool) {
    let w = world(&pool).await;
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Appointment(w.appointment.uuid()),
        0,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();
    let limit = secs(ENDS) + LIFETIME_MICROS;

    for now in [secs(STARTS), secs(ENDS), limit - 1] {
        let found = find_valid_at(&mut connection, &token, at(now))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            found.target,
            InviteLinkTarget::Appointment(w.appointment.uuid())
        );
        assert_eq!(found.expires_at, None);
        assert!(is_valid_at(&mut connection, id, at(now)).await.unwrap());
    }
    for now in [limit, limit + 1, limit + LIFETIME_MICROS] {
        assert!(
            find_valid_at(&mut connection, &token, at(now))
                .await
                .unwrap()
                .is_none()
        );
        assert!(!is_valid_at(&mut connection, id, at(now)).await.unwrap());
    }
}

#[sqlx::test]
async fn moving_the_appointment_moves_the_expiry(pool: PgPool) {
    let w = world(&pool).await;
    let (token, _) = link(
        &pool,
        w.person,
        InviteLinkTarget::Appointment(w.appointment.uuid()),
        0,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();
    let old_limit = secs(ENDS) + LIFETIME_MICROS;
    assert!(
        find_valid_at(&mut connection, &token, at(old_limit))
            .await
            .unwrap()
            .is_none()
    );

    let shift = 10 * 24 * HOUR_MICROS;
    sqlx::query(
        "UPDATE appointment SET starts_at = starts_at + $1 * interval '1 microsecond', \
                                ends_at = ends_at + $1 * interval '1 microsecond'",
    )
    .bind(shift as f64)
    .execute(&mut *connection)
    .await
    .unwrap();
    assert!(
        find_valid_at(&mut connection, &token, at(old_limit))
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        find_valid_at(&mut connection, &token, at(old_limit + shift - 1))
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        find_valid_at(&mut connection, &token, at(old_limit + shift))
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test]
async fn appointment_link_ends_with_a_deleted_appointment(pool: PgPool) {
    let w = world(&pool).await;
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Appointment(w.appointment.uuid()),
        0,
    )
    .await;
    let mut connection = pool.acquire().await.unwrap();
    let now = at(secs(STARTS));
    assert!(
        find_valid_at(&mut connection, &token, now)
            .await
            .unwrap()
            .is_some()
    );
    sqlx::query("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid()")
        .execute(&mut *connection)
        .await
        .unwrap();
    assert!(
        find_valid_at(&mut connection, &token, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(!is_valid_at(&mut connection, id, now).await.unwrap());
}

#[sqlx::test]
async fn deadline_appointment_links_are_never_valid(pool: PgPool) {
    let w = world(&pool).await;
    let mut connection = pool.acquire().await.unwrap();
    let deadline = new_appointment(&mut connection, w.team, AppointmentKind::Deadline).await;
    let (token, id) = link(
        &pool,
        w.person,
        InviteLinkTarget::Appointment(deadline.uuid()),
        0,
    )
    .await;
    let now = at(secs(STARTS));
    assert!(
        find_valid_at(&mut connection, &token, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(!is_valid_at(&mut connection, id, now).await.unwrap());
}

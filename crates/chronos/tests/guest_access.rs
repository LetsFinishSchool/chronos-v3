//! Gast-Zugriff (#449) gegen echtes PostgreSQL: Was ein Termin-Gast und ein Gast-Mitglied lesen
//! und setzen dürfen, Wirkung des Widerrufs, die Positivliste über alle Operationen und der
//! Datenschutz. Die Gäste kommen wie im Betrieb aus dem `GuestStore`.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::guest::GuestStore;
use chronos_core::invite_links::{InviteLink, InviteLinkTarget, find_valid};
use chronos_core::invite_token::InviteToken;
use chronos_core::{ActorKind, Environment, Error, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const POSITIVE_LIST: [&str; 5] = [
    "appointment.get",
    "appointment.list",
    "team.list",
    "response.set",
    "response.summary",
];

struct World {
    choir: Uuid,
    probe: Uuid,
    neighbour: Uuid,
    sub_appointment: Uuid,
    club_appointment: Uuid,
    creator: Uuid,
}

async fn team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn appointment(pool: &PgPool, team: Uuid, title: &str, start: &str, end: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, description, starts_at, ends_at, \
                                  time_zone) \
         VALUES ($1, 'meeting', $2, 'Noten mitbringen', now() + $3::text::interval, \
                 now() + $4::text::interval, 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(title)
    .bind(start)
    .bind(end)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Oberteam `club`, Team `choir`, Unter-Team `sub`; zwei Termine im Chor, je einer im Oberteam
/// und im Unter-Team.
async fn world(pool: &PgPool) -> World {
    let club = team(pool, "Verein", None).await;
    let choir = team(pool, "Chor", Some(club)).await;
    let sub = team(pool, "Sopran", Some(choir)).await;
    let creator = sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    World {
        probe: appointment(pool, choir, "Probe", "1 day", "2 days").await,
        neighbour: appointment(pool, choir, "Konzert", "3 days", "4 days").await,
        sub_appointment: appointment(pool, sub, "Stimmprobe", "1 day", "2 days").await,
        club_appointment: appointment(pool, club, "Versammlung", "1 day", "2 days").await,
        choir,
        creator,
    }
}

async fn link(pool: &PgPool, w: &World, target: InviteLinkTarget) -> InviteLink {
    let token = InviteToken::generate().unwrap();
    let (kind, team, appointment) = match target {
        InviteLinkTarget::Team(team) => ("team", Some(team), None),
        InviteLinkTarget::Appointment(appointment) => ("appointment", None, Some(appointment)),
    };
    sqlx::query(
        "INSERT INTO invite_link (kind, team_id, appointment_id, token_hash, created_by, \
                                  expires_at) \
         VALUES ($1, $2, $3, $4, $5, \
                 CASE WHEN $1 = 'team' THEN now() + interval '30 days' END)",
    )
    .bind(kind)
    .bind(team)
    .bind(appointment)
    .bind(token.hash().as_slice())
    .bind(w.creator)
    .execute(pool)
    .await
    .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    find_valid(&mut conn, &token).await.unwrap().unwrap()
}

async fn guest_of(pool: &PgPool, link: &InviteLink, name: &str) -> Principal {
    let store = GuestStore::new(pool.clone());
    let (cookie, _) = store.join(link, name).await.unwrap();
    store.resolve(&cookie).await.unwrap().unwrap()
}

async fn appointment_guest(pool: &PgPool, w: &World, appointment: Uuid, name: &str) -> Principal {
    let link = link(pool, w, InviteLinkTarget::Appointment(appointment)).await;
    guest_of(pool, &link, name).await
}

async fn team_guest(pool: &PgPool, w: &World, team: Uuid, name: &str) -> (Principal, InviteLink) {
    let link = link(pool, w, InviteLinkTarget::Team(team)).await;
    (guest_of(pool, &link, name).await, link)
}

async fn revoke(pool: &PgPool, link: &InviteLink) {
    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(link.id.uuid())
        .execute(pool)
        .await
        .unwrap();
}

async fn call(pool: &PgPool, who: &Principal, name: &str, params: Value) -> Result<Value, Error> {
    Frame::new(pool.clone(), Environment::Test)
        .execute(who, name, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
}

fn not_found(result: Result<Value, Error>) {
    assert_eq!(result.unwrap_err().code, ErrorCode::NotFound);
}

fn ids(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test]
async fn appointment_guest_sees_only_that_appointment(pool: PgPool) {
    let w = world(&pool).await;
    let guest = appointment_guest(&pool, &w, w.probe, "Anna").await;

    let listed = call(&pool, &guest, "appointment.list", json!({}))
        .await
        .unwrap();
    assert_eq!(ids(&listed, "appointments"), [w.probe.to_string()]);
    let detail = call(&pool, &guest, "appointment.get", json!({ "id": w.probe }))
        .await
        .unwrap();
    assert_eq!(detail["description"], "Noten mitbringen");
    assert_eq!(detail["my_response"], Value::Null);
    not_found(
        call(
            &pool,
            &guest,
            "appointment.get",
            json!({ "id": w.neighbour }),
        )
        .await,
    );
    not_found(
        call(
            &pool,
            &guest,
            "appointment.get",
            json!({ "id": Uuid::new_v4() }),
        )
        .await,
    );
    let teams = call(&pool, &guest, "team.list", json!({})).await.unwrap();
    assert_eq!(teams, json!({ "teams": [] }));
}

#[sqlx::test]
async fn team_guest_sees_the_team_but_neither_sub_team_nor_parent(pool: PgPool) {
    let w = world(&pool).await;
    let (guest, _) = team_guest(&pool, &w, w.choir, "Bea").await;

    let listed = call(&pool, &guest, "appointment.list", json!({}))
        .await
        .unwrap();
    let mut seen = ids(&listed, "appointments");
    seen.sort();
    let mut expected = vec![w.probe.to_string(), w.neighbour.to_string()];
    expected.sort();
    assert_eq!(seen, expected);
    for hidden in [w.sub_appointment, w.club_appointment] {
        not_found(call(&pool, &guest, "appointment.get", json!({ "id": hidden })).await);
    }
    let teams = call(&pool, &guest, "team.list", json!({})).await.unwrap();
    assert_eq!(ids(&teams, "teams"), [w.choir.to_string()]);
}

#[sqlx::test]
async fn revoking_the_link_locks_the_guest_out_at_once(pool: PgPool) {
    let w = world(&pool).await;
    let link = link(&pool, &w, InviteLinkTarget::Appointment(w.probe)).await;
    let guest = guest_of(&pool, &link, "Anna").await;
    call(&pool, &guest, "appointment.get", json!({ "id": w.probe }))
        .await
        .unwrap();

    revoke(&pool, &link).await;

    not_found(call(&pool, &guest, "appointment.get", json!({ "id": w.probe })).await);
    not_found(
        call(
            &pool,
            &guest,
            "response.set",
            json!({ "appointment_id": w.probe, "status": "accepted" }),
        )
        .await,
    );
    let listed = call(&pool, &guest, "appointment.list", json!({}))
        .await
        .unwrap();
    assert!(ids(&listed, "appointments").is_empty());
}

#[sqlx::test]
async fn revoking_a_team_link_locks_the_team_guest_out(pool: PgPool) {
    let w = world(&pool).await;
    let (guest, link) = team_guest(&pool, &w, w.choir, "Bea").await;
    revoke(&pool, &link).await;

    not_found(call(&pool, &guest, "appointment.get", json!({ "id": w.probe })).await);
    let teams = call(&pool, &guest, "team.list", json!({})).await.unwrap();
    assert_eq!(teams, json!({ "teams": [] }));
}

#[sqlx::test]
async fn guest_sets_and_changes_the_answer_and_shows_up_in_the_summary(pool: PgPool) {
    let w = world(&pool).await;
    let guest = appointment_guest(&pool, &w, w.probe, "Anna").await;
    let set = |status: &'static str| {
        call(
            &pool,
            &guest,
            "response.set",
            json!({ "appointment_id": w.probe, "status": status }),
        )
    };

    set("accepted").await.unwrap();
    let detail = call(&pool, &guest, "appointment.get", json!({ "id": w.probe }))
        .await
        .unwrap();
    assert_eq!(detail["my_response"], "accepted");
    let summary = call(
        &pool,
        &guest,
        "response.summary",
        json!({ "appointment_id": w.probe }),
    )
    .await
    .unwrap();
    assert_eq!(summary["accepted"]["count"], 1);
    assert_eq!(summary["accepted"]["people"][0]["guest"], true);
    assert_eq!(summary["accepted"]["people"][0]["display_name"], "Anna");
    assert_eq!(summary["open"]["count"], 0);

    set("declined").await.unwrap();
    let summary = call(
        &pool,
        &guest,
        "response.summary",
        json!({ "appointment_id": w.probe }),
    )
    .await
    .unwrap();
    assert_eq!(summary["declined"]["people"][0]["guest"], true);
    assert_eq!(summary["accepted"]["count"], 0);
    not_found(
        call(
            &pool,
            &guest,
            "response.set",
            json!({ "appointment_id": w.neighbour, "status": "accepted" }),
        )
        .await,
    );
}

#[sqlx::test]
async fn team_guest_answers_for_its_team_only(pool: PgPool) {
    let w = world(&pool).await;
    let (guest, _) = team_guest(&pool, &w, w.choir, "Bea").await;
    call(
        &pool,
        &guest,
        "response.set",
        json!({ "appointment_id": w.neighbour, "status": "accepted" }),
    )
    .await
    .unwrap();
    for hidden in [w.sub_appointment, w.club_appointment] {
        not_found(
            call(
                &pool,
                &guest,
                "response.summary",
                json!({ "appointment_id": hidden }),
            )
            .await,
        );
    }
}

#[sqlx::test]
async fn answering_after_the_start_or_for_a_cancelled_appointment_is_refused(pool: PgPool) {
    let w = world(&pool).await;
    let started = appointment(&pool, w.choir, "Läuft", "-1 hour", "1 hour").await;
    let guest = appointment_guest(&pool, &w, started, "Anna").await;
    let cancelled = appointment_guest(&pool, &w, w.probe, "Ben").await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(w.probe)
        .execute(&pool)
        .await
        .unwrap();

    for (who, id, reason) in [
        (&guest, started, "started"),
        (&cancelled, w.probe, "cancelled"),
    ] {
        let error = call(
            &pool,
            who,
            "response.set",
            json!({ "appointment_id": id, "status": "accepted" }),
        )
        .await
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::ValidationError);
        assert_eq!(error.params.get("reason").map(String::as_str), Some(reason));
    }
}

/// Eine Beispieleingabe zum Schema, die sich einlesen lässt; Kennungen zeigen auf `id`, damit
/// eine fälschlich zugelassene Operation den Termin findet und nicht schon an `not_found` scheitert.
fn sample(schema: &Value, root: &Value, id: Uuid) -> Value {
    if let Some(target) = schema["$ref"].as_str() {
        let name = target.rsplit('/').next().unwrap();
        return sample(&root["$defs"][name], root, id);
    }
    if schema.get("const").is_some() {
        return schema["const"].clone();
    }
    if let Some(first) = schema["enum"].as_array().and_then(|values| values.first()) {
        return first.clone();
    }
    for key in ["oneOf", "anyOf", "allOf"] {
        if let Some(options) = schema[key].as_array() {
            let option = options
                .iter()
                .find(|option| option["type"] != "null")
                .unwrap_or(&options[0]);
            let chosen = sample(option, root, id);
            if schema["properties"].is_object()
                && let Value::Object(mut merged) = sample_object(schema, root, id)
            {
                if let Value::Object(extra) = chosen {
                    merged.extend(extra);
                }
                return Value::Object(merged);
            }
            return chosen;
        }
    }
    let kind = match &schema["type"] {
        Value::Array(kinds) => kinds.iter().find(|kind| *kind != "null").cloned(),
        other => Some(other.clone()),
    };
    match kind.as_ref().and_then(Value::as_str) {
        Some("string") if schema["format"] == "uuid" => json!(id),
        Some("string") => json!("x"),
        Some("integer" | "number") => json!(1),
        Some("boolean") => json!(false),
        Some("array") => json!([]),
        Some("object") | None => sample_object(schema, root, id),
        Some(_) => Value::Null,
    }
}

fn sample_object(schema: &Value, root: &Value, id: Uuid) -> Value {
    let mut object = serde_json::Map::new();
    let required = schema["required"].as_array().cloned().unwrap_or_default();
    for name in required.iter().filter_map(Value::as_str) {
        object.insert(
            name.to_owned(),
            sample(&schema["properties"][name], root, id),
        );
    }
    Value::Object(object)
}

#[sqlx::test]
async fn every_operation_off_the_positive_list_refuses_guests(pool: PgPool) {
    let w = world(&pool).await;
    let appointment_guest = appointment_guest(&pool, &w, w.probe, "Anna").await;
    let (team_guest, _) = team_guest(&pool, &w, w.choir, "Bea").await;
    let mut checked = 0;
    for registration in chronos_core::registered_operations() {
        if POSITIVE_LIST.contains(&registration.name) {
            continue;
        }
        let schema = (registration.params_schema)();
        let params = sample(&schema, &schema, w.probe);
        for guest in [&appointment_guest, &team_guest] {
            let result = call(&pool, guest, registration.name, params.clone()).await;
            let code = result.as_ref().err().map(|error| error.code);
            assert_eq!(
                code,
                Some(ErrorCode::NotFound),
                "{} must refuse guests, got {result:?}",
                registration.name
            );
        }
        checked += 1;
    }
    assert!(checked > 20, "only {checked} operations were checked");
    for name in POSITIVE_LIST {
        assert!(chronos_core::registered_operations().any(|r| r.name == name));
    }
}

#[sqlx::test]
async fn a_revoked_guest_keeps_the_answer_in_the_summary(pool: PgPool) {
    let w = world(&pool).await;
    let link = link(&pool, &w, InviteLinkTarget::Appointment(w.probe)).await;
    let guest = guest_of(&pool, &link, "Anna").await;
    call(
        &pool,
        &guest,
        "response.set",
        json!({ "appointment_id": w.probe, "status": "accepted" }),
    )
    .await
    .unwrap();
    revoke(&pool, &link).await;
    let (other, _) = team_guest(&pool, &w, w.choir, "Bea").await;

    let summary = call(
        &pool,
        &other,
        "response.summary",
        json!({ "appointment_id": w.probe }),
    )
    .await
    .unwrap();
    assert_eq!(summary["accepted"]["people"][0]["display_name"], "Anna");
    assert_eq!(summary["open"]["count"], 0);
}

#[sqlx::test]
async fn no_guest_response_shows_an_email_address_or_delivery_target(pool: PgPool) {
    let w = world(&pool).await;
    let other: Uuid = sqlx::query_scalar(
        "INSERT INTO person (kind, display_name) VALUES ('person', 'Carl') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(other)
        .bind(w.choir)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE person SET notify_email = 'carl@example.org', notify_email_confirmed_at = now() WHERE id = $1")
        .bind(other)
        .execute(&pool)
        .await
        .unwrap();
    let guest = appointment_guest(&pool, &w, w.probe, "Anna").await;

    let mut seen = String::new();
    for (name, params) in [
        ("appointment.get", json!({ "id": w.probe })),
        ("appointment.list", json!({})),
        ("team.list", json!({})),
        ("response.summary", json!({ "appointment_id": w.probe })),
    ] {
        seen += &call(&pool, &guest, name, params).await.unwrap().to_string();
    }
    assert!(!seen.contains("carl@example.org"));
    assert!(!seen.contains("notify_email"));
    assert!(!seen.contains("endpoint"));
    assert!(seen.contains("Carl"));
}

#[sqlx::test]
async fn test_guests_without_link_stay_refused(pool: PgPool) {
    let w = world(&pool).await;
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    not_found(call(&pool, &guest, "appointment.get", json!({ "id": w.probe })).await);
}

//! Gast-Sitzung über HTTP (#448) gegen echtes PostgreSQL: `POST /guest/session`, `/guest/return`
//! und `/guest/return-link`, das Gast-Cookie bei Operationsaufrufen, Nichtunterscheidbarkeit
//! ungültiger Token und der Log. Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use chronos_adapters::identity::OidcClient;
use chronos_adapters::identity::mock::MockIdentityService;
use chronos_core::guest::GuestStore;
use chronos_core::invite_links::{InviteLink, InviteLinkTarget, find_valid};
use chronos_core::invite_token::InviteToken;
use chronos_core::session::{KEY_LEN, SessionKeys, SessionStore};
use chronos_core::time::Timestamp;
use chronos_core::{
    Context, Environment, Error, Frame, Mode, Operation, Scope, register_operation,
};
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
};
use chronos_domain::teams::{TeamId, create_team};
use chronos_web::Instance;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracing::instrument::WithSubscriber;
use uuid::Uuid;

const PUBLIC_URL: &str = "https://chronos.test";
const GUEST_COOKIE: &str = "__Host-chronos_guest";
const THIRTY_DAYS: u64 = 30 * 24 * 3600;

#[derive(Debug, Deserialize, Serialize, chronos_core::schema::JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
struct ProbeParams {}

#[derive(Debug, Deserialize, Serialize, chronos_core::schema::JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
struct Probed {
    reached: bool,
    caller: String,
}

struct ParticipantProbe;

impl Operation for ParticipantProbe {
    type Params = ProbeParams;
    type Output = Probed;
    const NAME: &'static str = "guest_probe.participant";
    const DESCRIPTION: &'static str = "Test operation open to every person and guest.";
    const MODE: Mode = Mode::Read;

    fn scope(_params: &ProbeParams) -> Scope {
        Scope::Participant
    }

    async fn run(ctx: &mut Context<'_>, _params: ProbeParams) -> Result<Probed, Error> {
        Ok(Probed {
            reached: true,
            caller: ctx.principal().kind().as_db().to_owned(),
        })
    }
}
register_operation!(ParticipantProbe);

struct World {
    pool: PgPool,
    app: Router,
    parent: TeamId,
    child: TeamId,
    appointment: AppointmentId,
    creator: Uuid,
    sessions: SessionStore,
    _mock: MockIdentityService,
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    /// Die Antwort ohne die Korrelations-ID, die je Antwort neu entsteht.
    fn comparable(&self) -> (StatusCode, Value) {
        let mut body = self.json();
        body.as_object_mut().unwrap().remove("correlation_id");
        (self.status, body)
    }

    fn set_cookie(&self) -> Option<String> {
        self.headers
            .get(header::SET_COOKIE)
            .map(|value| value.to_str().unwrap().to_owned())
    }

    /// `name=wert` des gesetzten Gast-Cookies, so wie ein Browser es zurückschickt.
    fn cookie_pair(&self) -> String {
        let set = self.set_cookie().expect("a Set-Cookie header");
        set.split(';').next().unwrap().to_owned()
    }
}

impl World {
    async fn new(pool: PgPool) -> Self {
        Self::with_environment(pool, Environment::Production).await
    }

    async fn with_environment(pool: PgPool, environment: Environment) -> Self {
        let mock = MockIdentityService::start().await;
        let keys = SessionKeys::new("k1", [("k1".to_owned(), [7; KEY_LEN])]).unwrap();
        let auth = chronos_web::Auth::new(
            PUBLIC_URL,
            OidcClient::new(mock.config()).unwrap(),
            SessionStore::new(pool.clone(), keys.clone()),
            keys.clone(),
        )
        .unwrap();
        let app = chronos_web::router(
            Path::new("/nonexistent-frontend"),
            Frame::new(pool.clone(), environment),
            Some(auth),
            GuestStore::new(pool.clone()),
            Instance::default(),
        );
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
        let creator: Uuid =
            sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        drop(conn);
        Self {
            pool: pool.clone(),
            app,
            parent,
            child,
            appointment,
            creator,
            sessions: SessionStore::new(pool, keys),
            _mock: mock,
        }
    }

    async fn link(&self, target: InviteLinkTarget) -> (InviteLink, InviteToken) {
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
        .bind(self.creator)
        .execute(&self.pool)
        .await
        .unwrap();
        let mut conn = self.pool.acquire().await.unwrap();
        let link = find_valid(&mut conn, &token).await.unwrap().unwrap();
        (link, token)
    }

    async fn appointment_link(&self) -> (InviteLink, InviteToken) {
        self.link(InviteLinkTarget::Appointment(self.appointment.uuid()))
            .await
    }

    async fn team_link(&self, team: TeamId) -> (InviteLink, InviteToken) {
        self.link(InviteLinkTarget::Team(team.uuid())).await
    }

    async fn revoke(&self, link: &InviteLink) {
        sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
            .bind(link.id.uuid())
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn send(
        &self,
        path: &str,
        body: &Value,
        origin: Option<&str>,
        cookie: Option<&str>,
    ) -> Reply {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let response = self
            .app
            .clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        Reply {
            status,
            headers,
            body: body.to_vec(),
        }
    }

    async fn post(&self, path: &str, body: Value, cookie: Option<&str>) -> Reply {
        self.send(path, &body, Some(PUBLIC_URL), cookie).await
    }

    async fn session(
        &self,
        token: &InviteToken,
        name: Option<&str>,
        cookie: Option<&str>,
    ) -> Reply {
        let mut body = json!({ "token": token.as_str() });
        if let Some(name) = name {
            body["name"] = json!(name);
        }
        self.post("/guest/session", body, cookie).await
    }

    async fn probe(&self, cookie: Option<&str>) -> Reply {
        self.post(
            "/api/v1/operations/guest_probe.participant",
            json!({}),
            cookie,
        )
        .await
    }
}

#[sqlx::test]
async fn a_valid_link_without_name_asks_for_the_name_and_shows_only_the_title(pool: PgPool) {
    let w = World::new(pool).await;
    let cases = [
        (w.appointment_link().await.1, "appointment", "Probe", true),
        (w.team_link(w.parent).await.1, "team", "Chor", false),
        (w.team_link(w.child).await.1, "team", "Sopran", true),
    ];
    for (token, kind, title, guests_only) in cases {
        let reply = w.session(&token, None, None).await;

        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
        assert!(reply.set_cookie().is_none());
        assert_eq!(
            reply.json(),
            json!({ "state": "needs_name", "kind": kind, "title": title, "guests_only": guests_only })
        );
    }
    let guests: i64 = sqlx::query_scalar("SELECT count(*) FROM guest")
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(guests, 0);
}

#[sqlx::test]
async fn joining_sets_the_guest_cookie_and_shows_the_return_token_once(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;

    let reply = w.session(&token, Some("Anna"), None).await;

    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.json();
    assert_eq!(body["state"], "ready");
    assert!(body["return_token"].as_str().is_some_and(|t| t.len() >= 43));
    let set = reply.set_cookie().unwrap();
    let mut parts = set.split("; ");
    assert!(
        parts
            .next()
            .unwrap()
            .starts_with(&format!("{GUEST_COOKIE}="))
    );
    let max_age: u64 = parts
        .next()
        .unwrap()
        .strip_prefix("Max-Age=")
        .unwrap()
        .parse()
        .unwrap();
    assert!(max_age > THIRTY_DAYS, "{max_age}");
    let attributes: Vec<_> = parts.collect();
    assert_eq!(attributes, ["Path=/", "Secure", "HttpOnly", "SameSite=Lax"]);

    let again = w.session(&token, None, Some(&reply.cookie_pair())).await;
    assert_eq!(again.json(), json!({ "state": "ready" }));
    assert!(again.set_cookie().is_none());
}

#[sqlx::test]
async fn a_team_link_makes_a_member_of_exactly_that_team(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.team_link(w.child).await;

    let reply = w.session(&token, Some("Bea"), None).await;

    assert_eq!(reply.json()["state"], "ready");
    let teams: Vec<Uuid> = sqlx::query_scalar(
        "SELECT m.team_id FROM membership m JOIN person p ON p.id = m.person_id \
         WHERE p.kind = 'guest'",
    )
    .fetch_all(&w.pool)
    .await
    .unwrap();
    assert_eq!(teams, [w.child.uuid()]);
    let max_age = reply
        .set_cookie()
        .unwrap()
        .split("; ")
        .nth(1)
        .and_then(|part| part.strip_prefix("Max-Age=").map(str::to_owned))
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(
        (THIRTY_DAYS - 60..=THIRTY_DAYS).contains(&max_age),
        "{max_age}"
    );
}

#[sqlx::test]
async fn a_cookie_of_another_link_does_not_count(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, first) = w.appointment_link().await;
    let (_, second) = w.team_link(w.parent).await;
    let joined = w.session(&first, Some("Anna"), None).await;

    let reply = w.session(&second, None, Some(&joined.cookie_pair())).await;

    assert_eq!(reply.json()["state"], "needs_name");
}

#[sqlx::test]
async fn an_invalid_name_is_a_validation_error_and_creates_no_guest(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;

    let reply = w.session(&token, Some("   "), None).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["code"], "validation_error");
    assert_eq!(reply.json()["params"]["field"], "name");
    assert!(reply.set_cookie().is_none());
}

#[sqlx::test]
async fn wrong_revoked_and_expired_tokens_cannot_be_told_apart(pool: PgPool) {
    let w = World::new(pool).await;
    let (revoked, revoked_token) = w.team_link(w.parent).await;
    w.revoke(&revoked).await;
    let (expired, expired_token) = w.team_link(w.parent).await;
    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(expired.id.uuid())
        .execute(&w.pool)
        .await
        .unwrap();
    let (_, deleted_token) = w.appointment_link().await;
    sqlx::query("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1")
        .bind(w.appointment.uuid())
        .execute(&w.pool)
        .await
        .unwrap();
    let unknown = InviteToken::generate().unwrap();

    let mut replies = Vec::new();
    for token in [&unknown, &revoked_token, &expired_token, &deleted_token] {
        for name in [None, Some("Anna")] {
            replies.push(w.session(token, name, None).await);
        }
    }

    let expected = replies[0].comparable();
    assert_eq!(expected.0, StatusCode::NOT_FOUND);
    assert_eq!(expected.1["code"], "not_found");
    for reply in &replies {
        assert_eq!(reply.comparable(), expected);
        assert!(reply.set_cookie().is_none());
    }
    let guests: i64 = sqlx::query_scalar("SELECT count(*) FROM guest")
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(guests, 0);
}

#[sqlx::test]
async fn a_guest_calls_operations_until_the_link_is_revoked(pool: PgPool) {
    let w = World::new(pool).await;
    let (link, token) = w.appointment_link().await;
    let cookie = w.session(&token, Some("Anna"), None).await.cookie_pair();

    let allowed = w.probe(Some(&cookie)).await;
    assert_eq!(allowed.status, StatusCode::OK, "{:?}", allowed.json());
    assert_eq!(
        allowed.json(),
        json!({ "reached": true, "caller": "guest" })
    );

    w.revoke(&link).await;
    let after = w.probe(Some(&cookie)).await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
    assert_eq!(after.json()["code"], "unauthenticated");
}

#[sqlx::test]
async fn a_revoked_team_link_ends_its_guests_but_not_other_links(pool: PgPool) {
    let w = World::new(pool).await;
    let (team_link, team_token) = w.team_link(w.parent).await;
    let (_, appointment_token) = w.appointment_link().await;
    let team_cookie = w
        .session(&team_token, Some("Bea"), None)
        .await
        .cookie_pair();
    let other_cookie = w
        .session(&appointment_token, Some("Cem"), None)
        .await
        .cookie_pair();

    w.revoke(&team_link).await;

    assert_eq!(
        w.probe(Some(&team_cookie)).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(w.probe(Some(&other_cookie)).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn an_unknown_guest_cookie_never_falls_back_to_the_test_principal(pool: PgPool) {
    let w = World::with_environment(pool, Environment::Test).await;

    let without = w.probe(None).await;
    let with_bad_cookie = w.probe(Some(&format!("{GUEST_COOKIE}=not-a-token"))).await;

    assert_eq!(without.status, StatusCode::OK);
    assert_eq!(with_bad_cookie.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn the_return_token_gives_a_new_cookie_and_retires_the_old_one(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let joined = w.session(&token, Some("Anna"), None).await;
    let old_cookie = joined.cookie_pair();
    let return_token = joined.json()["return_token"].as_str().unwrap().to_owned();

    let reply = w
        .post(
            "/guest/return",
            json!({ "return_token": return_token }),
            None,
        )
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({ "state": "ready" }));
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
    let set = reply.set_cookie().unwrap();
    assert!(
        set.ends_with("Path=/; Secure; HttpOnly; SameSite=Lax"),
        "{set}"
    );
    assert_ne!(reply.cookie_pair(), old_cookie);
    assert_eq!(
        w.probe(Some(&reply.cookie_pair())).await.status,
        StatusCode::OK
    );
    assert_eq!(
        w.probe(Some(&old_cookie)).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn a_return_token_fails_like_an_unknown_one_after_revocation(pool: PgPool) {
    let w = World::new(pool).await;
    let (link, token) = w.team_link(w.parent).await;
    let return_token = w.session(&token, Some("Bea"), None).await.json()["return_token"]
        .as_str()
        .unwrap()
        .to_owned();
    w.revoke(&link).await;

    let revoked = w
        .post(
            "/guest/return",
            json!({ "return_token": return_token }),
            None,
        )
        .await;
    let unknown = w
        .post("/guest/return", json!({ "return_token": "nope" }), None)
        .await;

    assert_eq!(revoked.status, StatusCode::NOT_FOUND);
    assert_eq!(revoked.comparable(), unknown.comparable());
    assert!(revoked.set_cookie().is_none());
}

#[sqlx::test]
async fn the_return_link_rotates_and_needs_a_guest_cookie(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let joined = w.session(&token, Some("Anna"), None).await;
    let cookie = joined.cookie_pair();
    let first = joined.json()["return_token"].as_str().unwrap().to_owned();

    let rotated = w.post("/guest/return-link", json!({}), Some(&cookie)).await;

    assert_eq!(rotated.status, StatusCode::OK);
    assert_eq!(rotated.headers[header::CACHE_CONTROL], "no-store");
    let second = rotated.json()["return_token"].as_str().unwrap().to_owned();
    assert_ne!(first, second);
    let old = w
        .post("/guest/return", json!({ "return_token": first }), None)
        .await;
    assert_eq!(old.status, StatusCode::NOT_FOUND);
    let new = w
        .post("/guest/return", json!({ "return_token": second }), None)
        .await;
    assert_eq!(new.status, StatusCode::OK);

    for cookie in [None, Some(format!("{GUEST_COOKIE}=unknown"))] {
        let denied = w
            .post("/guest/return-link", json!({}), cookie.as_deref())
            .await;
        assert_eq!(denied.status, StatusCode::UNAUTHORIZED);
        assert_eq!(denied.json()["code"], "unauthenticated");
    }
}

#[sqlx::test]
async fn unsafe_requests_need_the_public_origin(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let joined = w.session(&token, Some("Anna"), None).await;
    let cookie = joined.cookie_pair();
    let bodies = [
        (
            "/guest/session",
            json!({ "token": token.as_str(), "name": "Eve" }),
        ),
        ("/guest/return", json!({ "return_token": "x" })),
        ("/guest/return-link", json!({})),
    ];
    for (path, body) in &bodies {
        for origin in [None, Some("https://evil.example")] {
            let reply = w.send(path, body, origin, Some(&cookie)).await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{path} {origin:?}");
            assert_eq!(reply.json()["code"], "invalid_origin");
            assert!(reply.set_cookie().is_none());
        }
    }
    let guests: i64 = sqlx::query_scalar("SELECT count(*) FROM guest")
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(guests, 1);
}

#[sqlx::test]
async fn malformed_bodies_and_other_methods_use_the_error_format(pool: PgPool) {
    let w = World::new(pool).await;

    let malformed = w
        .post("/guest/session", json!({ "name": "Anna" }), None)
        .await;
    assert_eq!(malformed.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(malformed.json()["code"], "invalid_params");

    let response = w
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/guest/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[sqlx::test]
async fn neither_tokens_nor_names_reach_the_log(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(buffer.clone())
        .finish();
    let name = "Quirin Geheimname";

    let secrets = async {
        let joined = w.session(&token, Some(name), None).await;
        let cookie = joined.cookie_pair();
        let return_token = joined.json()["return_token"].as_str().unwrap().to_owned();
        let rotated = w.post("/guest/return-link", json!({}), Some(&cookie)).await;
        let second = rotated.json()["return_token"].as_str().unwrap().to_owned();
        w.post("/guest/return", json!({ "return_token": second }), None)
            .await;
        w.post(
            "/guest/return",
            json!({ "return_token": "ungueltig-xyz" }),
            None,
        )
        .await;
        w.session(&InviteToken::from_fragment("falsch-abc"), Some(name), None)
            .await;
        w.probe(Some(&cookie)).await;
        [
            token.as_str().to_owned(),
            cookie.split_once('=').unwrap().1.to_owned(),
            return_token,
            second,
            "ungueltig-xyz".to_owned(),
            "falsch-abc".to_owned(),
            name.to_owned(),
            "Geheimname".to_owned(),
        ]
    }
    .with_subscriber(subscriber)
    .await;

    let log = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    for secret in secrets {
        assert!(!log.contains(&secret), "{secret} in {log}");
    }
}

/// `name=wert` eines Sitzungs-Cookies für eine angemeldete Person.
async fn session_cookie(w: &World) -> String {
    let token = w
        .sessions
        .sign_in(
            "subject-1",
            Some("Dora"),
            false,
            Some("sid-1"),
            "refresh",
            None,
            std::time::SystemTime::now(),
        )
        .await
        .unwrap();
    format!("__Host-chronos_session={}", token.as_str())
}

#[sqlx::test]
async fn in_test_mode_a_valid_guest_cookie_is_the_guest_not_the_test_principal(pool: PgPool) {
    let w = World::with_environment(pool, Environment::Test).await;
    let (_, token) = w.appointment_link().await;
    let cookie = w.session(&token, Some("Anna"), None).await.cookie_pair();

    let as_guest = w.probe(Some(&cookie)).await;
    let as_test_principal = w.probe(None).await;

    assert_eq!(as_guest.json()["caller"], "guest");
    assert_eq!(as_test_principal.json()["caller"], "person");
}

#[sqlx::test]
async fn the_session_cookie_of_a_person_wins_over_a_guest_cookie(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let guest = w.session(&token, Some("Anna"), None).await.cookie_pair();
    let person = session_cookie(&w).await;

    let reply = w.probe(Some(&format!("{guest}; {person}"))).await;

    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    assert_eq!(reply.json()["caller"], "person");
}

#[sqlx::test]
async fn an_unknown_session_cookie_is_unauthenticated_unless_a_guest_cookie_is_valid(pool: PgPool) {
    let w = World::new(pool).await;
    let (_, token) = w.appointment_link().await;
    let guest = w.session(&token, Some("Anna"), None).await.cookie_pair();
    let stale = "__Host-chronos_session=unknown-token";

    let alone = w.probe(Some(stale)).await;
    let with_guest = w.probe(Some(&format!("{stale}; {guest}"))).await;

    assert_eq!(alone.status, StatusCode::UNAUTHORIZED);
    assert_eq!(with_guest.status, StatusCode::OK);
    assert_eq!(with_guest.json()["caller"], "guest");
}

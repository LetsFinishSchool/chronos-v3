//! Tests des Operationsrahmens (ADR-005, ADR-009) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` und `DATABASE_URL`.

mod beispiel;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{
    ActorKind, Environment, ErrorCode, Frame, Principal, Run, registered_operations,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use beispiel::SETUP_SQL;

async fn setup(pool: &PgPool) -> (Frame, Principal) {
    sqlx::query(SETUP_SQL).execute(pool).await.unwrap();
    let frame = Frame::new(pool.clone(), Environment::Test);
    let principal = frame.test_principal().await.unwrap();
    (frame, principal)
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "example_note" => "SELECT count(*) FROM example_note",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        "person" => "SELECT count(*) FROM person WHERE kind <> 'rule'",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

fn create_params(owner: Principal) -> Value {
    json!({ "owner": owner.id(), "text": "Hello" })
}

/// Ruft eine Operation über den HTTP-Endpunkt auf; die Anfragen berühren keine Dateien der
/// Oberfläche.
async fn call_over_http(frame: Frame, name: &str) -> (StatusCode, Value) {
    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        frame,
        None,
        // Der Aufruf trägt kein Gast-Cookie; der Speicher wird nie befragt.
        chronos_core::guest::GuestStore::new(
            chronos_core::db::connect_lazy("postgres://unused@localhost/unused").unwrap(),
        ),
        chronos_web::Instance::default(),
    );
    let request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/operations/{name}"))
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

mod operationsrahmen {
    use super::*;

    #[sqlx::test]
    async fn change_history_and_event_share_one_transaction(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;
        let correlation_id = Uuid::new_v4();

        let outcome = frame
            .execute(
                &principal,
                "notes.create",
                create_params(principal),
                correlation_id,
                Run::Apply,
            )
            .await
            .unwrap();

        assert!(outcome.applied);
        let note_id: Uuid = serde_json::from_value(outcome.result["id"].clone()).unwrap();
        assert_eq!(count(&pool, "example_note").await, 1);

        let history: (Uuid, String, String, Uuid, Uuid, Option<Uuid>) = sqlx::query_as(
            "SELECT actor, action, object_kind, object_id, correlation_id, bundle_id \
                 FROM history",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            history,
            (
                principal.id().uuid(),
                "notes.create".to_owned(),
                "note".to_owned(),
                note_id,
                correlation_id,
                None,
            )
        );

        let event: (String, Value, Uuid, Uuid) =
            sqlx::query_as("SELECT event, payload, actor, correlation_id FROM outbox")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            event,
            (
                "note.created".to_owned(),
                json!({ "id": note_id }),
                principal.id().uuid(),
                correlation_id,
            )
        );
    }

    #[sqlx::test]
    async fn rule_principal_writes_history_and_outbox_as_the_rule(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;
        let note = frame
            .execute(
                &principal,
                "notes.create",
                create_params(principal),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();
        let note_id: Uuid = serde_json::from_value(note.result["id"].clone()).unwrap();
        let rule = frame.rule_principal();
        let correlation_id = Uuid::new_v4();

        let outcome = frame
            .execute(&rule, "notes.purge", json!({}), correlation_id, Run::Apply)
            .await
            .unwrap();

        assert_eq!(outcome.result, json!({ "purged": 1 }));
        assert_eq!(count(&pool, "example_note").await, 0);
        let history: (Uuid, String, Uuid, Uuid) = sqlx::query_as(
            "SELECT actor, action, object_id, correlation_id FROM history \
             WHERE action = 'notes.purge'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            history,
            (
                rule.id().uuid(),
                "notes.purge".to_owned(),
                note_id,
                correlation_id
            )
        );
        let event_actor: Uuid =
            sqlx::query_scalar("SELECT actor FROM outbox WHERE event = 'notes.purged'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(event_actor, rule.id().uuid());
    }

    #[sqlx::test]
    async fn the_rule_has_exactly_one_person_row_of_kind_rule(pool: PgPool) {
        let frame = Frame::new(pool.clone(), Environment::Production);
        let rule = frame.rule_principal();

        let kinds: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, kind FROM person WHERE kind = 'rule'")
                .fetch_all(&pool)
                .await
                .unwrap();

        assert_eq!(kinds, vec![(rule.id().uuid(), "rule".to_owned())]);
        assert_eq!(rule.kind(), ActorKind::Rule);
        assert_eq!(ActorKind::Rule.as_db(), "rule");
    }

    #[sqlx::test]
    async fn person_kind_still_rejects_unknown_values(pool: PgPool) {
        let error = sqlx::query("INSERT INTO person (kind) VALUES ('assistant')")
            .execute(&pool)
            .await
            .unwrap_err();

        let sqlx::Error::Database(error) = error else {
            panic!("expected a database error, got {error:?}");
        };
        assert_eq!(error.code().as_deref(), Some("23514"));
    }

    #[sqlx::test]
    async fn rule_principal_works_in_production(pool: PgPool) {
        sqlx::query(SETUP_SQL).execute(&pool).await.unwrap();
        let production = Frame::new(pool.clone(), Environment::Production);

        let outcome = production
            .execute(
                &production.rule_principal(),
                "notes.purge",
                json!({}),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();

        assert!(outcome.applied);
    }

    #[sqlx::test]
    async fn rule_scope_refuses_persons_and_guests(pool: PgPool) {
        let (frame, person) = setup(&pool).await;
        let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
        frame
            .execute(
                &person,
                "notes.create",
                create_params(person),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();
        let history_before = count(&pool, "history").await;

        for actor in [person, guest] {
            let error = frame
                .execute(&actor, "notes.purge", json!({}), Uuid::new_v4(), Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error.code, ErrorCode::NotFound);
        }

        assert_eq!(count(&pool, "example_note").await, 1);
        assert_eq!(count(&pool, "history").await, history_before);
    }

    #[sqlx::test]
    async fn rule_operation_cannot_be_run_over_http(pool: PgPool) {
        let (frame, person) = setup(&pool).await;
        frame
            .execute(
                &person,
                "notes.create",
                create_params(person),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();
        let history_before = count(&pool, "history").await;

        // Im Testmodus ruft HTTP als Test-Principal auf (eine Person); ohne Testmodus und
        // ohne Sitzung ist der Aufruf nicht angemeldet. Beides erreicht die Operation nicht.
        let as_person = call_over_http(frame, "notes.purge").await;
        let anonymous = call_over_http(
            Frame::new(pool.clone(), Environment::Production),
            "notes.purge",
        )
        .await;

        assert_eq!(as_person.0, StatusCode::NOT_FOUND);
        assert_eq!(as_person.1["code"], "not_found");
        assert_eq!(anonymous.0, StatusCode::UNAUTHORIZED);
        assert_eq!(count(&pool, "example_note").await, 1);
        assert_eq!(count(&pool, "history").await, history_before);
    }

    #[sqlx::test]
    async fn operator_scope_answers_operators_and_hides_the_rest(pool: PgPool) {
        let (frame, person) = setup(&pool).await;
        let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
        let operator = frame.test_operator().await.unwrap();
        assert!(operator.is_operator());
        frame
            .execute(
                &person,
                "notes.create",
                create_params(person),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();

        let outcome = frame
            .execute(
                &operator,
                "notes.count",
                json!({}),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();
        assert_eq!(outcome.result, json!({ "count": 1 }));

        for actor in [person, guest, frame.rule_principal()] {
            let error = frame
                .execute(&actor, "notes.count", json!({}), Uuid::new_v4(), Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error.code, ErrorCode::NotFound);
        }
    }

    #[sqlx::test]
    async fn test_operator_is_created_on_demand_with_a_fixed_id(pool: PgPool) {
        let (frame, _) = setup(&pool).await;
        let before = count(&pool, "person").await;

        let first = frame.test_operator().await.unwrap();
        let second = frame.test_operator().await.unwrap();

        assert_eq!(first, second);
        assert_eq!(first.id().uuid(), Uuid::from_u128(3));
        assert_eq!(first.kind(), ActorKind::Person);
        assert_eq!(count(&pool, "person").await, before + 1);
    }

    #[sqlx::test]
    async fn history_stores_no_previous_state(pool: PgPool) {
        let columns: Vec<String> = sqlx::query_scalar(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema = current_schema() AND table_name = 'history'",
        )
        .fetch_all(&pool)
        .await
        .unwrap();

        assert!(!columns.is_empty(), "table history not found");
        assert!(
            !columns.iter().any(|name| name == "previous_state"),
            "history still has previous_state: {columns:?}"
        );
    }

    #[sqlx::test]
    async fn history_has_indexes_for_objects_and_bundles(pool: PgPool) {
        let definitions: Vec<(String, String)> = sqlx::query_as(
            "SELECT indexname::text, indexdef FROM pg_indexes \
             WHERE schemaname = current_schema() AND tablename = 'history'",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let definition = |name: &str| {
            definitions
                .iter()
                .find(|(index, _)| index == name)
                .map(|(_, definition)| definition.as_str())
                .unwrap_or_else(|| panic!("index {name} missing: {definitions:?}"))
        };

        assert!(definition("history_object_idx").ends_with("(object_kind, object_id, id)"));
        assert!(
            definition("history_bundle_idx").ends_with("(bundle_id) WHERE (bundle_id IS NOT NULL)")
        );
    }

    #[sqlx::test]
    async fn failure_after_writes_leaves_nothing_behind(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;

        let error = frame
            .execute(
                &principal,
                "notes.create_then_fail",
                create_params(principal),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();

        assert_eq!(error.code, ErrorCode::Database);
        assert_eq!(count(&pool, "example_note").await, 0);
        assert_eq!(count(&pool, "history").await, 0);
        assert_eq!(count(&pool, "outbox").await, 0);
    }

    #[sqlx::test]
    async fn failure_while_writing_history_rolls_back_the_change(pool: PgPool) {
        let (frame, _) = setup(&pool).await;
        // Ohne Zeile in `person` verletzt der Verlauf den Fremdschlüssel.
        let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
        sqlx::query("DELETE FROM person WHERE id = $1")
            .bind(stranger.id().uuid())
            .execute(&pool)
            .await
            .unwrap();

        let error = frame
            .execute(
                &stranger,
                "notes.create",
                create_params(stranger),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();

        assert_eq!(error.code, ErrorCode::Database);
        assert_eq!(count(&pool, "example_note").await, 0);
        assert_eq!(count(&pool, "outbox").await, 0);
    }

    #[sqlx::test]
    async fn dry_run_returns_the_change_list_and_writes_nothing(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;

        let outcome = frame
            .execute(
                &principal,
                "notes.create",
                create_params(principal),
                Uuid::new_v4(),
                Run::DryRun,
            )
            .await
            .unwrap();

        assert!(!outcome.applied);
        assert_eq!(outcome.changes.len(), 1);
        assert_eq!(outcome.changes[0].action, "notes.create");
        assert_eq!(
            outcome.changes[0].new_state,
            Some(json!({ "text": "Hello" }))
        );
        assert_eq!(outcome.events.len(), 1);
        assert_eq!(count(&pool, "example_note").await, 0);
        assert_eq!(count(&pool, "history").await, 0);
        assert_eq!(count(&pool, "outbox").await, 0);
    }

    #[sqlx::test]
    async fn dry_run_fails_like_apply_when_the_actor_has_no_person_row(pool: PgPool) {
        let (frame, _) = setup(&pool).await;
        let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
        sqlx::query("DELETE FROM person WHERE id = $1")
            .bind(stranger.id().uuid())
            .execute(&pool)
            .await
            .unwrap();

        let error = frame
            .execute(
                &stranger,
                "notes.create",
                create_params(stranger),
                Uuid::new_v4(),
                Run::DryRun,
            )
            .await
            .unwrap_err();

        assert_eq!(error.code, ErrorCode::Database);
        assert_eq!(error.params["sqlstate"], "23503");
    }

    #[sqlx::test]
    async fn out_of_scope_looks_like_a_missing_object(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;
        let other = frame.test_actor(ActorKind::Person).await.unwrap();
        let foreign_note = Uuid::new_v4();
        sqlx::query("INSERT INTO example_note (id, owner, text) VALUES ($1, $2, 'secret')")
            .bind(foreign_note)
            .bind(other.id().uuid())
            .execute(&pool)
            .await
            .unwrap();

        let read = |owner: Principal, id: Uuid| {
            let frame = frame.clone();
            async move {
                frame
                    .execute(
                        &principal,
                        "notes.read",
                        json!({ "owner": owner.id(), "id": id }),
                        Uuid::new_v4(),
                        Run::Apply,
                    )
                    .await
                    .unwrap_err()
            }
        };

        let foreign_existing = read(other, foreign_note).await;
        let foreign_missing = read(other, Uuid::new_v4()).await;
        let own_missing = read(principal, Uuid::new_v4()).await;

        assert_eq!(foreign_existing.code, ErrorCode::NotFound);
        assert_eq!(foreign_existing, foreign_missing);
        assert_eq!(foreign_existing, own_missing);
    }

    #[sqlx::test]
    async fn read_operation_reads_within_scope(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;
        let created = frame
            .execute(
                &principal,
                "notes.create",
                create_params(principal),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();

        let read = frame
            .execute(
                &principal,
                "notes.read",
                json!({ "owner": principal.id(), "id": created.result["id"] }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap();

        assert_eq!(read.result, json!({ "text": "Hello" }));
        assert!(read.changes.is_empty());
    }

    #[sqlx::test]
    async fn read_operation_cannot_write(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;

        let database_write = frame
            .execute(
                &principal,
                "notes.write_while_reading",
                create_params(principal),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();
        let recorded_change = frame
            .execute(
                &principal,
                "notes.record_while_reading",
                create_params(principal),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();

        assert_eq!(database_write.code, ErrorCode::ReadOnly);
        assert_eq!(recorded_change.code, ErrorCode::ReadOnly);
        assert_eq!(count(&pool, "example_note").await, 0);
    }

    #[sqlx::test]
    async fn unknown_operation_and_bad_params_are_error_codes(pool: PgPool) {
        let (frame, principal) = setup(&pool).await;

        let unknown = frame
            .execute(
                &principal,
                "notes.vanish",
                json!({}),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();
        let invalid = frame
            .execute(
                &principal,
                "notes.create",
                json!({ "owner": "not-a-uuid" }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();

        assert_eq!(unknown.code, ErrorCode::UnknownOperation);
        assert_eq!(unknown.params["operation"], "notes.vanish");
        assert_eq!(invalid.code, ErrorCode::InvalidParams);
        assert_eq!(invalid.params["operation"], "notes.create");
    }

    #[test]
    fn operation_names_are_unique() {
        let mut names: Vec<_> = registered_operations()
            .map(|registration| registration.name)
            .collect();
        let total = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), total);
    }

    #[test]
    fn operation_schema_snapshot() {
        insta::assert_json_snapshot!(Frame::describe());
    }

    #[test]
    fn schema_document_lists_operations_sorted_by_name() {
        let document = Frame::schema_document();

        let operations = document["operations"].as_array().unwrap();
        let names: Vec<_> = operations
            .iter()
            .map(|operation| operation["name"].as_str().unwrap())
            .collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        let create = operations
            .iter()
            .find(|operation| operation["name"] == "notes.create")
            .unwrap();
        assert_eq!(create["mode"], "write");
        assert_eq!(create["params"]["title"], "CreateNote");
        assert_eq!(create["result"]["title"], "NoteCreated");
        assert!(create["description"].is_string());
        assert_eq!(document.as_object().unwrap().len(), 1);
    }

    #[sqlx::test]
    async fn test_principal_is_refused_in_production(pool: PgPool) {
        let production = Frame::new(pool.clone(), Environment::Production);

        let error = production.test_principal().await.unwrap_err();

        assert_eq!(error.code, ErrorCode::TestPrincipalForbidden);
        let actor = production.test_actor(ActorKind::Guest).await.unwrap_err();
        assert_eq!(actor.code, ErrorCode::TestPrincipalForbidden);
        let operator = production.test_operator().await.unwrap_err();
        assert_eq!(operator.code, ErrorCode::TestPrincipalForbidden);
        assert_eq!(count(&pool, "person").await, 0);
    }

    #[test]
    fn only_known_environment_names_parse() {
        assert_eq!(
            Environment::parse("production"),
            Ok(Environment::Production)
        );
        assert!(Environment::parse("prod").is_err());
        assert!(Environment::parse("").is_err());
        assert!(!Environment::Production.allows_test_principal());
    }
}

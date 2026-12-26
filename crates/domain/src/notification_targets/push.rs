//! Operationen für Push-Abos der eigenen Person. Schlüsselmaterial (`p256dh`, `auth`) wird
//! gespeichert, aber nie ausgegeben und nie in den Verlauf geschrieben.

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// Höchstzahl der Abos je Person (ein Gerät oder Browser je Abo).
pub const MAX_SUBSCRIPTIONS_PER_PERSON: i64 = 10;
const ENDPOINT_MAX_CHARS: usize = 2048;
const KEY_MAX_CHARS: usize = 256;
const USER_AGENT_MAX_CHARS: usize = 255;

fn invalid(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

fn key(field: &str, value: &str) -> Result<String, Error> {
    let value = value.trim();
    if value.is_empty() {
        return Err(invalid(field, "empty"));
    }
    if value.chars().count() > KEY_MAX_CHARS {
        return Err(invalid(field, "too_long").with("max", KEY_MAX_CHARS.to_string()));
    }
    Ok(value.to_owned())
}

fn endpoint(value: &str) -> Result<String, Error> {
    let value = value.trim();
    if value.is_empty() {
        return Err(invalid("endpoint", "empty"));
    }
    if value.chars().count() > ENDPOINT_MAX_CHARS {
        return Err(invalid("endpoint", "too_long").with("max", ENDPOINT_MAX_CHARS.to_string()));
    }
    if !value.starts_with("https://") || value.len() == "https://".len() {
        return Err(invalid("endpoint", "not_https"));
    }
    Ok(value.to_owned())
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AddPushSubscription {
    /// Push service URL of the subscription; must start with `https://`.
    pub endpoint: String,
    /// Public key of the subscription (base64url).
    pub p256dh: String,
    /// Authentication secret of the subscription (base64url).
    pub auth: String,
    /// User agent of the browser, shown to the person to tell devices apart.
    #[serde(default)]
    pub user_agent: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PushSubscriptionAdded {
    /// Identifier of the stored subscription; unchanged when an existing one was updated.
    pub id: Uuid,
}

/// Speichert ein Abo für `person` mit Grenze und Besitzprüfung. Gemeinsam für
/// `push_subscription.add` und `guest.push_subscription_add`; `action` ist der Name im Verlauf.
pub(super) async fn add(
    ctx: &mut Context<'_>,
    person: PersonId,
    action: &str,
    params: AddPushSubscription,
) -> Result<PushSubscriptionAdded, Error> {
    let endpoint = endpoint(&params.endpoint)?;
    let p256dh = key("p256dh", &params.p256dh)?;
    let auth = key("auth", &params.auth)?;
    let user_agent: String = params
        .user_agent
        .chars()
        .take(USER_AGENT_MAX_CHARS)
        .collect();

    // Die Personenzeile serialisiert gleichzeitige Aufrufe derselben Person, damit die
    // Grenze nicht durch zwei parallele `add` überschritten wird.
    sqlx::query!(
        "SELECT id FROM person WHERE id = $1 FOR UPDATE",
        person.uuid()
    )
    .fetch_one(ctx.db())
    .await?;
    let known = sqlx::query_scalar!(
        r#"SELECT count(*) > 0 AS "known!" FROM push_subscription WHERE endpoint = $1 AND person = $2"#,
        endpoint,
        person.uuid()
    )
    .fetch_one(ctx.db())
    .await?;
    if !known {
        let count = sqlx::query_scalar!(
            r#"SELECT count(*) AS "count!" FROM push_subscription WHERE person = $1"#,
            person.uuid()
        )
        .fetch_one(ctx.db())
        .await?;
        if count >= MAX_SUBSCRIPTIONS_PER_PERSON {
            return Err(invalid("endpoint", "limit_reached")
                .with("max", MAX_SUBSCRIPTIONS_PER_PERSON.to_string()));
        }
    }
    // Der Unique-Index auf `endpoint` entscheidet auch zwischen zwei Personen: Wer
    // zweiter kommt, aktualisiert nichts und bekommt keine Zeile zurück.
    let id = sqlx::query_scalar!(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth, user_agent) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (endpoint) DO UPDATE \
         SET p256dh = EXCLUDED.p256dh, auth = EXCLUDED.auth, user_agent = EXCLUDED.user_agent \
         WHERE push_subscription.person = EXCLUDED.person \
         RETURNING id",
        person.uuid(),
        endpoint,
        p256dh,
        auth,
        user_agent
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(|| invalid("endpoint", "taken"))?;
    ctx.record_change(Change {
        bundle_id: None,
        action: action.to_owned(),
        object_kind: "push_subscription".to_owned(),
        object_id: id,
        previous_state: None,
        new_state: Some(json!({ "changed": ["endpoint", "keys", "user_agent"] })),
    })?;
    Ok(PushSubscriptionAdded { id })
}

pub struct PushSubscriptionAdd;

impl Operation for PushSubscriptionAdd {
    type Params = AddPushSubscription;
    type Output = PushSubscriptionAdded;
    const NAME: &'static str = "push_subscription.add";
    const DESCRIPTION: &'static str = "Stores a push subscription of the calling person. The same endpoint of the same person updates the subscription; an endpoint of another person, a non-https endpoint or an eleventh subscription is a `validation_error`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &AddPushSubscription) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: AddPushSubscription,
    ) -> Result<PushSubscriptionAdded, Error> {
        let caller = ctx.principal().id();
        add(ctx, caller, "push_subscription.add", params).await
    }
}
register_operation!(PushSubscriptionAdd);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RemovePushSubscription {
    /// Identifier of one of the caller's own subscriptions.
    pub id: Uuid,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PushSubscriptionRemoved {
    /// Identifier of the removed subscription.
    pub id: Uuid,
}

async fn delete_subscription(
    ctx: &mut Context<'_>,
    id: Uuid,
    owner: Option<Uuid>,
    action: &str,
) -> Result<bool, Error> {
    let removed = sqlx::query_scalar!(
        "DELETE FROM push_subscription WHERE id = $1 AND ($2::uuid IS NULL OR person = $2) \
         RETURNING id",
        id,
        owner
    )
    .fetch_optional(ctx.db())
    .await?
    .is_some();
    if removed {
        ctx.record_change(Change {
            bundle_id: None,
            action: action.to_owned(),
            object_kind: "push_subscription".to_owned(),
            object_id: id,
            previous_state: None,
            new_state: None,
        })?;
    }
    Ok(removed)
}

/// Entfernt ein Abo von `person`; fremde und unbekannte Abos sind beide `not_found`.
pub(super) async fn remove(
    ctx: &mut Context<'_>,
    person: PersonId,
    action: &str,
    id: Uuid,
) -> Result<PushSubscriptionRemoved, Error> {
    if !delete_subscription(ctx, id, Some(person.uuid()), action).await? {
        return Err(Error::not_found());
    }
    Ok(PushSubscriptionRemoved { id })
}

pub struct PushSubscriptionRemove;

impl Operation for PushSubscriptionRemove {
    type Params = RemovePushSubscription;
    type Output = PushSubscriptionRemoved;
    const NAME: &'static str = "push_subscription.remove";
    const DESCRIPTION: &'static str = "Removes a push subscription of the calling person. Unknown identifiers and subscriptions of other persons get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RemovePushSubscription) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RemovePushSubscription,
    ) -> Result<PushSubscriptionRemoved, Error> {
        let caller = ctx.principal().id();
        remove(ctx, caller, "push_subscription.remove", params.id).await
    }
}
register_operation!(PushSubscriptionRemove);

pub struct PushSubscriptionRemoveExpired;

impl Operation for PushSubscriptionRemoveExpired {
    type Params = RemovePushSubscription;
    type Output = PushSubscriptionRemoved;
    const NAME: &'static str = "push_subscription.remove_expired";
    const DESCRIPTION: &'static str = "Removes a push subscription the push service reported as gone (404 or 410). Only the worker's rule actor may run it; an already removed subscription is not an error.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RemovePushSubscription) -> Scope {
        Scope::Rule
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RemovePushSubscription,
    ) -> Result<PushSubscriptionRemoved, Error> {
        delete_subscription(ctx, params.id, None, "push_subscription.remove_expired").await?;
        Ok(PushSubscriptionRemoved { id: params.id })
    }
}
register_operation!(PushSubscriptionRemoveExpired);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListPushSubscriptions {}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PushSubscriptionEntry {
    /// Identifier of the subscription, for `push_subscription.remove`.
    pub id: Uuid,
    /// User agent of the browser that subscribed.
    pub user_agent: String,
    /// RFC 3339 timestamp in UTC.
    pub created_at: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PushSubscriptionsListed {
    /// Subscriptions of the calling person, oldest first.
    pub subscriptions: Vec<PushSubscriptionEntry>,
}

pub struct PushSubscriptionList;

impl Operation for PushSubscriptionList {
    type Params = ListPushSubscriptions;
    type Output = PushSubscriptionsListed;
    const NAME: &'static str = "push_subscription.list";
    const DESCRIPTION: &'static str = "Lists the push subscriptions of the calling person, oldest first, without endpoint or key material.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListPushSubscriptions) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        _: ListPushSubscriptions,
    ) -> Result<PushSubscriptionsListed, Error> {
        let caller = ctx.principal().id();
        let rows = sqlx::query!(
            r#"SELECT id, user_agent,
                      to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS "created_at!"
               FROM push_subscription WHERE person = $1 ORDER BY created_at, id"#,
            caller.uuid()
        )
        .fetch_all(ctx.db())
        .await?;
        Ok(PushSubscriptionsListed {
            subscriptions: rows
                .into_iter()
                .map(|row| PushSubscriptionEntry {
                    id: row.id,
                    user_agent: row.user_agent,
                    created_at: row.created_at,
                })
                .collect(),
        })
    }
}
register_operation!(PushSubscriptionList);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct FindPushSubscription {
    /// Push service URL of the device's subscription; must start with `https://`.
    pub endpoint: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PushSubscriptionFound {
    /// Identifier of the subscription, `null` if the endpoint is unknown or belongs to another person.
    pub id: Option<Uuid>,
}

pub struct PushSubscriptionFind;

impl Operation for PushSubscriptionFind {
    type Params = FindPushSubscription;
    type Output = PushSubscriptionFound;
    const NAME: &'static str = "push_subscription.find";
    const DESCRIPTION: &'static str = "Returns the identifier of the calling person's push subscription for an endpoint, so a device can find its own subscription without endpoints appearing in lists. An unknown endpoint and one of another person both give `id: null`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &FindPushSubscription) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: FindPushSubscription,
    ) -> Result<PushSubscriptionFound, Error> {
        let endpoint = endpoint(&params.endpoint)?;
        let id = sqlx::query_scalar!(
            "SELECT id FROM push_subscription WHERE endpoint = $1 AND person = $2",
            endpoint,
            ctx.principal().id().uuid()
        )
        .fetch_optional(ctx.db())
        .await?;
        Ok(PushSubscriptionFound { id })
    }
}
register_operation!(PushSubscriptionFind);

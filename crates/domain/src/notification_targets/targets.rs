//! Operation `person.notification_targets`: was die Oberfläche über die Zustellziele der
//! eigenen Person anzeigt.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, PersonId, Scope, register_operation};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct NotificationTargets {
    /// Address for notifications, `null` if none is set.
    #[schemars(required, schema_with = "nullable_string")]
    pub email: Option<String>,
    /// Whether the address was confirmed; always `false` without an address.
    pub email_confirmed: bool,
    /// Number of push subscriptions.
    pub push_count: u32,
}

fn nullable_string(
    generator: &mut chronos_core::schema::schemars::SchemaGenerator,
) -> chronos_core::schema::schemars::Schema {
    <Option<String> as JsonSchema>::json_schema(generator)
}

/// Liest die Zustellziele einer Person. Die Person muss es geben (der Rahmen legt sie an).
pub async fn targets_of(
    connection: &mut PgConnection,
    person: PersonId,
) -> Result<NotificationTargets, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT p.notify_email AS "email?", (p.notify_email_confirmed_at IS NOT NULL) AS "confirmed!",
                  (SELECT count(*) FROM push_subscription s WHERE s.person = p.id) AS "push_count!"
           FROM person p WHERE p.id = $1"#,
        person.uuid()
    )
    .fetch_one(connection)
    .await?;
    Ok(NotificationTargets {
        email: row.email,
        email_confirmed: row.confirmed,
        push_count: u32::try_from(row.push_count).unwrap_or(u32::MAX),
    })
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct NotificationTargetsOf {}

pub struct PersonNotificationTargets;

impl Operation for PersonNotificationTargets {
    type Params = NotificationTargetsOf;
    type Output = NotificationTargets;
    const NAME: &'static str = "person.notification_targets";
    const DESCRIPTION: &'static str = "Returns the notification address, whether it is confirmed and the number of push subscriptions of the calling person. Never returns key material.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &NotificationTargetsOf) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        _: NotificationTargetsOf,
    ) -> Result<NotificationTargets, Error> {
        let caller = ctx.principal().id();
        Ok(targets_of(ctx.db(), caller).await?)
    }
}
register_operation!(PersonNotificationTargets);

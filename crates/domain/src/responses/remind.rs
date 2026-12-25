//! Operation `response.remind_due`: trägt die fälligen Erinnerungen an offene Rückmeldungen ein
//! und meldet sie als **ein** Ereignis `response.reminder` (F-005, #507). Wer erinnert wird,
//! entscheidet erst der Planer beim Planen; hier geht es nur um die Termine.

use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Stufe der Erinnerung, Wert in `response_reminder.stage` und im Ereignis.
pub const STAGE_WEEK: &str = "week";
pub const STAGE_DAYS3: &str = "days3";

/// Abstand zum Beginn, ab dem die Stufe fällig ist, in Stunden. Stunden statt Tage, damit die
/// Sommerzeit der Sitzungszone das Fenster nicht verschiebt.
const WEEK_HOURS: i32 = 7 * 24;
const DAYS3_HOURS: i32 = 3 * 24;

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RemindDue {
    /// Point in time the reminders are computed for, RFC 3339 in UTC; default is the database
    /// clock. The worker passes the scheduled time of its daily run, so a later catch-up finds the
    /// same appointments.
    pub now: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RemindersDue {
    /// Number of appointments newly entered for a reminder in this run.
    pub reminded_appointments: u64,
}

pub struct ResponseRemindDue;

impl Operation for ResponseRemindDue {
    type Params = RemindDue;
    type Output = RemindersDue;
    const NAME: &'static str = "response.remind_due";
    const DESCRIPTION: &'static str = "Enters the reminders for open responses that are due: for meetings that are neither deleted, cancelled nor started, `days3` if the start is at most 3 days away, otherwise `week` if it is at most 7 days away. An earlier stage that was skipped is recorded without a reminder. All newly entered appointments leave as one `response.reminder` event; no new entries, no event. Running again changes nothing. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RemindDue) -> Scope {
        Scope::Rule
    }

    async fn run(ctx: &mut Context<'_>, params: RemindDue) -> Result<RemindersDue, Error> {
        let now = params
            .now
            .map(|text| {
                text.parse::<Timestamp>().map(time::micros).map_err(|_| {
                    Error::new(ErrorCode::ValidationError)
                        .with("field", "now")
                        .with("reason", "invalid")
                })
            })
            .transpose()?;

        // Termine, die Antworten annehmen: Treffen (Fristen haben kein Ende und nehmen keine
        // Antwort an, `response.set`), nicht gelöscht, nicht abgesagt, noch nicht begonnen.
        // Die frühere Stufe wird vermerkt, damit sie später nicht nachkommt.
        sqlx::query!(
            r#"WITH clock AS (
                   SELECT COALESCE('epoch'::timestamptz + $1::bigint / 1000000 * interval '1 second'
                                         + $1::bigint % 1000000 * interval '1 microsecond',
                                   now()) AS now
               )
               INSERT INTO response_reminder (appointment_id, stage, starts_at, run_at, skipped)
               SELECT a.id, $2, a.starts_at, clock.now, true
               FROM appointment a, clock
               WHERE a.deleted_at IS NULL AND a.status <> 'cancelled' AND a.kind = 'meeting'
                 AND a.starts_at > clock.now
                 AND a.starts_at <= clock.now + make_interval(hours => $3)
               ORDER BY a.starts_at, a.id
               ON CONFLICT DO NOTHING"#,
            now,
            STAGE_WEEK,
            DAYS3_HOURS
        )
        .execute(ctx.db())
        .await?;

        let entered = sqlx::query!(
            r#"WITH clock AS (
                   SELECT COALESCE('epoch'::timestamptz + $1::bigint / 1000000 * interval '1 second'
                                         + $1::bigint % 1000000 * interval '1 microsecond',
                                   now()) AS now
               ),
               due AS (
                   SELECT a.id, a.starts_at, clock.now,
                          CASE WHEN a.starts_at <= clock.now + make_interval(hours => $3)
                               THEN $2 ELSE $4 END AS stage
                   FROM appointment a, clock
                   WHERE a.deleted_at IS NULL AND a.status <> 'cancelled' AND a.kind = 'meeting'
                     AND a.starts_at > clock.now
                     AND a.starts_at <= clock.now + make_interval(hours => $5)
               )
               INSERT INTO response_reminder (appointment_id, stage, starts_at, run_at)
               SELECT id, stage, starts_at, now FROM due
               ORDER BY starts_at, id
               ON CONFLICT DO NOTHING
               RETURNING appointment_id, stage"#,
            now,
            STAGE_DAYS3,
            DAYS3_HOURS,
            STAGE_WEEK,
            WEEK_HOURS
        )
        .fetch_all(ctx.db())
        .await?;

        if !entered.is_empty() {
            let appointments: Vec<_> = entered
                .iter()
                .map(|row| json!({ "id": row.appointment_id, "stage": row.stage }))
                .collect();
            ctx.emit(Event {
                name: "response.reminder".to_owned(),
                payload: json!({ "appointments": appointments }),
            })?;
        }
        Ok(RemindersDue {
            reminded_appointments: entered.len() as u64,
        })
    }
}
register_operation!(ResponseRemindDue);

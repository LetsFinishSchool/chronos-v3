//! Operation `person.update_profile`: setzt Anzeigename und Sprache der angemeldeten Person.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::Deserialize;
use serde_json::json;

use super::{Profile, read_profile, validate_display_name, validate_language};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct UpdateProfile {
    /// New display name, at most 64 characters after trimming.
    pub display_name: String,
    /// Language tag such as `de` or `en-GB`; `null` means the browser language applies.
    #[schemars(required)]
    #[serde(deserialize_with = "Option::deserialize")]
    pub language: Option<String>,
}

pub struct PersonUpdateProfile;

impl Operation for PersonUpdateProfile {
    type Params = UpdateProfile;
    type Output = Profile;
    const NAME: &'static str = "person.update_profile";
    const DESCRIPTION: &'static str = "Sets display name and language of the signed-in person; both fields are always set together. A no-op if both values stay the same.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &UpdateProfile) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: UpdateProfile) -> Result<Profile, Error> {
        let display_name = validate_display_name(&params.display_name)?.to_owned();
        let language = validate_language(params.language.as_deref())?.map(str::to_owned);
        let new = Profile {
            display_name: Some(display_name),
            language,
        };

        let current = read_profile(ctx, true).await?;
        if current == new {
            return Ok(current);
        }

        let person = ctx.principal().id().uuid();
        sqlx::query!(
            "UPDATE person SET display_name = $1, language = $2 WHERE id = $3",
            new.display_name,
            new.language,
            person
        )
        .execute(ctx.db())
        .await?;
        ctx.record_change(Change {
            bundle_id: None,
            action: "person.update_profile".to_owned(),
            object_kind: "person".to_owned(),
            object_id: person,
            previous_state: None,
            new_state: None,
        })?;
        // Weder Name noch Sprache gehören ins Ereignis (QA-007).
        ctx.emit(Event {
            name: "person.profile_updated".to_owned(),
            payload: json!({ "id": person }),
        })?;
        Ok(new)
    }
}
register_operation!(PersonUpdateProfile);

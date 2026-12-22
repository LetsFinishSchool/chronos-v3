//! Operation `person.get_profile`: Profil der angemeldeten Person.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::Deserialize;

use super::{Profile, read_profile};

/// No parameters: the operation always reads the profile of the caller.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct GetProfile {}

pub struct PersonGetProfile;

impl Operation for PersonGetProfile {
    type Params = GetProfile;
    type Output = Profile;
    const NAME: &'static str = "person.get_profile";
    const DESCRIPTION: &'static str = "Returns the display name and language of the signed-in person. Both are null where nothing is set.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &GetProfile) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, _: GetProfile) -> Result<Profile, Error> {
        read_profile(ctx, false).await
    }
}
register_operation!(PersonGetProfile);

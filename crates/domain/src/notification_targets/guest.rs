//! Operationen `guest.set_email`, `guest.clear_email`, `guest.push_subscription_add` und
//! `guest.push_subscription_remove` (#522): Adresse und Push-Abos der Gast-Person. Sie teilen die
//! Logik mit den Operationen der Konten (`email.rs`, `push.rs`), wirken aber nur auf die
//! Gast-Person des Aufrufers und nur, solange ihr Link gilt.

use chronos_core::invite_links::is_valid;
use chronos_core::{
    ActorKind, Context, Error, Mode, Operation, PersonId, Scope, register_operation,
};

use super::email::{self, ClearEmail, SetEmail};
use super::push::{
    self, AddPushSubscription, PushSubscriptionAdded, PushSubscriptionRemoved,
    RemovePushSubscription,
};
use super::targets::NotificationTargets;

/// Die Gast-Person des Aufrufers. Kein Gast, ein Gast ohne Link, ein anonymisierter Gast und ein
/// Gast mit abgelaufenem, widerrufenem oder gelöschtem Link bekommen alle dasselbe `not_found`;
/// der Rahmen hat die Sitzung zwar beim Auflösen geprüft, die Operation prüft die Gültigkeit aber
/// selbst, weil `Scope::Participant` auch Personen durchlässt.
async fn guest(ctx: &mut Context<'_>) -> Result<PersonId, Error> {
    let principal = ctx.principal();
    let person = principal.id();
    let (ActorKind::Guest, Some(link)) = (principal.kind(), principal.guest_link()) else {
        return Err(Error::not_found());
    };
    let bound = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM guest WHERE person_id = $1 AND link_id = $2) AS "bound!""#,
        person.uuid(),
        link.uuid()
    )
    .fetch_one(ctx.db())
    .await?;
    if !bound || !is_valid(ctx.db(), link).await? {
        return Err(Error::not_found());
    }
    Ok(person)
}

pub struct GuestEmailSet;

impl Operation for GuestEmailSet {
    type Params = SetEmail;
    type Output = NotificationTargets;
    const NAME: &'static str = "guest.set_email";
    const DESCRIPTION: &'static str = "Sets the notification address of the calling guest and resets its confirmation, even if the address stays the same; works like `person.set_email`. Only a guest whose invite link is still valid can call it, everyone else gets `not_found`. The address is never visible to others and never in the history.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &SetEmail) -> Scope {
        Scope::Participant
    }

    async fn run(ctx: &mut Context<'_>, params: SetEmail) -> Result<NotificationTargets, Error> {
        let person = guest(ctx).await?;
        email::set(ctx, person, "guest.set_email", &params.email).await
    }
}
register_operation!(GuestEmailSet);

pub struct GuestEmailClear;

impl Operation for GuestEmailClear {
    type Params = ClearEmail;
    type Output = NotificationTargets;
    const NAME: &'static str = "guest.clear_email";
    const DESCRIPTION: &'static str = "Removes the notification address and its confirmation of the calling guest; a no-op without an address. Only a guest whose invite link is still valid can call it, everyone else gets `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ClearEmail) -> Scope {
        Scope::Participant
    }

    async fn run(ctx: &mut Context<'_>, _: ClearEmail) -> Result<NotificationTargets, Error> {
        let person = guest(ctx).await?;
        email::clear(ctx, person, "guest.clear_email").await
    }
}
register_operation!(GuestEmailClear);

pub struct GuestPushSubscriptionAdd;

impl Operation for GuestPushSubscriptionAdd {
    type Params = AddPushSubscription;
    type Output = PushSubscriptionAdded;
    const NAME: &'static str = "guest.push_subscription_add";
    const DESCRIPTION: &'static str = "Stores a push subscription of the calling guest for this device; works like `push_subscription.add` (same limit, same validation errors). Only a guest whose invite link is still valid can call it, everyone else gets `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &AddPushSubscription) -> Scope {
        Scope::Participant
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: AddPushSubscription,
    ) -> Result<PushSubscriptionAdded, Error> {
        let person = guest(ctx).await?;
        push::add(ctx, person, "guest.push_subscription_add", params).await
    }
}
register_operation!(GuestPushSubscriptionAdd);

pub struct GuestPushSubscriptionRemove;

impl Operation for GuestPushSubscriptionRemove {
    type Params = RemovePushSubscription;
    type Output = PushSubscriptionRemoved;
    const NAME: &'static str = "guest.push_subscription_remove";
    const DESCRIPTION: &'static str = "Removes a push subscription of the calling guest. Unknown identifiers and subscriptions of anyone else get the same `not_found`; so does a guest whose invite link is no longer valid.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RemovePushSubscription) -> Scope {
        Scope::Participant
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RemovePushSubscription,
    ) -> Result<PushSubscriptionRemoved, Error> {
        let person = guest(ctx).await?;
        push::remove(ctx, person, "guest.push_subscription_remove", params.id).await
    }
}
register_operation!(GuestPushSubscriptionRemove);

//! Zustellziele einer Person: E-Mail-Adresse für Benachrichtigungen und Push-Abos. Alle
//! Operationen wirken nur auf die eigene Person (K-002); die Bestätigung der Adresse folgt mit
//! #329, das Versenden mit den Zustellkanälen.

mod confirmation;
pub(crate) mod confirmation_mail;
mod email;
mod guest;
mod push;
mod targets;

pub use confirmation::{
    CONFIRMATION_REQUESTED, ConfirmEmail, EmailConfirm, EmailConfirmationRequest,
    MAX_OPEN_PER_HOUR, RequestEmailConfirmation,
};
pub use confirmation_mail::ConfirmationPlanner;
pub use email::{ClearEmail, EMAIL_MAX_CHARS, EmailClear, EmailSet, SetEmail, validate_email};
pub use guest::{
    GuestEmailClear, GuestEmailSet, GuestPushSubscriptionAdd, GuestPushSubscriptionRemove,
};
pub use push::{
    AddPushSubscription, FindPushSubscription, ListPushSubscriptions, MAX_SUBSCRIPTIONS_PER_PERSON,
    PushSubscriptionAdd, PushSubscriptionFind, PushSubscriptionList, PushSubscriptionRemove,
    PushSubscriptionRemoveExpired, RemovePushSubscription,
};
pub use targets::{
    NotificationTargets, NotificationTargetsOf, PersonNotificationTargets, targets_of,
};

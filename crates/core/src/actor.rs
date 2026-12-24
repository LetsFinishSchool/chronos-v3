//! Akteure: Wer eine Operation ausführt (K-004, ADR-005 Punkt 7).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::invite_links::InviteLinkId;
use crate::schema::JsonSchema;

/// Identifier of a person or guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct PersonId(Uuid);

impl PersonId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

/// Feste Kennung des Akteurs „Regel“. Die Migration `person_kind_rule` legt die Zeile mit
/// genau dieser Kennung an. Nicht `Uuid::from_u128(1)`: Das ist der Test-Principal (eine Person).
const RULE_ID: Uuid = Uuid::from_u128(2);

/// Art des Akteurs. Assistent und Import kommen mit ihren Features.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    Person,
    Guest,
    /// Hintergrundarbeit des Workers, etwa das Bereinigen gelöschter Objekte (K-004).
    Rule,
}

impl ActorKind {
    /// Wert der Spalte `person.kind`.
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Guest => "guest",
            Self::Rule => "rule",
        }
    }
}

/// Der angemeldete Akteur. Die Konstruktoren sind nicht öffentlich: Sonst könnte jeder Code
/// beliebige Akteure erzeugen und die Sperre des Test-Principals umgehen. Erzeugen dürfen ihn
/// nur der Rahmen (`Frame::test_principal`, `Frame::test_actor`) und später der Login-Pfad.
///
/// ```compile_fail,E0624
/// let id = chronos_core::PersonId::new(uuid::Uuid::nil());
/// let _ = chronos_core::Principal::person(id);
/// ```
///
/// ```compile_fail,E0624
/// let _ = chronos_core::Principal::rule();
/// ```
///
/// ```compile_fail,E0624
/// let id = chronos_core::PersonId::new(uuid::Uuid::nil());
/// let _ = chronos_core::Principal::operator(id);
/// ```
///
/// ```compile_fail,E0624
/// let id = chronos_core::PersonId::new(uuid::Uuid::nil());
/// let link = chronos_core::invite_links::InviteLinkId::new(uuid::Uuid::nil());
/// let _ = chronos_core::Principal::guest_of_link(id, link);
/// ```
///
/// ```compile_fail,E0451
/// let id = chronos_core::PersonId::new(uuid::Uuid::nil());
/// let _ = chronos_core::Principal { id, kind: chronos_core::ActorKind::Guest, operator: false, guest_link: None };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Principal {
    id: PersonId,
    kind: ActorKind,
    /// Betreiber-Merkmal; nur bei `ActorKind::Person` je `true`.
    operator: bool,
    /// Link, an den ein Gast gebunden ist; nur bei `ActorKind::Guest` und nur, wenn der Gast
    /// über [`crate::guest::GuestStore`] aufgelöst wurde.
    guest_link: Option<InviteLinkId>,
}

impl Principal {
    pub(crate) const fn person(id: PersonId) -> Self {
        Self {
            id,
            kind: ActorKind::Person,
            operator: false,
            guest_link: None,
        }
    }

    /// Person mit Betreiber-Merkmal. Gäste und die Regel können es nicht tragen.
    pub(crate) const fn operator(id: PersonId) -> Self {
        Self {
            id,
            kind: ActorKind::Person,
            operator: true,
            guest_link: None,
        }
    }

    /// Gast ohne Link, nur für Test-Akteure des Rahmens. Echte Gäste kommen aus dem
    /// `GuestStore` und tragen ihren Link.
    pub(crate) const fn guest(id: PersonId) -> Self {
        Self {
            id,
            kind: ActorKind::Guest,
            operator: false,
            guest_link: None,
        }
    }

    pub(crate) const fn guest_of_link(id: PersonId, link: InviteLinkId) -> Self {
        Self {
            id,
            kind: ActorKind::Guest,
            operator: false,
            guest_link: Some(link),
        }
    }

    /// Es gibt genau einen Regel-Akteur; nur das `Frame` gibt ihn heraus.
    pub(crate) const fn rule() -> Self {
        Self {
            id: PersonId::new(RULE_ID),
            kind: ActorKind::Rule,
            operator: false,
            guest_link: None,
        }
    }

    pub const fn id(&self) -> PersonId {
        self.id
    }

    pub const fn kind(&self) -> ActorKind {
        self.kind
    }

    pub const fn is_operator(&self) -> bool {
        self.operator
    }

    /// Der Link, an den dieser Gast gebunden ist. `None` bei Personen, der Regel und
    /// Test-Gästen ohne Link.
    pub const fn guest_link(&self) -> Option<InviteLinkId> {
        self.guest_link
    }
}

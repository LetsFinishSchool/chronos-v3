//! Geltungsbereich: Auf wessen Daten eine Operation wirkt, abgeleitet aus ihren Parametern
//! (ADR-005 Punkt 2, K-002).

use crate::actor::{ActorKind, PersonId, Principal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Public,
    Authenticated,
    Person(PersonId),
    /// Nur der Akteur „Regel“ (Hintergrundarbeit des Workers). Über HTTP nie erreichbar, weil
    /// HTTP keine Regel anmeldet.
    Rule,
    /// Nur der Betreiber (eine Person mit Betreiber-Merkmal).
    Operator,
    /// Eine Person **oder** ein Gast, nicht die Regel. Für Operationen, die Gäste ausdrücklich
    /// dürfen (Lesen, eigene Antwort); ob ein Gast an das Objekt herankommt, prüft die
    /// Operation selbst über seinen Link ([`Principal::guest_link`]).
    Participant,
}

impl Scope {
    pub(crate) fn permits(self, principal: &Principal) -> bool {
        match self {
            Self::Public => true,
            Self::Authenticated => principal.kind() == ActorKind::Person,
            // Die Regel ist keine Person, auch wenn jemand ihre Kennung als `PersonId` angibt.
            Self::Person(id) => principal.kind() != ActorKind::Rule && principal.id() == id,
            Self::Rule => principal.kind() == ActorKind::Rule,
            Self::Operator => principal.kind() == ActorKind::Person && principal.is_operator(),
            Self::Participant => matches!(principal.kind(), ActorKind::Person | ActorKind::Guest),
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::invite_links::InviteLinkId;

    fn id() -> PersonId {
        PersonId::new(Uuid::new_v4())
    }

    #[test]
    fn public_permits_guests() {
        assert!(Scope::Public.permits(&Principal::guest(id())));
    }

    #[test]
    fn authenticated_refuses_guests() {
        assert!(Scope::Authenticated.permits(&Principal::person(id())));
        assert!(!Scope::Authenticated.permits(&Principal::guest(id())));
    }

    #[test]
    fn participant_permits_persons_operators_and_guests_but_not_the_rule() {
        assert!(Scope::Participant.permits(&Principal::person(id())));
        assert!(Scope::Participant.permits(&Principal::operator(id())));
        assert!(Scope::Participant.permits(&Principal::guest(id())));
        assert!(Scope::Participant.permits(&Principal::guest_of_link(
            id(),
            InviteLinkId::new(Uuid::new_v4())
        )));
        assert!(!Scope::Participant.permits(&Principal::rule()));
    }

    #[test]
    fn participant_is_not_authenticated_and_guests_stay_refused_there() {
        let guest = Principal::guest_of_link(id(), InviteLinkId::new(Uuid::new_v4()));
        assert!(Scope::Participant.permits(&guest));
        assert!(!Scope::Authenticated.permits(&guest));
        assert!(!Scope::Operator.permits(&guest));
        assert!(!Scope::Rule.permits(&guest));
        assert!(!Scope::Person(id()).permits(&guest));
        assert!(Scope::Person(guest.id()).permits(&guest));
    }

    #[test]
    fn public_permits_the_rule() {
        assert!(Scope::Public.permits(&Principal::rule()));
    }

    #[test]
    fn authenticated_refuses_the_rule() {
        assert!(!Scope::Authenticated.permits(&Principal::rule()));
    }

    #[test]
    fn person_scope_refuses_the_rule_even_with_its_own_id() {
        let rule = Principal::rule();
        assert!(!Scope::Person(id()).permits(&rule));
        assert!(!Scope::Person(rule.id()).permits(&rule));
    }

    #[test]
    fn rule_scope_permits_only_the_rule() {
        assert!(Scope::Rule.permits(&Principal::rule()));
        assert!(!Scope::Rule.permits(&Principal::person(id())));
        assert!(!Scope::Rule.permits(&Principal::guest(id())));
    }

    #[test]
    fn operator_scope_permits_only_operators() {
        assert!(Scope::Operator.permits(&Principal::operator(id())));
        assert!(!Scope::Operator.permits(&Principal::person(id())));
        assert!(!Scope::Operator.permits(&Principal::guest(id())));
        assert!(!Scope::Operator.permits(&Principal::rule()));
    }

    #[test]
    fn operator_is_still_a_person_for_other_scopes() {
        let operator = Principal::operator(id());
        assert!(Scope::Authenticated.permits(&operator));
        assert!(Scope::Person(operator.id()).permits(&operator));
        assert!(!Scope::Rule.permits(&operator));
    }

    #[test]
    fn foreign_person_ids_are_not_operators() {
        assert!(!Scope::Operator.permits(&Principal::person(PersonId::new(Uuid::from_u128(3)))));
    }

    #[test]
    fn person_scope_permits_only_that_actor() {
        let owner = id();
        assert!(Scope::Person(owner).permits(&Principal::person(owner)));
        assert!(!Scope::Person(owner).permits(&Principal::person(id())));
    }
}

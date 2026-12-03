use mnemosyne_aegis::registry::{PolicyId, Registry, RegistryError, ScopedInput};
use mnemosyne_aegis::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(name: &str) -> PolicyId {
    PolicyId::new(name).unwrap()
}

fn scope() -> Scope {
    Scope {
        snapshot: "synthetic-v1".into(),
        field: "fictional.title".into(),
    }
}

fn context() -> EvaluationContext {
    EvaluationContext {
        operation: Operation::Analyze,
        purpose: Purpose::SyntheticTest,
        destination: Destination::PrivateStore,
        now: 10,
        supported_obligations: BTreeSet::new(),
    }
}

fn revision(number: u64, status: Status, decision: Decision) -> PolicyRevision {
    let c = context();
    PolicyRevision {
        revision: number,
        scope: scope(),
        status,
        evidence_id: "synthetic-review".into(),
        valid_from: 0,
        expires_at: Some(100),
        grants: BTreeMap::from([(
            GrantKey {
                operation: c.operation,
                purpose: c.purpose,
                destination: c.destination,
            },
            decision,
        )]),
        obligations: BTreeSet::new(),
    }
}

fn register(registry: &mut Registry, name: &str, decision: Decision) {
    registry
        .append(id(name), revision(1, Status::Proposed, decision))
        .unwrap();
    registry
        .append(id(name), revision(2, Status::Active, decision))
        .unwrap();
}

fn decision(registry: &Registry) -> Decision {
    registry
        .evaluate(
            &context(),
            &[ScopedInput {
                scope: scope(),
                private: false,
            }],
        )
        .result
        .decision
}

#[test]
fn empty_and_proposed_registry_fail_closed() {
    let mut registry = Registry::default();
    assert_eq!(decision(&registry), Decision::ReviewRequired);
    registry
        .append(id("grant"), revision(1, Status::Proposed, Decision::Allow))
        .unwrap();
    assert_eq!(decision(&registry), Decision::ReviewRequired);
}

#[test]
fn activation_preserves_history_and_advances_epoch() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    assert_eq!(registry.epoch(), 2);
    assert_eq!(decision(&registry), Decision::Allow);
    let history = registry.history(&id("grant")).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].status, Status::Proposed);
    assert_eq!(history[1].status, Status::Active);
}

#[test]
fn invalid_writes_leave_epoch_and_history_unchanged() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    for number in [0, 1, 2, 4] {
        assert_eq!(
            registry.append(id("grant"), revision(number, Status::Active, Decision::Allow)),
            Err(RegistryError::InvalidRevision)
        );
    }
    let mut wrong = revision(3, Status::Active, Decision::Allow);
    wrong.scope.field = "fictional.other".into();
    assert_eq!(registry.append(id("grant"), wrong), Err(RegistryError::ScopeChanged));
    assert_eq!(registry.epoch(), 2);
    assert_eq!(registry.history(&id("grant")).unwrap().len(), 2);
}

#[test]
fn new_policy_requires_proposal_and_valid_evidence() {
    let mut registry = Registry::default();
    assert_eq!(
        registry.append(id("grant"), revision(1, Status::Active, Decision::Allow)),
        Err(RegistryError::InvalidTransition)
    );
    let mut invalid = revision(1, Status::Proposed, Decision::Allow);
    invalid.evidence_id.clear();
    assert_eq!(
        registry.append(id("grant"), invalid),
        Err(RegistryError::MissingEvidence)
    );
    let mut invalid = revision(1, Status::Proposed, Decision::Allow);
    invalid.expires_at = Some(0);
    assert_eq!(registry.append(id("grant"), invalid), Err(RegistryError::InvalidValidity));
    assert_eq!(registry.epoch(), 0);
}

#[test]
fn all_applicable_policy_components_are_intersected() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    register(&mut registry, "restriction", Decision::Deny);
    assert_eq!(registry.applicable(&scope()).len(), 2);
    assert_eq!(decision(&registry), Decision::Deny);
}

#[test]
fn revocation_is_terminal_and_not_filtered_out() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    registry.revoke(&id("grant"), "synthetic-revocation".into()).unwrap();
    assert_eq!(registry.epoch(), 3);
    assert_eq!(decision(&registry), Decision::Deny);
    assert_eq!(
        registry.append(id("grant"), revision(4, Status::Active, Decision::Allow)),
        Err(RegistryError::InvalidTransition)
    );
    register(&mut registry, "replacement", Decision::Allow);
    assert_eq!(decision(&registry), Decision::Deny);
}

#[test]
fn suspension_and_expiry_are_not_ignored() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    registry
        .append(id("grant"), revision(3, Status::Suspended, Decision::Allow))
        .unwrap();
    assert_eq!(decision(&registry), Decision::ReviewRequired);
    let mut expired = revision(4, Status::Active, Decision::Allow);
    expired.expires_at = Some(10);
    registry.append(id("grant"), expired).unwrap();
    assert_eq!(decision(&registry), Decision::ReviewRequired);
}

#[test]
fn unrelated_scope_does_not_grant_permission() {
    let mut registry = Registry::default();
    register(&mut registry, "grant", Decision::Allow);
    let result = registry.evaluate(
        &context(),
        &[ScopedInput {
            scope: Scope {
                snapshot: "synthetic-v2".into(),
                field: "fictional.title".into(),
            },
            private: false,
        }],
    );
    assert_eq!(result.epoch, 2);
    assert_eq!(result.result.decision, Decision::ReviewRequired);
}

#[test]
fn invalid_identifiers_and_unknown_revocation_are_rejected() {
    assert_eq!(PolicyId::new(" "), Err(RegistryError::InvalidIdentifier));
    assert_eq!(PolicyId::new(" grant"), Err(RegistryError::InvalidIdentifier));
    let mut registry = Registry::default();
    assert_eq!(
        registry.revoke(&id("missing"), "synthetic".into()),
        Err(RegistryError::UnknownPolicy)
    );
}

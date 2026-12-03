use mnemosyne_aegis::*;
use std::collections::{BTreeMap, BTreeSet};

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

fn key(c: &EvaluationContext, operation: Operation) -> GrantKey {
    GrantKey {
        operation,
        purpose: c.purpose,
        destination: c.destination,
    }
}

fn policy(c: &EvaluationContext, decision: Decision) -> PolicyRevision {
    PolicyRevision {
        revision: 1,
        scope: scope(),
        status: Status::Active,
        evidence_id: "fictional-grant".into(),
        valid_from: 0,
        expires_at: Some(100),
        grants: BTreeMap::from([(key(c, c.operation), decision)]),
        obligations: BTreeSet::new(),
    }
}

fn run(c: &EvaluationContext, policies: &[PolicyRevision], private: bool) -> Evaluation {
    evaluate(
        c,
        &[Input {
            scope: scope(),
            private,
            policies,
        }],
    )
}

#[test]
fn explicit_grant_allows_only_matching_operation() {
    let mut c = context();
    let p = policy(&c, Decision::Allow);
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::Allow);
    c.operation = Operation::Train;
    assert_eq!(run(&c, &[p], false).decision, Decision::ReviewRequired);
}

#[test]
fn empty_inputs_and_missing_policy_fail_closed() {
    let c = context();
    assert_eq!(evaluate(&c, &[]).decision, Decision::ReviewRequired);
    assert_eq!(run(&c, &[], false).decision, Decision::ReviewRequired);
}

#[test]
fn intersection_is_order_independent_and_restrictive() {
    let c = context();
    for a in [Decision::Allow, Decision::ReviewRequired, Decision::Deny] {
        for b in [Decision::Allow, Decision::ReviewRequired, Decision::Deny] {
            let pa = policy(&c, a);
            let pb = policy(&c, b);
            let ab = run(&c, &[pa.clone(), pb.clone()], false);
            let ba = run(&c, &[pb, pa], false);
            assert_eq!(ab, ba);
            assert_eq!(ab.decision, a.max(b));
        }
    }
}

#[test]
fn denial_wins_over_missing_evidence() {
    let c = context();
    let mut p = policy(&c, Decision::Deny);
    p.evidence_id.clear();
    assert_eq!(run(&c, &[p], false).decision, Decision::Deny);
}

#[test]
fn invalid_or_expired_policy_cannot_allow() {
    let c = context();
    let mut p = policy(&c, Decision::Allow);
    p.expires_at = Some(c.now);
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::ReviewRequired);
    p.expires_at = None;
    p.valid_from = c.now + 1;
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::ReviewRequired);
    p.status = Status::Revoked;
    assert_eq!(run(&c, &[p], false).decision, Decision::Deny);
}

#[test]
fn scope_and_revision_must_match() {
    let c = context();
    let mut p = policy(&c, Decision::Allow);
    p.scope.field = "other".into();
    assert_eq!(run(&c, &[p], false).decision, Decision::ReviewRequired);
    let mut p = policy(&c, Decision::Allow);
    p.revision = 0;
    assert_eq!(run(&c, &[p], false).decision, Decision::ReviewRequired);
}

#[test]
fn commercial_permission_is_additive() {
    let mut c = context();
    c.purpose = Purpose::Commercial;
    let mut p = policy(&c, Decision::Allow);
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::ReviewRequired);
    p.grants.insert(key(&c, Operation::CommercialUse), Decision::Allow);
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::Allow);
    p.obligations.insert(Obligation::NoCommercial);
    assert_eq!(run(&c, &[p], false).decision, Decision::Deny);
}

#[test]
fn public_export_requires_boundary_grants_and_blocks_private_inputs() {
    let mut c = context();
    c.destination = Destination::PublicExport;
    let mut p = policy(&c, Decision::Allow);
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::ReviewRequired);
    for op in [Operation::Export, Operation::Publish, Operation::Redistribute] {
        p.grants.insert(key(&c, op), Decision::Allow);
    }
    assert_eq!(run(&c, &[p.clone()], false).decision, Decision::Allow);
    assert_eq!(run(&c, &[p], true).decision, Decision::Deny);
}

#[test]
fn obligations_accumulate_and_earliest_deadline_wins() {
    let mut c = context();
    let mut a = policy(&c, Decision::Allow);
    let mut b = a.clone();
    a.obligations.insert(Obligation::RetainUntil(30));
    b.obligations.insert(Obligation::RetainUntil(20));
    b.obligations.insert(Obligation::Attribution("fictional".into()));
    let policies = [a, b];
    let result = run(&c, &policies, false);
    assert_eq!(result.decision, Decision::ReviewRequired);
    assert_eq!(result.retention_deadline, Some(20));
    assert_eq!(result.obligations.len(), 3);
    c.supported_obligations = result.obligations;
    assert_eq!(run(&c, &policies, false).decision, Decision::Allow);
    c.now = 20;
    assert_eq!(run(&c, &policies, false).decision, Decision::Deny);
}

#[test]
fn unresolved_share_alike_blocks_even_with_handler() {
    let mut c = context();
    let mut p = policy(&c, Decision::Allow);
    p.obligations.insert(Obligation::ShareAlikeReview);
    c.supported_obligations.insert(Obligation::ShareAlikeReview);
    assert_eq!(run(&c, &[p], false).decision, Decision::ReviewRequired);
}

#[test]
fn multiple_inputs_cannot_hide_denial_or_missing_policy() {
    let c = context();
    let p = [policy(&c, Decision::Allow)];
    let d = [policy(&c, Decision::Deny)];
    let allowed = Input { scope: scope(), private: false, policies: &p };
    let unknown = Input { scope: scope(), private: false, policies: &[] };
    let denied = Input { scope: scope(), private: false, policies: &d };
    assert_eq!(evaluate(&c, &[allowed.clone(), unknown]).decision, Decision::ReviewRequired);
    assert_eq!(evaluate(&c, &[allowed, denied]).decision, Decision::Deny);
}

#[test]
fn standalone_commercial_and_delete_are_not_authorized() {
    let mut c = context();
    for op in [Operation::CommercialUse, Operation::Delete] {
        c.operation = op;
        let p = policy(&c, Decision::Allow);
        assert_eq!(run(&c, &[p], false).decision, Decision::ReviewRequired);
    }
}

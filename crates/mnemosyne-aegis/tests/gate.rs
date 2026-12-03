use mnemosyne_aegis::gate::{Gate, GateError, Request};
use mnemosyne_aegis::lineage::{Artifact, ArtifactId, Digest, Graph, Limits, Origin};
use mnemosyne_aegis::registry::{PolicyId, Registry};
use mnemosyne_aegis::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(value: &str) -> ArtifactId {
    ArtifactId::new(value).unwrap()
}

fn digest(value: u8) -> Digest {
    Digest::from_bytes([value; 32])
}

fn setup(private: bool, expires: u64, retain: bool) -> (Gate, Request, BTreeMap<ArtifactId, Digest>) {
    let scope = Scope {
        snapshot: "synthetic-v1".into(),
        field: "fixture".into(),
    };
    let mut graph = Graph::new(Limits::default()).unwrap();
    graph.insert(Artifact {
        id: id("source"),
        digest: digest(1),
        private,
        origin: Origin::Source {
            scope: scope.clone(),
            manifest: digest(2),
        },
    }).unwrap();
    let request = Request {
        operation: Operation::Analyze,
        purpose: Purpose::SyntheticTest,
        destination: Destination::PrivateStore,
        inputs: BTreeSet::from([id("source")]),
        actor: "synthetic-worker".into(),
        transform: "synthetic-analysis/v1".into(),
        configuration: digest(3),
    };
    let mut grants = BTreeMap::new();
    for destination in [Destination::PrivateStore, Destination::EphemeralMemory] {
        for operation in [Operation::Analyze, Operation::RetainRaw] {
            grants.insert(
                GrantKey { operation, purpose: request.purpose, destination },
                if operation == Operation::RetainRaw && !retain { Decision::Deny } else { Decision::Allow },
            );
        }
    }
    let mut policy = PolicyRevision {
        revision: 1,
        scope,
        status: Status::Proposed,
        evidence_id: "fictional-evidence".into(),
        valid_from: 0,
        expires_at: Some(expires),
        grants,
        obligations: BTreeSet::new(),
    };
    let mut registry = Registry::default();
    let policy_id = PolicyId::new("synthetic").unwrap();
    registry.append(policy_id.clone(), policy.clone()).unwrap();
    policy.revision = 2;
    policy.status = Status::Active;
    registry.append(policy_id, policy).unwrap();
    (Gate::new(registry, graph), request, BTreeMap::from([(id("source"), digest(1))]))
}

fn output(private: bool) -> Artifact {
    Artifact {
        id: id("result"),
        digest: digest(4),
        private,
        origin: Origin::Derived {
            parents: BTreeSet::from([id("source")]),
            transform: "synthetic-analysis/v1".into(),
            configuration: digest(3),
        },
    }
}

#[test]
fn authorize_start_checkpoint_commit() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    let running = gate.checkpoint(running, &req, 12, &observed).unwrap();
    gate.commit(running, &req, 13, &observed, output(false)).unwrap();
    assert_eq!(gate.graph().len(), 2);
}

#[test]
fn wrong_gate_cannot_consume_permit() {
    let (mut a, req, observed) = setup(false, 100, true);
    let (mut b, _, _) = setup(false, 100, true);
    let permit = a.authorize(req.clone(), 10, 30, &observed).unwrap();
    assert!(matches!(b.start(permit, &req, 11, &observed), Err(GateError::ForeignGate)));
}

#[test]
fn request_changes_are_rejected() {
    let (mut gate, req, observed) = setup(false, 100, true);
    for changed in [
        Request { operation: Operation::Train, ..req.clone() },
        Request { transform: "synthetic-analysis/v2".into(), ..req.clone() },
        Request { actor: "other".into(), ..req.clone() },
        Request { destination: Destination::EphemeralMemory, ..req.clone() },
        Request { configuration: digest(9), ..req.clone() },
    ] {
        let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
        assert!(matches!(gate.start(permit, &changed, 10, &observed), Err(GateError::RequestMismatch)));
    }
}

#[test]
fn digest_mismatch_blocks_issue_and_start() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let changed = BTreeMap::from([(id("source"), digest(9))]);
    assert!(matches!(gate.authorize(req.clone(), 10, 30, &changed), Err(GateError::DigestMismatch)));
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    assert!(matches!(gate.start(permit, &req, 11, &changed), Err(GateError::DigestMismatch)));
}

#[test]
fn expiry_and_clock_regression_fail_closed() {
    let (mut gate, req, observed) = setup(false, 100, true);
    assert!(matches!(gate.authorize(req.clone(), 10, 0, &observed), Err(GateError::InvalidTtl)));
    assert!(matches!(gate.authorize(req.clone(), 10, 301, &observed), Err(GateError::InvalidTtl)));
    let permit = gate.authorize(req.clone(), 10, 5, &observed).unwrap();
    assert!(matches!(gate.start(permit, &req, 15, &observed), Err(GateError::Expired)));
    assert!(matches!(gate.authorize(req, 14, 5, &observed), Err(GateError::TimeRegression)));
}

#[test]
fn source_expiry_is_checked_even_without_epoch_change() {
    let (mut gate, req, observed) = setup(false, 12, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    assert!(matches!(gate.checkpoint(running, &req, 12, &observed), Err(GateError::Blocked(Decision::ReviewRequired))));
}

#[test]
fn revocation_between_start_and_commit_blocks_output() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    gate.revoke_policy(&PolicyId::new("synthetic").unwrap(), "revoked".into()).unwrap();
    assert_eq!(gate.commit(running, &req, 12, &observed, output(false)), Err(GateError::StaleEpoch));
    assert_eq!(gate.graph().len(), 1);
}

#[test]
fn commit_rejects_privacy_downgrade_and_wrong_parent() {
    let (mut gate, req, observed) = setup(true, 100, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    assert_eq!(gate.commit(running, &req, 12, &observed, output(false)), Err(GateError::OutputMismatch));
    let permit = gate.authorize(req.clone(), 12, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 13, &observed).unwrap();
    let mut wrong = output(true);
    if let Origin::Derived { parents, .. } = &mut wrong.origin {
        parents.clear();
    }
    assert_eq!(gate.commit(running, &req, 14, &observed, wrong), Err(GateError::OutputMismatch));
    assert_eq!(gate.graph().len(), 1);
}

#[test]
fn retained_output_requires_separate_permission() {
    let (mut gate, req, observed) = setup(false, 100, false);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    assert_eq!(gate.commit(running, &req, 12, &observed, output(false)), Err(GateError::Blocked(Decision::Deny)));
    assert_eq!(gate.graph().len(), 1);
}

#[test]
fn ephemeral_finish_registers_no_output() {
    let (mut gate, mut req, observed) = setup(false, 100, false);
    req.destination = Destination::EphemeralMemory;
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    gate.finish_ephemeral(running, &req, 12, &observed).unwrap();
    assert_eq!(gate.graph().len(), 1);
}

#[test]
fn real_and_public_contexts_are_not_supported() {
    let (mut gate, mut req, observed) = setup(false, 100, true);
    req.purpose = Purpose::PersonalResearch;
    assert!(matches!(gate.authorize(req.clone(), 10, 30, &observed), Err(GateError::UnsupportedContext)));
    req.purpose = Purpose::SyntheticTest;
    req.destination = Destination::PublicExport;
    assert!(matches!(gate.authorize(req, 10, 30, &observed), Err(GateError::UnsupportedContext)));
}

#[test]
fn obligations_block_until_handlers_exist() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let id = PolicyId::new("synthetic").unwrap();
    let mut next = gate.registry().current(&id).unwrap().clone();
    next.revision += 1;
    next.obligations.insert(Obligation::Attribution("fictional".into()));
    gate.append_policy(id, next).unwrap();
    assert!(matches!(gate.authorize(req, 10, 30, &observed), Err(GateError::Blocked(Decision::ReviewRequired))));
}

#[test]
fn commit_rejects_another_transform_version() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    let mut artifact = output(false);
    if let Origin::Derived { transform, .. } = &mut artifact.origin {
        *transform = "synthetic-analysis/v2".into();
    }
    assert_eq!(
        gate.commit(running, &req, 12, &observed, artifact),
        Err(GateError::OutputMismatch)
    );
    assert_eq!(gate.graph().len(), 1);
}

#[test]
fn revocation_reports_committed_output_and_preserves_epoch_on_failure() {
    let (mut gate, req, observed) = setup(false, 100, true);
    let permit = gate.authorize(req.clone(), 10, 30, &observed).unwrap();
    let running = gate.start(permit, &req, 11, &observed).unwrap();
    gate.commit(running, &req, 12, &observed, output(false))
        .unwrap();
    let policy = PolicyId::new("synthetic").unwrap();
    let before = gate.registry().epoch();
    assert!(gate.revoke_with_impact(&policy, String::new()).is_err());
    assert_eq!(gate.registry().epoch(), before);
    let impact = gate.revoke_with_impact(&policy, "withdrawn".into()).unwrap();
    assert_eq!(impact.epoch, before + 1);
    assert_eq!(impact.affected, BTreeSet::from([id("source"), id("result")]));
}

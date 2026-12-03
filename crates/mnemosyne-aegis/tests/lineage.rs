use mnemosyne_aegis::lineage::{Artifact, ArtifactId, Digest, Graph, Limits, LineageError, Origin};
use mnemosyne_aegis::registry::{PolicyId, Registry};
use mnemosyne_aegis::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(name: &str) -> ArtifactId {
    ArtifactId::new(name).unwrap()
}

fn scope(name: &str) -> Scope {
    Scope {
        snapshot: "synthetic-v1".into(),
        field: name.into(),
    }
}

fn root(name: &str, private: bool) -> Artifact {
    Artifact {
        id: id(name),
        digest: Digest::from_bytes([1; 32]),
        private,
        origin: Origin::Source {
            scope: scope(name),
            manifest: Digest::from_bytes([2; 32]),
        },
    }
}

fn derived(name: &str, parents: &[&str], private: bool) -> Artifact {
    Artifact {
        id: id(name),
        digest: Digest::from_bytes([3; 32]),
        private,
        origin: Origin::Derived {
            parents: parents.iter().map(|name| id(name)).collect(),
            transform: "synthetic-transform-v1".into(),
            configuration: Digest::from_bytes([4; 32]),
        },
    }
}

fn graph() -> Graph {
    Graph::new(Limits::default()).unwrap()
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

fn grant(registry: &mut Registry, name: &str, c: &EvaluationContext, decision: Decision) {
    let mut grants = BTreeMap::new();
    for operation in [
        c.operation,
        Operation::Export,
        Operation::Publish,
        Operation::Redistribute,
    ] {
        grants.insert(
            GrantKey {
                operation,
                purpose: c.purpose,
                destination: c.destination,
            },
            decision,
        );
    }
    let mut p = PolicyRevision {
        revision: 1,
        scope: scope(name),
        status: Status::Proposed,
        evidence_id: "synthetic-evidence".into(),
        valid_from: 0,
        expires_at: Some(100),
        grants,
        obligations: BTreeSet::new(),
    };
    let policy_id = PolicyId::new(name).unwrap();
    registry.append(policy_id.clone(), p.clone()).unwrap();
    p.revision = 2;
    p.status = Status::Active;
    registry.append(policy_id, p).unwrap();
}

#[test]
fn diamond_deduplicates_ancestors_and_is_order_independent() {
    let mut g = graph();
    g.insert(root("source", false)).unwrap();
    g.insert(derived("left", &["source"], false)).unwrap();
    g.insert(derived("right", &["source"], false)).unwrap();
    g.insert(derived("join", &["left", "right"], false)).unwrap();
    let a = g.resolve(&[id("join"), id("left")]).unwrap();
    let b = g.resolve(&[id("left"), id("join")]).unwrap();
    assert_eq!(a.digests, b.digests);
    assert_eq!(a.digests.len(), 4);
    assert_eq!(a.inputs.len(), 1);
    assert_eq!(a.inputs[0].scope, scope("source"));
}

#[test]
fn malformed_insertions_do_not_mutate_graph() {
    let mut g = graph();
    g.insert(root("source", false)).unwrap();
    assert_eq!(g.insert(root("source", true)), Err(LineageError::DuplicateId));
    assert_eq!(
        g.insert(derived("missing", &["unknown"], false)),
        Err(LineageError::MissingNode)
    );
    assert_eq!(
        g.insert(derived("self", &["self"], false)),
        Err(LineageError::SelfReference)
    );
    assert_eq!(
        g.insert(derived("empty", &[], false)),
        Err(LineageError::EmptyParents)
    );
    assert_eq!(g.len(), 1);
}

#[test]
fn future_parent_cannot_form_cycle() {
    let mut g = graph();
    assert_eq!(
        g.insert(derived("a", &["b"], false)),
        Err(LineageError::MissingNode)
    );
    assert_eq!(
        g.insert(derived("b", &["a"], false)),
        Err(LineageError::MissingNode)
    );
    assert!(g.is_empty());
}

#[test]
fn empty_or_unknown_selection_blocks_evaluation() {
    let g = graph();
    let registry = Registry::default();
    assert_eq!(
        g.evaluate(&registry, &context(), &[]),
        Err(LineageError::EmptySelection)
    );
    assert_eq!(
        g.evaluate(&registry, &context(), &[id("missing")]),
        Err(LineageError::MissingNode)
    );
}

#[test]
fn depth_limit_applies_to_longest_branch() {
    let mut g = Graph::new(Limits {
        max_nodes: 10,
        max_depth: 1,
        max_edges: 10,
    })
    .unwrap();
    g.insert(root("source", false)).unwrap();
    g.insert(derived("first", &["source"], false)).unwrap();
    assert_eq!(
        g.insert(derived("second", &["source", "first"], false)),
        Err(LineageError::DepthLimit)
    );
    assert_eq!(g.len(), 2);
}

#[test]
fn graph_node_and_edge_limits_are_enforced() {
    let mut g = Graph::new(Limits {
        max_nodes: 3,
        max_depth: 3,
        max_edges: 1,
    })
    .unwrap();
    g.insert(root("a", false)).unwrap();
    g.insert(root("b", false)).unwrap();
    assert_eq!(
        g.insert(derived("join", &["a", "b"], false)),
        Err(LineageError::EdgeLimit)
    );
    g.insert(derived("one", &["a"], false)).unwrap();
    assert_eq!(g.insert(root("c", false)), Err(LineageError::NodeLimit));
}

#[test]
fn restricted_model_ancestor_blocks_derived_artifact() {
    let mut g = graph();
    g.insert(root("features", false)).unwrap();
    g.insert(root("model", false)).unwrap();
    g.insert(derived("embedding", &["features", "model"], false))
        .unwrap();
    let c = context();
    let mut registry = Registry::default();
    grant(&mut registry, "features", &c, Decision::Allow);
    assert_eq!(
        g.evaluate(&registry, &c, &[id("embedding")])
            .unwrap()
            .result
            .decision,
        Decision::ReviewRequired
    );
    grant(&mut registry, "model", &c, Decision::Deny);
    assert_eq!(
        g.evaluate(&registry, &c, &[id("embedding")])
            .unwrap()
            .result
            .decision,
        Decision::Deny
    );
}

#[test]
fn private_intermediate_taints_public_export() {
    let mut g = graph();
    g.insert(root("source", false)).unwrap();
    g.insert(derived("private", &["source"], true)).unwrap();
    g.insert(derived("output", &["private"], false)).unwrap();
    let mut c = context();
    c.destination = Destination::PublicExport;
    let mut registry = Registry::default();
    grant(&mut registry, "source", &c, Decision::Allow);
    let result = g.evaluate(&registry, &c, &[id("output")]).unwrap();
    assert_eq!(result.result.decision, Decision::Deny);
    assert!(result.result.reasons.contains(&Reason::PrivateBoundary));
}

#[test]
fn ancestor_revocation_changes_future_evaluation() {
    let mut g = graph();
    g.insert(root("source", false)).unwrap();
    g.insert(derived("output", &["source"], false)).unwrap();
    let c = context();
    let mut registry = Registry::default();
    grant(&mut registry, "source", &c, Decision::Allow);
    let first = g.evaluate(&registry, &c, &[id("output")]).unwrap();
    assert_eq!(first.result.decision, Decision::Allow);
    registry
        .revoke(&PolicyId::new("source").unwrap(), "synthetic".into())
        .unwrap();
    let next = g.evaluate(&registry, &c, &[id("output")]).unwrap();
    assert!(next.epoch > first.epoch);
    assert_eq!(next.result.decision, Decision::Deny);
}

#[test]
fn invalid_scope_and_transform_are_rejected() {
    let mut g = graph();
    let mut invalid = root("invalid", false);
    if let Origin::Source { scope, .. } = &mut invalid.origin {
        scope.field.clear();
    }
    assert_eq!(g.insert(invalid), Err(LineageError::InvalidScope));
    g.insert(root("source", false)).unwrap();
    let mut invalid = derived("invalid", &["source"], false);
    if let Origin::Derived { transform, .. } = &mut invalid.origin {
        transform.clear();
    }
    assert_eq!(g.insert(invalid), Err(LineageError::InvalidTransform));
}

#[test]
fn impact_follows_every_matching_root_through_joins() {
    let mut g = graph();
    g.insert(root("z", false)).unwrap();
    let mut same_scope = root("z", true);
    same_scope.id = id("y");
    g.insert(same_scope).unwrap();
    let mut other_snapshot = root("z", false);
    other_snapshot.id = id("other");
    if let Origin::Source { scope, .. } = &mut other_snapshot.origin {
        scope.snapshot = "synthetic-v2".into();
    }
    g.insert(other_snapshot).unwrap();
    g.insert(root("unrelated", false)).unwrap();
    g.insert(derived("b", &["z", "other"], false)).unwrap();
    g.insert(derived("a", &["y", "b", "z"], false)).unwrap();
    assert_eq!(
        g.affected_by_scope(&scope("z")),
        BTreeSet::from([id("z"), id("y"), id("b"), id("a")])
    );
    assert!(g.affected_by_scope(&scope("missing")).is_empty());
}

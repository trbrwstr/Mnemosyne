//! Pure policy intersection for trusted, pre-resolved synthetic inputs.
//! Not an execution gate: registry trust, complete lineage and evidence
//! verification must be established by later integration.

pub mod gate;
pub mod lineage;
pub mod registry;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Operation {
    Acquire,
    RetainRaw,
    Read,
    Normalize,
    Join,
    Analyze,
    ExtractFeatures,
    GenerateEmbedding,
    Train,
    Infer,
    Publish,
    Redistribute,
    Export,
    CommercialUse,
    Delete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Purpose {
    SyntheticTest,
    PersonalResearch,
    PublicResearch,
    Commercial,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Destination {
    EphemeralMemory,
    PrivateStore,
    PublicExport,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Decision {
    Allow,
    ReviewRequired,
    Deny,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Proposed,
    Active,
    Suspended,
    Revoked,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Obligation {
    Attribution(String),
    PreserveNotice(String),
    NoCommercial,
    PrivateOnly,
    NoThirdPartyTransmission,
    RetainUntil(u64),
    ShareAlikeReview,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Reason {
    EmptyInputs,
    MissingPolicy,
    MissingEvidence,
    InvalidRevision,
    InactivePolicy,
    RevokedPolicy,
    OutsideValidity,
    ScopeMismatch,
    UnknownPermission,
    ExplicitDenial,
    PrivateBoundary,
    CommercialRestriction,
    TransmissionRestriction,
    UnsupportedOperation,
    UnenforcedObligation,
    RetentionExpired,
    ShareAlikeUnresolved,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Scope {
    pub snapshot: String,
    pub field: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct GrantKey {
    pub operation: Operation,
    pub purpose: Purpose,
    pub destination: Destination,
}

/// A policy component applies to exactly one snapshot and field.
/// Multiple applicable policies must all be supplied by the trusted resolver.
#[derive(Clone, Debug)]
pub struct PolicyRevision {
    pub revision: u64,
    pub scope: Scope,
    pub status: Status,
    pub evidence_id: String,
    pub valid_from: u64,
    pub expires_at: Option<u64>,
    pub grants: BTreeMap<GrantKey, Decision>,
    pub obligations: BTreeSet<Obligation>,
}

#[derive(Clone, Debug)]
pub struct Input<'a> {
    pub scope: Scope,
    pub private: bool,
    pub policies: &'a [PolicyRevision],
}

#[derive(Clone, Debug)]
pub struct EvaluationContext {
    pub operation: Operation,
    pub purpose: Purpose,
    pub destination: Destination,
    /// Injected time, in UTC Unix seconds.
    pub now: u64,
    /// Exact obligations supported by trusted handlers for this request.
    /// Support is not completion; later execution must enforce them.
    pub supported_obligations: BTreeSet<Obligation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evaluation {
    pub decision: Decision,
    pub reasons: BTreeSet<Reason>,
    pub obligations: BTreeSet<Obligation>,
    pub retention_deadline: Option<u64>,
}

impl Evaluation {
    fn record(&mut self, decision: Decision, reason: Reason) {
        self.decision = self.decision.max(decision);
        self.reasons.insert(reason);
    }
}

/// Intersect all applicable grants. The caller is trusted to supply complete
/// policy ancestry and accurate privacy flags. No I/O or authorization token.
pub fn evaluate(context: &EvaluationContext, inputs: &[Input<'_>]) -> Evaluation {
    let mut result = Evaluation {
        decision: Decision::Allow,
        reasons: BTreeSet::new(),
        obligations: BTreeSet::new(),
        retention_deadline: None,
    };
    if inputs.is_empty() {
        result.record(Decision::ReviewRequired, Reason::EmptyInputs);
    }
    // Deletion requires a distinct maintenance gate. This evaluator cannot
    // establish that authority. CommercialUse is an additive grant only.
    if matches!(context.operation, Operation::Delete | Operation::CommercialUse) {
        result.record(Decision::ReviewRequired, Reason::UnsupportedOperation);
    }
    for input in inputs {
        if input.private && context.destination == Destination::PublicExport {
            result.record(Decision::Deny, Reason::PrivateBoundary);
        }
        if input.scope.snapshot.trim().is_empty() || input.scope.field.trim().is_empty() {
            result.record(Decision::ReviewRequired, Reason::ScopeMismatch);
        }
        if input.policies.is_empty() {
            result.record(Decision::ReviewRequired, Reason::MissingPolicy);
        }
        for policy in input.policies {
            if policy.scope != input.scope {
                result.record(Decision::ReviewRequired, Reason::ScopeMismatch);
                continue;
            }
            if policy.revision == 0 {
                result.record(Decision::ReviewRequired, Reason::InvalidRevision);
            }
            if policy.evidence_id.trim().is_empty() {
                result.record(Decision::ReviewRequired, Reason::MissingEvidence);
            }
            match policy.status {
                Status::Active => {}
                Status::Revoked => result.record(Decision::Deny, Reason::RevokedPolicy),
                Status::Proposed | Status::Suspended => {
                    result.record(Decision::ReviewRequired, Reason::InactivePolicy);
                }
            }
            if context.now < policy.valid_from
                || policy.expires_at.is_some_and(|end| context.now >= end)
            {
                result.record(Decision::ReviewRequired, Reason::OutsideValidity);
            }
            let mut required = BTreeSet::from([context.operation]);
            if context.purpose == Purpose::Commercial {
                required.insert(Operation::CommercialUse);
            }
            // Public boundary crossing requires explicit export and publish
            // permission, in addition to the requested processing operation.
            if context.destination == Destination::PublicExport {
                required.extend([Operation::Export, Operation::Publish, Operation::Redistribute]);
            }
            for operation in required {
                let key = GrantKey {
                    operation,
                    purpose: context.purpose,
                    destination: context.destination,
                };
                match policy.grants.get(&key) {
                    Some(Decision::Allow) => {}
                    Some(Decision::Deny) => {
                        result.record(Decision::Deny, Reason::ExplicitDenial);
                    }
                    _ => result.record(Decision::ReviewRequired, Reason::UnknownPermission),
                }
            }
            result.obligations.extend(policy.obligations.iter().cloned());
        }
    }
    for obligation in result.obligations.clone() {
        match &obligation {
            Obligation::NoCommercial if context.purpose == Purpose::Commercial => {
                result.record(Decision::Deny, Reason::CommercialRestriction);
            }
            Obligation::PrivateOnly if context.destination == Destination::PublicExport => {
                result.record(Decision::Deny, Reason::PrivateBoundary);
            }
            Obligation::NoThirdPartyTransmission
                if context.destination == Destination::PublicExport =>
            {
                result.record(Decision::Deny, Reason::TransmissionRestriction);
            }
            Obligation::RetainUntil(deadline) => {
                result.retention_deadline = Some(
                    result.retention_deadline.map_or(*deadline, |old| old.min(*deadline)),
                );
                if context.now >= *deadline {
                    result.record(Decision::Deny, Reason::RetentionExpired);
                }
            }
            // No compatibility resolver exists in this milestone.
            Obligation::ShareAlikeReview => {
                result.record(Decision::ReviewRequired, Reason::ShareAlikeUnresolved);
            }
            _ => {}
        }
        if !context.supported_obligations.contains(&obligation) {
            result.record(Decision::ReviewRequired, Reason::UnenforcedObligation);
        }
    }
    result
}

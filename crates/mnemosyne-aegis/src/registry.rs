//! In-memory registry for synthetic, trusted administrative inputs.
//! Not an authentication boundary or durable policy store.

use crate::{evaluate, Evaluation, EvaluationContext, Input, PolicyRevision, Scope, Status};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct PolicyId(String);

impl PolicyId {
    pub fn new(value: impl Into<String>) -> Result<Self, RegistryError> {
        let value = value.into();
        if value.trim().is_empty() || value.trim() != value {
            return Err(RegistryError::InvalidIdentifier);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryError {
    InvalidIdentifier,
    InvalidScope,
    MissingEvidence,
    InvalidValidity,
    InvalidRevision,
    ScopeChanged,
    InvalidTransition,
    UnknownPolicy,
    EpochOverflow,
}

#[derive(Clone, Debug, Default)]
pub struct Registry {
    epoch: u64,
    histories: BTreeMap<PolicyId, Vec<PolicyRevision>>,
}

#[derive(Clone, Debug)]
pub struct ScopedInput {
    pub scope: Scope,
    pub private: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistryEvaluation {
    pub epoch: u64,
    pub result: Evaluation,
}

impl Registry {
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn history(&self, id: &PolicyId) -> Option<&[PolicyRevision]> {
        self.histories.get(id).map(Vec::as_slice)
    }

    pub fn current(&self, id: &PolicyId) -> Option<&PolicyRevision> {
        self.histories.get(id).and_then(|history| history.last())
    }

    /// Append a validated immutable revision. New policies start Proposed.
    /// A revoked policy ID is terminal; no resurrection or deletion API.
    pub fn append(
        &mut self,
        id: PolicyId,
        revision: PolicyRevision,
    ) -> Result<u64, RegistryError> {
        if revision.scope.snapshot.trim().is_empty()
            || revision.scope.field.trim().is_empty()
            || revision.scope.snapshot.trim() != revision.scope.snapshot
            || revision.scope.field.trim() != revision.scope.field
        {
            return Err(RegistryError::InvalidScope);
        }
        if revision.evidence_id.trim().is_empty() {
            return Err(RegistryError::MissingEvidence);
        }
        if revision
            .expires_at
            .is_some_and(|end| end <= revision.valid_from)
        {
            return Err(RegistryError::InvalidValidity);
        }
        match self.current(&id) {
            None => {
                if revision.revision != 1 {
                    return Err(RegistryError::InvalidRevision);
                }
                if revision.status != Status::Proposed {
                    return Err(RegistryError::InvalidTransition);
                }
            }
            Some(previous) => {
                if previous.revision.checked_add(1) != Some(revision.revision) {
                    return Err(RegistryError::InvalidRevision);
                }
                if previous.scope != revision.scope {
                    return Err(RegistryError::ScopeChanged);
                }
                let allowed = matches!(
                    (previous.status, revision.status),
                    (Status::Proposed, Status::Proposed | Status::Active | Status::Revoked)
                        | (Status::Active, Status::Active | Status::Suspended | Status::Revoked)
                        | (Status::Suspended, Status::Suspended | Status::Active | Status::Revoked)
                );
                if !allowed {
                    return Err(RegistryError::InvalidTransition);
                }
            }
        }
        let next = self.epoch.checked_add(1).ok_or(RegistryError::EpochOverflow)?;
        self.histories.entry(id).or_default().push(revision);
        self.epoch = next;
        Ok(next)
    }

    /// Append a revocation retaining the prior scope, grants and obligations.
    pub fn revoke(
        &mut self,
        id: &PolicyId,
        evidence_id: String,
    ) -> Result<u64, RegistryError> {
        let mut next = self.current(id).cloned().ok_or(RegistryError::UnknownPolicy)?;
        next.revision = next.revision.checked_add(1).ok_or(RegistryError::InvalidRevision)?;
        next.status = Status::Revoked;
        next.evidence_id = evidence_id;
        self.append(id.clone(), next)
    }

    /// All current revisions for an exact scope, including non-active
    /// revisions. Never let an expired, suspended or revoked policy vanish.
    pub fn applicable(&self, scope: &Scope) -> Vec<PolicyRevision> {
        self.histories
            .values()
            .filter_map(|history| history.last())
            .filter(|revision| &revision.scope == scope)
            .cloned()
            .collect()
    }

    /// Resolve every registered component for each supplied scope.
    /// Scope completeness and privacy still depend on a trusted caller.
    pub fn evaluate(
        &self,
        context: &EvaluationContext,
        inputs: &[ScopedInput],
    ) -> RegistryEvaluation {
        let policies: Vec<_> = inputs
            .iter()
            .map(|input| self.applicable(&input.scope))
            .collect();
        let resolved: Vec<_> = inputs
            .iter()
            .zip(&policies)
            .map(|(input, policies)| Input {
                scope: input.scope.clone(),
                private: input.private,
                policies,
            })
            .collect();
        RegistryEvaluation {
            epoch: self.epoch,
            result: evaluate(context, &resolved),
        }
    }
}

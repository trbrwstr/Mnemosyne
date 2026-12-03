//! Synthetic-only, in-process execution authorization.
//! The gate owns its registry and graph. Trusted callers supply time, observed
//! digests and execution context. This module does not verify actual file bytes,
//! authenticate actors, enforce external side effects or provide durable tokens.

use crate::lineage::{Artifact, ArtifactId, Digest, Graph, LineageError, Origin};
use crate::registry::{PolicyId, Registry, RegistryError};
use crate::{Decision, Destination, EvaluationContext, Obligation, Operation, PolicyRevision, Purpose};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const MAX_TTL_SECONDS: u64 = 300;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub operation: Operation,
    pub purpose: Purpose,
    pub destination: Destination,
    pub inputs: BTreeSet<ArtifactId>,
    pub actor: String,
    /// Declared transform identifier, including its version when applicable.
    pub transform: String,
    pub configuration: Digest,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateError {
    Lineage(LineageError),
    Registry(RegistryError),
    InvalidRequest,
    UnsupportedContext,
    InvalidTtl,
    TimeOverflow,
    TimeRegression,
    DigestMismatch,
    Blocked(Decision),
    ForeignGate,
    RequestMismatch,
    StaleEpoch,
    Expired,
    PendingObligations,
    OutputMismatch,
}

impl From<LineageError> for GateError {
    fn from(value: LineageError) -> Self {
        Self::Lineage(value)
    }
}

impl From<RegistryError> for GateError {
    fn from(value: RegistryError) -> Self {
        Self::Registry(value)
    }
}

// Opaque, non-Clone typestate values. No public constructors or serialization.
struct Binding {
    owner: Rc<()>,
    request: Request,
    epoch: u64,
    issued_at: u64,
    expires_at: u64,
    digests: BTreeMap<ArtifactId, Digest>,
}

pub struct Permit(Binding);
pub struct Running(Binding);

/// Point-in-time impact of a successful policy revocation in this gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RevocationImpact {
    pub epoch: u64,
    pub affected: BTreeSet<ArtifactId>,
}

/// Owns one synthetic policy and provenance universe. No Clone implementation.
pub struct Gate {
    owner: Rc<()>,
    registry: Registry,
    graph: Graph,
    last_now: Option<u64>,
}

impl Gate {
    /// Only empty or trusted synthetic registries/graphs may be supplied.
    pub fn new(registry: Registry, graph: Graph) -> Self {
        Self {
            owner: Rc::new(()),
            registry,
            graph,
            last_now: None,
        }
    }

    pub fn append_policy(
        &mut self,
        id: PolicyId,
        revision: PolicyRevision,
    ) -> Result<u64, GateError> {
        Ok(self.registry.append(id, revision)?)
    }

    pub fn revoke_policy(&mut self, id: &PolicyId, evidence: String) -> Result<u64, GateError> {
        Ok(self.registry.revoke(id, evidence)?)
    }

    /// Revoke the policy and identify registered artifacts that use its scope.
    pub fn revoke_with_impact(
        &mut self,
        id: &PolicyId,
        evidence: String,
    ) -> Result<RevocationImpact, GateError> {
        let scope = self
            .registry
            .current(id)
            .ok_or(RegistryError::UnknownPolicy)?
            .scope
            .clone();
        let epoch = self.revoke_policy(id, evidence)?;
        Ok(RevocationImpact {
            epoch,
            affected: self.graph.affected_by_scope(&scope),
        })
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    fn observe_time(&mut self, now: u64) -> Result<(), GateError> {
        if self.last_now.is_some_and(|previous| now < previous) {
            return Err(GateError::TimeRegression);
        }
        self.last_now = Some(now);
        Ok(())
    }

    fn inspect(
        &self,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<(), GateError> {
        // This increment supports local synthetic execution only. Public
        // exports, acquisition, commercial use and maintenance are not wired.
        if request.purpose != Purpose::SyntheticTest
            || request.destination == Destination::PublicExport
            || !matches!(
                request.operation,
                Operation::Read
                    | Operation::Normalize
                    | Operation::Join
                    | Operation::Analyze
                    | Operation::ExtractFeatures
                    | Operation::GenerateEmbedding
                    | Operation::Train
                    | Operation::Infer
            )
        {
            return Err(GateError::UnsupportedContext);
        }
        if request.inputs.is_empty()
            || request.actor.trim().is_empty()
            || request.actor.trim() != request.actor
            || request.actor.len() > 256
            || request.transform.is_empty()
            || request.transform.trim() != request.transform
            || request.transform.len() > 256
        {
            return Err(GateError::InvalidRequest);
        }
        let ids: Vec<_> = request.inputs.iter().cloned().collect();
        let resolved = self.graph.resolve(&ids)?;
        if &resolved.digests != observed {
            return Err(GateError::DigestMismatch);
        }
        let context = EvaluationContext {
            operation: request.operation,
            purpose: request.purpose,
            destination: request.destination,
            now,
            // Fail closed until real obligation handlers exist.
            supported_obligations: BTreeSet::<Obligation>::new(),
        };
        let result = self.registry.evaluate(&context, &resolved.inputs).result;
        if result.decision != Decision::Allow {
            return Err(GateError::Blocked(result.decision));
        }
        if !result.obligations.is_empty() {
            return Err(GateError::PendingObligations);
        }
        Ok(())
    }

    pub fn authorize(
        &mut self,
        request: Request,
        now: u64,
        ttl_seconds: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<Permit, GateError> {
        self.observe_time(now)?;
        if ttl_seconds == 0 || ttl_seconds > MAX_TTL_SECONDS {
            return Err(GateError::InvalidTtl);
        }
        let expires_at = now.checked_add(ttl_seconds).ok_or(GateError::TimeOverflow)?;
        self.inspect(&request, now, observed)?;
        Ok(Permit(Binding {
            owner: Rc::clone(&self.owner),
            request,
            epoch: self.registry.epoch(),
            issued_at: now,
            expires_at,
            digests: observed.clone(),
        }))
    }

    fn recheck(
        &mut self,
        binding: &Binding,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<(), GateError> {
        if !Rc::ptr_eq(&self.owner, &binding.owner) {
            return Err(GateError::ForeignGate);
        }
        self.observe_time(now)?;
        if now < binding.issued_at {
            return Err(GateError::TimeRegression);
        }
        if now >= binding.expires_at {
            return Err(GateError::Expired);
        }
        if &binding.request != request {
            return Err(GateError::RequestMismatch);
        }
        if binding.epoch != self.registry.epoch() {
            return Err(GateError::StaleEpoch);
        }
        if &binding.digests != observed {
            return Err(GateError::DigestMismatch);
        }
        // Time-dependent source grants can expire without an epoch change.
        self.inspect(request, now, observed)
    }

    /// Consume the permit. Failure also consumes it.
    pub fn start(
        &mut self,
        permit: Permit,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<Running, GateError> {
        self.recheck(&permit.0, request, now, observed)?;
        Ok(Running(permit.0))
    }

    /// A checkpoint consumes the running handle and returns it only on success.
    pub fn checkpoint(
        &mut self,
        running: Running,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<Running, GateError> {
        self.recheck(&running.0, request, now, observed)?;
        Ok(running)
    }

    /// Consume authorization and register one derived graph node atomically
    /// within this mutable borrow. No external storage publication occurs.
    /// Independent retention permission is required for PrivateStore outputs.
    pub fn commit(
        &mut self,
        running: Running,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
        output: Artifact,
    ) -> Result<(), GateError> {
        self.recheck(&running.0, request, now, observed)?;
        // Ephemeral operations must not register retained output.
        if request.destination != Destination::PrivateStore {
            return Err(GateError::UnsupportedContext);
        }
        let ids: Vec<_> = request.inputs.iter().cloned().collect();
        let resolved = self.graph.resolve(&ids)?;
        match &output.origin {
            Origin::Derived { parents, transform, configuration }
                if parents == &request.inputs
                    && transform == &request.transform
                    && configuration == &request.configuration
                    && (!resolved.private || output.private) => {}
            _ => return Err(GateError::OutputMismatch),
        }
        let retention = EvaluationContext {
            operation: Operation::RetainRaw,
            purpose: request.purpose,
            destination: request.destination,
            now,
            supported_obligations: BTreeSet::new(),
        };
        let decision = self.registry.evaluate(&retention, &resolved.inputs).result;
        if decision.decision != Decision::Allow {
            return Err(GateError::Blocked(decision.decision));
        }
        if !decision.obligations.is_empty() {
            return Err(GateError::PendingObligations);
        }
        self.graph.insert(output)?;
        Ok(())
    }

    /// Complete an ephemeral operation without registering an output.
    pub fn finish_ephemeral(
        &mut self,
        running: Running,
        request: &Request,
        now: u64,
        observed: &BTreeMap<ArtifactId, Digest>,
    ) -> Result<(), GateError> {
        self.recheck(&running.0, request, now, observed)?;
        if request.destination != Destination::EphemeralMemory {
            return Err(GateError::UnsupportedContext);
        }
        Ok(())
    }
}

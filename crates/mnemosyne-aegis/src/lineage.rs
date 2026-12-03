//! Append-only synthetic provenance graph.
//! Registration is trusted; digests and completeness of captured dependencies
//! are not independently verified. No authorization token is issued.

use crate::registry::{Registry, RegistryEvaluation, ScopedInput};
use crate::{EvaluationContext, Scope};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ArtifactId(String);

impl ArtifactId {
    pub fn new(value: impl Into<String>) -> Result<Self, LineageError> {
        let value = value.into();
        if value.is_empty() || value.trim() != value || value.len() > 256 {
            return Err(LineageError::InvalidId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Digest([u8; 32]);

impl Digest {
    /// Declared digest only; verification against actual bytes is deferred.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Debug)]
pub enum Origin {
    Source {
        scope: Scope,
        manifest: Digest,
    },
    Derived {
        parents: BTreeSet<ArtifactId>,
        transform: String,
        configuration: Digest,
    },
}

#[derive(Clone, Debug)]
pub struct Artifact {
    pub id: ArtifactId,
    pub digest: Digest,
    pub private: bool,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageError {
    InvalidId,
    InvalidScope,
    InvalidTransform,
    DuplicateId,
    MissingNode,
    EmptyParents,
    EmptySelection,
    SelfReference,
    NodeLimit,
    DepthLimit,
    EdgeLimit,
    InvalidLimits,
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_edges: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_nodes: 4096,
            max_depth: 64,
            max_edges: 16384,
        }
    }
}

#[derive(Clone, Debug)]
struct Stored {
    artifact: Artifact,
    depth: usize,
}

#[derive(Clone, Debug)]
pub struct Graph {
    nodes: BTreeMap<ArtifactId, Stored>,
    limits: Limits,
    edge_count: usize,
}

#[derive(Clone, Debug)]
pub struct Resolved {
    /// Includes selected artifacts and all ancestors, sorted by identifier.
    pub digests: BTreeMap<ArtifactId, Digest>,
    pub inputs: Vec<ScopedInput>,
    pub private: bool,
}

impl Graph {
    pub fn new(limits: Limits) -> Result<Self, LineageError> {
        if limits.max_nodes == 0 || limits.max_edges == 0 {
            return Err(LineageError::InvalidLimits);
        }
        Ok(Self {
            nodes: BTreeMap::new(),
            limits,
            edge_count: 0,
        })
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Existing-parent-only insertion with immutable identities guarantees
    /// acyclicity by construction. No mutation or replacement of ancestry.
    pub fn insert(&mut self, artifact: Artifact) -> Result<(), LineageError> {
        if self.nodes.contains_key(&artifact.id) {
            return Err(LineageError::DuplicateId);
        }
        if self.nodes.len() >= self.limits.max_nodes {
            return Err(LineageError::NodeLimit);
        }

        let (depth, edges) = match &artifact.origin {
            Origin::Source { scope, .. } => {
                if scope.snapshot.trim().is_empty()
                    || scope.field.trim().is_empty()
                    || scope.snapshot.trim() != scope.snapshot
                    || scope.field.trim() != scope.field
                {
                    return Err(LineageError::InvalidScope);
                }
                (0, 0)
            }
            Origin::Derived {
                parents, transform, ..
            } => {
                if parents.is_empty() {
                    return Err(LineageError::EmptyParents);
                }
                if transform.trim().is_empty() {
                    return Err(LineageError::InvalidTransform);
                }
                if parents.contains(&artifact.id) {
                    return Err(LineageError::SelfReference);
                }
                let mut depth = 0;
                for parent in parents {
                    let node = self.nodes.get(parent).ok_or(LineageError::MissingNode)?;
                    depth = depth.max(
                        node.depth
                            .checked_add(1)
                            .ok_or(LineageError::DepthLimit)?,
                    );
                }
                (depth, parents.len())
            }
        };
        if depth > self.limits.max_depth {
            return Err(LineageError::DepthLimit);
        }
        let edge_count = self
            .edge_count
            .checked_add(edges)
            .ok_or(LineageError::EdgeLimit)?;
        if edge_count > self.limits.max_edges {
            return Err(LineageError::EdgeLimit);
        }
        self.nodes
            .insert(artifact.id.clone(), Stored { artifact, depth });
        self.edge_count = edge_count;
        Ok(())
    }

    /// Iterative bounded traversal, deduplicating shared ancestors. A private
    /// flag anywhere in the ancestry taints the entire selected operation.
    pub fn resolve(&self, selected: &[ArtifactId]) -> Result<Resolved, LineageError> {
        if selected.is_empty() {
            return Err(LineageError::EmptySelection);
        }
        if selected.len() > self.limits.max_nodes {
            return Err(LineageError::NodeLimit);
        }
        let mut pending: BTreeSet<_> = selected.iter().cloned().collect();
        let mut digests = BTreeMap::new();
        let mut scopes = BTreeSet::new();
        let mut private = false;
        let mut edges = 0usize;
        while let Some(id) = pending.pop_first() {
            if digests.contains_key(&id) {
                continue;
            }
            if digests.len() >= self.limits.max_nodes {
                return Err(LineageError::NodeLimit);
            }
            let node = self.nodes.get(&id).ok_or(LineageError::MissingNode)?;
            if node.depth > self.limits.max_depth {
                return Err(LineageError::DepthLimit);
            }
            private |= node.artifact.private;
            digests.insert(id, node.artifact.digest.clone());
            match &node.artifact.origin {
                Origin::Source { scope, .. } => {
                    scopes.insert(scope.clone());
                }
                Origin::Derived { parents, .. } => {
                    edges = edges
                        .checked_add(parents.len())
                        .ok_or(LineageError::EdgeLimit)?;
                    if edges > self.limits.max_edges {
                        return Err(LineageError::EdgeLimit);
                    }
                    pending.extend(
                        parents
                            .iter()
                            .filter(|parent| !digests.contains_key(*parent))
                            .cloned(),
                    );
                }
            }
        }
        if scopes.is_empty() {
            return Err(LineageError::EmptyParents);
        }
        let inputs = scopes
            .into_iter()
            .map(|scope| ScopedInput { scope, private })
            .collect();
        Ok(Resolved {
            digests,
            inputs,
            private,
        })
    }

    /// Find roots in the exact scope and every artifact derived from them.
    /// Depth strictly increases along each edge, so one ordered pass suffices.
    pub fn affected_by_scope(&self, scope: &Scope) -> BTreeSet<ArtifactId> {
        let mut nodes: Vec<_> = self.nodes.values().collect();
        nodes.sort_unstable_by_key(|node| node.depth);
        let mut affected = BTreeSet::new();
        for node in nodes {
            let matches = match &node.artifact.origin {
                Origin::Source { scope: source, .. } => source == scope,
                Origin::Derived { parents, .. } => parents.iter().any(|id| affected.contains(id)),
            };
            if matches {
                affected.insert(node.artifact.id.clone());
            }
        }
        affected
    }

    /// Resolve ancestry before evaluation. An error blocks the request;
    /// callers must not fall back to evaluating a partial input list.
    pub fn evaluate(
        &self,
        registry: &Registry,
        context: &EvaluationContext,
        selected: &[ArtifactId],
    ) -> Result<RegistryEvaluation, LineageError> {
        let resolved = self.resolve(selected)?;
        Ok(registry.evaluate(context, &resolved.inputs))
    }
}

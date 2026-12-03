# Phase 0B.5 — Aegis policy architecture
Status: proposed design, not legal clearance or implemented enforcement. Based on LICENSING.md, CANONICAL_SCHEMA.md and PILOT_DATASETS.md. Zero paid resources. No real source, model or personal export approved by this specification.

## 1. Trust and scope
Aegis is a deterministic, fail-closed authorization service for data operations, not a lawyer or autonomous license interpreter. Human reviewers enter evidence-backed, versioned grants and obligations. A source adapter, user flag or model cannot grant itself permission. Evaluate at the actual operation boundary, not just at ingestion. Protect local data against accidental misuse by application components; this is not DRM or a sandbox against a privileged host administrator.

## 2. Requests and policy objects
A request names operation, input assertion/artifact IDs and exact field selectors, purpose (synthetic test, personal research, public research, commercial), actor/capability, destination (ephemeral memory, private store, approved public export), jurisdiction/context when relevant, time, policy revision and expected input digests. No implicit scope expansion. Validate known operation, identities, destination and nonempty lineage before evaluation. Original synthetic roots have explicit project-authored manifests; no anonymous root artifact.

Operation vocabulary: Acquire, RetainRaw, Read, Normalize, Join, Analyze, ExtractFeatures, GenerateEmbedding, Train, Infer, Publish, Redistribute, Export, CommercialUse, Delete. CommercialUse is an additional required permission for every operation in commercial context, not an alternative to it. Publish/Redistribute/Export distinguish boundary crossing; require all applicable permissions. Deletion for safety/retention is a separate privileged maintenance path and never grants read/analysis rights.

Policy record: policy_id, revision, source/snapshot/field scope, exact license and service terms references/digests, grant evidence, reviewer identity, review timestamp, validity interval, allowed/denied/unknown per operation and purpose, allowed destinations, obligations, status (proposed, active, suspended, revoked, expired), supersedes, reason codes. Immutable revisions and append-only decision history. No free-text license string grants permission. A source-wide grant must expressly cover a field; field rules can narrow it, not broaden an upstream restriction. Independent authorized evidence may justify a distinct input assertion; never launder a restricted assertion through relabeling.

## 3. Decision algebra
Decision values: Allow, Deny, ReviewRequired. Only Allow permits execution. All known applicable constraints must be satisfied.
| Inputs or condition | Decision |
|---|---|
| Any applicable explicit prohibition, privacy boundary violation or revoked grant | Deny |
| No prohibition, but missing evidence, unknown operation permission, expired approval, unresolved scope or conflicting obligations | ReviewRequired |
| All required grants active and allow, all obligations enforceable and context matches | Allow |
Deny takes precedence over ReviewRequired; both fail closed. Empty input ancestry, missing node, cycle, untrusted manifest or unsupported policy revision cannot allow. Evaluate all inputs, including models and intermediate artifacts. A join of approved metadata and restricted tags is not automatically approved; a derived aggregate is not automatically unrestricted. For combined inputs, allowed operation/purpose/destination sets intersect, obligations accumulate, earliest applicable retention deadline wins. Incompatible obligations block pending review; do not invent legal compatibility. Distinguish contractual acquisition restrictions from copyright licenses and privacy rules. Evaluate separately and combine conservatively. Retention and redistribution rights are independent.

## 4. Obligations
Structured obligations include attribution (source, required credit and license link), notice preservation, permitted destination, no-commercial use, share-alike review, deletion/retention deadline, no third-party transmission and private visibility. Use typed obligations with handler version, enforcement phase (before execution, before commit, before export, scheduled retention) and completion evidence. Unknown obligation or missing handler => ReviewRequired. Do not treat noncommercial restrictions as automatically compatible with downstream licenses. Do not silently drop obligations during serialization or feature extraction.

## 5. Execution and lineage
1. Preflight source/operation and permissions before requesting or retaining any external payload; request only allowlisted fields where possible.
2. Parse within bounded staging memory; discard unexpected restricted fields without logging or persistence. If safe acquisition/inspection cannot be authorized, do not fetch.
3. Resolve assertions and artifacts to exact policy revision and content digest. Traverse DAG of derivations with bounded depth/node count and cycle detection; reject malformed or incomplete graph.
4. Evaluate operation, purpose, destination and obligations. Emit decision with reasons and evidence IDs, without raw private data.
5. Issue short-lived, operation-bound authorization carrying input digests, policy epoch and destination. Only trusted execution boundary may consume it. No reusable blanket token.
6. Recheck policy epoch, input digests and obligations at publication/commit; if changed, abort and discard staged output. Atomic commit of output, lineage and decision. For long jobs revalidate at checkpoints.
7. Output artifact references all contributing assertions/artifacts/models and transform version/config digest. Never rely on caller-declared lineage alone where engine can capture reads.
8. Re-evaluate every downstream use; cache by full request digest, policy epoch and lineage digest. No stale allow after revocation or expiry. Deny on unavailable policy store.

## 6. Quarantine, revocation and deletion
Quarantine means blocked from analytics; not permission to persist content. Store only permitted minimal reason/identifier/digest; if raw storage denied, discard bytes. Quarantine review requires explicit evidence, not manual bypass. Revocation increments policy epoch, blocks new jobs, cancels affected work and traverses reverse lineage to mark dependent features, embeddings, models, indexes, projections and exports stale/unavailable. Delete or isolate according to actual obligations; derived artifacts may require recomputation from clean inputs. Track public exports and notify maintainer of irreversible disclosures; cannot promise remote deletion. Do not claim exact machine unlearning. Keep only lawful minimal audit/tombstone data; protect against hash linkage of private data. Retention cleanup is idempotent and records failures; backups included in retention design. User deletion must not be blocked by analysis permissions.

## 7. Initial source rules
| Source component | Initial state |
|---|---|
| Project-authored synthetic fixtures | Candidate for explicit local test grants; no external data |
| MusicBrainz core fields | ReviewRequired until exact approved source scope/terms |
| MusicBrainz supplementary tags/ratings/annotations | Separate restricted policy; exclude from CC0 lane |
| AcousticBrainz low-level features | ReviewRequired until exact snapshot/source approved |
| Spotify API content | Deny analytical, training, inference and embedding operations; no MVP adapter |
| Spotify personal exports | ReviewRequired; do not acquire or process for pilot |
| FMA track audio | ReviewRequired per track and operation; exclude Echo Nest features |
| Unapproved model weights | ReviewRequired; no load/inference |
| Private user observations | Private only; explicit authorized operations; no public export |
No blanket commercial approval. Public repository is not a grant of software license. Policy fixtures are hypothetical and not source approvals.

## 8. Rust implementation proposal
Create mnemosyne-aegis only when implementation begins. Dependency-free pure evaluator first; domain enums for Operation, Purpose, Destination, Decision, ReasonCode, Obligation, PolicyRevision and EvaluationContext. Use typed IDs, deterministic ordering and injected clock/epoch (no hidden wall clock in evaluator). Separate policy registry, lineage repository, execution gate and audit sink traits. First in-memory synthetic implementation, then persistence after ADR-001. No network, legal-text parser, database or model dependency required for evaluator. Deny by default for new enum variants or unrecognized deserialized values. No unsafe. Later integration through Archive and Cortex interfaces; prevent direct unrestricted storage/export paths. Audit is metadata-only and access-controlled.

## 9. Acceptance matrix
| Test | Expected behavior |
|---|---|
| Explicit valid synthetic grant | Allow only requested scope |
| Missing policy, unknown field, unknown purpose | ReviewRequired |
| Denied input plus allowed input | Deny regardless of order |
| Missing evidence plus explicit denial | Deny |
| Allowed input plus unknown model license | ReviewRequired |
| Noncommercial input, commercial job | Deny or ReviewRequired as recorded; never allow |
| Private record in public export | Deny |
| Mixed source field licensing | Restricted component cannot enter permissive lane |
| Attribution obligation without handler | ReviewRequired |
| Conflicting obligations | ReviewRequired |
| Missing lineage, cycle, oversized graph | Fail closed |
| Different digest or expired authorization | Reject execution/commit |
| Policy revoked between preflight and commit | Reject and discard staged output |
| Revocation of ancestor | Invalidate all dependent artifacts |
| Denied raw retention | No quarantined raw bytes |
| Deletion under denied read | Authorized maintenance deletion succeeds |
| Repeated evaluations with same context | Identical outcome and ordered reasons |
| Permuted input order | Same decision and obligations |
| Audit inspection | No private payload, secret or local path |
Property tests: adding a restrictive input cannot broaden allowed scope; unknown never becomes allow by omission; policy intersection is commutative/idempotent for grants; obligations are not lost; no empty ancestry bypass. Test crash/retry and publication atomicity during storage integration. Use synthetic fixtures only, no real data.

## 10. Open ADRs and gate
ADR-003 remains proposed: exact policy serialization, reviewer authorization, signature/tamper-evidence mechanism, graph limits, persistent transactions, retention scheduler and concurrency design require implementation review. Project license, source approvals, live source smoke tests and foundation CI remain open. Phase 0B design sequence complete upon review of this document, but Phase 0 feasibility exit gate is NOT met. Next: synthetic-first Aegis evaluator and Archive fixtures, with local tests where available; no real acquisition or paid infrastructure. No changes to billing or CI verification.

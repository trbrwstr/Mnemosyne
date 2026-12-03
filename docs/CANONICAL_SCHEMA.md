# Phase 0B.4 — Canonical music data architecture
Status: proposed for review; no migrations, database or external ingestion implemented. Builds on SOURCE_FEASIBILITY.md and PILOT_DATASETS.md. Zero paid resources. Physical database choice remains subject to ADR and benchmark.

## 1. Principles
Separate musical works, recorded performances, releases, track placements and digital audio assets. Internal opaque UUIDs are stable; external identifiers are scoped by provider and entity type, never primary keys. Preserve uncertainty, original assertions, version history and source rights. No destructive automatic merges. Missing values are not zero, false or evidence of absence. Synthetic identities are namespaced and never represented as real MBIDs.

## 2. Logical entities
All IDs below are internal UUIDs unless noted. UTC timestamps for events; partial dates preserve precision (year/month/day/unknown). Foreign keys are mandatory except explicitly optional associations. All source-derived facts reference assertion/provenance records.

| Entity | Key fields and grain |
|---|---|
| artist | artist_id, display_name, kind; one person/group/other credited entity |
| artist_alias | alias_id, artist_id, text, locale, alias_type, assertion_id |
| artist_credit | credit_id; ordered credit group |
| credit_member | credit_id, position (composite key), artist_id, credited_name, join_phrase, role |
| work | work_id, title; underlying composition |
| recording | recording_id, title, duration_ms nullable, version_kind nullable, credit_id nullable; recorded performance |
| recording_work | recording_id, work_id, relation_kind, assertion_id; many-to-many |
| release_group | group_id, title, type nullable, credit_id nullable |
| release | release_id, group_id nullable, title, release_date partial, country nullable, credit_id nullable |
| medium | medium_id, release_id, position, format nullable; unique release/position |
| track | track_id, medium_id, position, display_number, title, recording_id, credit_id nullable, duration_ms nullable; unique medium/position |
| audio_asset | asset_id, recording_id nullable, SHA256 bytes, codec, sample_rate_hz, channels, duration_samples, local locator private; one distinct binary |
| external_identity | identity_id, entity_type, entity_id, namespace, normalized_value, status, assertion_id |
| relationship | relation_id, typed endpoints, relation_type, assertion_id; documented and inferred separate |
| annotation | annotation_id, target type/id, vocabulary, value, assertion_id; never assume genre/tag CC0 |
| preference | preference_id, local_profile_id, recording_id, type, value, observed_at nullable, assertion_id; private |
| listening_event | event_id, local_profile_id, recording_id nullable, event_time_utc, played_ms nullable, source_event_key nullable, assertion_id; private, not implemented in MVP |

Artist credits preserve credited spelling, order and joining punctuation. A recording may appear on many releases; a release may contain multiple media. A cover is a different recording linked to the same work if evidenced. A remaster can be a distinct asset or recording according to source identity evidence; do not infer equivalence automatically. ISRC is a candidate matching key, not guaranteed globally unique in dirty data. External MBID redirects retain old aliases and current target; do not rewrite historical evidence.

## 3. Provenance and ingestion
| Entity | Grain / fields |
|---|---|
| source | source_id, provider, namespace, trust boundary |
| source_snapshot | snapshot_id, source_id, version, retrieval time, terms URI and digest, content manifest digest |
| ingest_run | run_id, snapshot_id, schema_version, config_digest, start/end, status, counters |
| source_record | record_id, run_id, source_native_key, payload_digest, permitted raw locator nullable, status |
| assertion | assertion_id, record_id, typed subject, field path, typed value or value digest, observed_at, policy_ref, supersedes nullable |
| artifact | artifact_id, type, schema_version, digest, creator_run, policy_ref, visibility |
| derivation | output_artifact_id, input_artifact_id or assertion_id, operation, transform_version, config_digest |

Field-level assertions separate MusicBrainz core from supplementary fields; do not persist restricted raw fields in a CC0-only store. Before retaining or transforming a payload, enforce operation permissions. Store permitted hashes/metadata only when allowed. Aegis determines permissions at ingest, read, processing and export; unknown/revoked decisions block use. Derived artifact restrictions are the intersection of applicable permissions plus cumulative obligations; unresolved conflicts quarantine. This is a schema contract, not an implemented policy engine. Record supersession and tombstones, preserve non-sensitive audit metadata only where permitted. Deletion invalidates downstream artifacts and indexes.

## 4. Feature and experiment model
| Entity | Fields |
|---|---|
| feature_schema | schema_id, namespace, version, feature name, dtype, unit, shape, extractor_version, normalization contract |
| feature_observation | observation_id, recording_id, asset_id nullable, source_submission_key nullable, segment start/end nullable, schema_id, value nullable, status, assertion_id or artifact_id |
| embedding | embedding_id, recording_id, segment nullable, view, model_manifest_id, dimensions, dtype, vector artifact, normalization_version |
| model_manifest | model_id, exact checkpoint, weight digest, runtime/version, license decision, training-data evidence |
| experiment | experiment_id, cohort manifest digest, code revision, config digest, seed, environment, input artifacts, metric definition version, status |
| cluster_assignment | experiment_id, recording_id, cluster_label nullable, membership nullable, status |
| projection | experiment_id, recording_id, coordinate vector, method and dimension |

Feature statuses: valid, not_available, not_requested, invalid, withheld, failed. Transport failure is not absence. Non-finite numeric values rejected or explicitly invalid; no implicit imputation. Distinguish track duration from segment bounds; use integer sample coordinates when source supplies sample rate, otherwise explicit millisecond bounds. AcousticBrainz submission key includes recording MBID, offset and snapshot; keep separate observations rather than overwrite duplicates. Offset zero is pilot baseline only. No vectors compared across incompatible schemas/models without documented calibration. Cluster noise distinct from unprocessed. Projection coordinates not authoritative similarity.

## 5. Resolution workflow
1. Validate source, scope and policy before parsing/storing permitted fields. Preserve original text; derive versioned normalization (Unicode NFC, casefold, whitespace; do not discard accents or version suffixes in authoritative identity).
2. Exact verified provider identifier resolves only within same entity type; conflicting mappings quarantine. Follow verified redirects with cycle detection.
3. ISRC generates candidates; check artist credit, title, duration and version evidence. Never auto-merge on ISRC alone.
4. Search normalized title/artist; rank candidates with explicit evidence from credit, duration, release year and version compatibility. Unknown fields do not count as agreement. Fuzzy similarity is not calibrated probability.
5. Exact authoritative mapping may auto-accept; fuzzy candidates initially require manual review. Record accepted/rejected/unresolved/conflict status, candidate list, evidence, resolver version and reviewer decision.
6. Audio fingerprints only if lawful and separately approved; matching is advisory. Reversible merge/split proposal records, never silent destructive merge; invalidate affected downstream features and experiment results.
7. Re-import idempotent by source snapshot/native key/payload digest; changed payload creates superseding assertions. Stable canonical IDs across reruns.

## 6. Storage and access proposal
DuckDB + Parquet for approved analytical data; SQLite for private app state, job checkpoints and resolution review is a candidate split. Avoid cross-database foreign-key assumptions: enforce logical consistency through validated manifests and application transactions, publish immutable analytical snapshots atomically. Test migrations and recovery; no multiwriter DuckDB assumptions. Keep private profiles/events/local paths in separate local store with restrictive permissions; exclude by construction from public exports. No mandatory vector database until exact retrieval baseline measured. Schema versions and migrations must be explicit. Use parameterized queries, bounded imports, transaction rollback, integrity checks and portable exports. No SQL migration in this design-only milestone.

## 7. Integrity and acceptance tests
- Distinct work/recording/release/track/asset cardinalities; one recording on two releases, same work with cover, live and remastered versions.
- Ordered artist credits, Unicode aliases and partial dates round-trip without loss.
- Duplicate import idempotence; conflicting MBIDs/ISRC candidates trigger review; redirect cycles fail safely.
- Unknown/null fields preserved; invalid durations, dangling references and nonfinite features rejected.
- Multiple AcousticBrainz submissions retained; missing vs failed vs withheld distinct.
- Source component licensing and derived lineage preserved through joins; denied or unknown policy cannot publish.
- Deletion/supersession invalidates downstream indexes, snapshots and derived artifacts.
- Private preference/event records never appear in public fixtures, logs or exports.
- Synthetic cases in SYN-001: 40 metadata cases to be enumerated in implementation; no real identities needed.
- Measure resolution precision against reviewed truth; recall only with known ground truth. Report requested/resolved/ambiguous/unavailable/failure counts separately and per era.

## 8. Open decisions and follow-up
ADR-001 physical storage and transaction boundaries; ADR-002 identity model acceptance; ADR-003 Aegis policy and lineage (0B.5); ADR-004 concrete feature schemas; UUID generation strategy; normalization library; exact physical types and migration tooling; private profile retention. No external source approval implied. CI checkout failure remains a blocker for verified implementation. No paid infrastructure, private records or datasets introduced. Next: Aegis specification, then synthetic-first implementation after validation.

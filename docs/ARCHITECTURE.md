# Architecture
Status: proposed unless explicitly implemented.

```mermaid
flowchart TD
  S[Approved sources] --> A[Archive staging]
  A --> G[Aegis policy gate]
  G -->|allowed| D[Canonical storage]
  G -->|unknown or denied| Q[Quarantine]
  D --> C[Cortex]
  C --> T[Atlas and Echo]
  D --> H[Chronicle and Lineage]
  T --> P[Prism and Muse]
  H --> P
  P --> I[CLI and Workbench]
```
All processing and export boundaries enforce policy, not only ingress. Derived artifacts inherit applicable restrictions and lineage. Keep Spotify integration isolated if ever approved; never route its API content into analysis.

## Contracts
Source adapter: identify source, capabilities, configuration validation, bounded incremental ingestion and cursor/checksum manifest. Storage: canonical IDs, raw staging, migration/version tracking, transaction boundaries and snapshot exports. Jobs: idempotent operations, checkpointing, bounded queues, cancellation, progress and sanitized errors. Aegis: operation-specific allow/deny/review, restrictive default, versioned decisions, inherited constraints, deletion propagation. Cortex: immutable feature schema, units, parameter hashes, model manifests, recording identity and segment bounds. Atlas/Echo: experiment ID, input vector version, missingness policy, seeds, distances and metrics. API: typed requests/results, versioned schemas; no direct database access from frontend.

## Proposed storage
DuckDB/Parquet for analytics, SQLite for local app/job state, optional vector index after exact-search benchmark. Recordings, works, releases and track placements are separate; many-to-many artist credits. Store provenance per source record and derived artifact. No user data or model weights in Git. Atomic exports and explicit migration tests.

## Incremental Rust workspace
Initial: mnemosyne-core and mnemosyne-cli only. Later introduce domain/storage/archive/resolution/aegis/audio/dsp/features/embeddings/atlas/echo/prism/chronicle/lineage/muse/jobs/api crates as justified. Python experiments remain separate from production. Adapters may become modules or crates when boundaries warrant. Prefer simple dependencies and avoid duplicated Rust/Python implementations until baseline validated.

## Proposed interfaces
CLI: init, sources list/audit, import, resolve, enrich, features import, analyze, embeddings build, atlas cluster, echo similar, prism report, provenance inspect, export, serve. Only version/help scaffold currently exists.
Local API candidate: /v1/health, /recordings, /artists, /imports, /jobs/{id}, /atlas, /clusters, /recordings/{id}/features, /similarity/search, /prism/profile, /chronicle, /lineage/{id}, /muse/compose, /provenance/{id}, /experiments. Not implemented. Bind loopback; authenticated local access and no remote exposure by default.

## ADR backlog
ADR-001 storage split and migration; 002 identity model; 003 policy representation and derived lineage; 004 feature schema; 005 model runtime; 006 vector index; 007 desktop interface; 008 software license; 009 toolchain/MSRV and reproducibility; 010 dataset acquisition. Each records context, alternatives, decision, consequences and status. No ADR is accepted by this scaffold.

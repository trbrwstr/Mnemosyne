# Mnemosyne master plan v1.0
Status: proposed architecture; name and initialization confirmed. No research outcomes claimed.

## Purpose and research question
Can unsupervised and representation learning identify coherent musical relationships across apparently unrelated genres? Treat aesthetic affinity as a hypothesis, not a predetermined taxonomy or a psychological diagnosis. Build an independent scientific instrument, not a streaming clone. Local-first, CPU-compatible, transparent, portable and reproducible.

## Scope
MVP: approved local/imported reference library, canonical recording identity, licensed features, data-quality report, clustering, nearest neighbors, interactive atlas. Later: neural embeddings, temporal listening analysis, explainable preference summaries, knowledge graphs, constrained playlist composition, optional service integrations. Exclude streaming, cloud accounts, mandatory telemetry and unapproved data/model use from MVP.

## Subsystems
| Name | Responsibility |
|---|---|
| Archive | Source adapters, resumable ingestion, normalization, entity resolution |
| Aegis | Versioned permissions, quarantine, lineage, policy enforcement |
| Cortex | Decoding, DSP, features, model inference and embeddings |
| Atlas | Dimensionality reduction, clustering and visualization |
| Echo | Similarity, cross-genre retrieval, novelty/diversity |
| Prism | Evidence-based explanations and preference summaries |
| Chronicle | Release-year analysis and authorized temporal preference analysis |
| Lineage | Documented music relationships and separately identified inferred links |
| Muse | Constrained playlist composition |
| Workbench | Desktop exploration, jobs, source inspection, experiments |

## Data architecture
MusicBrainz recording identifiers when known; internal IDs otherwise. Separate work, recording, release group, release and track placement. Preserve artist credits, aliases, external IDs, tags, instruments, regions, user preference observations, listening events, features, vectors, experiments and provenance. Never collapse remasters, covers or live versions merely on title. Use exact IDs, ISRC candidates, normalized title/artist, duration/year, fuzzy matching and optionally lawful fingerprints. Ambiguous results go to human review. Store raw and normalized records separately; source and transform manifests include checksum, schema version, acquisition date, license and rejection counts.

## Scientific approach
Traditional baseline: duration, tempo/onsets, RMS/loudness, dynamic range, spectral centroid/rolloff/flatness/contrast, MFCC, chroma and tonal/rhythmic statistics. Segment and aggregate without hiding changes across a track. Later examine structure, instrumentation, texture, vocals and stereo production with validation. Candidate neural families (not approved): MERT, musicnn, CLAP, MusicFM; vet exact checkpoint, training-data provenance, model card, license, inference cost. Keep independently versioned acoustic, semantic, cultural, structural and behavioral vectors. Normalize per view; combine calibrated similarities with nonnegative weights and explicit missing-view policy. Do not infer mood or nostalgia directly from a single acoustic proxy.

PCA baseline; compare UMAP/t-SNE visualization; K-means, HDBSCAN, hierarchical/GMM clustering; graph communities later. Fit clusters in appropriate feature space, not solely a 2D projection. Neutral cluster IDs before interpretation. Evaluate stability, separation and neighborhood fidelity. Echo compares exact retrieval before ANN; user-selected relevance vs novelty and diversity. Chronicle separates release era from actual listening time; divergence and change-point methods require enough authorized events. Lineage labels documented vs inferred edges. Muse optimizes duration, energy trajectory, artist repetition, transition quality, diversity, familiarity and exclusions.

## User experience
Scientific retrofuturist observatory: archival typography, readable controls, accessible colors, map zoom/filter/selection, cluster inspector, feature laboratory, source/license panel, search and evidence views. Export portable CSV/JSON/Parquet and reproducible manifests. CLI first; Tauri/Svelte desktop later. No invented scores in real analysis.

## Engineering strategy
Rust production engine, Python research laboratory. Candidate DuckDB/Parquet analytical storage, SQLite application state, Arrow/Polars transformations, Symphonia/RustFFT/native DSP, scikit-learn/PyTorch, ONNX Runtime/Candle, optional LanceDB, petgraph, Axum/Tokio, Tauri/Svelte/D3/WebGL. All dependencies remain subject to licensing, compatibility, security and benchmark decisions. Avoid premature crate creation. Localhost by default, no secrets or user data in Git, no automatic dataset or model downloads, bounded parsing, checksum verification, offline operation for core features.

## Validation and targets
Design targets, not measured results: 10k-record personal-scale import; 100k+ catalogue stretch; search p95 <200 ms; indexed retrieval p95 <100 ms; idle memory <500 MB; interactive 10k point display. Record hardware, dataset, cold/warm cache and workload. CPU-only baseline on 8–16 GB systems; optional accelerators. Compare simple baselines before adopting neural complexity. Audit matching precision/recall, missingness, coverage, clustering stability, retrieval ranking, explanation fidelity, policy negatives and performance.

## Delivery
Phases 0–8 and releases v0.1–v1.0 in [ROADMAP.md](ROADMAP.md). v0.3 CLI cartography is first portfolio milestone. Keep each change small, testable and reviewable. Research reports distinguish observations from hypotheses and record negative results.

## Risks and open decisions
- Spotify API-derived content is excluded from ML and analysis. Personal exports remain quarantined pending review.
- AcousticBrainz historical coverage, archive size and selective extraction feasibility unknown.
- No dataset/checkpoint has final approval. Review exact license versions and obligations.
- Project software license, Rust MSRV, Python lock strategy, storage/vector backends, schema details and UI stack are proposed or open.
- Avoid duplicate/version leakage, genre circularity, selection bias, false mood claims and misleading projections.
- No commercial claims until rights, efficacy and operating costs are validated.
- No private listening data in public documentation, fixtures, issues, logs or artifacts.
- Dataset acquisition/storage and optional GPU costs are unknown; no paid services required for scaffold.

See [ARCHITECTURE.md](ARCHITECTURE.md), [RESEARCH_PLAN.md](RESEARCH_PLAN.md), [LICENSING.md](LICENSING.md), [ETHICS.md](ETHICS.md) and [ROADMAP.md](ROADMAP.md).

# Roadmap
Status: Phase 0 scaffold in progress; no completed feasibility gate.

| Phase | Deliverable | Exit gate |
|---|---|---|
| 0 | Documentation, minimal Rust/Python scaffold, CI, source review | One approved accessible pilot, canonical schema and ADRs |
| 1 / v0.1 Archive | Import, validation, storage, Aegis | Provenance-backed import/export with negative policy tests |
| 2 | Metadata resolution and feature coverage | Measured coverage, reviewed matching, missingness strategy |
| 3 / v0.2 Cortex | Traditional DSP/feature pipeline | Reference agreement, reproducible extraction and CPU benchmarks |
| 4 / v0.3 Cartographer | PCA/UMAP, clustering, exact similarity | Validated baselines, stability and reproducible CLI results |
| 5 / v0.4 Observatory | Desktop atlas and inspection | Local usable application without streaming/cloud |
| 6 / v0.5 Resonance | Neural embeddings and fusion | Approved checkpoint and baseline comparison |
| 7 / v0.6–0.8 | Chronicle, Prism, Lineage, Muse | Each subsystem evaluated with explicit limits |
| 8 / v0.9–1.0 | Packaging, docs, security and release | Tested installable artifact and reviewed licenses |

## Immediate backlog
- [x] Initialize project and foundational documents
- [ ] Confirm software license and toolchain/MSRV
- [ ] Verify CI and lock research dependencies
- [ ] Select and approve small independent dataset
- [ ] Investigate MusicBrainz/AcousticBrainz coverage and acquisition
- [ ] Resolve personal export rights before import
- [ ] Document canonical schema and policy ADR
- [ ] Implement operation-level Aegis gate and synthetic fixtures
- [ ] Implement generic importer and storage migration tests
- [ ] Register EXP-001 and EXP-002
v0.3 is first portfolio target. No schedule commitment; size work after feasibility. Keep reviewable PRs and do not merge failed checks.

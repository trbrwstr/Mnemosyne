# Roadmap

Mnemosyne’s first portfolio target is a reproducible offline comparison in v0.3. Its first visual target is a hosted music atlas in v0.4. A visitor can explore a cleared public collection. A listener can open a private analysis bundle locally in the browser. The charts work independently of any model. A listener who wants a written interpretation can use an existing assistant or local model without a project-funded inference service.

## Current baseline

Phase 0 feasibility remains open. The [Aegis gate](AEGIS_GATE.md) implements synthetic in-process authorization and revocation impact reporting. Real-source enforcement and durable storage remain open. With PR #14 merged, the [research fixtures](../research/README.md) cover 36 of 48 planned signals. Eight pulse trains, four seeded noise cases and 40 fictional metadata cases remain in the [pilot plan](PILOT_DATASETS.md).

## Delivery sequence

| Phase | Deliverable | Exit evidence |
|---|---|---|
| 0 | Synthetic pilot, source review, toolchain and schema decisions | Verified checks, reviewed schema and ADRs, one accessible pilot approved for its intended operations |
| 1 / v0.1 Archive | Import, validation, storage and Aegis integration | Provenance-backed import/export, migration tests and negative policy tests |
| 2 | Recording identity and feature coverage | Measured matching quality, coverage by source and explicit missing-data handling |
| 3 / v0.2 Cortex | CPU feature extraction and passage measurements | Agreement with synthetic references, reproducible extraction and CPU benchmarks |
| 4 / v0.3 Cartographer | Offline comparison CLI, exact similarity and projection/clustering baselines | Compare two pulse trains with equal spacing and different levels. Report the shared interval and measured level difference. Change the interval and verify the explanation changes. Report insufficient evidence for unsupported measurements. Evaluate retrieval and projection stability separately. |
| 5 / v0.4 Observatory | Hosted atlas, private local bundle viewer and first Prism theme page | Explore one collection from a chart to its supporting recordings. Export evidence, import a model reading and resolve its citations against the same snapshot. Exercise private mode offline after loading. Use the curator trial below to select the next view or integration. |
| 6 / v0.5 Resonance | Neural embeddings and multi-view similarity | Compare an approved checkpoint against the acoustic baseline. Show how rankings change when a signal such as timbre is removed. |
| 7 / v0.6–0.8 | Expand Chronicle, Prism, Lineage and Muse | Evaluate historical and scene evidence, interpretation fidelity and playlist constraints. Compare listener judgments on held-out examples before adopting personalized rankings. |
| 8 / v0.9–1.0 | Packaging, documentation, security and release | Reproducible web build, tested local installation and reviewed source and software licenses |

The CLI remains the reproducibility baseline. Desktop packaging can reuse the web views later. Hosting provider, storage backend and release dates remain open.

## First theme page

1. **Explore the evidence.** Start with a collection, an evidence matrix, a passage comparison and a timeline. Every plotted observation opens its underlying records and source. Show missing coverage explicitly. Offer track-weighted and equal-artist-weighted views, counterexamples and the option to hide dominant artists.
2. **Export an untitled Markdown evidence pack.** Freeze the collection snapshot, filters, weights, measurement versions, coverage gaps and stable evidence IDs. Preview the exact export and check permissions for the intended destination, including third-party model use. Keep private notes out by default.
3. **Let the model discover and phrase the themes.** The listener opens the pack in their chosen assistant or local model. Ask what recurring sensibilities the evidence supports, invite multiple readings or insufficient evidence, and request citations and counterexamples. Supply no suggested theme wording, target label or required anchor songs.
4. **Bring the reading back.** Import Markdown as an interpretation tied to the snapshot. Use the model’s title and prose. Resolve evidence IDs to native charts and passages, flag unknown references and render imported text safely. Keep the original reading when the listener edits it or requests a second reading with explicitly selected personal context.

A round-trip test should show that importing two different readings of the same pack preserves both interpretations, chart values and evidence links. A reading from another snapshot must be identified before its references can be used.

## What the first prototype must prove

Local AI listening summaries and model-readable collection notes already exist. A [linked collection vault](https://github.com/cpitzi/music-curator) is a practical baseline for export, and [Spotilyze](https://github.com/flaser381/spotilyze) demonstrates optional local interpretation. The open question for Mnemosyne is whether someone can discover a connection, inspect the evidence and use it in work they would publish.

Build one complete example before expanding the atlas. A sentence in a model-generated reading opens a permitted passage or a dated source. The reader can inspect a contrary example, change the artist weighting and attach a correction to that claim. Keep the original draft, its evidence snapshot and the correction available for later review. Test private-to-public export failures as well as mismatched citations.

| Prototype decision | Reference to study | Acceptance check |
|---|---|---|
| Preserve measurements, annotations and disagreements independently | [JAMS](https://github.com/marl/jams) | Two annotators can disagree about the same interval while the measured values and both attributions remain intact. |
| Open an exact passage from a claim | [BBC Peaks.js](https://github.com/bbc/peaks.js) | A citation selects the intended time range on mobile and with a keyboard. Playback respects the destination permissions. |
| Explain a connection across recordings | [Dunya](https://github.com/MTG/dunya) and [Music Explore](https://github.com/MTG/music-explore) | A curator can distinguish acoustic similarity, a documented credit and scene membership, then see which links survive a change of evidence layer. |

These projects are design references. Record software, model, dataset and sample-media rights by version before adopting a component. Provide an independently runnable CPU demo with original fixtures and a rights manifest for prospective partners.

## Curator trial before wider rollout

The proposed first professional user is an independent label editor or reissue curator preparing a catalog retrospective. Interview five curators about a completed assignment. Seek two partners with 30–100 recordings or excerpts each and explicit permissions for the planned uses. These are recruitment targets. Commercial demand remains unverified.

Compare three ways to prepare an editorial feature: the curator’s usual workflow, a plain Markdown evidence pack interpreted by their chosen model, and the Mnemosyne page with clickable claims, counterexamples and corrections. Use comparable tasks, the same authorized evidence and the same model for both assisted conditions. Rotate task order. Where feasible, ask another editor to assess anonymized drafts for publishability.

| Question | Proposed decision rule |
|---|---|
| Does the page save editorial time? | Target a 25% reduction in median hands-on time to an approved draft versus the usual workflow, with equivalent or better editorial quality. Report each partner’s result. |
| Does the interface add value beyond Markdown? | Count substantive corrections and supported discoveries the editor keeps. If the plain pack performs as well, improve export first and defer additional visualizations. |
| Can readers trust the published result? | Review each factual claim in the public demo against its evidence. Block publication for materially false attribution or unauthorized disclosure. Evaluate listener recognition separately from factual support. |
| Is a professional edition worth building? | Seek one paid repeat assignment or signed, scoped paid pilot, then test with a second partner. Record CPU time, hosting transfer, rights preparation and support hours. Pursue an embeddable integration if a partner has a recurring use for it. |

## Visual coverage as sources become available

| Evidence | View and interaction |
|---|---|
| Audio, arrangement and performance | Align two passages and inspect changes in rhythm, level or timbre at the cited timestamps. |
| Authorized lyrical themes and language | Explore a motif matrix with links to authorized annotations, language and translation provenance. |
| Genre and decade | Filter a heatmap by release era and compare track-weighted with artist-balanced patterns. |
| Location and scene | Explore a dated map and sourced network of venues, labels and collaborators. Distinguish recording location, artist origin and scene membership. |
| Listening history and memory | Separate release, discovery, authorized listening events and voluntary recollections on parallel timelines. Preserve approximate dates. |

The public demo starts with synthetic or explicitly cleared material. Private bundles stay on the listener’s device. Exporting evidence to an external assistant is a separate, user-initiated step. Spotify API content remains excluded from analysis, and personal exports remain on hold under the [licensing register](LICENSING.md).

## Immediate backlog

- Finish the synthetic signals and metadata cases, then validate the first CPU comparison against known inputs.
- Verify CI, lock research dependencies and resolve the software license and minimum supported Rust version.
- Review the canonical schema and policy ADR. Implement the generic importer, storage migrations and policy checks at storage and export boundaries.
- Register EXP-001 and EXP-002 from the [research plan](RESEARCH_PLAN.md). Review independent pilot permissions and MusicBrainz/AcousticBrainz access before acquisition.
- Prototype the evidence-pack round trip with synthetic data before choosing a host or building the wider atlas. Test whether listeners recognize a reported relationship on an approved pilot before generalizing from synthetic results.

# Phase 0B.3: pilot dataset selection
Date: 2026-12-02. Proposed selection; no external dataset approved, acquired or processed. Budget: zero incremental paid services; CPU-only; no private data. CI checkout remains unverified. Do not bypass commit verification.

## Cohorts
| ID | Source | Target | Purpose | Status |
|---|---|---:|---|---|
| SYN-001 | Original deterministic synthetic signals and fictional metadata | 48 signals, 40 metadata cases | DSP and ingestion tests | Selected for implementation; owner software license pending |
| MB-001 | MusicBrainz core fields | 250 unique recordings | Resolution and historical coverage denominator | Candidate pending source approval |
| AB-001 | AcousticBrainz low-level data joined to MB-001 | Up to 250 matched recordings | Features and missingness | Candidate pending approval and endpoint test |
| FMA-001 | Free Music Archive individually vetted recordings | Up to 64 clips | Independent real-audio DSP validation | Deferred pending track-level review |

SYN-001 can proceed offline without obtaining external content. Generate at runtime; do not distribute external audio. Synthetic names/IDs must be clearly marked and never presented as real MBIDs. No private Spotify records, exports, audio previews or derived features. No paid accounts, GPU jobs or services.

## Synthetic specification
48 deterministic cases: 12 sine tones (110/440/1000 Hz across sample rates 8k/16k/44.1k/48k), 8 silence/DC/impulse cases, 8 amplitude-scaled or clipped signals, 8 harmonic mixtures/chirps, 8 pulse trains with known onset intervals, 4 seeded noise cases. Freeze explicit frequencies, amplitudes, durations, channels, seed and generator version before implementation. Validate RMS for coherent sinusoid A/sqrt(2), frequency peak within one FFT bin, silence handling, clipping, sample count, channel behavior and deterministic regeneration. Pulse intervals are onset test truth, not universal beat/tempo truth. Test malformed WAV, invalid headers, truncation and size limits separately. 40 fictional metadata cases covering duplicates, title aliases, version differences, missing fields, conflicting IDs, Unicode, malformed records and restricted/unknown provenance; include expected accept/reject/review outcomes. Keep fixture truth independent of implementation.

### SYN-001 v1 gain and clipping recipes

The eight one-second mono PCM cases in `research/fixtures/dynamics.py` use the existing 1 kHz tone at zero phase and amplitude 0.5. Apply the listed gain, then clamp to the normalized range [−1, +1]. Generate samples in memory with no seed or quantization.

| Sample rate | Gain | Expected result |
|---|---:|---|
| 8 kHz | 0.125, 0.5, 1.5, 2.0 | Unclipped peaks of 0.0625, 0.25, 0.75 and 1.0 |
| 8 kHz | 2.5, 4.0 | 1000 and 3000 plateau samples per polarity |
| 16 kHz | 2.5, 4.0 | 3000 and 5000 plateau samples per polarity |

At gain 2.0 the tone reaches full scale without clipping. The clipped cases exceed full scale before limiting. Run `python -m unittest discover -s research/tests -v` from the repository root to verify the reference measurements.

## MB-001 sampling protocol
Five recording-era strata: pre-1980, 1980–1999, 2000–2009, 2010–2021, 2022 onward; target 50 unique independently obtained recording IDs per stratum. Use a documented permitted candidate sampling frame; fixed seed, sorted identifiers, one recording per work-family where feasible, artist cap (target 3). Record shortfalls rather than silently substituting or selecting only known AcousticBrainz hits. Use earliest documented release of the recording as era proxy, distinguish unknown dates; no claim of population representativeness. Freeze requested IDs before acoustic lookup. Exclude MusicBrainz community genre/tags/ratings/annotations from CC0 lane. Core database CC0; supplementary data CC BY-NC-SA 3.0; API access terms separate. Sources: https://musicbrainz.org/doc/About/Data_License ; https://musicbrainz.org/doc/MusicBrainz_Database ; https://musicbrainz.org/doc/MusicBrainz_API/Rate_Limiting .

## AB-001
Provider states CC0 for AcousticBrainz data; recording MBIDs join to MB-001. Historical archive ended submissions in 2022, so post-2022 cohort acts as a coverage stress test, not assumed zero. Request counts and low-level features in batches <=25 after smoke test and explicit approval; preserve submission offset, extractor version, field units, source snapshot and checksum. Distinguish no submission, missing field, invalid document and transport failure. Offset zero baseline; compare duplicate submissions on bounded subset. No high-level mood labels as truth. Report valid-feature coverage over all 250 requested IDs and over resolved IDs, by stratum, with denominator and uncertainty. Do not report coverage from a cohort preselected for AcousticBrainz presence. Offline fallback: published 100k-item sample, separate convenience cohort not a replacement for coverage denominator. Low-level archive ~2 GB compressed exceeds pilot staging budget; defer download. Sources: https://acousticbrainz.org/ ; https://acousticbrainz.org/download ; https://acousticbrainz.org/data .

## FMA-001
FMA small is 8,000 30-second clips across 8 genres, 7.2 GiB compressed; do not download whole archive under current budget. Metadata CC BY 4.0 per upstream, audio rights vary by track. Select only recordings with documented rights for proposed extraction/inference/training operations; prefer CC0 or CC BY and verify attribution and underlying rights. No assumption that permissive license alone clears all uses. Exclude echonest.csv (Spotify/Echo Nest provenance) and unreviewed listener data. A 64-clip stratified subset (up to 8 per genre) is a candidate, not guaranteed available by selective download. If unavailable within budget, defer and use synthetic baseline. Avoid using genre labels as features when validating genre recovery. Source: https://github.com/mdeff/fma ; https://freemusicarchive.org/FAQ_For_Musicians . No third-party repackaged dataset automatically approved.

## Resource controls
No paid expenditure. 1 GiB staging hard limit for selective pilot; 512 MiB process-memory design target, not measured. Explicit download opt-in, byte counters, bounded retry, checksums and resumable manifests. No bulk archive acquisition or paid inference. Stop if resource limit exceeded. Keep local data outside Git. Document actual transfer bytes, disk, peak memory, runtime and failures. No changes to account billing or CI settings.

## Acceptance gates
1. Synthetic generator and fixtures reviewed, deterministic test results recorded.
2. Source approval per exact version, operation, attribution, retention and provenance; unresolved rights quarantine.
3. Frozen cohort manifest and sampling frame; no personal data; coverage denominators explicit.
4. Live service smoke tests and bounded retrieval; failure is not missing data.
5. Manual review sample and measured matching precision; report recall only with known ground truth.
6. Record duplicates, missingness, schema versions, quality and resource metrics.
7. Phase 0B.4 canonical schema and 0B.5 Aegis specifications incorporate findings; no claim of Phase 0 completion until gates and CI validated.

## Open issues
Actual source access and coverage; exact FMA track rights and selective availability; storage overhead; final synthetic specification and software license; CI checkout problem. No benchmark or experimental results yet. Source selection is a proposal for owner review, not blanket legal clearance.

# Phase 0B.1–0B.2: source feasibility
Research date: 2026-12-02. Documentation findings, not operational approval. No private records or real dataset imported. No API availability guarantee.

## Decision proposal
Use selective MusicBrainz resolution and AcousticBrainz bulk feature retrieval for the pilot; use downloadable samples as offline fallback. Full mirrors are optional later. No Spotify-derived inputs. All source approvals remain gated.

## MusicBrainz
Official API: https://musicbrainz.org/doc/MusicBrainz_API
Rate limits: https://musicbrainz.org/doc/MusicBrainz_API/Rate_Limiting
Database and licenses: https://musicbrainz.org/doc/MusicBrainz_Database
Dumps: https://musicbrainz.org/doc/MusicBrainz_Database/Download
Live feed: https://musicbrainz.org/doc/Live_Data_Feed

API supports JSON, public lookup without API key, identifying User-Agent and at most one request per second. Noncommercial service access is free; commercial service access requires separate terms. Core database CC0; supplementary data (including community genre associations, tags, ratings, annotations) CC BY-NC-SA 3.0. Separate field/component provenance; do not ingest supplementary fields into a CC0-only pipeline. Core data includes recording IDs, titles, credits, duration, ISRC and release/relationship metadata. Cover art/audio rights are separate. Snapshot dumps are produced twice weekly; live feed needs separate signup. Prefer approved selective lookup; no polling loops, shared rate limiter, bounded retries for 503, checkpointed cache. Resolve exact MBID before fuzzy matching; retain candidates and ambiguity. Cache only approved fields and rights; no credentials or preference observations in logs.

## AcousticBrainz
https://acousticbrainz.org/
https://acousticbrainz.org/download
https://acousticbrainz.readthedocs.io/api.html
https://acousticbrainz.org/data
Historical feature data CC0 per provider. New submissions discontinued in 2022. Published archive reports 29,460,584 submissions, not unique recordings; approximate 7M unique estimate is historical.
Read-only documented endpoints: GET /api/v1/count, /api/v1/low-level, /api/v1/high-level with recording_ids (semicolon-separated MBID[:offset], max 25). Missing IDs omitted; compare requested and returned sets. Preserve canonical mapping, submission offset, extractor version, schema and acquisition manifest. Low-level feature selection supported via features parameter; use documented allowlist (average loudness, dynamic complexity, BPM, onset rate, tonal key/scale etc.), avoid tags and unnecessary metadata. Full document needed for MFCCs where not individually selectable. Treat high-level mood predictions as historical model outputs, not ground truth. Offset 0 is a reproducible baseline, not verified best submission; compare duplicates before choosing quality policy. Honor response rate headers, HTTP 429 and bounded retry; published typical limit 10 requests per 10 seconds, not guaranteed. Never submit datasets or user history. A public count endpoint probe through research browser was inaccessible; no conclusion about actual service uptime. Run opt-in smoke test before adapter acceptance.

## Archive alternatives and storage
Official listing:
https://data.metabrainz.org/pub/musicbrainz/acousticbrainz/dumps/acousticbrainz-sample-json-20220623/
https://data.metabrainz.org/pub/musicbrainz/acousticbrainz/dumps/acousticbrainz-lowlevel-features-20220623/
Listed compressed sizes: high-level sample 85M, low-level sample 2G (100k documents each); lowlevel CSV 1G, rhythm CSV 1G, tonal CSV 843M (each full feature CSV covers submissions). Rounded listing values, not measured disk footprint. Full JSON archives split into 30 parts per level, zstd compressed, filenames encode recording MBID and submission offset. Streaming scan avoids full extraction but not full download of selected compressed parts; no random-access/index guarantee. Verify published SHA256, use bounded decompression, stream allowlisted fields into temporary Parquet, reject path traversal, enforce disk quota and atomic commit. No archive downloaded or decompressed yet.

## Budget model
For N unique resolved IDs, one feature view needs ceil(N/25) bulk calls; count + low + high views need 3*ceil(N/25), excluding retries and duplicate offsets. 10k IDs = 400 per view, 1200 for all three. MusicBrainz 10k uncached calls at 1/s minimum ~2h47m, additional search/lookup/retries add time. These are theoretical request counts/time, not benchmarks. Measure response bytes, peak RSS, disk and throughput on small approved cohort; propose 250-record first smoke/coverage pilot, max 1 GiB staging, max 512 MiB process memory target, explicit opt-in and stop on budget. No full mirror required.

## Acceptance experiment
After explicit source approval, freeze independently sourced cohort of 250 unique recordings, stratify release era including post-2022, record selection method and denominator. Report resolved, ambiguous, missing, feature coverage among resolved and overall, extractor versions, duplicates, invalid schemas and errors separately. Do not conflate missing records with transport failure. Compare offset zero and duplicate stability on bounded subset. Measure storage and latency, test retries with synthetic fixtures. Persist only approved public manifest/aggregate evidence; no user history. If live API unavailable use verified sample archive or authorized local audio. Do not use private Spotify collection to construct cohort.

## Remaining gates
Owner review of source permissions and pilot dataset; actual endpoint smoke test; archive footprint; schema and Aegis ADRs; model/software licenses. Commercial use and user export rights remain unresolved. No production adapter implemented.

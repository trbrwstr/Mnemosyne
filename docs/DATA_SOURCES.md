# Data source feasibility
All real-source ingestion is gated by the licensing register.
- MusicBrainz: assess API rate limits, dump format, core vs supplementary tables, canonical IDs, incremental updates and storage requirements. Prefer approved selective queries for pilot; honor published limits.
- AcousticBrainz: historical archive; no assumption of current music coverage. Determine archive layout, indexing/selective extraction feasibility and disk/network budget before download. Count unique recording IDs separately from submissions and define aggregation/version rules.
- ListenBrainz: inspect permitted public datasets and authorized personal exports separately. Never infer identity or publish individual histories.
- Local audio: only with appropriate rights, user-controlled paths; decode offline with bounds.
- Generic import: CSV/JSON with explicit provenance, schema validation, duplicates report, unresolved identity review. No automatic approval based on format.
- FMA/MTG-Jamendo: select licensed pilot subset, track-level rights and checksums. Evaluate coverage and domain mismatch.
- Spotify: no API-derived analytical data. Export eligibility unresolved; no adapter in MVP.
Pilot acceptance: source evidence, acquisition method, estimated footprint, manifest, coverage denominator and missingness, quality sample, license decision, rollback/deletion procedure. No real dataset acquired during initialization.

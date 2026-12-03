# Licensing and provenance register
Status: preliminary; not legal advice or final clearance. Verify current terms, exact dataset/version, source rights and intended operations before approval. Default unknown = review required; denied = block. No network acquisition enabled by scaffold.

| Source | Preliminary status | Authority to verify |
|---|---|---|
| Spotify Web API | Deny analysis, ML training/inference and embeddings; optional display integration only after separate review | https://developer.spotify.com/policy ; https://developer.spotify.com/terms |
| Spotify personal exports | Quarantine; portability is not blanket ML or commercial permission | https://www.spotify.com/account/privacy/ ; https://www.spotify.com/legal/user-guidelines/ |
| MusicBrainz core data | Candidate CC0; separate supplementary data terms | https://musicbrainz.org/doc/MusicBrainz_Database/License |
| AcousticBrainz | Candidate CC0 historical features; verify snapshot terms | https://acousticbrainz.org/download |
| ListenBrainz | Candidate public data; verify exact dump terms and privacy | https://listenbrainz.org/ |
| FMA | Candidate metadata and track-specific licenses; no blanket audio clearance | https://github.com/mdeff/fma |
| MTG-Jamendo | Research candidate; review terms and track rights, commercial use not approved | https://mtg.github.io/mtg-jamendo-dataset/ |
| Last.fm / Discogs | Hold pending current terms and permission review | https://www.last.fm/api/tos ; https://www.discogs.com/developers |
| Local audio / user imports | Case-by-case rights and provenance; possession alone insufficient | Document permission |
| Synthetic fixtures | Project-authored only; no personal records or third-party content | Repository manifest |

## Software and models
Essentia software and weights have separate licensing; AGPL/proprietary software and noncommercial model variants need explicit review. MERT, CLAP, musicnn, MusicFM are research candidates only: verify exact checkpoint, dependencies, weights license, training data and intended use. No commercial clearance implied by an open-source runtime. Project software license remains undecided; do not add SPDX project identifier or license text without owner decision.

## Approval record
For each source/checkpoint record version, URL, terms snapshot/date, checksum, rights holder, operation permissions (store, analyze, features, embedding, training, inference, commercial, redistribute), obligations (attribution, retention, deletion, share-alike), reviewer, evidence, expiration and decision. Deny or quarantine on unknown. Check every transform, export and downstream use. Derived records preserve applicable restrictions; deletion invalidates dependent material. Never assume CC0 metadata licenses underlying recordings. No legal approval recorded yet.

## Privacy
Never commit real listening records, private identifiers, source exports, embeddings derived from personal data, credentials, or sensitive logs. Public datasets still require privacy review. Do not bypass access controls or scrape protected services.

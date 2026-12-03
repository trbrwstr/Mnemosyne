# Research plan
## Hypotheses and experiments
| ID | Question / experiment | Evaluation |
|---|---|---|
| EXP-001 | Canonical metadata identity | Reviewed precision, recall, F1 |
| EXP-002 | Historical acoustic coverage | Matched/eligible count by era and genre, ambiguity |
| EXP-003 | Feature quality | Missingness, duplicates, units, distribution |
| EXP-004 | Normalization | Compare robust scaling, standardization, missingness |
| EXP-005 | PCA vs UMAP | Trustworthiness, neighbor preservation, seeds |
| EXP-006 | K-means vs HDBSCAN | Silhouette, DBCV, noise fraction |
| EXP-007 | Cluster stability | Resampling, ARI, parameter sensitivity |
| EXP-008 | Acoustic retrieval | Exact-search baseline, relevance judgments |
| EXP-009 | Neural representations | Licensed checkpoints vs traditional features |
| EXP-010 | Multi-view fusion | Ablations, calibrated distances, missing views |
| EXP-011 | Genre bridges | Blinded relevance/diversity judgments |
| EXP-012 | Preference fingerprint | Calibration and interpretation fidelity |
| EXP-013 | Taste drift | Authorized time series, uncertainty, change points |
| EXP-014 | CPU performance | Throughput, p95 latency, peak RSS |
| EXP-015 | Playlist optimization | Constraint violations, diversity, transition ratings |
| EXP-016 | Provenance enforcement | Denied/unknown input and derivation tests |

## Protocol
Register hypothesis, approved source snapshot/checksums, split strategy, preprocessing, parameters, random seed, code commit, environment lock, metric definitions and acceptance rule before runs. Store results and negative findings with manifest. Public reports use approved aggregate or synthetic data only. Artist-disjoint or recording-family-disjoint splits where appropriate; prevent remaster/duplicate leakage. No test-set tuning. Compare feature/metadata baselines before neural models; compare exact retrieval before ANN. Report missingness by subgroup, not just overall. Avoid genre-tag leakage when evaluating genre recovery. Cluster high-dimensional features rather than treating map geometry as ground truth. Record stability across seeds and bootstrap samples.

## Interpretation
Labels are post-hoc descriptions; no clinical/personality inference. Mood and nostalgia require validated labels or explicit user annotation. A liked song is not a negative/positive training label for all other songs; exposure bias and selection bias must be documented. Release year is not listening date. Without authorized time history do not infer taste drift. Report retrieval Precision@K, Recall@K and NDCG only with an explicit relevance set; report coverage and uncertainty. For user studies use voluntary feedback, minimization and opt-out.

## First pilot
Use synthetic fixtures to verify mechanics. Choose an independently approved small reference dataset, then measure source coverage and entity-resolution quality. Freeze a manifest and held-out evaluation set before experiments. No actual source approved by this document. Personal library import is deferred pending rights review.

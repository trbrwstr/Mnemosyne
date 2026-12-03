# Mnemosyne

*Musical cartography through machine intelligence.*

Local-first, provider-independent music information retrieval (MIR): discover musical relationships beyond genre with reproducible signal processing, statistical learning and interactive cartography.

**Status:** Phase 0 scaffold. No ingestion, audio analysis, machine learning or graphical interface is implemented.

## Documentation
- [Master plan](docs/MASTER_PLAN.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Research plan](docs/RESEARCH_PLAN.md)
- [Licensing register](docs/LICENSING.md)
- [Data sources](docs/DATA_SOURCES.md)
- [Roadmap](docs/ROADMAP.md)
- [Ethics](docs/ETHICS.md)
- [Agent instructions](AGENTS.md)
- [Security](SECURITY.md)

## Quick start
Requires stable Rust with edition 2021 support.
```sh
cargo run -p mnemosyne-cli -- --version
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```
Research setup: see [research/README.md](research/README.md).

No Spotify API content or private listening records may enter the analytical pipeline or public repository. Use synthetic fixtures until sources are approved. No software license is selected yet; public visibility does not grant reuse rights.

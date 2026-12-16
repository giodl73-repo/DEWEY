# Project acceptance record

## Promise and scope

- Project and owner: DEWEY, giodl73-repo
- Intended user and task: Collection maintainers compare a local catalog with class counts.
- Starting point and prerequisites: Rust 1.95.0, Cargo, and UTF-8 TSV files.
- Scope and known limitations: Native class-level descriptive reporting. Counts retain their source units. No Pages deployment in this CLI pulse.
- Reference or license for inputs and outputs: Repository fixtures are synthetic. The MAXIM catalog was read locally. See LICENSE.
- Guide: README.md#first-task

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | `cargo run --locked -- compare fixtures/catalog.tsv fixtures/peer.tsv` | Three entries, ten comparator units, 900 gap -36.67 pp | Asserted in tests/cli.rs |
| One failure and recovery | Compare using fixtures/invalid.tsv, then fixtures/peer.tsv | Duplicate rejected, corrected input succeeds | Asserted in tests/cli.rs |
| Delivery-specific check | `cargo test --locked --offline` and `cargo clippy --locked --offline --all-targets -- -D warnings` | Tests and lint pass | Local native validation recorded in the first pulse |

Tested revision: Initial CLI source tree. See the checkpoint recorded in the first pulse.
Environment and tool versions: Windows x86-64, Rust and Cargo 1.95.0.
Reviewer and review date: Codex editorial self-review, 2026-12-16.
Decision and open evidence: Native implementation in review. CI and owner sign-off are tracked separately. Pages adoption is deferred to a browser task using local TSV input and the existing Rust core.

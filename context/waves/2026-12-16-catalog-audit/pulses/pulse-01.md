# Pulse 01 — Native CLI

The first consumer is MAXIM's catalog export. The public fixtures are
synthetic and run without a service account.

Validation uses `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked`, and `charter-repo check .`. See the [acceptance record](../../../../ACCEPTANCE.md)
for results and remaining review.

Native source checkpoint: 47423cc904230992c145e1c837bd7a06d3dbaaaa. Rust 1.95.0 on Windows passed formatting, Clippy, and all three integration tests. A local MAXIM run read 2,517 entries and reproduced all ten class counts. CHARTER check reported zero findings.

README review: ran all three documented commands and confirmed the duplicate-class failure. CHARTER, formatting, Clippy, and native tests passed. The product plan ranks snapshot provenance before division-level diffs and subject mappings.

# Pulse 01 — Native CLI

The first consumer is MAXIM's catalog export. The public fixtures are
synthetic and run without a service account.

Validation uses `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked`, and `charter-repo check .`. See the [acceptance record](../../../../ACCEPTANCE.md)
for results and remaining review.

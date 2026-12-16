# Pulse 02 — Snapshot provenance and JSON

Record source, date, counting unit, inclusion rules, and any declared total
alongside an existing TSV. Keep the row sum as the report denominator and
show findings for omitted classes, different comparison units, or inconsistent
declared totals. Reject projections that mix declared units.

Verify the synthetic comparison with both metadata files and JSON output.
Check that the comparator's declared 9 and computed 10 remain visible and
that the 900 share is 70%. Verify a valid projection and a mixed-unit
failure through the CLI tests.

Validation uses `cargo fmt --check`, `cargo clippy --locked --offline
--all-targets -- -D warnings`, `cargo test --locked --offline`, and
`charter-repo check .`. Division reports and snapshot diffs are next.

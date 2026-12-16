# Pulse 03 — Coverage changes

Report occupied divisions and the inherited assignments in a catalog. Compare
two catalogs by path or by stable ID. Keep division changes, path moves, and
assignment review status visible. Reconcile entry changes with before and
after division counts.

The synthetic comparison holds the total at four while detecting one
addition, one removal, one path move with recataloging, one review-status
change, and one unchanged entry. Header-only and invalid snapshots are
covered. The current MAXIM export supports path-based diffs and has no
stable-ID column.

Validation uses `cargo fmt --check`, `cargo clippy --locked --offline
--all-targets -- -D warnings`, `cargo test --locked --offline`, and
`charter-repo check .`.

Local validation passed formatting, Clippy, all ten integration tests, and CHARTER. MAXIM's export reconciled to 2,517 entries in 62 occupied divisions and 2,470 inherited assignments.

# Verification map

| Requirement | Evidence |
| --- | --- |
| DDC-001 Import and audit a catalog | tests/cli.rs, stats invocation and invalid catalog checks |
| DDC-002 Compare or project a snapshot | tests/cli.rs, comparison and projection assertions |
| DDC-003 Reject duplicate input and recover | tests/cli.rs, malformed comparator and corrected rerun |
| DDC-004 Preserve snapshot provenance and explain incompatible units, missing classes, and declared denominator differences | tests/cli.rs, provenance JSON comparison, date validation, and compatible and incompatible projections |
| DDC-005 Report division coverage and inherited assignments | tests/cli.rs, division report and queue checks |
| DDC-006 Distinguish additions, removals, moves, and recataloging | tests/cli.rs, stable-ID and path diffs, header-only baseline, and identity validation |

## BICK role review

The package owns catalog audit and comparison behavior. The CLI invokes
that public library API, so the combined package is an implementation.
The mixed-target advisory remains visible. On base 8e5e51a, BICK
enforcement, formatting, locked offline Clippy, and all ten tests passed.

## Baseline validation

On 2026-12-29, README development checks passed on the existing native CLI.
`cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`
completed successfully. `cargo test --locked` passed all three CLI tests.
Cargo emitted global cache bookkeeping warnings about a full disk or database.

## MAXIM coverage baseline

On 2026-12-29, the native `stats` command read the 5,000-entry
`dewey-section-audit/DEWEY-ENTRIES.tsv` in MAXIM checkout `3d2e6eff1`.
It reported 2,567 entry-assessed and 2,433 module-default assignments.
Aggregating that export with the delivery ledgers for 5,500, 6,000, and
6,500 yielded 6,500 distinct paths and 443 occupied sections. The ten
main-class totals matched MAXIM's `COVERAGE-AT-6500.md`.
The older 4,200-entry export was rejected on its `entry-review` basis.
README development checks passed, with Cargo global-cache warnings.

## MAXIM 10,000-guide subject pilot

On 2026-12-30, fetched MAXIM upstream master and checked out
`3bb72e644a82645b0dcacac583ed77e1b17acacc` in a clean detached worktree.
The milestone report lists 10,000 guides, including 2,034 in DDC 900.

Verified the [pilot sidecar](../../context/waves/maxim-subject-pilot/subjects.json)
as JSON and checked its article IDs and evidence headings against the pinned
checkout. A local PowerShell check yielded one substantive stormwater match
and zero article-focus matches among the two sampled guides. These counts
are scoped to the sample. README formatting, Clippy, and test checks passed
with the previously observed Cargo cache warnings.

After rebasing the closeout onto upstream `4a29b4b`, formatting, Clippy,
and all ten CLI tests passed. Cargo repeated its global-cache warnings.

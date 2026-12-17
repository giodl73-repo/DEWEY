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

# DEWEY

DEWEY audits and compares collections classified with Dewey Decimal numbers.
Import a catalog, see which assignments were reviewed, compare class shares
against a peer, and forecast the distribution after adding entries.

## First task

Requires Rust and Cargo. Run from the repository root:

    cargo run --locked -- stats fixtures/catalog.tsv
    cargo run --locked -- compare fixtures/catalog.tsv fixtures/peer.tsv
    cargo run --locked -- project fixtures/catalog.tsv fixtures/additions.tsv

The comparison reports three catalog entries and ten comparator units. The
900 class has a 33.33% catalog share and a 70% comparator share, a gap of
-36.67 percentage points. The projection raises the catalog total to six.

### Inputs

The UTF-8 catalog TSV matches MAXIM's entry export. Required columns are
`dewey_division`, `dewey_class`, `entry_path`, and `assignment_basis`.
Extra columns such as `title` are permitted. Use three-digit text for class
and division and a unique, nonempty entry path. The assignment basis is
`entry-assessed` or `module-default`.

Peer and addition inputs are UTF-8 TSVs with `class` and `count` columns.
Each class may appear once, with a nonnegative integer count. Omitted classes
count as zero. Supply a single, consistent counting unit per snapshot and
record its source and date alongside the file. The CLI derives the denominator
from the counts. It reports descriptive differences between snapshots.

    cargo run --locked -- compare fixtures/catalog.tsv fixtures/invalid.tsv

This exits with a duplicate-class error. Rerun with `fixtures/peer.tsv` to
recover. All fixture rows are synthetic. For MAXIM, replace the first path
with the local `DEWEY-ENTRIES.tsv` export.

## Development

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
and `cargo test --locked`. See the [acceptance record](ACCEPTANCE.md), the
[product plan](PRODUCT_PLAN.md), and the [license](LICENSE).

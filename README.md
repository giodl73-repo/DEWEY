# DEWEY

**See what a collection covers, how it compares, and what a new batch would change.**

DEWEY is a Rust CLI for auditing Dewey-classified collections. It reads local
TSV files and produces Markdown reports you can put in a coverage review,
collection plan, or pull request. MAXIM is the first collection tested with it.

The first public milestone is a native CLI for catalog audits, peer
comparisons, coverage projections, and snapshot diffs. Reports are available
as Markdown and versioned JSON. The examples use synthetic data, and the
repository includes the code and fixtures needed to reproduce them.

Install from the GitHub repository using the Rust toolchain specified in
[rust-toolchain.toml](rust-toolchain.toml):

```sh
cargo install --locked --git https://github.com/giodl73-repo/DEWEY.git
```

The examples below use a checkout. After installation, you can replace
`cargo run --locked --` with `dewey` and supply your own input paths.

## First task

With Rust and Cargo installed, clone the repository and run these commands
from its root:

```sh
cargo run --locked -- stats fixtures/catalog.tsv
cargo run --locked -- compare fixtures/catalog.tsv fixtures/peer.tsv
cargo run --locked -- project fixtures/catalog.tsv fixtures/additions.tsv
```

| Command | Question it answers |
| --- | --- |
| `stats` | How many entries are in each Dewey class, and how many assignments were individually reviewed? |
| `compare` | Where does this catalog differ from a peer collection, in percentage points? |
| `project` | How would the distribution change if a proposed batch were added? |

In the synthetic comparison, **History and geography (900)** is one of three
catalog entries and seven of ten peer units. Its catalog share is **33.33%**
against **70.00%**, a gap of **−36.67 percentage points**. The example projection
adds two 900 entries and one 200 entry, bringing the catalog to six entries
and the 900 share to **50.00%**.

To use MAXIM's real catalog, replace `fixtures/catalog.tsv` with the path to
your local `DEWEY-ENTRIES.tsv` export. DEWEY reads it directly.

## Input files

| File | Required TSV columns |
| --- | --- |
| Catalog | `dewey_division`, `dewey_class`, `entry_path`, `assignment_basis` |
| Peer counts or proposed additions | `class`, `count` |

Use UTF-8 and preserve leading zeros, such as `000`. Catalog paths must be
unique and nonempty. Assignment basis is `entry-assessed` or `module-default`.
The catalog can carry extra columns such as `title`. Count files allow one
row per class with a nonnegative integer count. Omitted classes count as zero.

The CLI derives each denominator from its file. Keep the source, date,
counting unit, and inclusion rules alongside a peer snapshot. A catalog of
encyclopedia entries and a count of physical library items can reveal useful
differences when the comparison identifies both units.

```sh
cargo run --locked -- compare fixtures/catalog.tsv fixtures/invalid.tsv
```

The invalid fixture repeats a class and exits with an error. Rerun with
`fixtures/peer.tsv` to recover. All bundled fixtures are synthetic.

## Provenance and JSON

Supply JSON metadata for the catalog and comparator to keep evidence with the
report. Use `--json` to produce a versioned `dewey.report.v1` document.

```sh
cargo run --locked -- compare fixtures/catalog.tsv fixtures/peer.tsv --catalog-meta fixtures/catalog.meta.json --other-meta fixtures/peer.meta.json --json
```

Each metadata file contains `source`, `date` (YYYY-MM-DD), `unit`, and
`inclusion_rules`. It can include `declared_total` from the source.
The fixture deliberately declares 9 peer items while its class rows sum to 10.
The report exposes both, calculates shares from 10, and flags the discrepancy.
It also flags the different counting units and the classes omitted from the
peer file. Omitted classes contribute zero to the current calculation.

The metadata options work with Markdown as well as JSON. Use `--other-meta`
for projected additions in the `project` command. Projection requires matching
units when supplied, with catalog rows treated as entries if catalog metadata
is absent. The metadata files are optional. Reports mark missing provenance
explicitly and keep the original TSV commands usable.

## Division reports and catalog changes

```sh
cargo run --locked -- divisions fixtures/after.tsv
cargo run --locked -- review fixtures/after.tsv
cargo run --locked -- diff fixtures/before.tsv fixtures/after.tsv --by-id
```

`divisions` reports each occupied division's count and share of the whole
catalog, split into reviewed and inherited assignments. `review` lists
inherited assignments in division and path order.

`diff` lists additions, removals, and changes to division or assignment basis,
with before and after division totals. It matches by `entry_path` by default,
which works with the current MAXIM export. With `--by-id`, both catalogs must
supply a unique, nonempty `entry_id` for each row. In that mode a path change
stays attached to the same entry. Use IDs for both snapshots before assessing
moves. Path mode counts a moved path as a removal and an addition. Titles and
article text are outside this catalog diff.

In the bundled ID-based example, one entry moves from `000` to `020` and
gets a new path. A second gets an individually reviewed assignment, one is
added, and one is removed. Both snapshots contain four entries.

All three commands accept `--json` for versioned output. A header-only
catalog is valid for these commands and supports comparisons against an
empty baseline.

## What DEWEY should do next

1. **Make comparisons reproducible.** Snapshot metadata and JSON export ship
   with the CLI. Next, capture additional benchmark snapshots with provenance.
2. **Review and compare coverage.** Division counts, inherited assignments,
   and catalog diffs are available. Export stable entry IDs from MAXIM to
   track path moves across future snapshots.
3. **Track modern subject mappings.** Give local subjects stable IDs, aliases,
   and explicit mappings with evidence and review status. An entry on signed
   languages, for example, could have one primary Dewey assignment and still
   appear under acquisition, grammar, and accessibility in subject browse.
4. **Make the workflow inspectable in a browser.** Load local files, explore
   differences, and try a proposed batch using the same Rust core compiled
   to WebAssembly.

The [product plan](PRODUCT_PLAN.md) defines what each milestone should prove.

## Development and reuse

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

See the [acceptance record](ACCEPTANCE.md), [review roles](.roles/ROLE.md), and
[license](LICENSE). Imported collections retain their source terms.

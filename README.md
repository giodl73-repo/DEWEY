# DEWEY

**See what a collection covers, how it compares, and what a new batch would change.**

DEWEY is a Rust CLI for auditing Dewey-classified collections. It reads local
TSV files and produces Markdown reports you can put in a coverage review,
collection plan, or pull request. MAXIM is the first collection tested with it.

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

## What DEWEY should do next

1. **Make comparisons reproducible.** Attach source, date, unit, and inclusion
   rules to each snapshot. Report incompatible units, missing classes, and
   denominator inconsistencies before presenting a gap.
2. **Show what changed below the main class.** Report divisions and distinguish
   new entries, removed entries, and recataloged entries between snapshots.
   That gives MAXIM a way to tell whether a new wave filled a content gap or
   corrected an inherited assignment.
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

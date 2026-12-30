# Product plan

DEWEY helps editors tell whether a collection gap comes from missing entries,
classification uncertainty, or the way a comparison was assembled.

| Milestone | Deliverable | Acceptance example |
| --- | --- | --- |
| 1. Native catalog audit | Import catalog TSV and report totals, peer gaps, and projected class shares. | Reproduce MAXIM's class counts. Check a synthetic comparison and recover from a duplicate class. |
| 2. Snapshot provenance (implemented) | Record source, collection date, counting unit, inclusion rules, and stated totals with each snapshot. Export structured results as JSON alongside Markdown. | Compare MAXIM with a peer and display their respective units. Explain a mismatch between a printed total and the sum of supplied rows. |
| 3. Coverage changes (implemented) | Add division reports, assignment review queues, and snapshot diffs keyed by stable entry identity. | Separate a new article from an existing article moved to another Dewey division. Reconcile both with the observed class changes. |
| 4. Subject mappings | Add local concept IDs, aliases, multiple browsing associations, and reviewed mappings with relation type, source, and assignment basis. | Find signed-language material under Language and through an Accessibility subject path while counting its primary assignment once. |
| 5. Browser explorer | Compile the Rust core to WebAssembly, load public synthetic examples and reader-supplied TSVs, and export a comparison or projection. | Run the same example in the CLI and browser. Verify results, invalid-file recovery, keyboard access, and source visibility. |

Snapshot provenance gives both the CLI and the future
browser a comparison contract, and makes it possible to compare peers whose
counts represent different units without losing that context.

MAXIM owns its encyclopedia text and catalog decisions. DEWEY owns analysis,
local mappings, and report formats. Bundled examples use synthetic data.
Imported collections carry their own source terms.

## Deferred options

Keep Dewey as the baseline for MAXIM collection audits. A focused LCC
comparison on a real commissioning question is an option if a future
review would benefit from a second classification lens. UDC, Colon
Classification, and shared subject metadata remain future options.

The [MAXIM subject pilot](context/waves/maxim-subject-pilot/subjects.json)
is a two-guide example from the 10,000-guide checkout. Its findings are
scoped to that sample. The pilot is closed.

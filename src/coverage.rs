use std::{collections::BTreeMap, fmt::Write};

use serde::Serialize;

use crate::{CatalogSnapshot, Entry, Result};

#[derive(Serialize)]
pub struct DivisionRow<'a> {
    pub division: &'a str,
    pub entries: usize,
    pub share_percent: f64,
    pub entry_assessed: usize,
    pub module_default: usize,
}

#[derive(Serialize)]
pub struct DivisionReport<'a> {
    pub schema: &'static str,
    pub total_entries: usize,
    pub divisions: Vec<DivisionRow<'a>>,
}

fn division_counts(entries: &[Entry]) -> BTreeMap<&str, (usize, usize)> {
    let mut counts = BTreeMap::new();
    for entry in entries {
        let (total, assessed) = counts
            .entry(entry.dewey_division.as_str())
            .or_insert((0, 0));
        *total += 1;
        *assessed += usize::from(entry.assignment_basis == "entry-assessed");
    }
    counts
}

impl<'a> DivisionReport<'a> {
    pub fn new(snapshot: &'a CatalogSnapshot) -> Self {
        let total_entries = snapshot.entries.len();
        let divisions = division_counts(&snapshot.entries)
            .into_iter()
            .map(|(division, (entries, assessed))| DivisionRow {
                division,
                entries,
                share_percent: 100.0 * entries as f64 / total_entries as f64,
                entry_assessed: assessed,
                module_default: entries - assessed,
            })
            .collect();
        Self {
            schema: "dewey.divisions.v1",
            total_entries,
            divisions,
        }
    }

    pub fn markdown(&self) -> String {
        let mut output = format!(
            "Catalog: {} entries

| Division | Entries | Share | Assessed | Inherited |
| --- | ---: | ---: | ---: | ---: |
",
            self.total_entries
        );
        for row in &self.divisions {
            writeln!(
                output,
                "| {} | {} | {:.2}% | {} | {} |",
                row.division,
                row.entries,
                row.share_percent,
                row.entry_assessed,
                row.module_default
            )
            .unwrap();
        }
        output
    }
}

#[derive(Serialize)]
pub struct ReviewQueue<'a> {
    pub schema: &'static str,
    pub catalog_total: usize,
    pub entries: Vec<&'a Entry>,
}

impl<'a> ReviewQueue<'a> {
    pub fn new(snapshot: &'a CatalogSnapshot) -> Self {
        let mut entries: Vec<_> = snapshot
            .entries
            .iter()
            .filter(|entry| entry.assignment_basis == "module-default")
            .collect();
        entries.sort_by(|a, b| {
            (&a.dewey_division, &a.entry_path).cmp(&(&b.dewey_division, &b.entry_path))
        });
        Self {
            schema: "dewey.review.v1",
            catalog_total: snapshot.entries.len(),
            entries,
        }
    }

    pub fn markdown(&self) -> String {
        let mut output = format!(
            "{} inherited assignments across {} catalog entries

| Division | Entry path |
| --- | --- |
",
            self.entries.len(),
            self.catalog_total
        );
        for entry in &self.entries {
            writeln!(
                output,
                "| {} | {} |",
                entry.dewey_division,
                cell(&entry.entry_path)
            )
            .unwrap();
        }
        output
    }
}

#[derive(Serialize)]
pub struct Change<'a> {
    pub before: &'a Entry,
    pub after: &'a Entry,
    pub path_changed: bool,
    pub division_changed: bool,
    pub assignment_basis_changed: bool,
}

#[derive(Serialize)]
pub struct Delta<'a> {
    pub division: &'a str,
    pub before: usize,
    pub after: usize,
    pub delta: i128,
}

#[derive(Serialize)]
pub struct Diff<'a> {
    pub schema: &'static str,
    pub identity: &'static str,
    pub before_total: usize,
    pub after_total: usize,
    pub added: Vec<&'a Entry>,
    pub removed: Vec<&'a Entry>,
    pub changed: Vec<Change<'a>>,
    pub unchanged: usize,
    pub divisions: Vec<Delta<'a>>,
}

impl<'a> Diff<'a> {
    pub fn new(
        before: &'a CatalogSnapshot,
        after: &'a CatalogSnapshot,
        by_id: bool,
    ) -> Result<Self> {
        let old = index(before, by_id, "before")?;
        let new = index(after, by_id, "after")?;
        let (mut added, mut removed, mut changed) = (Vec::new(), Vec::new(), Vec::new());
        let mut unchanged = 0;
        for (key, &entry) in &old {
            let Some(&next) = new.get(key) else {
                removed.push(entry);
                continue;
            };
            let change = Change {
                before: entry,
                after: next,
                path_changed: entry.entry_path != next.entry_path,
                division_changed: entry.dewey_division != next.dewey_division,
                assignment_basis_changed: entry.assignment_basis != next.assignment_basis,
            };
            if change.path_changed || change.division_changed || change.assignment_basis_changed {
                changed.push(change);
            } else {
                unchanged += 1;
            }
        }
        for (key, &entry) in &new {
            if !old.contains_key(key) {
                added.push(entry);
            }
        }
        let mut counts = BTreeMap::<&str, (usize, usize)>::new();
        for (key, (count, _)) in division_counts(&before.entries) {
            counts.entry(key).or_default().0 = count;
        }
        for (key, (count, _)) in division_counts(&after.entries) {
            counts.entry(key).or_default().1 = count;
        }
        let divisions = counts
            .into_iter()
            .map(|(division, (before, after))| Delta {
                division,
                before,
                after,
                delta: after as i128 - before as i128,
            })
            .collect();
        Ok(Self {
            schema: "dewey.diff.v1",
            identity: if by_id { "entry_id" } else { "entry_path" },
            before_total: old.len(),
            after_total: new.len(),
            added,
            removed,
            changed,
            unchanged,
            divisions,
        })
    }

    pub fn markdown(&self) -> String {
        let mut output = format!(
            "Catalog diff by {}: {} → {} entries

{} added, {} removed, {} changed, {} unchanged.

| Division | Before | After | Delta |
| --- | ---: | ---: | ---: |
",
            self.identity,
            self.before_total,
            self.after_total,
            self.added.len(),
            self.removed.len(),
            self.changed.len(),
            self.unchanged,
        );
        for delta in &self.divisions {
            writeln!(
                output,
                "| {} | {} | {} | {:+} |",
                delta.division, delta.before, delta.after, delta.delta
            )
            .unwrap();
        }
        output.push_str(
            "
| Change | Before path | After path | Before division | After division | Assignment basis |
| --- | --- | --- | --- | --- | --- |
",
        );
        for entry in &self.added {
            writeln!(
                output,
                "| Added | | {} | | {} | {} |",
                cell(&entry.entry_path),
                entry.dewey_division,
                entry.assignment_basis
            )
            .unwrap();
        }
        for entry in &self.removed {
            writeln!(
                output,
                "| Removed | {} | | {} | | {} |",
                cell(&entry.entry_path),
                entry.dewey_division,
                entry.assignment_basis
            )
            .unwrap();
        }
        for change in &self.changed {
            let before = change.before;
            let after = change.after;
            writeln!(
                output,
                "| Changed | {} | {} | {} | {} | {} → {} |",
                cell(&before.entry_path),
                cell(&after.entry_path),
                before.dewey_division,
                after.dewey_division,
                before.assignment_basis,
                after.assignment_basis
            )
            .unwrap();
        }
        output
    }
}

fn index<'a>(
    snapshot: &'a CatalogSnapshot,
    by_id: bool,
    side: &str,
) -> Result<BTreeMap<&'a str, &'a Entry>> {
    snapshot.entries.iter().map(|entry| {
        let key = if by_id {
            entry.entry_id.as_deref().ok_or_else(|| {
                format!("{side} catalog entry {:?} has no entry_id; diff --by-id requires IDs on every row", entry.entry_path)
            })?
        } else {
            &entry.entry_path
        };
        Ok((key, entry))
    }).collect()
}

fn cell(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "&#124;")
        .replace(['\n', '\r'], " ")
}

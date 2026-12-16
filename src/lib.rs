use std::{collections::HashSet, io::Read};

use serde::{Deserialize, Serialize};

pub mod coverage;
pub mod snapshot;

const CLASS_LABELS: [&str; 10] = [
    "Computing and information",
    "Philosophy and psychology",
    "Religion",
    "Social sciences",
    "Language",
    "Science and mathematics",
    "Technology and applied sciences",
    "Arts and recreation",
    "Literature",
    "History and geography",
];

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Distribution {
    pub counts: [u64; 10],
    pub total: u64,
}

impl Distribution {
    pub fn project(&self, additions: &Self) -> Result<Self> {
        let mut projected = Self::default();
        for (class, count) in additions.counts.into_iter().enumerate() {
            projected.add(class, count)?;
            projected.add(class, self.counts[class])?;
        }
        Ok(projected)
    }

    fn add(&mut self, class: usize, count: u64) -> Result<()> {
        self.total = self
            .total
            .checked_add(count)
            .ok_or("collection total exceeds u64")?;
        self.counts[class] += count;
        Ok(())
    }

    pub fn share(&self, class: usize) -> f64 {
        100.0 * self.counts[class] as f64 / self.total as f64
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    pub distribution: Distribution,
    pub inherited: u64,
    pub assessed: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Entry {
    pub dewey_division: String,
    pub dewey_class: String,
    pub entry_path: String,
    pub assignment_basis: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
}

#[derive(Debug, Default)]
pub struct CatalogSnapshot {
    pub catalog: Catalog,
    pub entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Count {
    class: String,
    count: u64,
}

fn class_index(value: &str) -> Result<usize> {
    let bytes = value.as_bytes();
    match bytes {
        [first @ b'0'..=b'9', b'0', b'0'] => Ok((first - b'0') as usize),
        _ => Err(format!("invalid Dewey class {value:?}; expected 000 through 900").into()),
    }
}

pub fn read_catalog(input: impl Read) -> Result<Catalog> {
    let snapshot = read_entries(input)?;
    if snapshot.entries.is_empty() {
        return Err("catalog has no entries".into());
    }
    Ok(snapshot.catalog)
}

/// Read a catalog, including a header-only snapshot for diffing an empty collection.
pub fn read_entries(input: impl Read) -> Result<CatalogSnapshot> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(input);
    let headers = reader.headers()?;
    for field in [
        "dewey_division",
        "dewey_class",
        "entry_path",
        "assignment_basis",
    ] {
        if headers.iter().filter(|column| *column == field).count() != 1 {
            return Err(format!("catalog must contain exactly one {field} column").into());
        }
    }
    let mut paths = HashSet::new();
    let mut ids = HashSet::new();
    let mut snapshot = CatalogSnapshot::default();
    for record in reader.deserialize::<Entry>() {
        let mut entry = record?;
        let class = class_index(&entry.dewey_class)?;
        let division = entry.dewey_division.as_bytes();
        if !matches!(division, [b'0'..=b'9', b'0'..=b'9', b'0'])
            || division[0] != b'0' + class as u8
        {
            return Err(format!("inconsistent division for {}", entry.entry_path).into());
        }
        if entry.entry_path.trim().is_empty() || !paths.insert(entry.entry_path.clone()) {
            return Err(format!("empty or duplicate entry path {:?}", entry.entry_path).into());
        }
        if let Some(id) = entry.entry_id.take() {
            let id = id.trim();
            if !id.is_empty() {
                if !ids.insert(id.to_owned()) {
                    return Err(format!("duplicate entry ID {id:?}").into());
                }
                entry.entry_id = Some(id.to_owned());
            }
        }
        match entry.assignment_basis.as_str() {
            "module-default" => snapshot.catalog.inherited += 1,
            "entry-assessed" => snapshot.catalog.assessed += 1,
            other => {
                return Err(format!(
                    "unrecognized assignment basis {other:?} for {}",
                    entry.entry_path
                )
                .into());
            }
        }
        snapshot.catalog.distribution.add(class, 1)?;
        snapshot.entries.push(entry);
    }
    Ok(snapshot)
}

pub fn read_counts(input: impl Read) -> Result<Distribution> {
    read_count_snapshot(input).map(|(distribution, _)| distribution)
}

pub fn read_count_snapshot(input: impl Read) -> Result<(Distribution, [bool; 10])> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(input);
    let mut seen = [false; 10];
    let mut result = Distribution::default();
    for record in reader.deserialize::<Count>() {
        let record = record?;
        let class = class_index(&record.class)?;
        if std::mem::replace(&mut seen[class], true) {
            return Err(format!("duplicate class {}", record.class).into());
        }
        result.add(class, record.count)?;
    }
    if result.total == 0 {
        return Err("count snapshot has no items".into());
    }
    Ok((result, seen))
}

pub fn report(
    catalog: &Catalog,
    peer: Option<&Distribution>,
    projected: Option<&Distribution>,
) -> String {
    use std::fmt::Write;
    let current = &catalog.distribution;
    let mut report = format!(
        "Catalog: {} entries ({} entry-assessed, {} module-default)\n",
        current.total, catalog.assessed, catalog.inherited
    );
    if let Some(peer) = peer {
        writeln!(
            report,
            "Comparator: {} units; gap = catalog share minus comparator share",
            peer.total
        )
        .unwrap();
    }
    if let Some(projected) = projected {
        writeln!(report, "Projection: {} entries", projected.total).unwrap();
    }
    let columns = match (peer, projected) {
        (Some(_), _) => " | Comparator count | Comparator share | Gap (pp)",
        (_, Some(_)) => " | Projected count | Projected share",
        _ => "",
    };
    let separators = match (peer, projected) {
        (Some(_), _) => " | ---: | ---: | ---:",
        (_, Some(_)) => " | ---: | ---:",
        _ => "",
    };
    writeln!(report, "\n| Class | Subject | Entries | Share{columns} |").unwrap();
    writeln!(report, "| --- | --- | ---: | ---:{separators} |").unwrap();
    for (index, label) in CLASS_LABELS.into_iter().enumerate() {
        let share = current.share(index);
        write!(
            report,
            "| {index}00 | {label} | {} | {share:.2}%",
            current.counts[index]
        )
        .unwrap();
        if let Some(peer) = peer {
            let other = peer.share(index);
            write!(
                report,
                " | {} | {other:.2}% | {:+.2}",
                peer.counts[index],
                share - other
            )
            .unwrap();
        } else if let Some(projected) = projected {
            write!(
                report,
                " | {} | {:.2}%",
                projected.counts[index],
                projected.share(index)
            )
            .unwrap();
        }
        report.push_str(" |\n");
    }
    report
}

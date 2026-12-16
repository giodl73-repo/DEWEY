use std::{fmt::Write, io::Read};

use serde::{Deserialize, Serialize};

use crate::{CLASS_LABELS, Catalog, Distribution, Result};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub source: String,
    pub date: String,
    pub unit: String,
    pub inclusion_rules: String,
    pub declared_total: Option<u64>,
}

pub fn read_metadata(input: impl Read) -> Result<Metadata> {
    let metadata: Metadata = serde_json::from_reader(input)?;
    for (name, value) in [
        ("source", &metadata.source),
        ("unit", &metadata.unit),
        ("inclusion_rules", &metadata.inclusion_rules),
    ] {
        if value.trim().is_empty() || value.chars().any(char::is_control) {
            return Err(format!("metadata {name} must be nonempty and on one line").into());
        }
    }
    if !valid_date(&metadata.date) {
        return Err("metadata date must be a calendar date in YYYY-MM-DD form".into());
    }
    Ok(metadata)
}

fn valid_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(i, b)| i != 4 && i != 7 && !b.is_ascii_digit())
    {
        return false;
    }
    let year: u16 = date[..4].parse().unwrap();
    let month: usize = date[5..7].parse().unwrap();
    let day: u8 = date[8..].parse().unwrap();
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    year != 0 && (1..=12).contains(&month) && (1..=days[month - 1]).contains(&day)
}

#[derive(Serialize)]
pub struct Input<'a> {
    pub computed_total: u64,
    pub metadata: Option<&'a Metadata>,
}

#[derive(Serialize)]
pub struct CountInput<'a> {
    #[serde(flatten)]
    pub input: Input<'a>,
    pub omitted_classes: Vec<String>,
}

impl<'a> CountInput<'a> {
    pub fn new(
        counts: &Distribution,
        supplied: [bool; 10],
        metadata: Option<&'a Metadata>,
    ) -> Self {
        Self {
            input: Input {
                computed_total: counts.total,
                metadata,
            },
            omitted_classes: supplied
                .into_iter()
                .enumerate()
                .filter(|&(_, present)| !present)
                .map(|(index, _)| format!("{index}00"))
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct Finding {
    pub code: &'static str,
    pub input: &'static str,
    pub message: String,
}

#[derive(Serialize)]
pub struct Row {
    pub class: String,
    pub subject: &'static str,
    pub entries: u64,
    pub share_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparator_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparator_share_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap_percentage_points: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projected_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projected_share_percent: Option<f64>,
}

#[derive(Serialize)]
pub struct Report<'a> {
    pub schema: &'static str,
    pub operation: &'static str,
    pub catalog: Input<'a>,
    pub entry_assessed: u64,
    pub module_default: u64,
    pub comparator: Option<CountInput<'a>>,
    pub additions: Option<CountInput<'a>>,
    pub projected_total: Option<u64>,
    pub findings: Vec<Finding>,
    pub classes: Vec<Row>,
}

impl<'a> Report<'a> {
    pub fn new(
        catalog: &Catalog,
        catalog_meta: Option<&'a Metadata>,
        comparison: Option<(&Distribution, CountInput<'a>)>,
        projection: Option<(&Distribution, CountInput<'a>)>,
    ) -> Self {
        let current = &catalog.distribution;
        let catalog_input = Input {
            computed_total: current.total,
            metadata: catalog_meta,
        };
        let peer = comparison.as_ref().map(|(d, _)| *d);
        let projected = projection.as_ref().map(|(d, _)| *d);
        let operation = if peer.is_some() {
            "compare"
        } else if projected.is_some() {
            "project"
        } else {
            "stats"
        };
        let mut findings = Vec::new();
        assess_input(&mut findings, "catalog", &catalog_input);
        if let Some((_, input)) = &comparison {
            assess_other(&mut findings, "comparator", input);
            if let (Some(a), Some(b)) = (catalog_meta, input.input.metadata)
                && !a.unit.trim().eq_ignore_ascii_case(b.unit.trim())
            {
                findings.push(Finding {
                        code: "different_units",
                        input: "comparator",
                        message: format!("Catalog counts {}; comparator counts {}. The gap compares shares of different units.", a.unit, b.unit),
                    });
            }
        }
        if let Some((_, input)) = &projection {
            assess_other(&mut findings, "additions", input);
        }
        let classes = CLASS_LABELS
            .into_iter()
            .enumerate()
            .map(|(i, subject)| Row {
                class: format!("{i}00"),
                subject,
                entries: current.counts[i],
                share_percent: current.share(i),
                comparator_count: peer.map(|d| d.counts[i]),
                comparator_share_percent: peer.map(|d| d.share(i)),
                gap_percentage_points: peer.map(|d| current.share(i) - d.share(i)),
                projected_count: projected.map(|d| d.counts[i]),
                projected_share_percent: projected.map(|d| d.share(i)),
            })
            .collect();
        Self {
            schema: "dewey.report.v1",
            operation,
            catalog: catalog_input,
            entry_assessed: catalog.assessed,
            module_default: catalog.inherited,
            comparator: comparison.map(|(_, input)| input),
            additions: projection.map(|(_, input)| input),
            projected_total: projected.map(|d| d.total),
            findings,
            classes,
        }
    }

    pub fn append_markdown(&self, output: &mut String) {
        output.push_str("\n## Snapshot provenance\n\n");
        write_input(output, "Catalog", &self.catalog);
        if let Some(peer) = &self.comparator {
            write_input(output, "Comparator", &peer.input);
        }
        if let Some(additions) = &self.additions {
            write_input(output, "Additions", &additions.input);
        }
        if !self.findings.is_empty() {
            output.push_str("\n## Findings\n\n");
            for finding in &self.findings {
                writeln!(
                    output,
                    "- **{}** — {}",
                    finding.input,
                    escape(&finding.message)
                )
                .unwrap();
            }
        }
    }
}

fn assess_input(findings: &mut Vec<Finding>, input: &'static str, snapshot: &Input<'_>) {
    match snapshot.metadata {
        None => findings.push(Finding {
            code: "missing_metadata",
            input,
            message: "Source, snapshot date, counting unit, and inclusion rules were not supplied."
                .into(),
        }),
        Some(metadata) => {
            if let Some(declared) = metadata.declared_total
                && declared != snapshot.computed_total
            {
                findings.push(Finding {
                    code: "declared_total_mismatch", input,
                    message: format!("Declared total {declared} differs from the row sum {}. Shares use the row sum.", snapshot.computed_total),
                });
            }
        }
    }
}

fn assess_other(findings: &mut Vec<Finding>, input: &'static str, snapshot: &CountInput<'_>) {
    assess_input(findings, input, &snapshot.input);
    if !snapshot.omitted_classes.is_empty() {
        findings.push(Finding {
            code: "omitted_classes",
            input,
            message: format!(
                "Classes omitted from the input are treated as zero: {}.",
                snapshot.omitted_classes.join(", ")
            ),
        });
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn write_input(output: &mut String, label: &str, input: &Input<'_>) {
    writeln!(output, "- **{label}** — row sum {}", input.computed_total).unwrap();
    if let Some(meta) = input.metadata {
        writeln!(output, "  - Source: {}", escape(&meta.source)).unwrap();
        writeln!(output, "  - Date: {}", meta.date).unwrap();
        writeln!(output, "  - Counting unit: {}", escape(&meta.unit)).unwrap();
        writeln!(
            output,
            "  - Inclusion rules: {}",
            escape(&meta.inclusion_rules)
        )
        .unwrap();
        if let Some(total) = meta.declared_total {
            writeln!(output, "  - Declared total: {total}").unwrap();
        }
    }
}

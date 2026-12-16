use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_dewey"))
        .args(args)
        .output()
        .expect("run DEWEY")
}

#[test]
fn reports_stats_comparison_and_projection() {
    let cases = [
        (
            vec!["stats", "fixtures/catalog.tsv"],
            "3 entries (2 entry-assessed, 1 module-default)",
        ),
        (
            vec!["compare", "fixtures/catalog.tsv", "fixtures/peer.tsv"],
            "| 900 | History and geography | 1 | 33.33% | 7 | 70.00% | -36.67 |",
        ),
        (
            vec!["project", "fixtures/catalog.tsv", "fixtures/additions.tsv"],
            "| 900 | History and geography | 1 | 33.33% | 3 | 50.00% |",
        ),
    ];
    for (args, expected) in cases {
        let result = run(&args);
        assert!(result.status.success(), "{:?}", result.stderr);
        let stdout = String::from_utf8(result.stdout).unwrap();
        assert!(stdout.contains(expected), "{stdout}");
    }
}

#[test]
fn rejects_duplicate_classes_and_recovers_with_valid_input() {
    let result = run(&["compare", "fixtures/catalog.tsv", "fixtures/invalid.tsv"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("duplicate class 200")
    );
    assert!(
        run(&["compare", "fixtures/catalog.tsv", "fixtures/peer.tsv"])
            .status
            .success()
    );
}

#[test]
fn rejects_catalog_class_mismatch_and_duplicate_paths() {
    let bad_class = b"dewey_division\tdewey_class\tentry_path\tassignment_basis\n290\t900\ta.md\tentry-assessed\n";
    let duplicate = b"dewey_division\tdewey_class\tentry_path\tassignment_basis\n290\t200\ta.md\tentry-assessed\n290\t200\ta.md\tmodule-default\n";
    assert!(dewey::read_catalog(bad_class.as_slice()).is_err());
    assert!(dewey::read_catalog(duplicate.as_slice()).is_err());
}

#[test]
fn comparison_json_keeps_provenance_and_reports_denominator_findings() {
    let result = run(&[
        "compare",
        "fixtures/catalog.tsv",
        "fixtures/peer.tsv",
        "--catalog-meta",
        "fixtures/catalog.meta.json",
        "--other-meta",
        "fixtures/peer.meta.json",
        "--json",
    ]);
    assert!(result.status.success(), "{:?}", result.stderr);
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["schema"], "dewey.report.v1");
    assert_eq!(report["catalog"]["metadata"]["unit"], "entries");
    assert_eq!(report["comparator"]["metadata"]["unit"], "physical items");
    assert_eq!(report["comparator"]["metadata"]["declared_total"], 9);
    assert_eq!(report["comparator"]["computed_total"], 10);
    assert_eq!(report["classes"][9]["comparator_share_percent"], 70.0);
    assert_eq!(report["classes"][0]["class"], "000");
    let findings = report["findings"].as_array().unwrap();
    for code in [
        "declared_total_mismatch",
        "omitted_classes",
        "different_units",
    ] {
        assert!(findings.iter().any(|finding| finding["code"] == code));
    }
}

#[test]
fn projection_rejects_incompatible_units_and_preserves_counts_with_matching_units() {
    let rejected = run(&[
        "project",
        "fixtures/catalog.tsv",
        "fixtures/peer.tsv",
        "--catalog-meta",
        "fixtures/catalog.meta.json",
        "--other-meta",
        "fixtures/peer.meta.json",
    ]);
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
    assert!(
        String::from_utf8(rejected.stderr)
            .unwrap()
            .contains("matching counting units")
    );
    let valid = run(&[
        "project",
        "fixtures/catalog.tsv",
        "fixtures/additions.tsv",
        "--catalog-meta",
        "fixtures/catalog.meta.json",
        "--other-meta",
        "fixtures/additions.meta.json",
        "--json",
    ]);
    assert!(valid.status.success());
    let report: serde_json::Value = serde_json::from_slice(&valid.stdout).unwrap();
    assert_eq!(report["projected_total"], 6);
    assert_eq!(report["additions"]["computed_total"], 3);
    assert_eq!(report["classes"][9]["projected_count"], 3);
}

#[test]
fn metadata_requires_valid_date_and_nonempty_unit() {
    fn validate(date: &str, unit: &str) -> dewey::Result<dewey::snapshot::Metadata> {
        let value = serde_json::json!({
            "source": "fixture", "date": date, "unit": unit, "inclusion_rules": "all"
        })
        .to_string();
        dewey::snapshot::read_metadata(value.as_bytes())
    }
    assert!(validate("2024-02-29", "entries").is_ok());
    assert!(validate("2026-02-29", "entries").is_err());
    assert!(validate("2026-04-31", "entries").is_err());
    assert!(validate("2026-12-16", " ").is_err());
}

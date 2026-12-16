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

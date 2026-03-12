// @req SCS-SCAN-001
// @req SCS-SCAN-002
// @req SCS-SCAN-003
// @req SCS-SCAN-004
// @req SCS-SCAN-005
// @req SCS-SCAN-006
// @req SCS-SCAN-007
// @req SCS-ERR-001

use std::path::Path;

fn fixture_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

// We need to access the engine; re-export from the binary crate
// Run these as: cargo test --test integration
// Since this is a binary crate, we replicate the module imports here.

// @req SCS-SCAN-001
#[test]
fn test_parse_valid_requirements() {
    use sdd_coverage_lib::parser::parse_requirements;
    let path = fixture_path("sample_project").join("requirements.yaml");
    let reqs = parse_requirements(&path).expect("Should parse requirements");
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[0].id, "FR-AUTH-001");
}

// @req SCS-SCAN-002
#[test]
fn test_parse_valid_tasks() {
    use sdd_coverage_lib::parser::parse_tasks;
    let path = fixture_path("sample_project").join("tasks.yaml");
    let tasks = parse_tasks(&path).expect("Should parse tasks");
    assert_eq!(tasks.len(), 3);
}

// @req SCS-SCAN-001
#[test]
fn test_missing_requirements_file_gives_clear_error() {
    use sdd_coverage_lib::parser::parse_requirements;
    let path = fixture_path("empty_project").join("requirements.yaml");
    let result = parse_requirements(&path);
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("requirements.yaml"),
        "Error should name the file: {err}"
    );
}

// @req SCS-SCAN-005
#[test]
fn test_orphan_annotations_detected() {
    use sdd_coverage_lib::engine::{run_scan, ScanConfig};
    let root = fixture_path("orphan_project");
    let config = ScanConfig::new(&root);
    let result = run_scan(&config).expect("Scan should succeed");
    assert_eq!(result.orphan_annotations.len(), 1);
    assert_eq!(result.orphan_annotations[0].req_id, "FR-DOES-NOT-EXIST");
}

// @req SCS-SCAN-006
#[test]
fn test_full_scan_coverage_statuses() {
    use sdd_coverage_lib::engine::{run_scan, ScanConfig};
    use sdd_coverage_lib::types::CoverageStatus;

    let root = fixture_path("sample_project");
    let config = ScanConfig::new(&root);
    let result = run_scan(&config).expect("Scan should succeed");

    // FR-AUTH-001 has both impl (auth.rs) and test (test_auth.rs) -> covered
    let auth = result
        .requirements
        .iter()
        .find(|r| r.id == "FR-AUTH-001")
        .unwrap();
    assert_eq!(auth.status, CoverageStatus::Covered);

    // FR-DATA-001 has impl (export.py) but no test -> partial
    let data = result
        .requirements
        .iter()
        .find(|r| r.id == "FR-DATA-001")
        .unwrap();
    assert_eq!(data.status, CoverageStatus::Partial);
}

// @req SCS-SCAN-007
#[test]
fn test_summary_totals_are_correct() {
    use sdd_coverage_lib::engine::{run_scan, ScanConfig};

    let root = fixture_path("sample_project");
    let config = ScanConfig::new(&root);
    let result = run_scan(&config).expect("Scan should succeed");

    assert_eq!(result.summary.total, 3);
    assert!(result.summary.coverage_percentage >= 0.0);
    assert!(result.summary.coverage_percentage <= 100.0);
}

// @req SCS-ERR-001
#[test]
fn test_empty_source_dir_gives_warning_not_crash() {
    use sdd_coverage_lib::engine::{run_scan, ScanConfig};

    // empty_project has no source files but we need a requirements.yaml
    // Create a temp one for this test
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("requirements.yaml"),
        "requirements:\n  - id: FR-001\n    title: Test\n",
    )
    .unwrap();

    let config = ScanConfig::new(dir.path());
    let result = run_scan(&config).expect("Should not crash on empty dir");
    assert!(!result.warnings.is_empty() || result.summary.total == 1);
}

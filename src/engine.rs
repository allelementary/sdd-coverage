// @req SCS-SCAN-001
// @req SCS-SCAN-002
// @req SCS-SCAN-003
// @req SCS-ERR-001
use crate::coverage::{compute_coverage, compute_summary};
use crate::errors::ScanResult;
use crate::parser::{parse_requirements, parse_tasks};
use crate::scanner::scan_directory;
use crate::types::ScanResult as ScanOutput;
use std::collections::HashSet;
use std::path::Path;

pub struct ScanConfig {
    pub project_root: std::path::PathBuf,
    pub source_dirs: Vec<std::path::PathBuf>,
    pub exclude_dirs: Vec<std::path::PathBuf>,
}

impl ScanConfig {
    pub fn new(project_root: impl AsRef<Path>) -> Self {
        let root = project_root.as_ref().to_path_buf();
        Self {
            source_dirs: vec![root.clone()],
            project_root: root,
            exclude_dirs: vec![],
        }
    }

    pub fn with_source_dirs(
        mut self,
        source: std::path::PathBuf,
        tests: std::path::PathBuf,
    ) -> Self {
        let fixtures = tests.join("fixtures");
        // Canonicalize to ensure path comparison works regardless of ./ prefix
        let fixtures = fixtures.canonicalize().unwrap_or(fixtures);
        self.source_dirs = vec![source, tests];
        self.exclude_dirs = vec![fixtures];
        self
    }

    pub fn with_source_dir(mut self, dir: impl AsRef<Path>) -> Self {
        self.source_dirs = vec![dir.as_ref().to_path_buf()];
        self
    }
}

pub fn run_scan(config: &ScanConfig) -> ScanResult<ScanOutput> {
    let mut warnings = Vec::new();

    // Parse requirements.yaml — required
    let req_path = config.project_root.join("requirements.yaml");
    let raw_requirements = parse_requirements(&req_path)?;

    // Parse tasks.yaml — optional
    let tasks_path = config.project_root.join("tasks.yaml");
    let raw_tasks = parse_tasks(&tasks_path).unwrap_or_else(|e| {
        warnings.push(format!("Could not load tasks.yaml: {e}"));
        Vec::new()
    });

    // Build known ID set for orphan detection
    let known_ids: HashSet<String> = raw_requirements.iter().map(|r| r.id.clone()).collect();

    // Scan all source directories
    let mut all_annotations = Vec::new();
    for dir in &config.source_dirs {
        if !dir.exists() {
            warnings.push(format!(
                "Source directory not found, skipping: {}",
                dir.display()
            ));
            continue;
        }
        let mut dir_annotations =
            scan_directory(dir, &known_ids, &config.exclude_dirs, &mut warnings);
        all_annotations.append(&mut dir_annotations);
    }

    let orphan_annotations: Vec<_> = all_annotations
        .iter()
        .filter(|a| a.is_orphan)
        .cloned()
        .collect();
    let valid_annotations: Vec<_> = all_annotations
        .iter()
        .filter(|a| !a.is_orphan)
        .cloned()
        .collect();

    // Compute coverage
    let (requirements, orphan_tasks) =
        compute_coverage(raw_requirements, &all_annotations, &raw_tasks);
    let summary = compute_summary(&requirements);

    Ok(ScanOutput {
        requirements,
        annotations: valid_annotations,
        tasks: raw_tasks,
        orphan_annotations,
        orphan_tasks,
        summary,
        warnings,
        last_scan_at: Some(unix_now()),
    })
}

fn unix_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}

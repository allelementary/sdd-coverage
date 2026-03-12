// @req SCS-SCAN-006
// @req SCS-SCAN-007
use crate::types::{
    Annotation, AnnotationType, CoverageStatus, CoverageSummary, RawRequirement, RawTask,
    RequirementCoverage,
};
use std::collections::{HashMap, HashSet};

pub fn compute_coverage(
    requirements: Vec<RawRequirement>,
    annotations: &[Annotation],
    tasks: &[RawTask],
) -> (Vec<RequirementCoverage>, Vec<RawTask>) {
    // @req SCS-SCAN-006
    let known_ids: HashSet<&str> = requirements.iter().map(|r| r.id.as_str()).collect();

    // Group annotations by requirement ID
    let mut impl_map: HashMap<&str, Vec<&Annotation>> = HashMap::new();
    let mut test_map: HashMap<&str, Vec<&Annotation>> = HashMap::new();

    for ann in annotations {
        if ann.is_orphan {
            continue;
        }
        match ann.annotation_type {
            AnnotationType::Impl => impl_map.entry(&ann.req_id).or_default().push(ann),
            AnnotationType::Test => test_map.entry(&ann.req_id).or_default().push(ann),
        }
    }

    // Group tasks by requirement ID, detect orphans
    let mut task_map: HashMap<&str, Vec<&RawTask>> = HashMap::new();
    let mut orphan_tasks = Vec::new();

    for task in tasks {
        if known_ids.contains(task.requirement_id.as_str()) {
            task_map.entry(&task.requirement_id).or_default().push(task);
        } else {
            orphan_tasks.push(task.clone());
        }
    }

    let coverage: Vec<RequirementCoverage> = requirements
        .into_iter()
        .map(|req| {
            let impls: Vec<Annotation> = impl_map
                .get(req.id.as_str())
                .map(|v| v.iter().map(|a| (*a).clone()).collect())
                .unwrap_or_default();
            let tests: Vec<Annotation> = test_map
                .get(req.id.as_str())
                .map(|v| v.iter().map(|a| (*a).clone()).collect())
                .unwrap_or_default();
            let req_tasks: Vec<RawTask> = task_map
                .get(req.id.as_str())
                .map(|v| v.iter().map(|t| (*t).clone()).collect())
                .unwrap_or_default();

            let impl_count = impls.len();
            let test_count = tests.len();

            let status = match (impl_count, test_count) {
                (0, _) => CoverageStatus::Missing,
                (_, 0) => CoverageStatus::Partial,
                _ => CoverageStatus::Covered,
            };

            let mut all_annotations = impls;
            all_annotations.extend(tests);

            RequirementCoverage {
                id: req.id,
                req_type: req.req_type,
                title: req.title,
                description: req.description,
                status,
                created_at: req.created_at,
                updated_at: req.updated_at,
                impl_count,
                test_count,
                annotations: all_annotations,
                tasks: req_tasks,
            }
        })
        .collect();

    (coverage, orphan_tasks)
}

pub fn compute_summary(requirements: &[RequirementCoverage]) -> CoverageSummary {
    // @req SCS-SCAN-007
    let total = requirements.len();
    let covered = requirements
        .iter()
        .filter(|r| r.status == CoverageStatus::Covered)
        .count();
    let partial = requirements
        .iter()
        .filter(|r| r.status == CoverageStatus::Partial)
        .count();
    let missing = requirements
        .iter()
        .filter(|r| r.status == CoverageStatus::Missing)
        .count();

    let coverage_percentage = if total == 0 {
        0.0
    } else {
        let pct = (covered as f64 / total as f64) * 100.0;
        (pct * 100.0).round() / 100.0
    };

    CoverageSummary {
        total,
        covered,
        partial,
        missing,
        coverage_percentage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AnnotationType;
    use std::path::PathBuf;

    fn make_annotation(req_id: &str, ann_type: AnnotationType) -> Annotation {
        Annotation {
            req_id: req_id.to_string(),
            file: PathBuf::from("src/foo.rs"),
            line: 1,
            annotation_type: ann_type,
            snippet: String::new(),
            is_orphan: false,
        }
    }

    fn make_req(id: &str) -> RawRequirement {
        RawRequirement {
            id: id.to_string(),
            title: format!("Req {id}"),
            description: None,
            req_type: None,
            created_at: None,
            updated_at: None,
        }
    }

    // @req SCS-SCAN-006
    #[test]
    fn test_covered_requires_impl_and_test() {
        let reqs = vec![make_req("FR-001")];
        let anns = vec![
            make_annotation("FR-001", AnnotationType::Impl),
            make_annotation("FR-001", AnnotationType::Test),
        ];
        let (cov, _) = compute_coverage(reqs, &anns, &[]);
        assert_eq!(cov[0].status, CoverageStatus::Covered);
    }

    // @req SCS-SCAN-006
    #[test]
    fn test_partial_impl_no_test() {
        let reqs = vec![make_req("FR-001")];
        let anns = vec![make_annotation("FR-001", AnnotationType::Impl)];
        let (cov, _) = compute_coverage(reqs, &anns, &[]);
        assert_eq!(cov[0].status, CoverageStatus::Partial);
    }

    // @req SCS-SCAN-006
    #[test]
    fn test_missing_no_annotations() {
        let reqs = vec![make_req("FR-001")];
        let (cov, _) = compute_coverage(reqs, &[], &[]);
        assert_eq!(cov[0].status, CoverageStatus::Missing);
    }

    // @req SCS-SCAN-007
    #[test]
    fn test_summary_percentage() {
        let reqs = vec![make_req("FR-001"), make_req("FR-002"), make_req("FR-003")];
        let anns = vec![
            make_annotation("FR-001", AnnotationType::Impl),
            make_annotation("FR-001", AnnotationType::Test),
        ];
        let (cov, _) = compute_coverage(reqs, &anns, &[]);
        let summary = compute_summary(&cov);
        assert_eq!(summary.total, 3);
        assert_eq!(summary.covered, 1);
        assert_eq!(summary.partial, 0);
        assert_eq!(summary.missing, 2);
        assert!((summary.coverage_percentage - 33.33).abs() < 0.01);
    }

    // @req SCS-SCAN-002
    #[test]
    fn test_orphan_tasks_detected() {
        let reqs = vec![make_req("FR-001")];
        let tasks = vec![
            RawTask {
                id: "TASK-001".to_string(),
                requirement_id: "FR-001".to_string(),
                title: "Valid task".to_string(),
                status: "done".to_string(),
                assignee: None,
                created_at: None,
                updated_at: None,
            },
            RawTask {
                id: "TASK-002".to_string(),
                requirement_id: "NONEXISTENT".to_string(),
                title: "Orphan task".to_string(),
                status: "open".to_string(),
                assignee: None,
                created_at: None,
                updated_at: None,
            },
        ];
        let (_, orphans) = compute_coverage(reqs, &[], &tasks);
        assert_eq!(orphans.len(), 1);
        assert_eq!(orphans[0].id, "TASK-002");
    }

    // @req SCS-SCAN-007
    #[test]
    fn test_summary_empty() {
        let summary = compute_summary(&[]);
        assert_eq!(summary.coverage_percentage, 0.0);
    }
}

// @req SCS-SCAN-001
// @req SCS-SCAN-002
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Raw requirement as parsed from requirements.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawRequirement {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub req_type: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<String>,
}

/// Raw task as parsed from tasks.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawTask {
    pub id: String,
    #[serde(rename = "requirementId")]
    pub requirement_id: String,
    pub title: String,
    pub status: String,
    pub assignee: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationType {
    Impl,
    Test,
}

impl std::fmt::Display for AnnotationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnnotationType::Impl => write!(f, "impl"),
            AnnotationType::Test => write!(f, "test"),
        }
    }
}

/// A discovered @req annotation in a source file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub file: PathBuf,
    pub line: usize,
    #[serde(rename = "reqId")]
    pub req_id: String,
    #[serde(rename = "type")]
    pub annotation_type: AnnotationType,
    pub snippet: String,
    #[serde(skip_serializing)]
    pub is_orphan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    Covered,
    Partial,
    Missing,
}

impl std::fmt::Display for CoverageStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoverageStatus::Covered => write!(f, "covered"),
            CoverageStatus::Partial => write!(f, "partial"),
            CoverageStatus::Missing => write!(f, "missing"),
        }
    }
}

/// Fully enriched requirement with coverage info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementCoverage {
    pub id: String,
    #[serde(rename = "type")]
    pub req_type: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub status: CoverageStatus,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<String>,
    #[serde(skip_serializing)]
    pub impl_count: usize,
    #[serde(skip_serializing)]
    pub test_count: usize,
    pub annotations: Vec<Annotation>,
    pub tasks: Vec<RawTask>,
}

/// Project-level summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageSummary {
    pub total: usize,
    pub covered: usize,
    pub partial: usize,
    pub missing: usize,
    pub coverage_percentage: f64,
}

/// Full scan result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub requirements: Vec<RequirementCoverage>,
    pub annotations: Vec<Annotation>,
    pub tasks: Vec<RawTask>,
    pub orphan_annotations: Vec<Annotation>,
    pub orphan_tasks: Vec<RawTask>,
    pub summary: CoverageSummary,
    pub warnings: Vec<String>,
    pub last_scan_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScanState {
    Idle,
    Scanning,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatus {
    pub status: ScanState,
    #[serde(rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(rename = "completedAt")]
    pub completed_at: Option<String>,
    pub duration: Option<u64>,
    pub error: Option<String>,
}

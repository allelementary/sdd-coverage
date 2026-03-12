// @req SCS-API-002
use crate::api::response::ApiError;
use crate::api::AppState;
use crate::types::AnnotationType;
use axum::{extract::State, response::IntoResponse, Json};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct StatsResponse {
    pub requirements: RequirementStats,
    pub annotations: AnnotationStats,
    pub tasks: TaskStats,
    pub coverage: f64,
    #[serde(rename = "lastScanAt")]
    pub last_scan_at: Option<String>,
}

#[derive(Serialize)]
pub struct RequirementStats {
    pub total: usize,
    #[serde(rename = "byType")]
    pub by_type: HashMap<String, usize>,
    #[serde(rename = "byStatus")]
    pub by_status: HashMap<String, usize>,
}

#[derive(Serialize)]
pub struct AnnotationStats {
    pub total: usize,
    pub impl_count: usize,
    pub test_count: usize,
    pub orphans: usize,
}

#[derive(Serialize)]
pub struct TaskStats {
    pub total: usize,
    #[serde(rename = "byStatus")]
    pub by_status: HashMap<String, usize>,
    pub orphans: usize,
}

pub async fn stats(State(state): State<AppState>) -> impl IntoResponse {
    // @req SCS-API-002
    let result_arc = state.current_result();
    let Some(result) = result_arc.as_ref() else {
        return Err(ApiError::service_unavailable(
            "No scan data available. POST /scan to trigger a scan first.",
        ));
    };

    let impl_count = result
        .annotations
        .iter()
        .filter(|a| a.annotation_type == AnnotationType::Impl)
        .count();
    let test_count = result
        .annotations
        .iter()
        .filter(|a| a.annotation_type == AnnotationType::Test)
        .count();

    // byType breakdown
    let mut by_type: HashMap<String, usize> = HashMap::new();
    for req in &result.requirements {
        let t = req.req_type.clone().unwrap_or_else(|| "FR".to_string());
        *by_type.entry(t).or_default() += 1;
    }

    // byStatus breakdown
    let mut by_status: HashMap<String, usize> = HashMap::new();
    for req in &result.requirements {
        let s = req.status.to_string();
        *by_status.entry(s).or_default() += 1;
    }

    // tasks byStatus
    let mut task_by_status: HashMap<String, usize> = HashMap::new();
    for task in &result.tasks {
        *task_by_status.entry(task.status.clone()).or_default() += 1;
    }

    Ok(Json(StatsResponse {
        requirements: RequirementStats {
            total: result.summary.total,
            by_type,
            by_status,
        },
        annotations: AnnotationStats {
            total: result.annotations.len(),
            impl_count,
            test_count,
            orphans: result.orphan_annotations.len(),
        },
        tasks: TaskStats {
            total: result.tasks.len(),
            by_status: task_by_status,
            orphans: result.orphan_tasks.len(),
        },
        coverage: result.summary.coverage_percentage,
        last_scan_at: result.last_scan_at.clone(),
    }))
}

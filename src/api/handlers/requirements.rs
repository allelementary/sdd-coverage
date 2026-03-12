// @req SCS-API-003
// @req SCS-API-004
use crate::api::response::ApiError;
use crate::api::AppState;
use crate::types::{CoverageStatus, RequirementCoverage};
use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RequirementsQuery {
    #[serde(rename = "type")]
    pub req_type: Option<String>,
    pub status: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

pub async fn list_requirements(
    State(state): State<AppState>,
    Query(params): Query<RequirementsQuery>,
) -> impl IntoResponse {
    // @req SCS-API-003
    let result_arc = state.current_result();
    let Some(result) = result_arc.as_ref() else {
        return Err(ApiError::service_unavailable(
            "No scan data available. POST /scan to trigger a scan first.",
        ));
    };

    let mut reqs: Vec<RequirementCoverage> = result.requirements.clone();

    // Filter by type prefix (e.g. ?type=FR)
    if let Some(ref t) = params.req_type {
        reqs.retain(|r| r.id.starts_with(t.as_str()));
    }

    // Filter by status
    if let Some(ref s) = params.status {
        let target = match s.as_str() {
            "covered" => Some(CoverageStatus::Covered),
            "partial" => Some(CoverageStatus::Partial),
            "missing" => Some(CoverageStatus::Missing),
            _ => return Err(ApiError::bad_request(format!("Unknown status filter: {s}"))),
        };
        if let Some(t) = target {
            reqs.retain(|r| r.status == t);
        }
    }

    // Sort
    let order_desc = params.order.as_deref() == Some("desc");
    match params.sort.as_deref() {
        Some("title") => reqs.sort_by(|a, b| a.title.cmp(&b.title)),
        Some("id") | None => reqs.sort_by(|a, b| a.id.cmp(&b.id)),
        Some(other) => {
            return Err(ApiError::bad_request(format!(
                "Unknown sort field: {other}"
            )))
        }
    }
    if order_desc {
        reqs.reverse();
    }

    Ok(Json(reqs))
}

pub async fn get_requirement(
    State(state): State<AppState>,
    Path(req_id): Path<String>,
) -> impl IntoResponse {
    // @req SCS-API-004
    let result_arc = state.current_result();
    let Some(result) = result_arc.as_ref() else {
        return Err(ApiError::service_unavailable(
            "No scan data available. POST /scan to trigger a scan first.",
        ));
    };

    match result.requirements.iter().find(|r| r.id == req_id) {
        Some(req) => Ok(Json(req.clone())),
        None => Err(ApiError::not_found(format!(
            "Requirement '{req_id}' not found"
        ))),
    }
}

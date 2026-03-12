// @req SCS-API-005
use crate::api::response::ApiError;
use crate::api::AppState;
use crate::types::AnnotationType;
use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AnnotationsQuery {
    #[serde(rename = "type")]
    pub ann_type: Option<String>,
    pub orphans: Option<bool>,
}

pub async fn list_annotations(
    State(state): State<AppState>,
    Query(params): Query<AnnotationsQuery>,
) -> impl IntoResponse {
    // @req SCS-API-005
    let result_arc = state.current_result();
    let Some(result) = result_arc.as_ref() else {
        return Err(ApiError::service_unavailable(
            "No scan data available. POST /scan to trigger a scan first.",
        ));
    };

    // Start with all annotations (valid + orphans together for orphans=true)
    let all: Vec<_> = result
        .annotations
        .iter()
        .chain(result.orphan_annotations.iter())
        .cloned()
        .collect();

    let filtered: Vec<_> = all
        .into_iter()
        .filter(|a| {
            if let Some(orphans_only) = params.orphans {
                if a.is_orphan != orphans_only {
                    return false;
                }
            }
            if let Some(ref t) = params.ann_type {
                match t.as_str() {
                    "impl" => return a.annotation_type == AnnotationType::Impl,
                    "test" => return a.annotation_type == AnnotationType::Test,
                    _ => return false,
                }
            }
            true
        })
        .collect();

    Ok(Json(filtered))
}

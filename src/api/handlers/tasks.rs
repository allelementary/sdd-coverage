// @req SCS-API-006
use crate::api::response::ApiError;
use crate::api::AppState;
use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct TasksQuery {
    pub status: Option<String>,
    pub orphans: Option<bool>,
}

pub async fn list_tasks(
    State(state): State<AppState>,
    Query(params): Query<TasksQuery>,
) -> impl IntoResponse {
    // @req SCS-API-006
    let result_arc = state.current_result();
    let Some(result) = result_arc.as_ref() else {
        return Err(ApiError::service_unavailable(
            "No scan data available. POST /scan to trigger a scan first.",
        ));
    };

    // Combine normal + orphan tasks, tagged with orphan info
    #[derive(serde::Serialize)]
    struct TaskWithOrphan {
        #[serde(flatten)]
        task: crate::types::RawTask,
        is_orphan: bool,
    }

    let all: Vec<TaskWithOrphan> = result
        .tasks
        .iter()
        .map(|t| TaskWithOrphan {
            task: t.clone(),
            is_orphan: false,
        })
        .chain(result.orphan_tasks.iter().map(|t| TaskWithOrphan {
            task: t.clone(),
            is_orphan: true,
        }))
        .collect();

    let filtered: Vec<_> = all
        .into_iter()
        .filter(|t| {
            if let Some(orphans_only) = params.orphans {
                if t.is_orphan != orphans_only {
                    return false;
                }
            }
            if let Some(ref s) = params.status {
                if t.task.status != *s {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(Json(filtered))
}

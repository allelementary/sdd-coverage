// @req SCS-API-001
// @req SCS-API-002
// @req SCS-API-003
// @req SCS-API-004
// @req SCS-API-005
// @req SCS-API-006
// @req SCS-API-007
pub mod handlers;
pub mod response;
pub mod state;

pub use state::AppState;

use axum::{routing::get, Router};
use tower_http::trace::TraceLayer;

pub fn build_router(state: AppState) -> Router<()> {
    Router::new()
        .route("/healthcheck", get(handlers::health::healthcheck))
        .route("/stats", get(handlers::stats::stats))
        .route(
            "/requirements",
            get(handlers::requirements::list_requirements),
        )
        .route(
            "/requirements/:id",
            get(handlers::requirements::get_requirement),
        )
        .route("/annotations", get(handlers::annotations::list_annotations))
        .route("/tasks", get(handlers::tasks::list_tasks))
        .route(
            "/scan",
            get(handlers::scan::scan_status).post(handlers::scan::trigger_scan),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

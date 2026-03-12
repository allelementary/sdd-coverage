// @req SCS-API-007
use crate::api::AppState;
use crate::engine::{run_scan, ScanConfig};
use crate::types::{ScanState, ScanStatus};
use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize)]
pub struct PostScanResponse {
    pub status: &'static str,
    pub message: &'static str,
}

fn unix_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn iso_now() -> String {
    unix_ts().to_string()
}

pub async fn trigger_scan(State(state): State<AppState>) -> impl IntoResponse {
    // @req SCS-API-007
    let already_scanning = state.current_status().status == ScanState::Scanning;

    if already_scanning {
        return (
            StatusCode::ACCEPTED,
            Json(PostScanResponse {
                status: "scanning",
                message: "Scan already in progress.",
            }),
        );
    }

    let started_at = iso_now();
    let start_ts = unix_ts();

    state.scan_status.store(Arc::new(ScanStatus {
        status: ScanState::Scanning,
        started_at: Some(started_at.clone()),
        completed_at: None,
        duration: None,
        error: None,
    }));

    let state_clone = state.clone();
    tokio::spawn(async move {
        let _lock = state_clone.scan_lock.lock().await;
        let root = state_clone.project_root.as_ref().clone();
        let config = ScanConfig::new(&root);

        match run_scan(&config) {
            Ok(result) => {
                let duration = unix_ts().saturating_sub(start_ts) * 1000;
                state_clone.scan_result.store(Arc::new(Some(result)));
                state_clone.scan_status.store(Arc::new(ScanStatus {
                    status: ScanState::Completed,
                    started_at: Some(started_at),
                    completed_at: Some(iso_now()),
                    duration: Some(duration),
                    error: None,
                }));
            }
            Err(e) => {
                state_clone.scan_status.store(Arc::new(ScanStatus {
                    status: ScanState::Failed,
                    started_at: Some(started_at),
                    completed_at: Some(iso_now()),
                    duration: None,
                    error: Some(e.to_string()),
                }));
            }
        }
    });

    (
        StatusCode::ACCEPTED,
        Json(PostScanResponse {
            status: "scanning",
            message: "Scan triggered. Poll GET /scan for status.",
        }),
    )
}

pub async fn scan_status(State(state): State<AppState>) -> impl IntoResponse {
    // @req SCS-API-007
    Json(state.current_status().as_ref().clone())
}

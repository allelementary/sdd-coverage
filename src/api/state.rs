// @req SCS-API-001
// @req SCS-API-007
use crate::types::{ScanResult, ScanState, ScanStatus};
use arc_swap::ArcSwap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct AppState {
    pub scan_result: Arc<ArcSwap<Option<ScanResult>>>,
    pub scan_status: Arc<ArcSwap<ScanStatus>>,
    pub scan_lock: Arc<Mutex<()>>,
    pub project_root: Arc<std::path::PathBuf>,
}

impl AppState {
    pub fn new(project_root: std::path::PathBuf) -> Self {
        Self {
            scan_result: Arc::new(ArcSwap::new(Arc::new(None))),
            scan_status: Arc::new(ArcSwap::new(Arc::new(ScanStatus {
                status: ScanState::Idle,
                started_at: None,
                completed_at: None,
                duration: None,
                error: None,
            }))),
            scan_lock: Arc::new(Mutex::new(())),
            project_root: Arc::new(project_root),
        }
    }

    pub fn current_result(&self) -> Arc<Option<ScanResult>> {
        self.scan_result.load_full()
    }

    pub fn current_status(&self) -> Arc<ScanStatus> {
        self.scan_status.load_full()
    }
}

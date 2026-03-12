// @req SCS-API-001
// @req SCS-API-002
// @req SCS-API-003
// @req SCS-API-004
// @req SCS-API-005
// @req SCS-API-006
// @req SCS-API-007
// @req SCS-ERR-001

use axum_test::TestServer;
use sdd_coverage_lib::api::build_router;
use sdd_coverage_lib::api::AppState;
use std::path::Path;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

async fn seeded_server(fixture_name: &str) -> TestServer {
    use sdd_coverage_lib::engine::{run_scan, ScanConfig};
    use std::sync::Arc;

    let root = fixture(fixture_name);
    let state = AppState::new(root.clone());

    let config = ScanConfig::new(&root);
    let result = run_scan(&config)
        .unwrap_or_else(|e| panic!("seeded_server: scan failed for '{fixture_name}': {e}"));

    state.scan_result.store(Arc::new(Some(result)));
    state
        .scan_status
        .store(Arc::new(sdd_coverage_lib::types::ScanStatus {
            status: sdd_coverage_lib::types::ScanState::Completed,
            started_at: Some("0".into()),
            completed_at: Some("0".into()),
            duration: Some(0),
            error: None,
        }));

    let app = build_router(state);
    TestServer::new(app).unwrap()
}

// @req SCS-API-001
#[tokio::test]
async fn test_healthcheck_returns_200() {
    let state = AppState::new(fixture("sample_project"));
    let server = TestServer::new(build_router(state)).unwrap();
    let resp = server.get("/healthcheck").await;
    resp.assert_status_ok();
    let json = resp.json::<serde_json::Value>();
    assert_eq!(json["status"], "healthy");
    assert!(json["version"].is_string());
}

// @req SCS-API-002
#[tokio::test]
async fn test_stats_returns_counts() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/stats").await;
    resp.assert_status_ok();
    let json = resp.json::<serde_json::Value>();
    assert!(json["requirements"]["total"].as_u64().unwrap() > 0);
    assert!(json["coverage"].is_number());
}

// @req SCS-API-002
#[tokio::test]
async fn test_stats_503_when_no_scan() {
    let state = AppState::new(fixture("sample_project"));
    let server = TestServer::new(build_router(state)).unwrap();
    let resp = server.get("/stats").await;
    resp.assert_status(axum::http::StatusCode::SERVICE_UNAVAILABLE);
}

// @req SCS-API-003
#[tokio::test]
async fn test_requirements_list() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/requirements").await;
    resp.assert_status_ok();
    let json = resp.json::<serde_json::Value>();
    assert!(json.as_array().unwrap().len() == 3);
}

// @req SCS-API-003
#[tokio::test]
async fn test_requirements_filter_by_status() {
    let server = seeded_server("sample_project").await;
    let resp = server
        .get("/requirements")
        .add_query_param("status", "missing")
        .await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    for item in items.as_array().unwrap() {
        assert_eq!(item["status"], "missing");
    }
}

// @req SCS-API-003
#[tokio::test]
async fn test_requirements_sort_by_title_desc() {
    let server = seeded_server("sample_project").await;
    let resp = server
        .get("/requirements")
        .add_query_param("sort", "title")
        .add_query_param("order", "desc")
        .await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    let titles: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["title"].as_str().unwrap())
        .collect();
    let mut sorted = titles.clone();
    sorted.sort();
    sorted.reverse();
    assert_eq!(titles, sorted);
}

// @req SCS-API-004
#[tokio::test]
async fn test_get_single_requirement() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/requirements/FR-AUTH-001").await;
    resp.assert_status_ok();
    let json = resp.json::<serde_json::Value>();
    assert_eq!(json["id"], "FR-AUTH-001");
    assert!(json["annotations"].is_array());
    assert!(json["tasks"].is_array());
}

// @req SCS-API-004
#[tokio::test]
async fn test_get_missing_requirement_returns_404() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/requirements/NONEXISTENT").await;
    resp.assert_status(axum::http::StatusCode::NOT_FOUND);
}

// @req SCS-API-005
#[tokio::test]
async fn test_annotations_list() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/annotations").await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    assert!(items.as_array().unwrap().len() > 0);
}

// @req SCS-API-005
#[tokio::test]
async fn test_annotations_filter_impl() {
    let server = seeded_server("sample_project").await;
    let resp = server
        .get("/annotations")
        .add_query_param("type", "impl")
        .await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    for item in items.as_array().unwrap() {
        assert_eq!(item["type"], "impl");
    }
}

// @req SCS-API-005
#[tokio::test]
async fn test_annotations_orphans_filter() {
    let server = seeded_server("orphan_project").await;
    let resp = server
        .get("/annotations")
        .add_query_param("orphans", "true")
        .await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    assert_eq!(items.as_array().unwrap().len(), 1);
    assert_eq!(items[0]["reqId"], "FR-DOES-NOT-EXIST");
}

// @req SCS-API-006
#[tokio::test]
async fn test_tasks_list() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/tasks").await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    assert_eq!(items.as_array().unwrap().len(), 3);
}

// @req SCS-API-006
#[tokio::test]
async fn test_tasks_filter_by_status() {
    let server = seeded_server("sample_project").await;
    let resp = server.get("/tasks").add_query_param("status", "done").await;
    resp.assert_status_ok();
    let items = resp.json::<serde_json::Value>();
    for item in items.as_array().unwrap() {
        assert_eq!(item["status"], "done");
    }
}

// @req SCS-API-007
#[tokio::test]
async fn test_post_scan_returns_202() {
    let state = AppState::new(fixture("sample_project"));
    let server = TestServer::new(build_router(state)).unwrap();
    let resp = server.post("/scan").await;
    resp.assert_status(axum::http::StatusCode::ACCEPTED);
    let json = resp.json::<serde_json::Value>();
    assert_eq!(json["status"], "scanning");
}

// @req SCS-API-007
#[tokio::test]
async fn test_get_scan_status() {
    let state = AppState::new(fixture("sample_project"));
    let server = TestServer::new(build_router(state)).unwrap();
    let resp = server.get("/scan").await;
    resp.assert_status_ok();
    let json = resp.json::<serde_json::Value>();
    assert!(json["status"].is_string());
}

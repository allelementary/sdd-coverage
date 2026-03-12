# sdd-navigator

A Rust HTTP service that scans a project codebase for `@req` annotations, cross-references them with `requirements.yaml` and `tasks.yaml`, computes traceability coverage metrics, and serves the results via a REST API.

## What It Does

- Parses `requirements.yaml` and `tasks.yaml` from a project root
- Recursively scans `.rs`, `.ts`, `.js`, `.py`, `.dart`, `.go` source files for `@req` annotations
- Classifies annotations as `impl` or `test` based on file path patterns
- Detects orphan annotations (referencing non-existent requirement IDs) and orphan tasks
- Computes per-requirement coverage status: `covered` / `partial` / `missing`
- Serves all data via a REST API, designed to be consumed by dashboards or mobile apps

## Project Structure

```
sdd-navigator/
├── Cargo.toml
├── requirements.yaml          # service's own requirements (self-hosting)
├── src/
│   ├── main.rs                # CLI entry point (serve + scan subcommands)
│   ├── lib.rs                 # public lib target
│   ├── types.rs               # core data types
│   ├── errors.rs              # typed error handling
│   ├── parser.rs              # YAML parsing
│   ├── scanner.rs             # @req annotation scanner
│   ├── coverage.rs            # coverage calculation
│   ├── engine.rs              # scan orchestrator
│   └── api/
│       ├── mod.rs             # axum router
│       ├── state.rs           # shared AppState
│       ├── response.rs        # ApiError helpers
│       └── handlers/
│           ├── health.rs      # GET /healthcheck
│           ├── stats.rs       # GET /stats
│           ├── requirements.rs# GET /requirements[/{id}]
│           ├── annotations.rs # GET /annotations
│           ├── tasks.rs       # GET /tasks
│           └── scan.rs        # GET|POST /scan
└── tests/
    ├── integration_scanner.rs
    ├── integration_api.rs
    └── fixtures/
        ├── sample_project/    # multi-language project with tasks
        ├── orphan_project/    # tests orphan annotation detection
        └── empty_project/     # tests graceful empty-dir handling
```

## Build

**Prerequisites:** Rust 1.75+ with Cargo.

```bash
git clone <repo-url>
cd sdd-navigator
cargo build --release
```

The binary is at `./target/release/sdd-coverage`.

## Run

### HTTP Server mode

```bash
# Start server (scans current directory, port 3000)
./target/release/sdd-coverage serve . --port 3000

# Or with cargo
cargo run -- serve /path/to/your/project --port 3000
```

The server starts with no scan data. Trigger an initial scan:

```bash
curl -X POST http://localhost:3000/scan
curl http://localhost:3000/scan   # poll until "status":"completed"
curl http://localhost:3000/stats
```

### CLI scan mode

```bash
# Print coverage report and exit
./target/release/sdd-coverage scan \
  --requirements requirements.yaml \
  --source ./src \
  --tests ./tests

# Fail with non-zero exit code if any requirements are missing or partial
./target/release/sdd-coverage scan \
  --requirements requirements.yaml \
  --source ./src \
  --tests ./tests \
  --strict
```

## Self-Hosting Check

The service scans its own codebase. Run from the repository root:

```bash
cargo build --release
./target/release/sdd-coverage scan --requirements requirements.yaml --source ./src --tests ./tests --strict
```

All source files contain `@req SCS-*` annotations referencing the service's own `requirements.yaml`.

## Quality Checks

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
```

---

## API Reference

All endpoints return `application/json`. Errors follow the shape:
```json
{ "error": "error_code", "message": "human-readable detail" }
```

---

### `GET /healthcheck`

Returns service liveness and version.

**Response 200:**
```json
{
  "status": "healthy",
  "version": "0.1.0",
  "timestamp": "1710000000"
}
```

---

### `GET /stats`

Aggregate counts for the dashboard: requirements by type and coverage status, annotation counts, task counts, and overall coverage percentage.

**Response 200:**
```json
{
  "requirements": {
    "total": 8,
    "byType":   { "FR": 6, "AR": 2 },
    "byStatus": { "covered": 5, "partial": 1, "missing": 2 }
  },
  "annotations": {
    "total": 16,
    "impl_count": 10,
    "test_count": 6,
    "orphans": 2
  },
  "tasks": {
    "total": 6,
    "byStatus": { "open": 3, "in_progress": 1, "done": 2 },
    "orphans": 1
  },
  "coverage": 62.5,
  "lastScanAt": "1710000000"
}
```

**Response 503** if no scan has completed yet.

---

### `GET /requirements`

Returns all requirements with optional filtering and sorting.

**Query parameters:**

| Param    | Values                               | Default |
|----------|--------------------------------------|---------|
| `type`   | `FR` \| `AR`                         | —       |
| `status` | `covered` \| `partial` \| `missing`  | —       |
| `sort`   | `id` \| `updatedAt`                  | `id`    |
| `order`  | `asc` \| `desc`                      | `asc`   |

**Response 200:**
```json
[
  {
    "id": "FR-SCAN-001",
    "type": "FR",
    "title": "Parse requirements.yaml",
    "description": "System MUST read requirements.yaml...",
    "status": "covered",
    "createdAt": "2026-02-10T09:00:00Z",
    "updatedAt": "2026-02-28T14:30:00Z",
    "annotations": [...],
    "tasks": [...]
  }
]
```

---

### `GET /requirements/{requirementId}`

Returns a single requirement with its full traceability chain — all linked annotations and tasks.

**Response 200:** Single requirement object (same shape as above).  
**Response 404:** `{ "error": "not_found", "message": "Requirement 'X' not found" }`

---

### `GET /annotations`

Returns all discovered `@req` annotations, sorted by file + line.

**Query parameters:**

| Param     | Values                         | Default |
|-----------|--------------------------------|---------|
| `type`    | `impl` \| `test`               | —       |
| `orphans` | `true` to return only orphans  | `false` |

**Response 200:**
```json
[
  {
    "file": "src/parser.rs",
    "line": 15,
    "reqId": "FR-SCAN-001",
    "type": "impl",
    "snippet": "/// @req FR-SCAN-001\nfn parse_requirements(path: &Path) -> Result<Vec<Requirement>> {"
  }
]
```

---

### `GET /tasks`

Returns all tasks from `tasks.yaml`.

**Query parameters:**

| Param     | Values                                   | Default |
|-----------|------------------------------------------|---------|
| `status`  | `open` \| `in_progress` \| `done`        | —       |
| `orphans` | `true` to return only orphan tasks        | `false` |
| `sort`    | `id` \| `updatedAt`                      | `id`    |
| `order`   | `asc` \| `desc`                          | `asc`   |

**Response 200:**
```json
[
  {
    "id": "TASK-001",
    "requirementId": "FR-SCAN-001",
    "title": "Implement YAML parser",
    "status": "done",
    "assignee": "alexey",
    "createdAt": "2026-02-10T09:00:00Z",
    "updatedAt": "2026-02-20T18:00:00Z"
  }
]
```

---

### `POST /scan`

Triggers a background re-scan of the project directory. Returns immediately with `202 Accepted`.

**Response 202:**
```json
{ "status": "scanning", "message": "Scan triggered. Poll GET /scan for status." }
```

---

### `GET /scan`

Returns the current scan state. Poll after `POST /scan`.

**Response 200:**
```json
{
  "status": "completed",
  "startedAt": "1710000000",
  "completedAt": "1710000002",
  "duration": 340
}
```

Possible `status` values: `idle` | `scanning` | `completed` | `failed`
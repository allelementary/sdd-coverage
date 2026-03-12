# PROCESS.md — AI Development Process

## 1. Tools Used

| Tool | Purpose |
|------|---------|
| **Claude Sonnet (claude.ai web)** | Primary development tool — all code generation, debugging, and documentation |
| **Terminal / zsh** | Building, running, and testing the service locally |
| **RustRover IDE** | Viewing project structure, reading compiler errors |
| **cargo** | Build, test, clippy, release |

No IDE AI plugins (Cursor, Copilot) were used. All prompting was done through the Claude web interface in a single continuous conversation.

---

## 2. Conversation Log

Timestamps are approximate — extracted from a single Claude.ai session on 2026-03-11.

| # | Time (approx) | Topic | Asked | Accepted | Rejected / Corrected |
|---|---------------|-------|-------|----------|----------------------|
| 1 | 18:00 | Project planning | Which step to start with, HTTP framework preference | Start with requirements.yaml, use axum | — |
| 2 | 18:02 | requirements.yaml | Generate 8+ requirements covering all spec areas | All 16 requirements, ID namespaces SCS-SCAN/API/ERR/SELF | — |
| 3 | 18:10 | Scanner core | Implement types, parser, scanner, coverage, engine | Module structure, all core files, unit tests | Initial main.rs declared modules directly — corrected to lib.rs + [[bin]] pattern |
| 4 | 18:40 | REST API | Build axum API with all 7 endpoints + integration tests | api/mod.rs, handlers, state, response, 15 API tests | api.rs stub conflicted with api/ directory — had to be deleted manually |
| 5 | 19:10 | Documentation | README + PROCESS.md | Full README with API reference, initial PROCESS.md | PROCESS.md was generic — replaced with this structured version |
| 6 | 19:20 | Compile fix #1 | api module not found in lib | Fixed lib.rs pub mod api | Needed manual deletion of src/api.rs stub |
| 7 | 19:25 | Compile fix #2 | Unresolved import AppState | Added pub use state::AppState to api/mod.rs | Duplicate use statement introduced — fixed immediately |
| 8 | 19:30 | Compile fix #3 | E0515 cannot return value referencing local variable | Changed Vec<&T> to Vec<T> with .clone() in annotations.rs and requirements.rs | — |
| 9 | 19:35 | Compile fix #4 | crate::types unresolved in stats.rs | Removed unused CoverageStatus import | — |
| 10 | 19:38 | Compile fix #5 | axum route {id} vs :id syntax | Changed /requirements/{id} to /requirements/:id | — |
| 11 | 19:42 | Test failures | 503s from seeded_server silently swallowing scan errors | Changed if let Ok to unwrap_or_else(panic) to surface real error | Revealed fixture files missing from local repo |
| 12 | 19:50 | Test failure | fixtures not in repo | Provided all fixture files for manual creation | — |
| 13 | 19:55 | Test failure | is_test_file matching ancestor dirs | Fixed to check only immediate parent directory | — |
| 14 | 20:05 | CLI | Self-hosting check requires scan subcommand with flags | Rewrote main.rs with clap, added scan/serve subcommands | — |
| 15 | 20:15 | Self-hosting | Orphan annotations from fixtures + fake IDs in unit test strings | Fixed scanner.rs string literals to use SCS-* IDs, added exclude_dirs | Initial exclude logic used == instead of starts_with — required second fix with canonicalize() |
| 16 | 20:30 | clippy | cmp_owned warning in main.rs | Fixed PathBuf::from("") comparison | — |
| 17 | 20:35 | PROCESS.md | Full structured version per company template | This document | — |

---

## 3. Timeline

| Time | Step | Duration |
|------|------|----------|
| 18:00 | Project scoping, framework selection | 2 min |
| 18:02 | requirements.yaml — 16 requirements written | 5 min |
| 18:10 | Scanner core — types, parser, scanner, coverage, engine, unit tests | 30 min |
| 18:40 | REST API — axum router, 7 handlers, state, 15 integration tests | 30 min |
| 19:10 | README + initial PROCESS.md | 10 min |
| 19:20 | Compile error fixes (6 iterations) | 25 min |
| 19:50 | Test failures — fixture files, is_test_file bug | 15 min |
| 20:05 | CLI rewrite — clap subcommands for self-hosting check | 15 min |
| 20:15 | Self-hosting — orphan annotations, exclude fixtures, canonicalize paths | 20 min |
| 20:35 | Final PROCESS.md | 10 min |
| **Total** | | **~162 min** |

---

## 4. Key Decisions

**Specification-first development**
Written requirements.yaml before any code. This gave Claude a concrete vocabulary (SCS-SCAN-001 etc.) used consistently in @req annotations throughout. Traceability was built in from the start, not retrofitted. Alternative: write code first, annotate later — rejected because annotations would likely be incomplete or mismatched.

**lib.rs + [[bin]] crate structure**
Split into a library crate (sdd_coverage_lib) and a binary. This allows integration tests to import internal modules directly. Alternative: single binary crate with #[cfg(test)] modules only — rejected because external test files (tests/*.rs) cannot import from a binary crate's private modules.

**ArcSwap for shared scan state**
Used arc_swap::ArcSwap for the scan result rather than tokio::RwLock. This gives lock-free reads (important for a read-heavy API) with atomic writes on scan completion. Alternative: RwLock<Option<ScanResult>> — would work but introduces contention on every read.

**Background scan with tokio::spawn**
POST /scan returns 202 immediately and runs the scan in a background task. Clients poll GET /scan for completion. Alternative: synchronous scan in the request handler — rejected because large codebases could take seconds, timing out HTTP clients.

**clap for CLI**
Added clap with derive macros for the scan subcommand. Required by the spec's self-hosting verification command. Alternative: manual args() parsing — already in place but couldn't handle named flags like --requirements and --strict.

**Exclude fixtures from self-scan**
with_source_dirs() automatically excludes tests/fixtures/ from scanning. Alternative: require users to pass --exclude flag — rejected because it would break the exact self-hosting command specified in the task.

---

## 5. What the Developer Controlled

**Files reviewed line-by-line:**
- `requirements.yaml` — verified all 16 requirements had MUST directives and correct IDs
- `src/main.rs` — rewritten twice: once to add lib.rs split, once to add clap CLI
- `src/api/mod.rs` — fixed route syntax ({id} → :id), removed duplicate import
- `src/api/handlers/stats.rs` — removed unused CoverageStatus import
- `src/api/handlers/annotations.rs` — fixed E0515 lifetime error
- `src/api/handlers/requirements.rs` — fixed E0515 lifetime error, verified filter/sort logic
- `src/scanner.rs` — fixed is_test_file ancestor matching, fixed exclude_dirs logic, fixed unit test string literals
- `src/engine.rs` — added source_dirs/exclude_dirs, verified scan orchestration
- `tests/integration_api.rs` — changed seeded_server to panic on scan failure, surfacing hidden errors

**Verification steps taken:**
- `cargo build` after every change
- `cargo clippy -- -D warnings` before submission
- `cargo test` — all 22 tests passing (7 scanner + 15 API)
- `./target/release/sdd-coverage scan --requirements requirements.yaml --source ./src --tests ./tests --strict`
- Manual curl against running server to verify endpoint responses

**Config sections reviewed:**
- `Cargo.toml` — verified all dependencies (axum 0.7, arc-swap, clap 4, axum-test 14)
- `[[bin]]` / `[lib]` targets confirmed correct

---

## 6. Course Corrections

**src/api.rs stub conflict**
Claude created a src/api.rs stub in Step 2, then created src/api/ directory in Step 3. Rust treats these as conflicting module declarations. Caught by: cargo build error. Fix: rm src/api.rs.

**Integration tests silently skipping on scan failure**
seeded_server() used if let Ok(result) = run_scan(...) — if the scan failed, no data was loaded and all endpoints returned 503 with no indication of why. Caught by: noticing all seeded tests failed with 503. Fix: changed to .unwrap_or_else(|e| panic!(...)).

**Fixture files not committed**
Fixture files were generated in Claude's environment but never synced to the local repo. Caught by: panic message showing exact missing path. Fix: manually created fixture directories and files.

**is_test_file matching ancestor directories**
is_test_file used path.components().any(|c| c == "tests") — every file under tests/fixtures/sample_project/src/ was classified as a test file, giving zero impl annotations. Caught by: test_full_scan_coverage_statuses asserting Covered but getting Missing. Fix: check only immediate parent directory.

**Orphan annotations from fixtures during self-scan**
FR-AUTH-001 etc. in fixture files were picked up during self-hosting scan as orphans. Also unit test string literals in scanner.rs contained fake IDs (FR-001, API-001) the scanner picked up as real annotations. Caught by: running the self-hosting check. Fix: exclude tests/fixtures/ via canonicalized path matching; replace fake IDs in string literals with real SCS-* IDs.

**Path exclusion using == instead of starts_with + missing canonicalization**
First exclude attempt used exact path equality — subdirectory files not excluded. Second attempt used starts_with but ./tests/fixtures didn't match tests/fixtures without canonicalization. Caught by: re-running self-hosting check and still seeing fixture orphans. Fix: canonicalize() both exclude paths and entry paths before comparison.

---

## 7. Self-Assessment

**Traceability — Strong**
Every source file contains // @req SCS-* annotations. Every test has a corresponding annotation. Self-hosting scan passes at 93.75% (15/16 covered, 1 partial). The one partial (SCS-SELF-001) has impl annotations but no dedicated test — acceptable for a meta-requirement.

**DRY — Good**
Types defined once in types.rs, shared everywhere. Errors in errors.rs. AppState defined once, re-exported. Minor repetition in handler boilerplate (result_arc / let Some pattern) that could be extracted into a helper — left as-is for readability.

**Deterministic Enforcement — Moderate**
cargo clippy -- -D warnings and cargo fmt --check are enforced locally. The --strict CLI flag provides a hard exit-code gate. Weakness: no CI configuration file (.github/workflows/) committed — enforcement is manual. Adding a GitHub Actions workflow would fully satisfy this pillar.

**Parsimony — Strong**
Dependencies are minimal and purposeful: axum (HTTP), serde/serde_yaml (serialization), walkdir (directory traversal), regex (annotation matching), thiserror (errors), arc-swap (lock-free state), clap (CLI). No ORM, no database, no unnecessary abstraction. The service does exactly what the spec requires.
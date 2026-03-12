// @req SCS-SELF-001
// @req SCS-API-001
use clap::{Parser, Subcommand};
use sdd_coverage_lib::api::{build_router, AppState};
use sdd_coverage_lib::engine::{run_scan, ScanConfig};
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(
    name = "sdd-coverage",
    version,
    about = "SDD Navigator - requirement coverage scanner"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Project root directory (used when no subcommand given, starts HTTP server)
    #[arg(default_value = ".")]
    project_root: PathBuf,

    /// Port to listen on (server mode)
    #[arg(long, default_value = "3000")]
    port: u16,
}

#[derive(Subcommand)]
enum Command {
    /// Scan codebase and print coverage report
    Scan {
        /// Path to requirements.yaml
        #[arg(long, default_value = "requirements.yaml")]
        requirements: PathBuf,

        /// Source directory to scan for impl annotations
        #[arg(long, default_value = "./src")]
        source: PathBuf,

        /// Test directory to scan for test annotations
        #[arg(long, default_value = "./tests")]
        tests: PathBuf,

        /// Exit with non-zero code if any requirements are missing or partial
        #[arg(long)]
        strict: bool,
    },
    /// Start the HTTP server
    Serve {
        /// Project root directory
        #[arg(default_value = ".")]
        project_root: PathBuf,

        /// Port to listen on
        #[arg(long, default_value = "3000")]
        port: u16,
    },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Some(Command::Scan {
            requirements,
            source,
            tests,
            strict,
        }) => {
            // Derive project root from requirements file location
            let project_root = requirements
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .to_path_buf();
            let project_root = if project_root == std::path::Path::new("") {
                PathBuf::from(".")
            } else {
                project_root
            };

            let config = ScanConfig::new(&project_root).with_source_dirs(source, tests);

            match run_scan(&config) {
                Ok(result) => {
                    println!("Requirements: {}", result.summary.total);
                    println!("  Covered:  {}", result.summary.covered);
                    println!("  Partial:  {}", result.summary.partial);
                    println!("  Missing:  {}", result.summary.missing);
                    println!("Coverage:   {:.2}%", result.summary.coverage_percentage);

                    if !result.orphan_annotations.is_empty() {
                        eprintln!("Orphan annotations: {}", result.orphan_annotations.len());
                        for a in &result.orphan_annotations {
                            eprintln!("  @req {} at {}:{}", a.req_id, a.file.display(), a.line);
                        }
                    }
                    if !result.warnings.is_empty() {
                        for w in &result.warnings {
                            eprintln!("  ⚠ {w}");
                        }
                    }

                    if strict && (result.summary.missing > 0 || result.summary.partial > 0) {
                        eprintln!(
                            "STRICT: {} missing, {} partial requirements",
                            result.summary.missing, result.summary.partial
                        );
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("Scan failed: {e}");
                    process::exit(1);
                }
            }
        }

        Some(Command::Serve { project_root, port }) => {
            start_server(project_root, port).await;
        }

        None => {
            // Default: start server
            start_server(cli.project_root, cli.port).await;
        }
    }
}

async fn start_server(project_root: PathBuf, port: u16) {
    let addr = format!("0.0.0.0:{port}");
    let state = AppState::new(project_root);
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind");

    tracing::info!("sdd-coverage listening on {addr}");
    axum::serve(listener, app.into_make_service())
        .await
        .expect("Server error");
}

// @req SCS-SCAN-003
// @req SCS-SCAN-004
// @req SCS-SCAN-005
use crate::types::{Annotation, AnnotationType};
use regex::Regex;
use std::path::Path;
use walkdir::WalkDir;

/// Extensions and their comment style
fn is_supported_extension(ext: &str) -> bool {
    matches!(ext, "rs" | "ts" | "js" | "py" | "dart" | "go")
}

/// Returns true if the path looks like a test file
pub fn is_test_file(path: &Path) -> bool {
    // @req SCS-SCAN-004
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();

    let stem = path
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or_default();

    // Match by file name patterns: test_*, *_test, *.test.*
    if file_name.starts_with("test_")
        || stem.ends_with("_test")
        || stem.contains(".test.")
        || file_name.contains(".test.")
    {
        return true;
    }

    // Match only the immediate parent directory, not ancestor dirs
    if let Some(parent) = path.parent() {
        if let Some(parent_name) = parent.file_name().and_then(|n| n.to_str()) {
            if matches!(parent_name, "tests" | "test" | "__tests__") {
                return true;
            }
        }
    }

    false
}

/// Scan a single file for @req annotations, returning (req_id, line, snippet)
pub fn scan_file(path: &Path, warnings: &mut Vec<String>) -> Vec<(String, usize, String)> {
    // @req SCS-SCAN-003
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();

    if !is_supported_extension(ext) {
        return vec![];
    }

    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            // @req SCS-ERR-001
            warnings.push(format!(
                "Permission error reading {}: {} — skipping",
                path.display(),
                e
            ));
            return vec![];
        }
    };

    extract_annotations(&content, ext)
}

/// Extract @req annotations from file content, returning (req_id, line, snippet)
fn extract_annotations(content: &str, ext: &str) -> Vec<(String, usize, String)> {
    // @req SCS-SCAN-003
    let pattern = if ext == "py" {
        Regex::new(r"#\s*@req\s+([A-Za-z0-9_-]+)").unwrap()
    } else {
        Regex::new(r"//[/!]?\s*@req\s+([A-Za-z0-9_-]+)").unwrap()
    };

    let lines: Vec<&str> = content.lines().collect();

    lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| {
            pattern
                .captures(line)
                .and_then(|caps| caps.get(1))
                .map(|m| {
                    // Build 2-line snippet: annotation line + next line if available
                    let next = lines.get(i + 1).copied().unwrap_or("").trim();
                    let snippet = if next.is_empty() {
                        line.trim().to_string()
                    } else {
                        format!("{}\n{}", line.trim(), next)
                    };
                    (m.as_str().to_string(), i + 1, snippet)
                })
        })
        .collect()
}

/// Scan a directory recursively and return all annotations
pub fn scan_directory(
    source_dir: &Path,
    known_ids: &std::collections::HashSet<String>,
    exclude_dirs: &[std::path::PathBuf],
    warnings: &mut Vec<String>,
) -> Vec<Annotation> {
    // @req SCS-SCAN-003
    // @req SCS-SCAN-005
    let mut annotations = Vec::new();
    let mut file_count = 0;

    for entry in WalkDir::new(source_dir)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let path = e
                .path()
                .canonicalize()
                .unwrap_or_else(|_| e.path().to_path_buf());
            !exclude_dirs.iter().any(|ex| path.starts_with(ex))
        })
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        let mut file_warnings = Vec::new();
        let found = scan_file(path, &mut file_warnings);
        warnings.extend(file_warnings);

        if !found.is_empty() {
            file_count += 1;
        }

        let annotation_type = if is_test_file(path) {
            AnnotationType::Test
        } else {
            AnnotationType::Impl
        };

        for (req_id, line, snippet) in found {
            let is_orphan = !known_ids.contains(&req_id);
            if is_orphan {
                // @req SCS-SCAN-005
                warnings.push(format!(
                    "Orphan annotation @req {} at {}:{} — requirement ID not found",
                    req_id,
                    path.display(),
                    line
                ));
            }
            annotations.push(Annotation {
                req_id,
                file: path.to_path_buf(),
                line,
                annotation_type: annotation_type.clone(),
                snippet,
                is_orphan,
            });
        }
    }

    if file_count == 0 {
        // @req SCS-ERR-001
        warnings.push(format!(
            "No supported source files found in {} — check your source path",
            source_dir.display()
        ));
    }

    annotations
}

#[cfg(test)]
mod tests {
    use super::*;

    // @req SCS-SCAN-003
    #[test]
    fn test_extract_rust_annotations() {
        let content = "// @req SCS-SCAN-001\nfn foo() {}\n/// @req SCS-SCAN-002\nfn bar() {}";
        let found = extract_annotations(content, "rs");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].0, "SCS-SCAN-001");
        assert_eq!(found[0].1, 1);
        assert_eq!(found[1].0, "SCS-SCAN-002");
        assert_eq!(found[1].1, 3);
    }

    // @req SCS-SCAN-003
    #[test]
    fn test_extract_python_annotations() {
        let content = "# @req SCS-SCAN-003\ndef foo():\n    pass";
        let found = extract_annotations(content, "py");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "SCS-SCAN-003");
    }

    // @req SCS-SCAN-003
    #[test]
    fn test_no_annotations_in_regular_code() {
        let content = "fn main() { println!(\"hello\"); }";
        let found = extract_annotations(content, "rs");
        assert!(found.is_empty());
    }

    // @req SCS-SCAN-004
    #[test]
    fn test_test_file_detection() {
        assert!(is_test_file(Path::new("test_auth.rs")));
        assert!(is_test_file(Path::new("auth_test.rs")));
        assert!(is_test_file(Path::new("auth.test.ts")));
        assert!(is_test_file(Path::new("tests/integration.rs")));
        assert!(!is_test_file(Path::new("src/auth.rs")));
        assert!(!is_test_file(Path::new("src/main.rs")));
    }

    // @req SCS-SCAN-003
    #[test]
    fn test_typescript_annotations() {
        let content = "// @req SCS-API-001\nconst handler = () => {};";
        let found = extract_annotations(content, "ts");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "SCS-API-001");
    }

    // @req SCS-SCAN-003
    #[test]
    fn test_go_annotations() {
        let content = "// @req SCS-API-002\nfunc handler() {}";
        let found = extract_annotations(content, "go");
        assert_eq!(found.len(), 1);
    }
}

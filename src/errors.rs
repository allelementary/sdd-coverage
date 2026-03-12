// @req SCS-ERR-001
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("File not found: {path}. Expected at project root.")]
    FileNotFound { path: String },

    #[error("YAML parse error in {path} at line {line}: {message}")]
    YamlParseError {
        path: String,
        line: usize,
        message: String,
    },

    #[error("Invalid requirement entry (missing 'id' or 'title') in {path}")]
    InvalidRequirement { path: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Empty source directory: {path}")]
    EmptySourceDir { path: String },
}

pub type ScanResult<T> = Result<T, ScanError>;

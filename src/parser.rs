// @req SCS-SCAN-001
// @req SCS-SCAN-002
use crate::errors::{ScanError, ScanResult};
use crate::types::{RawRequirement, RawTask};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct RequirementsFile {
    requirements: Vec<serde_yaml::Value>,
}

#[derive(Deserialize)]
struct TasksFile {
    tasks: Vec<serde_yaml::Value>,
}

pub fn parse_requirements(path: &Path) -> ScanResult<Vec<RawRequirement>> {
    // @req SCS-SCAN-001
    let content = std::fs::read_to_string(path).map_err(|_| ScanError::FileNotFound {
        path: path.display().to_string(),
    })?;

    let doc: RequirementsFile =
        serde_yaml::from_str(&content).map_err(|e| ScanError::YamlParseError {
            path: path.display().to_string(),
            line: e.location().map(|l| l.line()).unwrap_or(0),
            message: e.to_string(),
        })?;

    let mut requirements = Vec::new();
    for entry in doc.requirements {
        // Validate required fields
        let id = entry
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ScanError::InvalidRequirement {
                path: path.display().to_string(),
            })?
            .to_string();

        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ScanError::InvalidRequirement {
                path: path.display().to_string(),
            })?
            .to_string();

        let description = entry
            .get("description")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let req_type = entry
            .get("type")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let created_at = entry
            .get("createdAt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let updated_at = entry
            .get("updatedAt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        requirements.push(RawRequirement {
            id,
            title,
            description,
            req_type,
            created_at,
            updated_at,
        });
    }

    Ok(requirements)
}

pub fn parse_tasks(path: &Path) -> ScanResult<Vec<RawTask>> {
    // @req SCS-SCAN-002
    if !path.exists() {
        return Ok(Vec::new()); // tasks.yaml is optional
    }

    let content = std::fs::read_to_string(path).map_err(ScanError::Io)?;

    let doc: TasksFile = serde_yaml::from_str(&content).map_err(|e| ScanError::YamlParseError {
        path: path.display().to_string(),
        line: e.location().map(|l| l.line()).unwrap_or(0),
        message: e.to_string(),
    })?;

    let mut tasks = Vec::new();
    for entry in doc.tasks {
        let id = entry
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let requirement_id = entry
            .get("requirementId")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let status = entry
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("open")
            .to_string();

        let assignee = entry
            .get("assignee")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let created_at = entry
            .get("createdAt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let updated_at = entry
            .get("updatedAt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        tasks.push(RawTask {
            id,
            requirement_id,
            title,
            status,
            assignee,
            created_at,
            updated_at,
        });
    }

    Ok(tasks)
}

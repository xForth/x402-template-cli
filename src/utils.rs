use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize)]
pub struct Stats {
    pub file_count: usize,
    pub dir_count: usize,
    pub total_size: u64,
}

/// Find files matching pattern in a directory (non-recursive)
pub fn find_files(dir: &Path, pattern: &str) -> Result<Vec<PathBuf>> {
    let re = regex::Regex::new(&glob_to_regex(pattern))?;
    let mut files = Vec::new();

    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() {
                if let Some(name) = path.file_name() {
                    if let Some(name_str) = name.to_str() {
                        if re.is_match(name_str) {
                            files.push(path);
                        }
                    }
                }
            }
        }
    }

    Ok(files)
}

/// Find files matching pattern in a directory (recursive)
pub fn find_files_recursive(dir: &Path, pattern: &str) -> Result<Vec<PathBuf>> {
    let re = regex::Regex::new(&glob_to_regex(pattern))?;
    let mut files = Vec::new();

    for entry in WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        if path.is_file() {
            if let Some(name) = path.file_name() {
                if let Some(name_str) = name.to_str() {
                    if re.is_match(name_str) {
                        files.push(path.to_path_buf());
                    }
                }
            }
        }
    }

    Ok(files)
}

/// Process file content (example: convert to uppercase)
pub fn process_content(content: &str) -> String {
    // Example processing: you can replace this with actual logic
    content
        .lines()
        .map(|line| {
            if line.starts_with('#') {
                line.to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Analyze a path and return statistics
pub fn analyze_path(path: &Path) -> Result<Stats> {
    let mut file_count = 0;
    let mut dir_count = 0;
    let mut total_size = 0u64;

    if path.is_file() {
        file_count = 1;
        total_size = std::fs::metadata(path)?.len();
    } else if path.is_dir() {
        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.path().is_file() {
                file_count += 1;
                if let Ok(metadata) = std::fs::metadata(entry.path()) {
                    total_size += metadata.len();
                }
            } else if entry.path().is_dir() {
                dir_count += 1;
            }
        }
    }

    Ok(Stats {
        file_count,
        dir_count,
        total_size,
    })
}

/// Format bytes as human-readable size
pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// Convert glob pattern to regex pattern
fn glob_to_regex(glob: &str) -> String {
    glob.replace(".", "\\.")
        .replace("*", ".*")
        .replace("?", ".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glob_to_regex() {
        assert_eq!(glob_to_regex("*.txt"), ".*\\.txt");
        assert_eq!(glob_to_regex("test?.rs"), "test.\\rs");
    }

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(1024), "1.00 KB");
        assert_eq!(format_size(1024 * 1024), "1.00 MB");
    }
}

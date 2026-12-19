use std::fs;
use std::path::{Path, PathBuf};

pub fn is_bat_script_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("bat") || ext.eq_ignore_ascii_case("cmd"))
        .unwrap_or(false)
}

/// Scans a configured directory for `.bat` / `.cmd` files and returns full paths
/// sorted by file name (case-insensitive).
pub fn scan_bat_scripts(dir: &str) -> Vec<String> {
    let trimmed = dir.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(trimmed) else {
        return Vec::new();
    };
    let mut scripts: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_bat_script_file(path))
        .collect();
    scripts.sort_by(|a, b| {
        let an = a
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let bn = b
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        an.cmp(&bn)
    });
    scripts
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// Display label for a script row: only the file name, never the directory path.
pub fn bat_script_display_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

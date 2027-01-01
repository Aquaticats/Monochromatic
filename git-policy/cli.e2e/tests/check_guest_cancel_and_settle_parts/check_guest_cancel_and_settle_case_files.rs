//! What:
//!  Seeded files,
//!  snapshot placeholders and log-file inventory for the guest cancel-and-settle reference tests.
//! Why:
//!  Each disposable case needs the captured seed files,
//!  placeholder snapshot sources and exact log file modes and text.
use crate::support::object_of;
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The placeholder text written for snapshot test entries.
const SNAPSHOT_PLACEHOLDER: &str = "snapshot placeholder\n";

/// Write one case's seeded files and set the pre-made log folder mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [relative, text] of Object.entries(files)) writeFileSync(join(caseDir, relative), text);
/// ```
pub fn write_case_files(
    case_dir: &Path,
    files: &Map<String, Value>,
) {
    // Write every seeded file below the case folder.
    let mut made_logs: bool = false;
    for (relative, text) in files {
        let text_value: &str = text.as_str().unwrap_or("");
        let target: PathBuf = case_dir.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("seed parent folder is created");
        }
        fs::write(target.as_path(), text_value).expect("seed file is written");
        if relative.starts_with("logs/") {
            made_logs = true;
        }
    }
    // A pre-existing log folder keeps its owner-only mode, as Node leaves existing folders unchanged.
    if made_logs {
        fs::set_permissions(case_dir.join("logs"), fs::Permissions::from_mode(0o700))
            .expect("logs folder mode is set");
    }
}

/// Create placeholder snapshot entries under one disposable package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of wrapperSnapshotEntries({ context })) writeFileSync(entry.from, 'snapshot placeholder\n');
/// ```
pub fn make_snapshot_placeholders(
    package_root: &Path,
    context: &Path,
) {
    // Reuse the shared snapshot entry list and create one placeholder source for each entry.
    for entry in wrapper_snapshot_entries(package_root, context) {
        if let Some(parent) = entry.from.parent() {
            fs::create_dir_all(parent).expect("snapshot placeholder parent is created");
        }
        if !entry.from.exists() {
            fs::write(entry.from.as_path(), SNAPSHOT_PLACEHOLDER)
                .expect("snapshot placeholder is written");
        }
    }
}

/// List every file under a log folder except the copied snapshot subtree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walk(logDir) excluding snapshot/**;
/// ```
pub fn list_log_files(log_dir: &Path) -> Vec<Value> {
    // Collect sorted relative file entries with their mode and text.
    let mut rows: Vec<(String, u64, String)> = Vec::new();
    if log_dir.is_dir() {
        walk_log_dir(log_dir, "", &mut rows);
    }
    rows.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut entries: Vec<Value> = Vec::new();
    for (relative, mode, text) in rows {
        entries.push(object_of(vec![
            ("path", Value::String(relative)),
            ("mode", Value::from(mode)),
            ("text", Value::String(text)),
        ]));
    }
    return entries;
}

/// Recursively collect log files below one directory.
fn walk_log_dir(
    directory: &Path,
    prefix: &str,
    rows: &mut Vec<(String, u64, String)>,
) {
    // Read directory names in sorted order so traversal is deterministic.
    let mut names: Vec<String> = fs::read_dir(directory)
        .expect("log directory is readable")
        .map(|entry| {
            return entry
                .expect("log entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    for name in names {
        let full: PathBuf = directory.join(name.as_str());
        let relative: String = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if relative == "snapshot" || relative.starts_with("snapshot/") {
            continue;
        }
        let metadata =
            fs::symlink_metadata(full.as_path()).expect("log entry metadata is readable");
        if metadata.is_dir() {
            walk_log_dir(full.as_path(), relative.as_str(), rows);
        } else if metadata.is_file() {
            let text: String = fs::read_to_string(full.as_path()).expect("log file is UTF-8 text");
            rows.push((relative, metadata.permissions().mode() as u64 & 0o777, text));
        }
    }
}

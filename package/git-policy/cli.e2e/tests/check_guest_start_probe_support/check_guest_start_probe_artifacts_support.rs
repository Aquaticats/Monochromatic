//! Log artifact collection for one disposable case.

use crate::paths;
use crate::support::{
    RecordedArtifacts,
    RecordedFile,
};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// Four octal digits of one path's permissions.
fn mode_text(path: &Path) -> String {
    let mode: u32 = fs::metadata(path)
        .expect("path metadata is read")
        .permissions()
        .mode()
        & 0o777;
    return format!("{mode:04o}");
}

/// Collect the log directory's directories,
/// modes and files.
pub fn collect_artifacts(
    base: &Path,
    case_root: &Path,
) -> RecordedArtifacts {
    let mut directories: BTreeMap<String, String> = BTreeMap::new();
    let mut files: BTreeMap<String, RecordedFile> = BTreeMap::new();
    if !base.exists() {
        return RecordedArtifacts {
            directories,
            files,
        };
    }
    directories.insert(String::from("."), mode_text(base));
    let mut pending: Vec<(PathBuf, String)> = vec![(base.to_path_buf(), String::new())];
    while let Some((directory, relative)) = pending.pop() {
        let mut entries: Vec<_> = fs::read_dir(directory.as_path())
            .expect("log directory is read")
            .map(|entry| return entry.expect("directory entry is read"))
            .collect();
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let full: PathBuf = entry.path();
            let rel: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            if rel == "snapshot" || rel.starts_with("snapshot/") {
                continue;
            }
            let metadata = fs::metadata(full.as_path()).expect("entry metadata is read");
            if metadata.is_dir() {
                directories.insert(rel.clone(), mode_text(full.as_path()));
                pending.push((full, rel));
            } else if metadata.is_file() {
                let bytes: Vec<u8> = fs::read(full.as_path()).expect("artifact is read");
                let raw: String = String::from_utf8_lossy(&bytes).into_owned();
                files.insert(
                    rel,
                    RecordedFile {
                        mode: mode_text(full.as_path()),
                        content: paths::normalize(raw.as_str(), case_root),
                    },
                );
            }
        }
    }
    return RecordedArtifacts {
        directories,
        files,
    };
}

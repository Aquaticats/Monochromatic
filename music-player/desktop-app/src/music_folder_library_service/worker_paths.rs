//! Path byte conversion helpers for the desktop music-folder worker.

/// What:
/// imports `std::ffi::OsString` so worker paths can reach the shared types and helpers it names.
use std::ffi::OsString;
/// What:
/// imports `` so worker paths can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};

/// Represent raw path bytes as an owned OS string.
/// Why:
/// path bytes from the facts file become an absolute path without assuming UTF-8.
#[cfg(unix)]
pub(crate) fn os_string_from_bytes(bytes: &[u8]) -> OsString {
    /// What:
    /// imports `std::os::unix::ffi::OsStringExt` so worker paths can reach the shared types and helpers it names.
    use std::os::unix::ffi::OsStringExt;
    return OsString::from_vec(bytes.to_vec());
}

/// Represent raw path bytes as an owned OS string.
/// Why:
/// non-Unix platforms use lossy UTF-8 for the same path translation.
#[cfg(not(unix))]
pub(crate) fn os_string_from_bytes(bytes: &[u8]) -> OsString {
    return OsString::from(String::from_utf8_lossy(bytes).into_owned());
}

/// Tell whether one byte separates path parts.
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Join one path below `root` from its `/` separated byte form.
/// Why:
/// the facts file stores paths below a root and the controller needs absolute paths.
pub(crate) fn path_from_below_root(
    root: &Path,
    below: &[u8],
) -> PathBuf {
    let mut path: PathBuf = root.to_path_buf();
    for part in below.split(is_slash) {
        if part.is_empty() {
            continue;
        }
        path.push(os_string_from_bytes(part));
    }
    return path;
}

/// Convert one absolute path to its `/` separated bytes below `root`.
/// Why:
/// the cache stores paths relative to the cache root.
pub(crate) fn path_below_root(
    root: &Path,
    path: &Path,
) -> Option<Vec<u8>> {
    let relative: &Path = path.strip_prefix(root).ok()?;
    let mut out: Vec<u8> = Vec::new();
    for component in relative.components() {
        if !out.is_empty() {
            out.push(b'/');
        }
        out.extend_from_slice(component.as_os_str().as_encoded_bytes());
    }
    return Some(out);
}

/// What:
/// imports `Worker` so the path helpers can be methods on it.
use super::worker_operations::Worker;
/// What:
/// imports the facts shapes the path helpers translate.
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};

/// Methods of the worker that translate paths between the cache root and the opened folder.
impl Worker {
    /// Prefix one path below the opened folder so it names the cache root's path.
    pub(crate) fn to_cache_path(
        &self,
        path: Vec<u8>,
    ) -> Vec<u8> {
        if self.opened_prefix.is_empty() {
            return path;
        }
        let mut out: Vec<u8> = Vec::with_capacity(self.opened_prefix.len() + 1 + path.len());
        out.extend_from_slice(&self.opened_prefix);
        out.push(b'/');
        out.extend_from_slice(&path);
        return out;
    }

    /// Strip the cache-root prefix from one path,
    /// keeping only paths inside the opened folder.
    pub(crate) fn to_opened_path(
        &self,
        path: &[u8],
    ) -> Option<Vec<u8>> {
        if self.opened_prefix.is_empty() {
            return Some(path.to_vec());
        }
        // The separator has to follow: `Musicbox/b.flac` starts with `Music` and lies beside that folder.
        let below: &[u8] = path
            .strip_prefix(self.opened_prefix.as_slice())?
            .strip_prefix(b"/")?;
        return Some(below.to_vec());
    }

    /// Translate one observed file from opened-folder paths to cache-root paths.
    pub(crate) fn observe_for_cache(
        &self,
        file: &ObservedFile,
    ) -> ObservedFile {
        return ObservedFile {
            path: self.to_cache_path(file.path.clone()),
            size: file.size,
            time_nanos: file.time_nanos,
        };
    }

    /// Filter and strip one cache-root path list for the opened folder.
    pub(crate) fn opened_paths(
        &self,
        paths: &[Vec<u8>],
    ) -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for path in paths {
            if let Some(opened) = self.to_opened_path(path) {
                out.push(opened);
            }
        }
        return out;
    }

    /// Filter and strip the launch list for the opened folder.
    pub(crate) fn opened_entries(
        &self,
        entries: Vec<LaunchEntry>,
    ) -> Vec<LaunchEntry> {
        let mut out: Vec<LaunchEntry> = Vec::new();
        for entry in entries {
            if let Some(path) = self.to_opened_path(&entry.path) {
                out.push(LaunchEntry {
                    path,
                    size: entry.size,
                    time_nanos: entry.time_nanos,
                    duration_secs: entry.duration_secs,
                    level: entry.level,
                });
            }
        }
        return out;
    }

    /// Filter and strip the levels for the opened folder.
    pub(crate) fn opened_levels(
        &self,
        levels: Vec<(Vec<u8>, Level)>,
    ) -> Vec<(Vec<u8>, Level)> {
        let mut out: Vec<(Vec<u8>, Level)> = Vec::new();
        for (path, level) in levels {
            if let Some(opened_path) = self.to_opened_path(&path) {
                out.push((opened_path, level));
            }
        }
        return out;
    }

    /// Translate and filter one lookup report for the opened folder.
    pub(crate) fn opened_report(
        &self,
        report: LookReport,
    ) -> LookReport {
        return LookReport {
            // Nothing on the controller reads the unchanged tracks,
            // and a list of them grows with the library.
            known: Vec::new(),
            new_files: self.opened_paths(&report.new_files),
            changed: self.opened_paths(&report.changed),
            gone: self.opened_paths(&report.gone),
            dropped: self.opened_paths(&report.dropped),
            records_to_add: report.records_to_add,
        };
    }

    /// Translate and filter one takeover report for the opened folder.
    pub(crate) fn opened_takeover(
        &self,
        report: TakeOverReport,
    ) -> TakeOverReport {
        return TakeOverReport {
            records_to_add: report.records_to_add,
        };
    }

    /// Translate the observed files from opened-folder paths to cache-root paths.
    pub(crate) fn observed_for_cache(
        &self,
        files: &[ObservedFile],
    ) -> Vec<ObservedFile> {
        let mut out: Vec<ObservedFile> = Vec::with_capacity(files.len());
        for file in files {
            out.push(self.observe_for_cache(file));
        }
        return out;
    }

    /// Read the current list and levels for a message.
    pub(crate) fn current_levels(&self) -> Vec<(Vec<u8>, Level)> {
        return self.opened_levels(self.library.levels());
    }

    /// Translate one shared listening state into the opened folder's path.
    pub(crate) fn opened_listening_state(
        &self,
        state: Option<truepeak_core::appended_records::ListeningState>,
    ) -> Option<truepeak_core::appended_records::ListeningState> {
        let raw = state?;
        let path = self.to_opened_path(&raw.path)?;
        return Some(truepeak_core::appended_records::ListeningState {
            path,
            position_secs: raw.position_secs,
            written_at_nanos: raw.written_at_nanos,
        });
    }
}

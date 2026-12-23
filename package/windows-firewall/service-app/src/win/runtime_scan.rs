//! What:
//!     Walking one folder for program files with progress reporting and cancellation.
//! Why:
//!     A large folder search runs off the state thread and tells the client how many programs it found so far.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function scanFolderWithProgress(folder: string, onProgress: (found: number) => void, cancelled: () => boolean): FoundProgram[]
//! ```

/// What:
///     `std::collections::HashSet` remembers entered folders so links cannot loop.
/// Why:
///     A folder tree with a junction back to itself must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set().
/// ```
use std::collections::HashSet;
/// What:
///     `std::path::{ Path, PathBuf }` carry the scanned folder and found files.
/// Why:
///     The scan walks platform paths and returns found and real paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `std::sync::atomic::{ AtomicBool, Ordering }` reads the client-left cancellation flag.
/// Why:
///     A scan stops when its client left before the change began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared cancellation flag.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///     `std::time::{ Duration, Instant }` throttle progress replies.
/// Why:
///     Progress arrives often enough to show work without flooding the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() check for progress interval.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `PROGRESS_STEP` is how many found files pass between progress sends.
/// Why:
///     A 2000-file folder reports progress steadily without a frame per file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRESS_STEP = 50;
/// ```
const PROGRESS_STEP: usize = 50;
/// What:
///     `PROGRESS_INTERVAL` is the longest silence before another progress count.
/// Why:
///     A slow signature read still tells the client work goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRESS_INTERVAL = 500;
/// ```
const PROGRESS_INTERVAL: Duration = Duration::from_millis(500);

/// What:
///     `ScannedProgram` is one program file found with its found and real path.
/// Why:
///     Folder answers need the found path for matching and the real path for Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedProgram = { foundPath: string; realPath: string };
/// ```
pub(crate) struct ScannedProgram {
    /// The path as found under the searched folder.
    pub(crate) found_path: PathBuf,
    /// The path links resolve to.
    pub(crate) real_path: PathBuf,
}

/// What:
///     `scan_folder_with_progress` walks one folder without link loops,
///     reporting the number of programs found so far.
/// Why:
///     The initial folder answer and periodic checks need progress and cancellation off the state thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanFolderWithProgress(folder: string, onProgress: (found: number) => void, cancelled: () => boolean): ScannedProgram[]
/// ```
pub(crate) fn scan_folder_with_progress(
    folder: &Path,
    mut on_progress: impl FnMut(u32),
    cancelled: &AtomicBool,
) -> Result<Vec<ScannedProgram>, String> {
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    let mut entered: HashSet<PathBuf> = HashSet::new();
    let mut found: Vec<ScannedProgram> = Vec::new();
    let root_canonical: PathBuf = std::fs::canonicalize(folder)
        .map_err(|error| return format!("cannot search {}: {error}", folder.display()))?;
    entered.insert(root_canonical);
    let mut last_progress: Instant = Instant::now();
    on_progress(0);
    while let Some(current) = pending.pop() {
        if cancelled.load(Ordering::SeqCst) {
            return Ok(Vec::new());
        }
        let entries = match std::fs::read_dir(&current) {
            Ok(entries) => entries,
            Err(error) => {
                if current.as_path() == folder {
                    return Err(format!("cannot search {}: {error}", folder.display()));
                }
                continue;
            }
        };
        for item in entries {
            if cancelled.load(Ordering::SeqCst) {
                return Ok(Vec::new());
            }
            let Ok(entry) = item else {
                continue;
            };
            let path: PathBuf = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                let resolved: Option<PathBuf> = std::fs::canonicalize(&path).ok();
                if let Some(target_dir) = resolved
                    && entered.insert(target_dir)
                {
                    pending.push(path);
                }
                continue;
            }
            if !file_type.is_file() {
                let is_dir_link: bool = file_type.is_symlink()
                    && std::fs::metadata(&path)
                        .map(|meta| return meta.is_dir())
                        .unwrap_or(false);
                if is_dir_link {
                    if let Ok(canonical) = std::fs::canonicalize(&path)
                        && entered.insert(canonical)
                    {
                        pending.push(path);
                    }
                    continue;
                }
            }
            let has_exe: bool = path
                .extension()
                .map(|ext| return ext.to_string_lossy().eq_ignore_ascii_case("exe"))
                .unwrap_or(false);
            if !has_exe {
                continue;
            }
            let real_path: PathBuf =
                std::fs::canonicalize(&path).unwrap_or_else(|_| return path.clone());
            found.push(ScannedProgram {
                found_path: path,
                real_path,
            });
            let count: usize = found.len();
            if count % PROGRESS_STEP == 0 || last_progress.elapsed() >= PROGRESS_INTERVAL {
                last_progress = Instant::now();
                on_progress(u32::try_from(count).unwrap_or(u32::MAX));
            }
        }
    }
    on_progress(u32::try_from(found.len()).unwrap_or(u32::MAX));
    return Ok(found);
}

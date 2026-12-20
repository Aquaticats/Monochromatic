//! Folder walk that reports the tracks it finds while it is still walking.
//!
//! What:
//! `scan_streaming` walks a root the way `expand_paths` always has (files of a folder in sorted order,
//! then its subfolders in sorted order) and calls `on_batch` with each run of newly found paths,
//! so the caller can use them
//! before the walk ends.
//! The list it returns is the whole walk,
//! in the same order.
//! Why:
//! D111 requires Search to work while the library is still being scanned.
//! The walk of a large library takes seconds,
//! and a path's position in the walk is its position in the queue,
//! so the batches can be indexed at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const all = scanStreaming(root, 5000, (batch) => index.append(batch));
//! ```

/// Imports the hash map that pairs each found audio path with the metadata read while listing it.
/// What:
///     `HashMap<PathBuf, (u64, i128, Option<i128>)>` maps a file path to its size,
/// modified time and optional birth time.
/// Its siblings are `BTreeMap`,
/// which sorts keys,
/// and a plain `Vec` paired with the path list.
/// Why:
///     The directory loop collects metadata beside each audio path and hands it back in sorted order;
/// a map keyed by path keeps the existing sort over paths untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const metadataByPath: Map<string, [number, bigint, bigint | null]> = new Map();
/// ```
use std::collections::HashMap;
/// Imports the path types that the walk reports.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the duration and instant types that pace the reports.
use std::time::{
    Duration,
    Instant,
};

/// Imports the natural name comparison that orders each folder's entries.
use crate::natural_order::natural_cmp;
/// Imports the test that tells an audio file from any other file.
use crate::playback::is_audio_file;

/// What:
///      `pub(crate) const STREAM_BATCH: usize = 5_000`.
///  How many newly found tracks make a batch.
/// Why:
///       Five thousand paths normalize in about fifteen milliseconds,
/// small enough that no step of the feed is long.
pub(crate) const STREAM_BATCH: usize = 5_000;

/// What:
///      `pub(crate) const FIRST_BATCH_AFTER: Duration`.
///  How long the walk waits before it reports a first batch smaller than `STREAM_BATCH`.
/// Why:
///       A library whose first folders are small should still become searchable quickly.
pub(crate) const FIRST_BATCH_AFTER: Duration = Duration::from_millis(150);

/// What:
///      `pub(crate) const SCAN_PAUSE_ENV: &str = "MUSIC_PLAYER_SCAN_PAUSE_MS"`.
///  The environment variable that makes the folder scan deliberately slow.
/// Why:
///       D111 is tested with a scan that is slow on purpose:
/// the walk of a large library takes seconds,
/// which is too short to type a query in,
/// so a test or an end-to-end run sets this to pause after each reported batch.
pub(crate) const SCAN_PAUSE_ENV: &str = "MUSIC_PLAYER_SCAN_PAUSE_MS";

/// What:
///      `pub(crate) fn pause_from_environment() -> Duration`.
///  The pause to take after each reported batch:
/// the value of `MUSIC_PLAYER_SCAN_PAUSE_MS` in milliseconds,
/// or zero.
/// Why:
///       See `SCAN_PAUSE_ENV`;
/// unset or unparsable means no pause,
/// so normal runs are never slowed.
pub(crate) fn pause_from_environment() -> Duration {
    return parse_pause(std::env::var(SCAN_PAUSE_ENV).ok().as_deref());
}

/// What:
///      `fn parse_pause(text: Option<&str>) -> Duration`.
///  The pause a variable value means:
/// whole milliseconds,
/// or zero for a missing or unparsable value.
/// Why:
///       Kept apart from the environment read so the rule can be tested without touching the process environment.
fn parse_pause(text: Option<&str>) -> Duration {
    let milliseconds: u64 = match text {
        Some(value) => value.trim().parse::<u64>().unwrap_or(0),
        None => 0,
    };
    return Duration::from_millis(milliseconds);
}

/// What:
/// `by_natural_name` orders two `(name, path)` pairs by natural name order,
/// then by path.
/// Why:
/// the entries of a folder are sorted by this comparison,
/// and a sort comparison is a function of the two pairs alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byNaturalName = (left: [string, string], right: [string, string]): number => naturalCmp(left[0], right[0]) || compare(left[1], right[1]);
/// ```
fn by_natural_name(
    left: &(String, PathBuf),
    right: &(String, PathBuf),
) -> std::cmp::Ordering {
    let by_name = natural_cmp(&left.0, &right.0);
    if by_name != std::cmp::Ordering::Equal {
        return by_name;
    }
    return left.1.cmp(&right.1);
}

/// What:
///      `fn sort_naturally(paths: &mut Vec<PathBuf>)`.
///  Sorts sibling paths by file name in natural order (`Track 2` before `Track 10`,
/// case ignored),
/// with the whole path as the final tie-break.
/// Why:
///       The walk order is the queue order,
/// so this one sort decides how rows are listed and in which order they play
///  (LS5).
/// Sibling paths share their parent,
/// so the file name is the part that differs.
/// The name is read once per path,
///  not once per comparison,
/// because a flat folder can hold tens of thousands of files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// paths.sort((a, b) => naturalCmp(basename(a), basename(b)) || (a < b ? -1 : 1));
/// ```
fn sort_naturally(paths: &mut Vec<PathBuf>) {
    let mut keyed: Vec<(String, PathBuf)> = Vec::new();
    for path in std::mem::take(paths) {
        let name: String = match path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        };
        keyed.push((name, path));
    }
    keyed.sort_by(by_natural_name);
    for (_name, path) in keyed {
        paths.push(path);
    }
}

/// What:
/// `ignore_batch` is the batch callback of a walk that wants no progress reports.
/// Why:
/// `scan_streaming` always takes a callback,
/// and a named function that does nothing says so without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreBatch = (_batch: string[]): void => {};
/// ```
pub(crate) fn ignore_batch(_batch: &[PathBuf]) {}

/// What:
///     `pub(crate) struct FolderEntry` is one audio file found while listing one folder:
///     its path,
///     size,
///     modified time and optional birth time.
/// Why:
///     The cache needs the listing's size,
///     mtime and btime to derive page clusters without opening or re-statting each file;
///     handing the entries to the listener at folder completion keeps that listing with the walk that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderEntry = { path: string; size: number; mtimeNs: bigint; btimeNs: bigint | null };
/// ```
pub(crate) struct FolderEntry {
    /// Path of the audio file as the walk found it.
    pub(crate) path: PathBuf,
    /// File length in bytes from the directory entry's metadata.
    pub(crate) size: u64,
    /// Modified timestamp in nanoseconds since the Unix epoch.
    pub(crate) mtime_ns: i128,
    /// Creation timestamp in nanoseconds since the Unix epoch,
    /// when the OS reports it.
    pub(crate) btime_ns: Option<i128>,
}

/// What:
/// `BatchListener` receives each batch of tracks that the folder walk reports while it is still walking.
/// Why:
/// the controller that announces batches to the window keeps a counter and a pause between them,
/// and a trait with a named implementation carries that state without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface BatchListener { onBatch(batch: string[]): void }
/// ```
pub(crate) trait BatchListener {
    /// What:
    /// `on_batch` takes one batch of newly found tracks.
    /// Why:
    /// the walk calls it each time a batch is due.
    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    );

    /// What:
    /// `on_first_album_listed` is called once when the walk has listed the first folder holding audio.
    /// Why:
    /// the keystore notice of the launch needs the time the first album was listed,
    /// and the folder walk is where that listing happens;
    /// listeners without an interest keep the do-nothing default.
    fn on_first_album_listed(&mut self) {}

    ///     `on_folder_complete` receives one folder's own audio files and their listing metadata after the files are
    ///     sorted,
    ///     before its subfolders are walked.
    /// Why:
    ///     Page clusters and locks need each folder's own files together;
    ///     a default empty body keeps stateless batch callbacks and closures unchanged.
    fn on_folder_complete(
        &mut self,
        _folder: &Path,
        _entries: &[FolderEntry],
    ) {
    }
}

/// A callable of the same shape is a listener too,
/// so a test or a caller without state can pass one.
impl<F: FnMut(&[PathBuf])> BatchListener for F {
    /// What:
    /// `on_batch` calls the callable.
    /// Why:
    /// it lets a plain callable stand in for a listener.
    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    ) {
        self(batch);
    }
}

/// What:
///      `pub(crate) fn scan_streaming(root: &Path, batch: usize, on_batch: &mut dyn FnMut(&[PathBuf])) -> Vec<PathBuf>`.
///  Walks `root` and returns every audio file in queue order,
/// reporting new runs of at least `batch` paths on the way.
/// Why:
///       See the module description.
/// Pass `usize::MAX` for no reports (a final run may still be reported at the end).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanStreaming(root: string, batch: number, onBatch: (paths: string[]) => void): string[] { /* DFS */ }
/// ```
pub(crate) fn scan_streaming(
    root: &Path,
    batch: usize,
    on_batch: &mut dyn BatchListener,
) -> Vec<PathBuf> {
    let started: Instant = Instant::now();
    tracing::info!(root = %root.display(), "folder walk started");
    let mut out: Vec<PathBuf> = Vec::new();
    let mut reported: usize = 0;
    let mut first_album_listed: bool = false;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                tracing::warn!(dir = %dir.display(), error = %error, "cannot read dir");
                continue;
            }
        };
        let mut files: Vec<PathBuf> = Vec::new();
        let mut subdirs: Vec<PathBuf> = Vec::new();
        // What:     Map each audio path to the size, modified time and optional birth time read during listing.
        // Why:      The callback after sorting reports the folder's own files with their metadata without another stat.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadataByPath = new Map<string, [number, bigint, bigint | null]>();
        // ```
        let mut metadata_by_path: HashMap<PathBuf, (u64, i128, Option<i128>)> = HashMap::new();
        for entry in entries.flatten() {
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            let path: PathBuf = entry.path();
            // A directory entry already says whether it is a regular file, so only a symlink needs the extra `stat`
            // that `Path::is_file` makes; on a cold disk cache that call cost about a hundred microseconds per file.
            if file_type.is_dir() {
                subdirs.push(path);
            } else if is_audio_file(&path)
                && (file_type.is_file() || (file_type.is_symlink() && path.is_file()))
            {
                // What:     Read the file's metadata once; a symlink follows its target while a regular file uses the
                //           directory entry's own metadata.
                // Why:      The cache listing needs size and times and the walk already accepted this audio file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const meta = fileType.isSymlink ? statSync(path) : entry.metadata();
                // ```
                let metadata = if file_type.is_symlink() {
                    std::fs::metadata(&path)
                } else {
                    entry.metadata()
                };
                // What:     Keep the metadata when both the stat and its modified time succeeded.
                // Why:      A path with no modified time still stays in the queue; the cache later falls back to its own stat.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (meta.ok && modifiedOk) metadataByPath.set(path, [meta.len, mtimeNs, btimeNs]);
                // ```
                if let Ok(meta) = metadata
                    && let Ok(modified) = meta.modified()
                {
                    let mtime_ns: i128 = crate::peakcache::system_time_ns(modified);
                    let btime_ns: Option<i128> = meta
                        .created()
                        .ok()
                        .map(crate::peakcache::system_time_ns);
                    metadata_by_path.insert(path.clone(), (meta.len(), mtime_ns, btime_ns));
                }
                files.push(path);
            }
        }
        sort_naturally(&mut files);
        sort_naturally(&mut subdirs);
        if !first_album_listed && !files.is_empty() {
            first_album_listed = true;
            on_batch.on_first_album_listed();
        }
        // What:     Build the folder's sorted entry list from the metadata collected above.
        // Why:      The callback reports this folder's own files in walk order before any of its subfolders are listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries: FolderEntry[] = files.flatMap((p) => meta.has(p) ? [{ path: p, ...meta.get(p) }] : []);
        // ```
        let mut folder_entries: Vec<FolderEntry> = Vec::with_capacity(files.len());
        for path in &files {
            if let Some((size, mtime_ns, btime_ns)) = metadata_by_path.remove(path) {
                folder_entries.push(FolderEntry {
                    path: path.clone(),
                    size,
                    mtime_ns,
                    btime_ns,
                });
            }
        }
        // What:     Tell the listener this folder's own files are complete, before the walk descends into its subfolders.
        // Why:      Page clusters can use each folder's own files as soon as they are listed and before its subfolders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // listener.onFolderComplete(dir, folderEntries);
        // ```
        on_batch.on_folder_complete(&dir, &folder_entries);
        out.extend(files);
        stack.extend(subdirs.into_iter().rev());
        let waiting: usize = out.len() - reported;
        let due: bool = waiting >= batch
            || (reported == 0 && waiting > 0 && started.elapsed() >= FIRST_BATCH_AFTER);
        if due {
            tracing::debug!(
                first = reported,
                found = out.len() - reported,
                elapsed_ms = started.elapsed().as_millis(),
                "folder walk reports a batch"
            );
            on_batch.on_batch(&out[reported..]);
            reported = out.len();
        }
    }
    if reported < out.len() {
        on_batch.on_batch(&out[reported..]);
    }
    tracing::info!(
        tracks = out.len(),
        elapsed_ms = started.elapsed().as_millis(),
        "folder walk finished"
    );
    return out;
}

/// What:
///      `pub(crate) fn batch_names(root: &Path, paths: &[PathBuf]) -> Vec<String>`.
///  The names of newly found paths,
/// relative to the scan root and joined with `/`.
/// Why:
///       Search needs display names before the whole queue exists.
/// For a library with more than one top-level entry these equal the queue's display names;
/// the final queue replaces them if they differ.
pub(crate) fn batch_names(
    root: &Path,
    paths: &[PathBuf],
) -> Vec<String> {
    let mut names: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        let relative: &Path = path.strip_prefix(root).unwrap_or(path);
        let mut parts: Vec<std::borrow::Cow<str>> = Vec::new();
        for component in relative.components() {
            parts.push(component.as_os_str().to_string_lossy());
        }
        names.push(parts.join("/"));
    }
    return names;
}

/// Unit tests in `scan_stream_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "scan_stream_tests.rs"]
mod tests;

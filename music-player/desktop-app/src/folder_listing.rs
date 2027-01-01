//! Reading one folder's audio files with listing metadata and sorting its entries.
//!
//! What:
//! `read_folder_listing` turns one directory into its audio file paths,
//! their listing metadata,
//! and sorted subfolders.
//! Why:
//! both the live folder scan and the restore walk need the same natural order
//! and the same size,
//! modified time and birth time for page clusters and folder time locks,
//! so the listing lives in one place.

/// Imports the map that pairs each found audio path with metadata read while listing it.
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

/// Imports the natural name comparison that orders each folder's entries.
use crate::natural_order::natural_cmp;
/// Test counter of folder listings read,
/// so a start can prove one look walks once.
#[cfg(test)]
static LISTED_FOLDERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Test counter of file metadata reads during folder listings.
#[cfg(test)]
static LISTED_METADATA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the folder-listing counters before one measurement.
#[cfg(test)]
pub(crate) fn reset_listing_counts() {
    LISTED_FOLDERS.store(0, std::sync::atomic::Ordering::Relaxed);
    LISTED_METADATA.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Count folder listings read since the last reset.
#[cfg(test)]
pub(crate) fn listed_folders() -> usize {
    return LISTED_FOLDERS.load(std::sync::atomic::Ordering::Relaxed);
}

/// Count metadata reads during folder listings since the last reset.
#[cfg(test)]
pub(crate) fn listed_metadata() -> usize {
    return LISTED_METADATA.load(std::sync::atomic::Ordering::Relaxed);
}
/// Imports the test that tells an audio file from any other file.
use crate::playback::is_audio_file;

/// Imports the one decision of what a failure from a drive means.
/// What:
///     `what_a_failure_says` and its answer `Failure` come from the crate `monochromatic-drive-answer`.
/// Why:
///     A folder that is gone empties;
/// silence and a denial keep what the list holds below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatAFailureSays, type Failure } from 'monochromatic-drive-answer';
/// ```
use monochromatic_drive_answer::{
    Failure,
    what_a_failure_says,
};

/// What:
///     `pub(crate) struct FolderEntry` is one audio file found while listing one folder:
///     its path,
///     size,
///     modified time and optional birth time.
/// Why:
///     The cache needs the listing's size,
///     mtime and btime to derive page clusters and folder time locks without opening or re-statting each file;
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
///     `pub(crate) struct ScannedFolder` holds one folder's sorted audio paths,
///     the entries that carried metadata,
///     and its sorted subfolders.
/// Why:
///     The walk needs every audio path for the queue while the cache needs the metadata-bearing entries for
///     clusters and locks,
///     and both must come from the same directory read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedFolder = { paths: string[]; entries: FolderEntry[]; subdirs: string[] };
/// ```
pub(crate) struct ScannedFolder {
    /// Every audio file path of this folder in natural name order,
    /// including a file whose metadata could not be read.
    pub(crate) paths: Vec<PathBuf>,
    /// Audio files whose size and modified time were read while listing,
    /// in the same order as `paths` with unreadable-metadata entries omitted.
    pub(crate) entries: Vec<FolderEntry>,
    /// Subfolders of this folder in natural name order.
    pub(crate) subdirs: Vec<PathBuf>,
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
///      `pub(crate) fn sort_paths_naturally(paths: &mut Vec<PathBuf>)`.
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
pub(crate) fn sort_paths_naturally(paths: &mut Vec<PathBuf>) {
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

/// What one folder told when it was asked for its entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderRead = { folder: ScannedFolder | null; unanswered: string[]; denied: string[] };
/// ```
pub(crate) struct FolderRead {
    /// What the folder holds,
    /// or `None` when it could not be opened at all.
    /// `None` with nothing in `unanswered` is a folder that is gone,
    /// which counts as an empty folder.
    pub(crate) folder: Option<ScannedFolder>,
    /// The paths of `unanswered` that the system does not let the player read.
    pub(crate) denied: Vec<PathBuf>,
    /// The paths nothing is known below:
    /// the folder itself when it gave no answer or broke off in the middle,
    /// or single entries of it that could not be asked.
    /// What the list holds below them stays.
    pub(crate) unanswered: Vec<PathBuf>,
}

/// What:
///     `pub(crate) fn read_folder_listing(dir: &Path, opened: &Path) -> FolderRead` reads one folder's entries,
///     audio files,
///     listing metadata and subfolders.
///     `opened` is the folder the person opened,
///     which decides what a failure below it means.
/// Why:
///     Every walk needs the same directory rules,
///     natural sort and reading of failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFolderListing(dir: string, opened: string): FolderRead {
///   const entries = readdirSync(dir, { withFileTypes: true });
///   const paths = []; const entriesWithMeta = []; const subdirs = [];
///   for (const entry of entries) { ... }
///   paths.sort(natural); subdirs.sort(natural);
///   return { folder: { paths, entries: entriesWithMeta, subdirs }, unanswered };
/// }
/// ```
pub(crate) fn read_folder_listing(
    dir: &Path,
    opened: &Path,
) -> FolderRead {
    // `None` is "no watcher to tell".
    return read_folder_listing_telling(dir, opened, None);
}

/// `read_folder_listing` for a walk of a watched folder:
/// `known` is told of `dir` after the folder answered and before its entries are read,
/// so no change between the listing and the watch is missed and a silent folder holds up no watch.
/// `Option<&KnownFolders>` is "a lent teller,
/// or none".
pub(crate) fn read_folder_listing_telling(
    dir: &Path,
    opened: &Path,
    known: Option<&monochromatic_debounced_folder_watch::KnownFolders>,
) -> FolderRead {
    // What: say that the folder gave no answer, without opening it, once a quit was asked for.
    // Why: the next folder listing must not start in the drive's kernel work after the quit,
    //      and an empty reading would say that its songs are gone: whoever compares would take them off the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (SweepGate.shared().isQuitting()) return { folder: null, unanswered: [dir], denied: [] };
    // ```
    // What: hold one open count for the whole listing, and name the folder unanswered when it is refused.
    // Why: a leaving drive must not look like an empty or vanished folder.
    let Some(_listing_open) = crate::files_on_the_drive::OpenOnTheDrive::unless_held_still(dir)
    else {
        return FolderRead {
            folder: None,
            unanswered: vec![dir.to_path_buf()],
            denied: Vec::new(),
        };
    };
    #[cfg(test)]
    LISTED_FOLDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // What:     `#[cfg(test)]` compiles the next line into test builds only.
    // Why:      A test stands in for a distant share, which answers each listing after a while.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTest) await slowDrive.takeTheTimeOfAListing(dir);
    // ```
    #[cfg(test)]
    crate::folder_question::hung_drive::take_the_time_of_a_listing(dir);
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(dir = %dir.display(), error = %error, "cannot read dir");
            // A folder that is gone names nothing; a silent or a denied one is remembered.
            let mut unanswered: Vec<PathBuf> = Vec::new();
            let mut denied: Vec<PathBuf> = Vec::new();
            // `&mut` lends both lists for adding to.
            note_failure(&error, dir, opened, &mut unanswered, &mut denied);
            return FolderRead {
                folder: None,
                unanswered,
                denied,
            };
        }
    };
    // Opening a folder reads none of its entries yet: the watch stands before the first one is read.
    if let Some(teller) = known {
        // What:     `watched` is whether the watch of this folder stands now; a refusal is kept in the handle.
        // Why:      The log names the folder, and the walk's end asks `was_refused()` for the notice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watched = teller.aboutToList(dir); if (!watched) log.debug('not watched');
        // ```
        let watched: bool = teller.about_to_list(dir);
        if !watched {
            tracing::debug!(
                dir = %dir.display(),
                "the folder is not watched; changes there may not be told"
            );
        }
    }
    return read_entries(entries, dir, opened);
}

/// Remembers a path whose question failed:
/// among `unanswered` unless it is gone,
/// and also among `denied` when the system refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteFailure(error, path: string, opened: string, unanswered: string[], denied: string[]): void
/// ```
fn note_failure(
    error: &std::io::Error,
    path: &Path,
    opened: &Path,
    unanswered: &mut Vec<PathBuf>,
    denied: &mut Vec<PathBuf>,
) {
    // What:     `match value { A => ..., B => ... }` picks the branch of the case the value is; `{}` does nothing.
    // Why:      Each of the three is remembered differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (whatAFailureSays(error, path, opened)) { ... }
    // ```
    match what_a_failure_says(error, path, opened) {
        Failure::Gone => {}
        Failure::Silent => unanswered.push(path.to_path_buf()),
        Failure::Denied => {
            unanswered.push(path.to_path_buf());
            denied.push(path.to_path_buf());
        }
    }
}

/// What one opened folder's entries told.
/// `impl Iterator<Item = ...>` takes anything that hands out entries one by one,
/// so a test can hand out a failure in the middle,
/// which no real folder does on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEntries(entries: Iterable<DirEntry | Error>, dir: string, opened: string): FolderRead
/// ```
pub(crate) fn read_entries(
    entries: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>,
    dir: &Path,
    opened: &Path,
) -> FolderRead {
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
    // Set once the reading of the entries failed: the listing is then not the whole folder.
    let mut broke_off: bool = false;
    // Whether the folder held anything at all, audio or not.
    let mut held_something: bool = false;
    let mut unanswered: Vec<PathBuf> = Vec::new();
    let mut denied: Vec<PathBuf> = Vec::new();
    for result in entries {
        // What:     `match result { Ok(entry) => entry, Err(error) => { ...; continue; } }` takes the entry out of a
        //           successful read; a failed one is logged, remembered and skipped with `continue`.
        // Why:      A listing that fails in the middle must not pass for a whole one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entry; try { entry = result(); } catch (error) { log(error); brokeOff = true; continue; }
        // ```
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(dir = %dir.display(), error = %error, "the listing of a folder broke off");
                broke_off = true;
                continue;
            }
        };
        held_something = true;
        let path: PathBuf = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                tracing::warn!(path = %path.display(), error = %error, "cannot read the type of an entry");
                // A trash folder holds no tracks, so nothing about it is remembered either.
                if !path
                    .file_name()
                    .is_some_and(crate::trash_folders::is_trash_folder_name)
                {
                    note_failure(&error, &path, opened, &mut unanswered, &mut denied);
                }
                continue;
            }
        };
        // A directory entry already says whether it is a regular file, so only a symlink needs the extra `stat`
        // that `Path::is_file` makes; on a cold disk cache that call cost about a hundred microseconds per file.
        if file_type.is_dir() {
            // What:     `if let Some(name) = .. && (..)` runs the block when the path ends in a name and that name is the
            //           cache folder's or a trash folder's. `||` is "or".
            // Why:      Neither holds tracks: one is the player's own, the other holds what was deleted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (name === CACHE_FOLDER_NAME || isTrashFolderName(name)) continue;
            // ```
            if let Some(name) = path.file_name()
                && (name == crate::music_folder_cache::CACHE_FOLDER_NAME
                    || crate::trash_folders::is_trash_folder_name(name))
            {
                continue;
            }
            subdirs.push(path);
        } else if is_audio_file(&path) && (file_type.is_file() || file_type.is_symlink()) {
            // What:     Read the file's metadata once; a symlink follows its target while a regular file uses the
            //           directory entry's own metadata.
            // Why:      The cache listing needs size and times, and a link counts only while it leads to a file.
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
            // What:     `if let Err(error) = &metadata` runs the block only for a failed read and lends the failure;
            //           `&` keeps `metadata` usable afterwards.
            // Why:      A file that did not answer must be told apart from one that is not there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!meta.ok) noteFailure(meta.error, path, opened, unanswered, denied);
            // ```
            if let Err(error) = &metadata {
                tracing::warn!(path = %path.display(), error = %error, "a listed file could not be asked about");
                note_failure(error, &path, opened, &mut unanswered, &mut denied);
            }
            // A link that leads nowhere, to a folder or to silence is no file of this walk.
            if file_type.is_symlink() && !matches!(&metadata, Ok(target) if target.is_file()) {
                continue;
            }
            #[cfg(test)]
            LISTED_METADATA.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
                let btime_ns: Option<i128> =
                    meta.created().ok().map(crate::peakcache::system_time_ns);
                metadata_by_path.insert(path.clone(), (meta.len(), mtime_ns, btime_ns));
            }
            files.push(path);
        }
    }
    sort_paths_naturally(&mut files);
    sort_paths_naturally(&mut subdirs);
    // What:     Build the metadata-bearing entry list in the same sorted path order.
    // Why:      Clusters and locks need only files with known size and times,
    //           while the queue keeps every audio path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entriesWithMeta = files.flatMap((path) => meta.has(path) ? [{ path, ...meta.get(path) }] : []);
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
    // An opened folder with nothing at all in it is what a mount point looks like after its drive went.
    if broke_off || (dir == opened && !held_something) {
        unanswered.push(dir.to_path_buf());
    }
    // What:     `Some(ScannedFolder { ... })` wraps the value in the "there is one" case of `Option`.
    // Why:      The folder was opened and read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { folder: { paths, entries, subdirs }, unanswered };
    // ```
    return FolderRead {
        folder: Some(ScannedFolder {
            paths: files,
            entries: folder_entries,
            subdirs,
        }),
        unanswered,
        denied,
    };
}

//! What the paths named from outside (the command line) come to:
//! one folder to open and one song to select in it (D171).
//! Runs on the thread that waits for a folder,
//! because a drive may take long to answer or not answer at all.

/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The named paths are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each path is moved to the thread that asks about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `Arc` is a shared,
///     counted handle to one value,
///     usable from several threads (its sibling `Rc` is for one thread).
/// Why:
///     Each asking thread needs the function that asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Import the channel the tests use through this module's wildcard import.
/// What:
///     `mpsc` is the standard library's channel between threads.
/// Why:
///     the sidecar tests build a channel from the names this module exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Worker's postMessage.
/// ```
#[cfg(test)]
use std::sync::mpsc;

/// What:
///     `Duration` is a length of time.
/// Why:
///     Silent drives are waited for only so long when others have answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     `Looked` is what one look for a folder found;
///     `SILENCE_WORTH_TELLING` is how long the window waits before it says a drive is silent.
/// Why:
///     This is one such look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Looked, SILENCE_WORTH_TELLING } from './waiting_for_a_folder';
/// ```
use crate::waiting_for_a_folder::{
    Looked,
    SILENCE_WORTH_TELLING,
};

/// How long the other drives are waited for once something named has answered.
/// Below `SILENCE_WORTH_TELLING`,
/// so the window does not call a folder silent and then open it.
const WAIT_FOR_THE_OTHERS: Duration =
    Duration::from_millis(SILENCE_WORTH_TELLING.as_millis() as u64 * 3 / 4);

/// What:
///     `enum` is a value that is exactly one of these cases,
///     like a TS union of string literals.
/// Why:
///     What a named path is decides what it adds to the opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = 'folder' | 'song' | 'otherFile' | 'denied' | 'missing';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A folder.
    Folder,
    /// A file the player lists.
    Song,
    /// A file it does not.
    OtherFile,
    /// The system refuses to say.
    Denied,
    /// Not there,
    /// or neither a file nor a folder.
    Missing,
}

/// The function that asks a drive what a path is;
/// tests put a drive that does not answer in its place.
/// What:
///     `dyn Fn(&Path) -> Kind + Send + Sync` is "any function of this shape that may be called from several threads".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ask = (path: string) => Kind;
/// ```
pub(crate) type Ask = Arc<dyn Fn(&Path) -> Kind + Send + Sync>;

/// What:
///     `HowToLook` holds the mount points,
///     the way of asking and the wait a test lends the look.
/// Why:
///     Tests play two drives with the same stand-in the named-paths and common-folder tests use,
///     without mounting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowToLook = { mountPoints: string[]; ask: (path: string) => Kind; waitMs: number };
/// ```
#[cfg(test)]
#[derive(Clone)]
pub(crate) struct HowToLook {
    /// The mount points that make two folders different drives.
    pub(crate) mount_points: Vec<PathBuf>,
    /// The function that answers what a path is.
    pub(crate) ask: Ask,
    /// How long the others are waited for after an answer.
    pub(crate) wait: Duration,
}

/// Ask the drive what `path` is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(path: string): Kind
/// ```
pub(crate) fn kind_of(path: &Path) -> Kind {
    // `match` on a `Result`: `Ok(value)` on success, `Err(error)` on failure, in place of try/catch.
    let found: std::fs::Metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            // A permission the system refuses (macOS privacy folders) is told as such, not as a folder that is away.
            tracing::debug!(?error, path = %path.display(), "the named path does not answer");
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                return Kind::Denied;
            }
            return Kind::Missing;
        }
    };
    if found.is_dir() {
        return Kind::Folder;
    }
    if !found.is_file() {
        return Kind::Missing;
    }
    if crate::playback::is_audio_file(path) {
        return Kind::Song;
    }
    return Kind::OtherFile;
}

/// Whether any named path is a song the document portal lent the player.
/// What:
///     `paths: &[PathBuf]` is a borrowed list of named paths and `runtime_dir: Option<&Path>` is
///     `$XDG_RUNTIME_DIR` when the system names one.
/// Why:
///     A lent song is one file directly below its own document's folder,
///     and has no real folder of its own,
///     so an opening that names one is a list of opened songs,
/// never a folder (D171).
///     A folder chosen in the file dialog is a document directory:
///     its own name and every song below it have another part under that document id,
///     and it stays an ordinary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasLentSong(paths: string[], runtimeDir: string | undefined): boolean {
///   if (runtimeDir === undefined) return false;
///   const docFolder = path.join(runtimeDir, 'doc');
///   return paths.some((one) => {
///     const relative = path.relative(docFolder, one);
///     const parts = relative.split(path.sep);
///     return parts.length === 2 && isAudioFile(one);
///   });
/// }
/// ```
pub fn has_lent_song(
    paths: &[PathBuf],
    runtime_dir: Option<&Path>,
) -> bool {
    // What:     `let Some(..) = .. else` takes the runtime folder out, or returns "no lent song" when absent.
    // Why:      Without `$XDG_RUNTIME_DIR` there is no document portal mount for a path to lie below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (runtimeDir === undefined) return false;
    // ```
    let Some(runtime) = runtime_dir else {
        return false;
    };
    // What:     `runtime.join("doc")` builds the document portal's folder under the runtime folder.
    // Why:      The portal mounts each lent song below that folder under an id of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const docFolder = path.join(runtimeDir, 'doc');
    // ```
    let doc_folder: PathBuf = runtime.join("doc");
    for path in paths {
        // What:     `strip_prefix` gives the part below the doc folder, or `Err` when the path is not below it.
        // Why:      Only a path inside the mount has a document id as its first part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const below = relative(docFolder, one);
        // ```
        let Ok(below) = path.strip_prefix(&doc_folder) else {
            continue;
        };
        // What:     `components().count()` counts the parts of that path; 2 means `<document id>/<file>`.
        // Why:      A chosen folder has `<document id>/<folder>/<song>` or its own folder path, never one file of a song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isOneFileUnderItsDocument = below.components().count() === 2;
        // ```
        let is_one_file_under_its_document: bool = below.components().count() == 2;
        // What:     `crate::playback::is_audio_file(path)` asks whether the file name has an audio extension.
        // Why:      A chosen folder's own name may have two parts below doc too, and is not a lent song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isOneFileUnderItsDocument && isAudioFile(one)) return true;
        // ```
        if is_one_file_under_its_document && crate::playback::is_audio_file(path) {
            return true;
        }
    }
    return false;
}

/// The named paths made absolute,
/// each once,
/// in the order they were named.
/// A path with `..` is resolved by the system,
/// which may ask the drive;
/// every other one is completed from the working folder by its text alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const eachOnce = (paths: string[]): string[] => [...new Set(paths.map((path) => resolve(path)))];
/// ```
fn each_once(paths: &[PathBuf]) -> Vec<PathBuf> {
    // `HashSet` is TS's `Set`; `insert` answers whether the value was new.
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    let mut kept: Vec<PathBuf> = Vec::new();
    for path in paths {
        // `match` takes the completed path on `Ok`; on `Err` the path is kept as it was named.
        // Only an empty path cannot be completed; it is asked about as it is.
        let whole: PathBuf = match std::path::absolute(path) {
            Ok(completed) => completed,
            Err(_) => path.clone(),
        };
        // `clone()` makes a second owned copy: one for the set, one for the list.
        if seen.insert(whole.clone()) {
            kept.push(whole);
        }
    }
    return kept;
}

/// Resolve a path that climbs with `..`,
/// which the folder rule cannot compare by names.
fn without_climbing(path: PathBuf) -> PathBuf {
    let mut climbs: bool = false;
    for part in path.components() {
        climbs = climbs || part == std::path::Component::ParentDir;
    }
    if !climbs {
        return path;
    }
    return std::fs::canonicalize(&path).unwrap_or(path);
}

/// The place of an answer in the order the paths were named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeNamed = ([place]: [number, string, Kind]): number => place;
/// ```
fn place_named(answer: &(usize, PathBuf, Kind)) -> usize {
    return answer.0;
}

/// Group paths by the drive that holds each,
/// keeping each drive's places in the order named.
/// What:
///     `drive_groups` answers a map from a drive (or `None` when no mount point fits) to the places of its paths.
/// Why:
///     named paths and opened songs both ask one thread per drive,
///     and one grouping rule keeps them the same without a second written copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driveGroups(paths: string[], mountPoints: string[]): Map<string | null, number[]>
/// ```
pub(crate) fn drive_groups(
    paths: &[PathBuf],
    mount_points: &[PathBuf],
) -> std::collections::BTreeMap<Option<PathBuf>, Vec<usize>> {
    // `BTreeMap` is a `Map` kept in key order; the key is the drive and the value the places on it.
    let mut by_drive: std::collections::BTreeMap<Option<PathBuf>, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (place, path) in paths.iter().enumerate() {
        let drive: Option<PathBuf> =
            monochromatic_common_folder::drive_of(path, mount_points).map(Path::to_path_buf);
        // `entry(..).or_default()` is "the list under this key, made empty first if absent".
        by_drive.entry(drive).or_default().push(place);
    }
    return by_drive;
}

/// The mount points of this computer,
/// as the named-path look uses them.
/// Why:
///     one place names the machine's drives for every caller that groups paths by drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsHere(): string[]
/// ```
pub(crate) fn mount_points_here() -> Vec<PathBuf> {
    /// What:
    ///     `use` inside a function brings the trait's method `mounts` into reach there.
    /// Why:
    ///     The mount list is the one the drive's record is made from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Drives } from './drive_of_the_folder';
    /// ```
    use crate::drive_of_the_folder::Drives;
    let mut mount_points: Vec<PathBuf> = Vec::new();
    for volume in crate::drive_of_the_folder::ThisComputer.mounts() {
        mount_points.push(volume.mount_point);
    }
    return mount_points;
}

/// Declares the drive-asking and choosing module in the sibling file.
#[path = "named_paths_asking_and_choosing.rs"]
mod asking_and_choosing;
/// Import the per-drive asking and the answer choosing.
/// What:
///     `ask_each` asks one thread per drive;
///     `chosen_from` picks the folder and song from the answers.
/// Why:
///     the look assembles them beside the named-path kinds it also defines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askEach, chosenFrom } from "./named_paths_asking_and_choosing";
/// ```
use self::asking_and_choosing::{
    ask_each,
    chosen_from,
};

/// Look at the named paths with the given mount points,
/// way of asking and patience.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookWith(paths: string[], mountPoints: string[], ask: Ask, wait: number): Looked
/// ```
pub(crate) fn look_with(
    paths: &[PathBuf],
    mount_points: &[PathBuf],
    ask: &Ask,
    wait: Duration,
) -> Looked {
    return look_with_runtime_dir(
        paths,
        mount_points,
        ask,
        wait,
        runtime_dir_of_this_process().as_deref(),
    );
}

/// Look at the named paths with an explicit runtime folder,
/// so tests name the document portal's folder without changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookWithRuntimeDir(paths: string[], mountPoints: string[], ask: Ask,
///   wait: number, runtimeDir?: string): Looked
/// ```
fn look_with_runtime_dir(
    paths: &[PathBuf],
    mount_points: &[PathBuf],
    ask: &Ask,
    wait: Duration,
    runtime_dir: Option<&Path>,
) -> Looked {
    let (answers, unanswered) = ask_each(each_once(paths), mount_points, ask, wait);
    return chosen_from(&answers, &unanswered, mount_points, runtime_dir);
}

/// `$XDG_RUNTIME_DIR` as a path,
/// or nothing when the environment names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtimeDirOfThisProcess = (): string | undefined => process.env.XDG_RUNTIME_DIR;
/// ```
fn runtime_dir_of_this_process() -> Option<PathBuf> {
    return std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
}

/// Look at the named paths on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lookAtNamedPaths = (paths: string[]): Looked => lookWith(paths, mountPoints(), kindOf, WAIT);
/// ```
pub(crate) fn look_at_named_paths(paths: &[PathBuf]) -> Looked {
    let mount_points: Vec<PathBuf> = mount_points_here();
    // `as Ask` turns the plain function into the shared kind of function.
    return look_with(
        paths,
        &mount_points,
        &(Arc::new(kind_of) as Ask),
        WAIT_FOR_THE_OTHERS,
    );
}

/// Tests of what named paths come to.
#[cfg(test)]
#[path = "named_paths_tests.rs"]
mod tests;

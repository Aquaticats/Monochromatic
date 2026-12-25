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
///     `mpsc` is the standard library's channel:
///     many senders,
///     one receiver,
///     like a queue between threads.
/// Why:
///     The answers about several drives come back as each drive gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a Worker's postMessage.
/// ```
use std::sync::mpsc;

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

/// What:
///     `Duration` is a length of time and `Instant` a point on the clock that never goes back.
/// Why:
///     Silent drives are waited for only so long when others have answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and a number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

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
///     A lent song lives below the runtime folder's `doc` folder and has no real folder of its own,
///     so an opening that names one is a list of opened songs,
/// never a folder (D171).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasLentSong(paths: string[], runtimeDir: string | undefined): boolean {
///   if (runtimeDir === undefined) return false;
///   const docFolder = path.join(runtimeDir, 'doc');
///   return paths.some((one) => one.startsWith(docFolder + path.sep) && one !== docFolder);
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
        // What:     `starts_with` compares whole path components;
        //           `path.as_path() != doc_folder.as_path()` excludes the folder itself.
        // Why:      `documents` and `doc-other` are different names, and only a path strictly below `doc` is lent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (one.startsWith(docFolder) && one !== docFolder) return true;
        // ```
        if path.starts_with(&doc_folder) && path.as_path() != doc_folder.as_path() {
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

/// What:
///     Asks about every path and gives back `(path, kind)` for those that answered,
///     in the order they were named.
///     One thread for each drive,
///     so a drive that does not answer holds back only its own paths.
///     `std::thread::spawn(move || …)` starts a thread that takes ownership of what it uses.
/// Why:
///     Songs on a working drive open although another drive is silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askEach(paths: string[], mountPoints: string[], ask: Ask): Promise<Array<[string, Kind]>>
/// ```
fn ask_each(
    paths: Vec<PathBuf>,
    mount_points: &[PathBuf],
    ask: &Ask,
    wait: Duration,
) -> (Vec<(usize, PathBuf, Kind)>, Vec<(usize, PathBuf)>) {
    let count: usize = paths.len();
    // Every named path by its place, so the ones a silent drive did not answer can be told.
    let every: Vec<PathBuf> = paths.clone();
    let (send, receive) = mpsc::channel::<(usize, PathBuf, Kind)>();
    for (_drive, places) in drive_groups(&paths, mount_points) {
        let mut on_it: Vec<(usize, PathBuf)> = Vec::with_capacity(places.len());
        for place in places {
            on_it.push((place, paths[place].clone()));
        }
        let answers = send.clone();
        let asked = Arc::clone(ask);
        std::thread::spawn(move || {
            // What:     `StoredNames::new()` keeps the last parent folder's answer while the songs on this
            //           drive are asked.
            // Why:      The songs of one folder name the same parent, and on a distant share each part asked
            //           costs a round trip.
            // In TS you'd write (pseudocode):
            // ```ts
            // const names = new StoredNames();
            // ```
            let mut names: monochromatic_disk_stored_names::StoredNames =
                monochromatic_disk_stored_names::StoredNames::new();
            for (place, path) in on_it {
                let whole: PathBuf = without_climbing(path);
                // What:     `names.stored_names(&whole)` gives each path part the spelling its folder stores,
                //           once, before the drive is asked about it.
                // Why:      Finder may spell a letter in another normalization than the disk stores,
                //           and a folder listing compares the bytes it got from the disk.
                // In TS you'd write (pseudocode):
                // ```ts
                // whole = names.storedNames(whole);
                // ```
                let stored: PathBuf = names.stored_names(&whole);
                let kind: Kind = asked(&stored);
                // A receiver that stopped listening is no failure: the opening went on without this drive.
                if answers.send((place, stored, kind)).is_err() {
                    return;
                }
            }
        });
    }
    // Only the threads hold senders now, so the channel ends when the last of them is done.
    drop(send);
    let until: Instant = Instant::now() + wait;
    let mut heard: Vec<(usize, PathBuf, Kind)> = Vec::with_capacity(count);
    let mut something: bool = false;
    while heard.len() < count {
        // With nothing to open yet there is nothing to go on with, so the wait has no end of its own.
        let next = if something {
            receive
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
        } else {
            receive.recv().ok()
        };
        // `let ... else` takes the value out or leaves the loop.
        let Some(answer) = next else {
            break;
        };
        something = something || matches!(answer.2, Kind::Folder | Kind::Song);
        heard.push(answer);
    }
    heard.sort_by_key(place_named);
    // Which named places answered, so the silent ones can be named too.
    let mut answered_place: Vec<bool> = vec![false; count];
    for (place, _path, _kind) in &heard {
        if let Some(seen) = answered_place.get_mut(*place) {
            *seen = true;
        }
    }
    let mut unanswered: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path) in every.into_iter().enumerate() {
        if !answered_place.get(place).copied().unwrap_or(true) {
            unanswered.push((place, path));
        }
    }
    return (heard, unanswered);
}

/// The folder to open and the song to select for what answered.
/// Only songs and folders count;
/// a file that is no song counts when nothing else was named,
/// and then opens its folder with nothing selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chosenFrom(answers: Array<[string, Kind]>, mountPoints: string[]): Looked
/// ```
fn chosen_from(
    answers: &[(usize, PathBuf, Kind)],
    unanswered: &[(usize, PathBuf)],
    mount_points: &[PathBuf],
    runtime_dir: Option<&Path>,
) -> Looked {
    let mut named: Vec<monochromatic_common_folder::Named> = Vec::new();
    // The songs that answered, with their named places, for a virtual folder.
    let mut songs: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path, kind) in answers {
        if matches!(kind, Kind::Folder | Kind::Song) {
            named.push(monochromatic_common_folder::Named {
                path,
                is_folder: *kind == Kind::Folder,
            });
            if *kind == Kind::Song {
                // `clone()` makes the owned path the list keeps.
                songs.push((*place, path.clone()));
            }
        }
    }
    // A file that is no song is taken only when nothing else was named.
    let mut only_other_file: bool = false;
    if named.is_empty() {
        only_other_file = true;
        // The first file that is no song is taken, and `break` leaves the loop there.
        for (_place, path, kind) in answers {
            if *kind == Kind::OtherFile {
                named.push(monochromatic_common_folder::Named {
                    path,
                    is_folder: false,
                });
                break;
            }
        }
    }
    let Some(first) = named.first().copied() else {
        for (_place, _path, kind) in answers {
            if *kind == Kind::Denied {
                return Looked::Denied;
            }
        }
        return Looked::Away;
    };
    // A path a silent drive did not answer, whose file name is a song's, counts at its named place.
    let mut late_songs: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path) in unanswered {
        if crate::playback::is_audio_file(path) {
            late_songs.push((*place, path.clone()));
        }
    }
    let mut counted: Vec<monochromatic_common_folder::Named> = named.clone();
    for (_place, path) in &late_songs {
        counted.push(monochromatic_common_folder::Named {
            path,
            is_folder: false,
        });
    }
    let shared_by_all: Option<PathBuf> = monochromatic_common_folder::common_folder(&counted, mount_points);
    let mut named_a_folder: bool = false;
    for entry in &named {
        named_a_folder = named_a_folder || entry.is_folder;
    }
    // Every path named, answered or not, so a lent song forces the list whatever else was named.
    let mut named_paths: Vec<PathBuf> = Vec::with_capacity(answers.len() + unanswered.len());
    for (_place, path, _kind) in answers {
        named_paths.push(path.clone());
    }
    for (_place, path) in unanswered {
        named_paths.push(path.clone());
    }
    let lent_song_named: bool = has_lent_song(&named_paths, runtime_dir);
    if (lent_song_named || (shared_by_all.is_none() && !only_other_file && !named_a_folder)) && !songs.is_empty() {
        // Songs on different drives or any lent song leave no folder that means them together,
        // so the list itself is the source.
        // The first song that answered is selected; a silent drive's song keeps its named place.
        let select: PathBuf = match songs.first() {
            Some((_place, path)) => path.clone(),
            None => first.path.to_path_buf(),
        };
        songs.extend(late_songs);
        // Each song's place comes first in its pair and stands once, so this is the order they were named in.
        songs.sort();
        let mut all: Vec<PathBuf> = Vec::with_capacity(songs.len());
        for (_place, path) in songs {
            all.push(path);
        }
        return Looked::OpenedSongs {
            songs: all,
            select: Some(select),
        };
    }
    // Where a folder is named, a silent drive's song makes no list, so it does not take the folders apart either.
    let common: Option<PathBuf> = match shared_by_all {
        Some(folder) => Some(folder),
        None => monochromatic_common_folder::common_folder(&named, mount_points),
    };
    let root: PathBuf = match common {
        Some(folder) => folder,
        None if first.is_folder => first.path.to_path_buf(),
        None => first.path.parent().unwrap_or(first.path).to_path_buf(),
    };
    if monochromatic_drive_answer::system_denies_listing(&root) {
        return Looked::Denied;
    }
    // The first song named that lies in the opened folder; a file that is no song is never in its list.
    let mut select: Option<PathBuf> = None;
    for entry in &named {
        if !entry.is_folder && entry.path.starts_with(&root) {
            select = Some(entry.path.to_path_buf());
            break;
        }
    }
    return Looked::Found {
        root,
        select,
    };
}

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

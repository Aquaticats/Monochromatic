//! What the player remembers about the drive that holds its music folder,
//! and how it tells that drive from another one
//!
//! A path alone does not say which drive lies under it:
//! a drive comes back under another path or letter,
//! and another drive takes the path the first one had.
//! Beside the path the player keeps,
//! in its own folder on this computer:
//! the drive's identity (`monochromatic-fs-id`) with whether it lasts over a restart,
//! the folder's place below the drive's mount point,
//! and a random mark that also lies in the hidden folder in the music folder.
//! The identity never goes into the music folder,
//! and the mark says nothing about the person.
//! Nothing here runs on the window's or the engine's thread,
//! except reading and writing the record in the player's own folder.

/// Import the hidden folder's name.
/// What:
///     A constant of this crate:
/// the name of the folder the player writes beside the music.
/// Why:
///     The mark lies in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CACHE_FOLDER_NAME } from './music_folder_cache.ts';
/// ```
use crate::music_folder_cache::CACHE_FOLDER_NAME;

/// Import the trait that turns the record into text.
/// What:
///     `serde` is the most used Rust library for reading and writing data formats;
///     `Serialize` is its trait for types that can be written.
/// Why:
///     The record is saved as JSON,
/// like the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify.
/// ```
use serde::Serialize;

/// Import the trait that reads the record back.
/// What:
///     `Deserialize` is `serde`'s trait for types that can be read.
/// Why:
///     The record is read at a start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse.
/// ```
use serde::Deserialize;

/// One mounted volume and the choice of the one that holds a path,
/// from the package `mounted-volumes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountedVolume, volumeHolding } from 'mounted-volumes';
/// ```
use monochromatic_mounted_volumes::a_mounted_volume::MountedVolume;
/// The choice of the volume a path lies on,
/// from the same package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeHolding } from 'mounted-volumes';
/// ```
use monochromatic_mounted_volumes::volume_holding;
/// Import the path types.
/// What:
///     `Path` is a borrowed file path.
/// Why:
///     Functions here only look at the paths they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// Import the owned path.
/// What:
///     `PathBuf` is a path that owns its bytes.
/// Why:
///     The record and the answers keep paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the counter shared between threads.
/// What:
///     `AtomicU64` is a whole number several threads may change without a lock.
/// Why:
///     Only the newest open may write what it learned about its drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let newest = 0;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory ordering of an atomic operation.
/// What:
///     `Ordering` says how strictly one thread's writes are seen by others.
/// Why:
///     The counter alone carries no other data,
/// so the loosest ordering does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, nothing to order.
/// ```
use std::sync::atomic::Ordering;

/// Import the clock length type.
/// What:
///     `Duration` is a length of time.
/// Why:
///     Questions to volumes have a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Milliseconds = number;
/// ```
use std::time::Duration;

/// The file in the hidden folder that holds the mark of a library.
pub(crate) const MARK_FILE_NAME: &str = "library-mark";

/// The file in the player's own folder that holds the record.
pub(crate) const RECORD_FILE_NAME: &str = "drive-of-the-music-folder.json";

/// How many characters a mark has:
/// 16 random bytes written as hex digits.
const MARK_LENGTH: usize = 32;

/// How long the list of mounted volumes may take,
/// which only Windows asks its volumes for.
/// The example of `monochromatic-mounted-volumes` uses this length;
/// it was not measured here.
const MOUNT_LIST_DEADLINE: Duration = Duration::from_secs(2);

/// How long the search for a volume by its identity may take,
/// which runs on the looking thread only.
/// The example of `monochromatic-fs-id` uses this length;
/// it was not measured here.
const SEARCH_DEADLINE: Duration = Duration::from_secs(10);

/// Numbers the openings,
/// and is raised when a folder is followed to another path,
/// so that only the newest may write the record.
static NEWEST_OPEN: AtomicU64 = AtomicU64::new(0);

/// Give an opening its number,
/// before anything asks its drive.
/// Every number given before is overtaken by it,
/// and whoever holds one writes no record any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numberThisOpening = (): number => ++newest;
/// ```
pub(crate) fn number_this_opening() -> u64 {
    // What:     `fetch_add` adds one and gives the number before.
    // Why:      A later open makes this one's answer stale.
    // In TS you'd write (pseudocode):
    // ```ts
    // return ++newest;
    // ```
    return NEWEST_OPEN.fetch_add(1, Ordering::Relaxed) + 1;
}

/// Whether no opening or follow came after `number`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNewestOpening = (number: number): boolean => newest === number;
/// ```
fn is_newest_opening(number: u64) -> bool {
    return NEWEST_OPEN.load(Ordering::Relaxed) == number;
}

/// What the player remembers about the drive of one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Remembered = { folder: string; identity?: string; identityLasts: boolean; belowMount?: string; mark?: string };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Remembered {
    /// The path the folder was opened under;
    /// a record about another path says nothing.
    pub(crate) folder: PathBuf,
    /// The drive's identity as `fs-id` writes it,
    /// when it could be had.
    pub(crate) identity: Option<String>,
    /// Whether that identity survives a restart;
    /// one that does not is never compared.
    pub(crate) identity_lasts: bool,
    /// The folder's place below the drive's mount point.
    pub(crate) below_mount: Option<PathBuf>,
    /// The mark in the hidden folder,
    /// when one could be read or written.
    pub(crate) mark: Option<String>,
}

/// Methods of the record.
impl Remembered {
    /// The identity to compare,
    /// which is only one that lasts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastingIdentity(): string | undefined
    /// ```
    pub(crate) fn lasting_identity(&self) -> Option<&str> {
        if !self.identity_lasts {
            // What:     `None` is the absent value of an `Option`.
            // Why:      A number of the running system may belong to another drive after a restart.
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // `as_deref()` lends the text inside the `Option` without copying it.
        return self.identity.as_deref();
    }
}

/// The questions about drives,
/// so that tests can play the drives of all three systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Drives { identityOf; whatIsMounted; mounts; mountedWith }
/// ```
pub(crate) trait Drives: Send + Sync {
    /// The identity of the drive holding a folder,
    /// and whether it lasts.
    /// May start programs of the system and wait for the drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// identityOf(folder: string): [identity: string, lasts: boolean] | undefined
    /// ```
    fn identity_of(
        &self,
        folder: &Path,
    ) -> Option<(String, bool)>;

    /// A text that changes when something is mounted or taken away,
    /// got without asking any volume.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whatIsMounted(): Uint8Array
    /// ```
    fn what_is_mounted(&self) -> Vec<u8>;

    /// Every mounted volume.
    /// Windows asks each volume for this list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mounts(): MountedVolume[]
    /// ```
    fn mounts(&self) -> Vec<MountedVolume>;

    /// The mount points of the volumes with this identity,
    /// none when the question fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mountedWith(identity: string): string[]
    /// ```
    fn mounted_with(
        &self,
        identity: &str,
    ) -> Vec<PathBuf>;
}

/// The drives of the computer the player runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThisComputer implements Drives {}
/// ```
pub(crate) struct ThisComputer;

/// The real answers.
impl Drives for ThisComputer {
    /// Ask `monochromatic-fs-id`,
    /// which may start a program of the system.
    fn identity_of(
        &self,
        folder: &Path,
    ) -> Option<(String, bool)> {
        // What:     `match` picks by the outcome; `Ok` carries the answer and `Err` the failure.
        // Why:      Without an identity the mark alone recognizes the folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const r = resolveFsId(folder); return [r.value, r.isStable]; } catch (error) { log(error); }
        // ```
        match monochromatic_fs_id::resolve_fs_id(folder) {
            // `.to_string()` writes the identity as its text.
            Ok(resolution) => return Some((resolution.value.to_string(), resolution.is_stable())),
            Err(error) => {
                tracing::warn!(?error, folder = %folder.display(), "the drive of the folder has no identity");
                return None;
            }
        }
    }

    /// Read what is mounted,
    /// asking no volume.
    fn what_is_mounted(&self) -> Vec<u8> {
        match monochromatic_mounted_volumes::what_is_mounted() {
            Ok(mounted) => return mounted,
            Err(error) => {
                tracing::warn!(?error, "what is mounted cannot be read");
                // `Vec::new()` is an empty growable list.
                return Vec::new();
            }
        }
    }

    /// Read the system's list of mounted volumes.
    fn mounts(&self) -> Vec<MountedVolume> {
        match monochromatic_mounted_volumes::mounted_volumes(MOUNT_LIST_DEADLINE) {
            Ok(volumes) => return volumes,
            Err(error) => {
                tracing::warn!(?error, "the mounted volumes cannot be listed");
                return Vec::new();
            }
        }
    }

    /// Ask `monochromatic-fs-id` where the volume with this identity is mounted now.
    fn mounted_with(
        &self,
        identity: &str,
    ) -> Vec<PathBuf> {
        // What:     `parse::<FsId>()` reads stored text back, `<..>` naming the type wanted.
        // Why:      A record that is not an identity finds nothing, whenever it is asked.
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = FsId.parse(identity);
        // ```
        let Ok(id) = identity.parse::<monochromatic_fs_id::FsId>() else {
            return Vec::new();
        };
        match monochromatic_fs_id::mount_points_of(&id, SEARCH_DEADLINE) {
            Ok(answer) => {
                if answer.found.is_empty() && !answer.unanswered.is_empty() {
                    tracing::warn!(unanswered = ?answer.unanswered, "a volume did not say which it is");
                }
                return answer.found;
            }
            Err(error) => {
                tracing::warn!(?error, "the saved drive cannot be searched for");
                return Vec::new();
            }
        }
    }
}

/// Read the mark in one hidden folder.
/// A file that does not hold a whole mark counts as none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMark(cacheFolder: string): string | undefined
/// ```
pub(crate) fn read_mark(cache_folder: &Path) -> Option<String> {
    // What:     `.ok()?` turns a failure into `None` and leaves the function.
    // Why:      A folder without the file has no mark.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { text = readFileSync(join(cacheFolder, 'library-mark'), 'utf8'); } catch { return undefined; }
    // ```
    let text: String = std::fs::read_to_string(cache_folder.join(MARK_FILE_NAME)).ok()?;
    // What:     `.trim()` drops the line end; `.bytes()` walks the text's bytes, each asked whether it is a hex digit.
    // Why:      A torn write must not pass for a mark.
    // In TS you'd write (pseudocode):
    // ```ts
    // return /^[0-9a-f]{32}$/.test(text.trim()) ? text.trim() : undefined;
    // ```
    let mark: &str = text.trim();
    if mark.len() != MARK_LENGTH {
        return None;
    }
    for byte in mark.bytes() {
        if !byte.is_ascii_hexdigit() {
            return None;
        }
    }
    // `Some(...)` is the present value of an `Option`; `.to_owned()` copies the text.
    return Some(mark.to_owned());
}

/// Make a new random mark:
/// 32 hex digits.
/// The randomness is the standard library's hasher seed,
/// which comes from the operating system,
/// so no time,
/// name or number of this computer goes into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newMark = (): string => randomBytes(16).toString('hex');
/// ```
fn new_mark() -> String {
    // What:     `use` inside a function imports for this function only.
    //           `RandomState` is a hasher seeded at random; `BuildHasher` gives it `hash_one`.
    // Why:      It is random without another library.
    // In TS you'd write (pseudocode):
    // ```ts
    // import { randomBytes } from 'node:crypto';
    // ```
    /// Imports for making a mark only.
    use std::hash::{
        BuildHasher,
        RandomState,
    };
    let first: u64 = RandomState::new().hash_one(0_u8);
    let second: u64 = RandomState::new().hash_one(1_u8);
    // `{:016x}` writes a number as 16 hex digits with leading zeros.
    return format!("{first:016x}{second:016x}");
}

/// Give the mark of a library,
/// writing one when it has none.
/// `None` when the folder cannot be written.
/// The file is not forced to the disk:
/// a mark that is lost or torn is written anew at the next open,
/// and a folder whose mark is gone opens all the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureMark(cacheFolder: string): string | undefined
/// ```
pub(crate) fn ensure_mark(cache_folder: &Path) -> Option<String> {
    // `if let Some(x) = ...` runs the block when there is a value.
    if let Some(mark) = read_mark(cache_folder) {
        return Some(mark);
    }
    // What:     `create_dir` makes one folder, never its parents.
    // Why:      A music folder that is gone must not be made again.
    // Gotcha:   An existing folder is an error here, which the next step does not care about.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(cacheFolder); } catch (error) { if (error.code !== 'EEXIST') return undefined; }
    // ```
    if let Err(error) = std::fs::create_dir(cache_folder)
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        tracing::debug!(?error, folder = %cache_folder.display(), "no mark: the folder cannot be written");
        return None;
    }
    let mark: String = new_mark();
    if let Err(error) = write_new_mark(&cache_folder.join(MARK_FILE_NAME), &mark) {
        tracing::debug!(?error, folder = %cache_folder.display(), "the mark was not written as new");
        // What:     `?` after an `Option` leaves with `None` when there is no value.
        // Why:      Another start may have written the mark first; its mark is the library's.
        // In TS you'd write (pseudocode):
        // ```ts
        // return readMark(cacheFolder);
        // ```
        if let Some(theirs) = read_mark(cache_folder) {
            return Some(theirs);
        }
        // A file that holds no whole mark is replaced by one written like a new one, with a line end.
        let line: String = format!("{mark}\n");
        if let Err(replacing) =
            crate::session::replace_file(&cache_folder.join(MARK_FILE_NAME), line.as_bytes())
        {
            tracing::debug!(error = ?replacing, "no mark: the folder cannot be written");
            return None;
        }
    }
    return Some(mark);
}

/// Write a mark into a file that does not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNewMark(file: string, mark: string): void // throws when the file exists
/// ```
fn write_new_mark(
    file: &Path,
    mark: &str,
) -> std::io::Result<()> {
    // `Write` gives an open file its writing methods.
    /// Gives an open file its writing methods.
    use std::io::Write;
    // What:     `create_new(true)` opens only a file that does not exist; `?` returns the failure.
    // Why:      Two starts must not silently replace each other's mark.
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(file, 'wx');
    // ```
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)?;
    writeln!(handle, "{mark}")?;
    // Not forced to the disk: a mark that is lost or torn is written anew at the next open,
    // and a folder whose mark is gone opens all the same.
    return Ok(());
}

/// Whether this folder,
/// or a folder above it,
/// carries this mark in its hidden folder.
/// The folder's own is read first,
/// so the usual answer costs one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carries = (folder: string, mark: string): boolean => ancestors(folder).some((a) => readMark(a) === mark);
/// ```
pub(crate) fn carries(
    folder: &Path,
    mark: &str,
) -> bool {
    for ancestor in folder.ancestors() {
        // `.as_deref() == Some(mark)` compares the text inside the `Option`.
        if read_mark(&ancestor.join(CACHE_FOLDER_NAME)).as_deref() == Some(mark) {
            return true;
        }
    }
    return false;
}

/// Read the record,
/// when it speaks of `folder`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberedFor(appFolder: string, folder: string): Remembered | undefined
/// ```
pub(crate) fn remembered_for(
    app_folder: &Path,
    folder: &Path,
) -> Option<Remembered> {
    let text: String = std::fs::read_to_string(app_folder.join(RECORD_FILE_NAME)).ok()?;
    let record: Remembered = match serde_json::from_str(&text) {
        Ok(record) => record,
        Err(error) => {
            tracing::warn!(
                ?error,
                "the record of the music folder's drive cannot be read"
            );
            return None;
        }
    };
    if record.folder != folder {
        return None;
    }
    return Some(record);
}

/// Save the record in the player's own folder.
/// A failure is told and costs only the recognizing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function store(appFolder: string, record: Remembered): void
/// ```
pub(crate) fn store(
    app_folder: &Path,
    record: &Remembered,
) {
    if let Err(error) = write_record(app_folder, record) {
        tracing::warn!(
            ?error,
            "the drive of the music folder could not be remembered"
        );
    }
}

/// Write the record's text into the player's own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecord(appFolder: string, record: Remembered): void // throws
/// ```
fn write_record(
    app_folder: &Path,
    record: &Remembered,
) -> std::io::Result<()> {
    // What:     `?` returns a failure from this function at once.
    // Why:      Nothing can be written into a folder that cannot be made.
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(appFolder, { recursive: true });
    // ```
    std::fs::create_dir_all(app_folder)?;
    // `map_err` turns `serde`'s failure into the file kind, so one type carries both.
    let text: String = serde_json::to_string_pretty(record).map_err(std::io::Error::other)?;
    return crate::session::replace_file(&app_folder.join(RECORD_FILE_NAME), text.as_bytes());
}

/// A volume mounted at `point`,
/// as a test plays a drive:
/// no system numbers,
/// so the longest mount point holds a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountedAt(point: string): MountedVolume
/// ```
#[cfg(test)]
pub(crate) fn mounted_at(point: &Path) -> MountedVolume {
    /// The details a Windows volume has,
    /// which hold no system numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { SystemDetails, WindowsMount, WindowsMountKind } from 'mounted-volumes';
    /// ```
    use monochromatic_mounted_volumes::a_mounted_volume::{
        SystemDetails,
        WindowsMount,
        WindowsMountKind,
    };
    return MountedVolume {
        mount_point: point.to_path_buf(),
        source: std::ffi::OsString::new(),
        file_system: None,
        options: Vec::new(),
        read_only: None,
        details: SystemDetails::Windows(WindowsMount {
            kind: WindowsMountKind::LocalVolume,
            volume_serial: None,
        }),
        silence: None,
    };
}

/// The path a volume is mounted at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointOf(volume: MountedVolume): string
/// ```
pub(crate) fn mount_point_of(volume: MountedVolume) -> PathBuf {
    return volume.mount_point;
}

/// Where the folder lies below the mount point that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function belowMount(mounts: MountedVolume[], folder: string): string | undefined
/// ```
pub(crate) fn below_mount(
    mounts: &[MountedVolume],
    folder: &Path,
) -> Option<PathBuf> {
    let real: PathBuf = without_the_long_form(std::fs::canonicalize(folder).ok()?);
    // What:     `volume_holding` is the package's choice of the volume a path lies on.
    // Why:      A drive mounted inside another holds its own folders,
    //           and one mounted over a parent folder hides those below it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = volumeHolding(mounts, real);
    // ```
    let holder: &Path = &volume_holding(mounts, &real)?.mount_point;
    // `strip_prefix` gives the rest below the mount point.
    return Some(real.strip_prefix(holder).ok()?.to_path_buf());
}

/// Windows resolves a path to a long form beginning `\\?\`,
/// which the mount list does not use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheLongForm = (path: string): string => path.replace(/^\\\\\?\\/, '');
/// ```
pub(crate) fn without_the_long_form(path: PathBuf) -> PathBuf {
    // What:     `cfg!(windows)` is true only in a Windows build.
    // Why:      Elsewhere those characters are part of a name.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform !== 'win32') return path;
    // ```
    if !cfg!(windows) {
        return path;
    }
    // `let ... else` takes the value out of the `Option` or leaves; a name that is not text stays as it is.
    let Some(text) = path.to_str() else {
        return path;
    };
    match text.strip_prefix(r"\\?\") {
        // A network path keeps its long form.
        Some(rest) if !rest.starts_with("UNC\\") => return PathBuf::from(rest),
        _ => return path,
    }
}

/// Learn the drive of a folder that was just opened,
/// and save it.
/// It runs on a thread of its own beside the opening,
/// because the identity may take a program or two and a drive that wakes.
/// The mark is saved first,
/// so that a quit before the drive answers still leaves it.
/// `number` is the opening's own,
/// from `number_this_opening`:
/// once it is overtaken nothing is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberBesideTheOpening(
///   number: number, appFolder: string, folder: string, mark: string | undefined, drives: Drives): Thread
/// ```
pub(crate) fn remember_beside_the_opening(
    number: u64,
    app_folder: PathBuf,
    folder: PathBuf,
    mark: Option<String>,
    drives: impl Drives + 'static,
) -> std::thread::JoinHandle<()> {
    let before: Option<Remembered> = remembered_for(&app_folder, &folder);
    // The mark the record already holds, if it holds one for this folder.
    let mut recorded: Option<String> = None;
    if let Some(record) = before {
        recorded = record.mark;
    }
    if mark.is_some() && recorded != mark && is_newest_opening(number) {
        store(
            &app_folder,
            &Remembered {
                folder: folder.clone(),
                mark: mark.clone(),
                ..Remembered::default()
            },
        );
    }
    // What:     `thread::spawn(move || ...)` runs the closure on a new thread, which takes the values with it.
    // Why:      Nothing that is shown waits for the drive's identity.
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(learnAndStore);
    // ```
    return std::thread::spawn(move || {
        let identity: Option<(String, bool)> = drives.identity_of(&folder);
        let place: Option<PathBuf> = below_mount(&drives.mounts(), &folder);
        let mut record = Remembered {
            folder,
            below_mount: place,
            mark,
            ..Remembered::default()
        };
        if let Some((text, lasts)) = identity {
            record.identity = Some(text);
            record.identity_lasts = lasts;
        }
        // An unchanged record is not written again.
        // The number is read last, after the slow questions, so an overtaken opening writes nothing.
        if remembered_for(&app_folder, &record.folder).as_ref() != Some(&record)
            && is_newest_opening(number)
        {
            store(&app_folder, &record);
        }
    });
}

/// Tests of the mark,
/// the record and the search.
#[cfg(test)]
#[path = "drive_of_the_folder_tests.rs"]
mod tests;

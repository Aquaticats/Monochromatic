//! The look at a saved folder whose drive is remembered:
//! the same path with the same drive opens at once,
//! another drive under that path is left alone,
//! and the saved drive is searched for wherever it may be mounted now
//!
//! It runs on the looking thread of [`crate::waiting_for_a_folder`].
//! A search happens only when the saved path does not fit,
//! and again only when what is mounted changed,
//! so a wait asks no volume anything while nothing is plugged in or out.
//! A drive under the saved path that was found to be another one is not read again until then either.
//!
//! The folder at the saved path is left alone only when something says it is another one:
//! another lasting identity,
//! or another mark on a drive that is not known to be the same.
//! A mark that is gone and an identity that cannot be had say nothing.

/// Import the record and the questions about drives.
/// What:
///     `Remembered` is what is kept about the folder's drive,
/// `Drives` the questions,
/// `carries` and `read_mark` the mark checks.
/// Why:
///     This file decides with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Remembered, Drives, carries } from './drive_of_the_folder.ts';
/// ```
use crate::drive_of_the_folder::{
    Drives,
    Remembered,
    carries,
    read_mark,
};

/// Import what one look can find.
/// What:
///     The answers of the looking thread.
/// Why:
///     This look gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Looked } from './waiting_for_a_folder.ts';
/// ```
use crate::waiting_for_a_folder::Looked;

/// Import the borrowed path.
/// What:
///     `Path` is a borrowed file path.
/// Why:
///     The candidates are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// Import the owned path.
/// What:
///     `PathBuf` owns its bytes.
/// Why:
///     A found folder is handed to the engine thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the Windows options that let a folder be opened with metadata access only,
/// in a Windows build.
/// What:
///     `OpenOptionsExt` adds `custom_flags` and `access_mode` to the builder of a file;
///     the Windows API calls the rest of this file needs are below.
/// Why:
///     Comparing file numbers needs an open handle,
///     and opening a folder needs `FILE_FLAG_BACKUP_SEMANTICS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
/// Import the raw handle of an open file,
/// in a Windows build.
/// What:
///     `AsRawHandle` gives the operating system's handle number from a `std::fs::File`.
/// Why:
///     `GetFileInformationByHandle` asks that handle for the folder's disk and file numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: FileHandle.fd.
/// ```
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
/// Import Windows' handle type,
/// in a Windows build.
/// What:
///     `HANDLE` wraps the operating system's file handle pointer.
/// Why:
///     The file-information call takes that type and not a plain number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handle = number;
/// ```
#[cfg(windows)]
use windows::Win32::Foundation::HANDLE;
/// Import the call that reads a path's disk and file numbers,
/// in a Windows build.
/// What:
///     `GetFileInformationByHandle` fills the record `BY_HANDLE_FILE_INFORMATION`;
///     `FILE_FLAG_BACKUP_SEMANTICS` lets `OpenOptions` open a folder as well as a file.
/// Why:
///     The disk serial and file index stay equal through two spellings of one name,
///     while the path text Wine returns does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statSync(path).dev and statSync(path).ino.
/// ```
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION,
    FILE_FLAG_BACKUP_SEMANTICS,
    GetFileInformationByHandle,
};

/// What lies at the saved path now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AtPath = 'fits' | 'denied' | 'nothing' | 'another';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AtPath {
    /// The saved folder of the saved drive.
    Fits,
    /// A folder the system does not let the player read.
    Denied,
    /// No folder.
    Nothing,
    /// A folder of another drive,
    /// or what an unplugged drive left behind.
    Another,
}

/// The search for one saved folder,
/// which remembers what it already asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Search { look(): Looked }
/// ```
pub(crate) struct Search {
    /// What is remembered about the folder's drive.
    record: Remembered,
    /// Who answers about drives.
    drives: Box<dyn Drives>,
    /// What was mounted at the last search elsewhere,
    /// and what it found.
    searched: Option<(Vec<u8>, Vec<PathBuf>)>,
    /// What was mounted when the drive under the saved path was last asked,
    /// and whether it is the saved one;
    /// `None` inside when it could not say.
    asked: Option<(Vec<u8>, Option<bool>)>,
    /// What was mounted when the folder under the saved path was found to be another one.
    refused: Option<Vec<u8>>,
}

/// The methods of a search.
impl Search {
    /// Start a search for the folder of a record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Search(record, drives)
    /// ```
    pub(crate) fn new(
        record: Remembered,
        drives: impl Drives + 'static,
    ) -> Search {
        return Search {
            record,
            // What:     `Box::new` puts a value on the heap behind one owner, here as "any `Drives`".
            // Why:      The real computer and the played one are two types.
            // In TS you'd write (pseudocode):
            // ```ts
            // drives
            // ```
            drives: Box::new(drives),
            searched: None,
            asked: None,
            refused: None,
        }
    }

    /// Look once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// look(): Looked
    /// ```
    pub(crate) fn look(&mut self) -> Looked {
        // What:     `stored_names(&self.record.folder)` gives the saved folder the names its disk stores.
        // Why:      A session may spell the folder differently from its listing,
        //           and the folder it opens has to match a visit's named path byte for byte.
        // In TS you'd write (pseudocode):
        // ```ts
        // const saved = storedNames(self.record.folder);
        // ```
        let saved: PathBuf = monochromatic_disk_stored_names::stored_names(&self.record.folder);
        // This list asks no volume, so every look reads it, and it decides whether anything else is read.
        let mounted: Vec<u8> = self.drives.what_is_mounted();
        let at_path: AtPath = if self.refused.as_ref() == Some(&mounted) {
            AtPath::Another
        } else {
            self.look_at_the_path(&saved, &mounted)
        };
        if at_path == AtPath::Fits {
            return Looked::Found {
                root: saved,
                // `None`: no file was named to select.
                select: None,
            };
        }
        if at_path == AtPath::Denied {
            return Looked::Denied;
        }
        let mut found: Vec<PathBuf> = self.elsewhere(&saved, mounted);
        // What:     `len()` counts the list; `remove(0)` takes the first item out of it.
        // Why:      Exactly one folder that fits is opened; of two, none is guessed.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found.length === 1) return { found: found[0] };
        // ```
        if found.len() == 1 {
            return Looked::Found {
                root: found.remove(0),
                select: None,
            };
        }
        if found.len() > 1 {
            return Looked::TwoFit;
        }
        return Looked::Away
    }

    /// Say what lies at the saved path.
    /// The saved mark settles it and asks nothing else of the drive.
    /// Another mark refuses the folder,
    /// unless the drive has the saved lasting identity.
    /// Without a mark there to compare,
    /// another lasting identity refuses it,
    /// asked once for each change of what is mounted.
    /// Otherwise nothing speaks against the folder,
    /// and it is the saved one unless it is empty,
    /// as the folder is that an unplugged drive leaves behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAtThePath(saved: string): AtPath
    /// ```
    fn look_at_the_path(
        &mut self,
        saved: &Path,
        mounted: &[u8],
    ) -> AtPath {
        // What:     `std::fs::metadata` asks what the entry is, following links.
        // Why:      A missing entry and a dead mount both answer `Err`.
        // In TS you'd write (pseudocode):
        // ```ts
        // try { stats = statSync(saved); } catch (error) { return isDenial(error) ? 'denied' : 'nothing'; }
        // ```
        match std::fs::metadata(saved) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_not_a_folder) => return AtPath::Nothing,
            Err(error) => {
                if error.kind() == std::io::ErrorKind::PermissionDenied {
                    return AtPath::Denied;
                }
                return AtPath::Nothing;
            }
        }
        if monochromatic_drive_answer::system_denies_listing(saved) {
            return AtPath::Denied;
        }
        // `if let Some(mark) = ...` runs the block when a mark is remembered.
        if let Some(mark) = self.record.mark.as_deref() {
            if carries(saved, mark) {
                return AtPath::Fits;
            }
            if holds_a_mark_of_its_own(saved) {
                // The same drive at the same path is the person's folder, whatever its mark says:
                // two computers that share or synchronize a folder can each write one,
                // and one of the two stays.
                if self.is_the_saved_drive(saved, mounted) == Some(true) {
                    return AtPath::Fits;
                }
                // `to_vec` copies the borrowed bytes into a list this search keeps.
                self.refused = Some(mounted.to_vec());
                return AtPath::Another;
            }
        }
        // `match` on the answer of the drive: the same, another, or nothing said.
        match self.is_the_saved_drive(saved, mounted) {
            Some(true) => return AtPath::Fits,
            Some(false) => {
                self.refused = Some(mounted.to_vec());
                return AtPath::Another;
            }
            None => {}
        }
        if is_empty(saved) {
            return AtPath::Another;
        }
        return AtPath::Fits
    }

    /// Whether the drive under the saved path has the saved identity.
    /// `None` when no lasting identity is remembered or none can be had now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isTheSavedDrive(saved: string): boolean | undefined
    /// ```
    fn is_the_saved_drive(
        &mut self,
        saved: &Path,
        mounted: &[u8],
    ) -> Option<bool> {
        // `?` leaves with `None` when there is no lasting identity to compare with.
        let identity: String = self.record.lasting_identity()?.to_owned();
        if let Some((before, answer)) = self.asked.as_ref()
            && before == mounted
        {
            return *answer;
        }
        let mut answer: Option<bool> = None;
        // `(text, true)` matches only an identity that lasts.
        if let Some((text, true)) = self.drives.identity_of(saved) {
            answer = Some(text == identity);
        }
        self.asked = Some((mounted.to_vec(), answer));
        return answer
    }

    /// The folders elsewhere that fit,
    /// searched anew only when the mounted volumes changed.
    /// With a lasting identity the volumes that have it are candidates;
    /// without one every mounted volume is,
    /// and the mark decides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// elsewhere(saved: string): string[]
    /// ```
    fn elsewhere(
        &mut self,
        saved: &Path,
        mounted: Vec<u8>,
    ) -> Vec<PathBuf> {
        let Some(below) = self.record.below_mount.clone() else {
            return Vec::new();
        };
        let identity: Option<String> = self.record.lasting_identity().map(str::to_owned);
        if identity.is_none() && self.record.mark.is_none() {
            return Vec::new();
        }
        // The volumes are asked only when what is mounted differs from the last search.
        if let Some((before, found)) = self.searched.as_ref()
            && *before == mounted
        {
            return found.clone();
        }
        // `match` as a value: the candidates come from the identity when there is one.
        let points: Vec<PathBuf> = match identity.as_deref() {
            Some(text) => self.drives.mounted_with(text),
            None => self.drives.mounts().into_iter().map(crate::drive_of_the_folder::mount_point_of).collect(),
        };
        let mut found: Vec<PathBuf> = Vec::new();
        for point in points {
            // What:     `stored_names(&point.join(&below))` gives the candidate its stored spelling too.
            // Why:      The found folder is what the player opens, so it must match a visit's named path.
            // In TS you'd write (pseudocode):
            // ```ts
            // const candidate = storedNames(join(point, below));
            // ```
            let candidate: PathBuf = monochromatic_disk_stored_names::stored_names(&point.join(&below));
            if candidate == saved || !is_a_folder(&candidate) {
                continue;
            }
            if let Some(mark) = self.record.mark.as_deref()
                && !carries(&candidate, mark)
            {
                continue;
            }
            // One volume mounted twice shows one folder twice.
            add_unless_already_there(&mut found, candidate);
        }
        self.searched = Some((mounted, found.clone()));
        return found
    }
}

/// Whether the folder's own hidden folder holds a mark,
/// whatever it says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAMarkOfItsOwn = (folder: string): boolean => readMark(cacheFolderFor(folder, home)) !== undefined;
/// ```
fn holds_a_mark_of_its_own(folder: &Path) -> bool {
    // `let ... else` leaves when this computer names no home folder.
    let Some(places) = directories::BaseDirs::new() else {
        return false;
    };
    // The hidden folder is the library's, which may lie above the opened folder.
    match crate::music_folder_cache::cache_folder_for(folder, places.home_dir()) {
        Ok(cache_folder) => return read_mark(&cache_folder).is_some(),
        Err(_) => return false,
    }
}

/// Whether a folder lists and holds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEmpty = (folder: string): boolean => readdirSync(folder).length === 0;
/// ```
fn is_empty(folder: &Path) -> bool {
    match std::fs::read_dir(folder) {
        Ok(mut entries) => return entries.next().is_none(),
        Err(_) => return false,
    }
}

/// Whether a folder lies at this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAFolder = (path: string): boolean => statSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
/// ```
fn is_a_folder(path: &Path) -> bool {
    // A missing entry answers `Err`, which is no folder.
    match std::fs::metadata(path) {
        Ok(metadata) => return metadata.is_dir(),
        Err(_) => return false,
    }
}

/// Add a candidate to the folders found,
/// unless one of them is the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addUnlessAlreadyThere(found: string[], candidate: string): void
/// ```
fn add_unless_already_there(
    // `&mut` lends the list so that it can be added to.
    found: &mut Vec<PathBuf>,
    candidate: PathBuf,
) {
    for other in found.iter() {
        if is_the_same_folder(other, &candidate) {
            return;
        }
    }
    found.push(candidate);
}

/// Whether two paths show one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheSameFolder = (a: string, b: string): boolean => statSync(a).ino === statSync(b).ino && sameDevice;
/// ```
#[cfg(unix)]
pub(crate) fn is_the_same_folder(
    one: &Path,
    other: &Path,
) -> bool {
    /// The device and file numbers Unix keeps.
    use std::os::unix::fs::MetadataExt;
    // `(Ok(a), Ok(b))` matches a pair of successes at once.
    match (std::fs::metadata(one), std::fs::metadata(other)) {
        (Ok(first), Ok(second)) => return first.dev() == second.dev() && first.ino() == second.ino(),
        _ => return false,
    }
}

/// Whether two paths show one folder:
/// Windows resolves both to one path,
/// or keeps the same disk and file numbers for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheSameFolder = (a: string, b: string): boolean => {
///   if (realpathSync(a) === realpathSync(b)) return true;
///   const first = statSync(a);
///   const second = statSync(b);
///   return first.dev === second.dev && first.ino === second.ino;
/// };
/// ```
#[cfg(windows)]
pub(crate) fn is_the_same_folder(
    one: &Path,
    other: &Path,
) -> bool {
    // What:     `if let (Ok(first), Ok(second)) = (..) && ..` runs the block when both paths resolve and are equal.
    // Why:      A drive that keeps no file numbers (some network servers) is still told by its paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (realpathSync(one) === realpathSync(other)) return true;
    // ```
    if let (Ok(first), Ok(second)) = (std::fs::canonicalize(one), std::fs::canonicalize(other))
        && first == second
    {
        return true;
    }
    // What:     `file_identity(one)` and `file_identity(other)` are `Option<(u32, u64)>`:
    //           the disk's serial and the file's index, or `None` when the path cannot be opened.
    //           `(Some(first), Some(second))` matches only the pair where both paths opened.
    // Why:      Two spellings of one name give the same numbers even under Wine,
    //           where canonicalized paths keep the spelling that was asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = fileIdentity(one); const second = fileIdentity(other);
    // if (first !== undefined && second !== undefined) return first[0] === second[0] && first[1] === second[1];
    // return false;
    // ```
    match (file_identity(one), file_identity(other)) {
        (Some(first), Some(second)) => return first == second,
        _ => return false,
    }
}

/// What:
///     `file_identity` opens `path` for metadata only and returns `Some((serial, index))`
///     with the disk serial and the file index Windows keeps for it,
///     or `None` where the path does not open or the drive keeps no such index.
/// Why:
///     The pair identifies one folder apart from its spelling,
///     also where Wine's canonical path keeps the asked spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileIdentity = (path: string): [number, number] | undefined => {
///   try { const s = statSync(path); return [s.dev, s.ino]; } catch { return undefined; }
/// };
/// ```
#[cfg(windows)]
fn file_identity(path: &Path) -> Option<(u32, u64)> {
    // What:     `OpenOptions::new()` starts a file opener; `access_mode(0)` asks for no read or write right,
    //           and `custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)` allows a folder to be opened too.
    //           `open(path).ok()?` gives the open file or stops with `None` when the path is not there.
    // Why:      Only an open handle answers the file-information call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openForMetadata(path);
    // if (opened === undefined) return undefined;
    // ```
    let opened = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(path)
        .ok()?;
    // What:     `BY_HANDLE_FILE_INFORMATION::default()` is an empty record for the call to fill.
    // Why:      `GetFileInformationByHandle` writes the disk serial and file index into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const information = {};
    // ```
    let mut information: BY_HANDLE_FILE_INFORMATION = BY_HANDLE_FILE_INFORMATION::default();
    // What:     `HANDLE(opened.as_raw_handle())` wraps the open file's handle in the Windows type,
    //           `std::ptr::from_mut(&mut information)` lends the record for the call to write,
    //           and `unsafe` marks the call into Windows; `.ok()?` stops with `None` when it fails.
    // Why:      The call fills the record only when it succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = getFileInformation(opened.fd, information);
    // if (!ok) return undefined;
    // ```
    unsafe { GetFileInformationByHandle(HANDLE(opened.as_raw_handle()), std::ptr::from_mut(&mut information)) }
        .ok()?;
    // What:     `u64::from(information.nFileIndexHigh) << 32` moves the high half up, `|` joins the low half,
    //           and `information.dwVolumeSerialNumber` is the disk's number.
    // Why:      Windows splits the file index into two 32-bit halves; the pair identifies the file or folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = (BigInt(information.fileIndexHigh) << 32n) | BigInt(information.fileIndexLow);
    // return [information.volumeSerialNumber, index];
    // ```
    let index: u64 = (u64::from(information.nFileIndexHigh) << 32) | u64::from(information.nFileIndexLow);
    return folder_identity(information.dwVolumeSerialNumber, index);
}

/// What:
///     `folder_identity` turns a disk serial number and file index into the pair that names one folder,
///     or `None` when the drive keeps no file number.
/// Why:
///     a drive that answers 0 for every index would otherwise make any two folders the same;
///     keeping the rule pure lets a test cover that answer without such a drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderIdentity = (serial: number, index: bigint): [number, bigint] | undefined => {
///   if (index === 0n) return undefined;
///   return [serial, index];
/// };
/// ```
#[cfg(windows)]
fn folder_identity(
    serial: u32,
    index: u64,
) -> Option<(u32, u64)> {
    if index == 0 {
        return None;
    }
    return Some((serial, index));
}

/// Tests of the search on played drives.
#[cfg(test)]
#[path = "looking_for_the_saved_drive_tests.rs"]
mod tests;

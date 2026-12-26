//! Where a library's cache folder is and which writer number a running copy holds.
//!
//! What:
//! `cache_folder_for` finds `.monochromatic-music-player` by asking each folder above the opened
//! folder for that one name,
//! without listing any folder.
//! `hold_writer_number` keeps this installation's random number in the app folder and holds its
//! lock for as long as this copy runs;
//! `own_file_verdict` tells whether an own cache file still matches the length and last record
//! this installation wrote.
//! Why:
//! the cache lies beside the music,
//! so every folder of one library must agree on the topmost cache folder,
//! and two running copies of the desktop app must never append to the same numbered file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cacheFolderFor(opened: string, home: string): string { /* topmost hidden folder under home and the drive */ }
//! export function holdWriterNumber(appFolder: string): HeldWriterNumber { /* lock one of the installation's number files */ }
//! ```

/// What:
/// `mod own_write_state;` declares the sibling module `music_folder_cache/own_write_state.rs` that keeps each library's last written length and last record.
/// Why:
/// those records and their FNV-1a naming have their own layout and verdict apart from finding the cache folder and holding a writer number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ownWriteState from "./music_folder_cache/own_write_state";
/// ```
mod own_write_state;

/// Re-exports the own-write state types and functions.
/// What:
///     `OwnWritePosition`,
/// `OwnFileVerdict`,
/// `own_write_state_path`,
/// `load_own_write_position`,
/// `store_own_write_position` and `own_file_verdict` are the app-folder last-write record's shapes and operations.
/// Why:
///     callers keep the same public paths at `crate::music_folder_cache` after the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OwnWritePosition, OwnFileVerdict, ownWriteStatePath, loadOwnWritePosition, storeOwnWritePosition, ownFileVerdict } from "./music_folder_cache/own_write_state";
/// ```
pub use self::own_write_state::{
    OwnFileVerdict,
    OwnWritePosition,
    load_own_write_position,
    own_file_verdict,
    own_write_state_path,
    store_own_write_position,
};

/// Imports the OS-supplied random hasher state that seeds each new random number.
use std::collections::hash_map::RandomState;
/// Imports the filesystem functions that ask for one path by name and create the app folder.
use std::fs;
/// Imports the open file type that keeps a writer number's lock alive until the process ends.
use std::fs::File;
/// Imports the metadata type whose device number marks the edge of a drive.
use std::fs::Metadata;
/// Imports the open-options builder that opens a lock file read-write and can create only a new one.
use std::fs::OpenOptions;
/// Imports the result type of `File::try_lock`,
/// which separates "another process holds it" from an I/O error.
use std::fs::TryLockError;
/// Imports the trait that builds a hasher from `RandomState`.
use std::hash::BuildHasher;
/// Imports the trait that feeds bytes into the hasher and finishes it.
use std::hash::Hasher;
/// Imports the error type and kind that every fallible operation in this module returns.
use std::io;
/// Imports the Unix extension trait that adds the drive's device number to file metadata.
/// What:
///     `MetadataExt` adds `dev` to `std::fs::Metadata` on Unix (siblings:
/// `std::fs::Metadata`,
/// which carries only the cross-platform fields).
/// Why:
/// the standard cross-platform metadata exposes no drive identifier,
/// so the upward cache search compares device numbers through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stats } from "node:fs";
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
/// Imports the borrowed path type that callers pass in.
use std::path::Path;
/// Imports the owned path type this module returns and stores.
use std::path::PathBuf;
/// Imports the process id that makes two starts of the same machine draw different numbers.
use std::process;
/// Imports the atomic counter that separates repeated draws inside one process.
use std::sync::atomic::AtomicU64;
/// Imports the memory ordering that the random counter uses.
use std::sync::atomic::Ordering;
/// Imports the clock and Unix epoch that add time to a new random draw.
use std::time::SystemTime;
/// Imports the Unix epoch that the clock is measured from.
use std::time::UNIX_EPOCH;

/// What:
/// `CACHE_FOLDER_NAME` is the one hidden folder a library holds and every app writes inside.
/// Why:
/// the same name lets the desktop and Android apps find each other's cache,
/// and the leading dot hides it from music file pickers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_FOLDER_NAME = ".monochromatic-music-player";
/// ```
pub const CACHE_FOLDER_NAME: &str = ".monochromatic-music-player";

/// What:
/// `WRITER_LOCK_PREFIX` starts every writer-number lock file name the app gives.
/// Why:
/// only names with the exact prefix,
/// fixed-width lowercase hex and suffix are read,
/// so a sync program's conflict copy is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITER_LOCK_PREFIX = "writer-number-";
/// ```
const WRITER_LOCK_PREFIX: &str = "writer-number-";

/// What:
/// `WRITER_LOCK_SUFFIX` ends every writer-number lock file name the app gives.
/// Why:
/// the suffix marks the file as a lock beside other files in the app folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITER_LOCK_SUFFIX = ".lock";
/// ```
const WRITER_LOCK_SUFFIX: &str = ".lock";

/// What:
/// `WRITER_NUMBER_HEX_DIGITS` is the fixed width of a written writer number in hexadecimal.
/// Why:
/// a fixed width keeps `0000000000000007` apart from a shorter hand-made or copied name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITER_NUMBER_HEX_DIGITS = 16;
/// ```
const WRITER_NUMBER_HEX_DIGITS: usize = 16;

/// What:
/// `RANDOM_COUNTER` counts the random numbers drawn in this process.
/// Why:
/// two quick draws in one process must differ even if the clock reads the same instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let randomCounter = 0n;
/// ```
static RANDOM_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
/// `HeldWriterNumber` is a writer number together with the open locked file that proves this process holds it.
/// Why:
/// dropping the open file closes the descriptor or the process exits and the operating system releases the lock,
/// so the next start can reuse the number without a stale marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldWriterNumber = { number: bigint; lockPath: string; lockFile: File };
/// ```
pub struct HeldWriterNumber {
    /// What:
    /// `number: u64` is the installation's random writer number
    /// (siblings:
    /// `u32` and `i64`,
    /// which hold fewer or signed bits).
    /// Why:
    /// the number names the cache files and fits exactly in the 16 hex digits of a lock name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number: bigint;
    /// ```
    number: u64,
    /// What:
    /// `lock_path: PathBuf` is the owned path of the lock file carrying the number
    /// (siblings:
    /// `Path`,
    /// a borrowed view,
    /// and `String`,
    /// which cannot hold arbitrary file names).
    /// Why:
    /// the caller may report or compare the lock file after the app folder path is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockPath: string;
    /// ```
    lock_path: PathBuf,
    /// What:
    /// `lock_file: File` is the open descriptor whose OS lock lives as long as this value
    /// (siblings:
    /// a bare path or number,
    /// which hold no lock).
    /// Why:
    /// keeping the descriptor alive is what keeps a second running copy from taking the same number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockFile: File;
    /// ```
    lock_file: File,
}

/// Methods of `HeldWriterNumber`.
impl HeldWriterNumber {
    /// What:
    /// `pub fn number(&self) -> u64` returns the number this running copy writes with.
    /// `&self` is a read-only borrow of the held value.
    /// Why:
    /// the caller names its cache files with this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number(): bigint { return this.number; }
    /// ```
    pub fn number(&self) -> u64 {
        return self.number;
    }

    /// What:
    /// `pub fn lock_path(&self) -> &Path` lends the path of the lock file holding the number.
    /// Why:
    /// tests and diagnostics name the kept file without taking ownership of its path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockPath(): string { return this.lockPath; }
    /// ```
    pub fn lock_path(&self) -> &Path {
        return &self.lock_path;
    }
}

/// Releasing the number when the held value is dropped normally.
impl Drop for HeldWriterNumber {
    /// What:
    /// `fn drop(&mut self)` unlocks the file before the descriptor closes.
    /// Why:
    /// a later start in the same process can then reuse the number at once;
    /// a killed process skips this and the operating system still releases the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Dropping the File closes it and releases its OS lock.
    /// ```
    fn drop(&mut self) {
        if let Err(error) = self.lock_file.unlock() {
            tracing::warn!(
                ?error,
                path = %self.lock_path.display(),
                "failed to release the writer number lock",
            );
        }
    }
}

/// What:
/// `fn folder_is_on_device(folder: &Path, opened_device: u64) -> bool` says whether a folder lies on the drive whose identifier is `opened_device`.
/// `&Path` borrows the folder name read-only (siblings:
/// `PathBuf`,
/// which owns the name);
/// `u64` is the drive's numbered identifier (siblings:
/// `u32`,
/// which is narrower).
/// Why:
/// the upward cache search stops at the edge of the opened folder's drive,
/// and a missing or unreadable parent counts as beyond that edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderIsOnDevice(folder: string, openedDevice: bigint): boolean {
///   try { return deviceId(statSync(folder)) === openedDevice; } catch { return false; }
/// }
/// ```
fn folder_is_on_device(
    folder: &Path,
    opened_device: u64,
) -> bool {
    // What:     `match fs::metadata(folder)` compares the parent's device number with the opened folder's;
    //           a failed lookup answers `false`.
    // Why:      a parent on another drive ends the chain, and one that cannot be read must not extend it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return deviceId(statSync(folder)) === openedDevice; } catch { return false; }
    // ```
    return match fs::metadata(folder) {
        Ok(metadata) => device_id(&metadata) == opened_device,
        Err(_) => false,
    };
}

/// What:
/// `pub fn cache_folder_for(opened_folder: &Path, home_folder: &Path) -> io::Result<PathBuf>`
/// finds the topmost `.monochromatic-music-player` folder between the opened folder and the allowed edge,
/// or names the one inside the opened folder when none exists.
/// `&Path` borrows both folder names read-only;
/// `PathBuf` is the owned answer (siblings:
/// `Path`,
/// a borrowed view,
/// and `String`,
/// which cannot hold a non-UTF-8 name).
/// `io::Result` carries canonicalization or metadata failures.
/// Why:
/// every folder of a library then agrees on one cache folder,
/// and nothing is listed or created while looking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheFolderFor(openedFolder: string, homeFolder: string): string {
///   const opened = realpath(openedFolder);
///   const home = realpath(homeFolder);
///   const candidates = candidateFolders(opened, home, sameDeviceAs(opened));
///   for (const folder of candidates) {
///     const cache = join(folder, CACHE_FOLDER_NAME);
///     if (isDirectory(cache)) return cache;
///   }
///   return join(opened, CACHE_FOLDER_NAME);
/// }
/// ```
pub fn cache_folder_for(
    opened_folder: &Path,
    home_folder: &Path,
) -> io::Result<PathBuf> {
    // What:     `find_cache_folder(..)?` does the lookup, `?` passes its error on, and `Ok(..)` wraps the path as success.
    // Why:      A caller that needs the path alone does not read the rest of the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return findCacheFolder(openedFolder, homeFolder).cacheFolder;
    // ```
    return Ok(find_cache_folder(opened_folder, home_folder)?.cache_folder);
}

/// What:
///     `struct FoundCacheFolder` is a record of one lookup.
///     `PathBuf` is an owned path (sibling `&Path`,
///     a borrowed one) and `bool` is true or false.
/// Why:
///     The opening needs the resolved folder and whether anything is there,
///     without asking the drive again.
///     Owned paths,
///     because the answer outlives the borrowed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundCacheFolder = { cacheFolder: string; openedCanonical: string; mayExist: boolean };
/// ```
pub struct FoundCacheFolder {
    /// The cache folder found,
    /// or the one the opened folder would get.
    pub cache_folder: PathBuf,
    /// The opened folder with `.`,
    /// `..` and links resolved.
    pub opened_canonical: PathBuf,
    /// False only when the drive said of every candidate that there is no cache folder.
    /// A candidate the drive would not answer for counts as one that may be there.
    pub may_exist: bool,
}

/// What:
///     `pub fn find_cache_folder(opened_folder: &Path, home_folder: &Path) -> io::Result<FoundCacheFolder>`
///     is `cache_folder_for` with what it learnt on the way.
/// Why:
///     A folder with no cache yet is walked before the cache is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findCacheFolder(openedFolder: string, homeFolder: string): FoundCacheFolder;
/// ```
pub fn find_cache_folder(
    opened_folder: &Path,
    home_folder: &Path,
) -> io::Result<FoundCacheFolder> {
    // What:     `fs::canonicalize(opened_folder)?` resolves `.`, `..`, a trailing separator and symbolic links to one real absolute path;
    //           `?` returns the error from this function instead of continuing with a path that has no answer.
    // Why:      a relative path, a trailing slash and a symlink must all find the same library folder and the same home boundary.
    // Gotcha:   canonicalize follows links, so an opened symlink uses the real target's ancestors, not the link's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = realpathSync(openedFolder);
    // ```
    let opened = fs::canonicalize(opened_folder)?;
    // What:     `let home = fs::canonicalize(home_folder)?;` gives the home folder in the same real form as `opened`.
    // Why:      component comparison below must compare real paths, not a symlinked spelling with its target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = realpathSync(homeFolder);
    // ```
    let home = fs::canonicalize(home_folder)?;
    // What:     `let opened_metadata = fs::metadata(&opened)?;` reads the opened folder's own metadata; `?` propagates a missing or unreadable folder.
    // Why:      its device number is the edge the upward search may not cross.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openedMetadata = statSync(opened);
    // ```
    let opened_metadata = fs::metadata(&opened)?;
    // What:     `let opened_device = device_id(&opened_metadata);` extracts the drive identifier as a plain number.
    // Why:      every parent asked for is on the same drive only while its identifier equals this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openedDevice = deviceId(openedMetadata);
    // ```
    let opened_device = device_id(&opened_metadata);
    // What:     `let candidates = candidate_folders(&opened, &home, opened_device, folder_is_on_device);` builds the allowed folder chain;
    //           the named function answers whether a parent folder lies on the opened folder's drive.
    // Why:      the chain is already ordered topmost first, so the first folder holding the hidden cache wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = candidateFolders(opened, home, openedDevice, folderIsOnDevice);
    // ```
    let candidates = candidate_folders(&opened, &home, opened_device, folder_is_on_device);
    // What:     `for folder in candidates { ... }` walks the allowed folders from the topmost down to the opened one.
    // Why:      checking in that order makes the topmost cache win with one lookup per candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of candidates) { ... }
    // ```
    // `let mut` declares a flag the loop may raise.
    let mut may_exist: bool = false;
    for folder in candidates {
        // What:     `let cache = folder.join(CACHE_FOLDER_NAME);` asks for the hidden folder by its exact name under this candidate.
        // Why:      no directory listing is ever read, so an unreadable folder with search permission still answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cache = pathJoin(folder, CACHE_FOLDER_NAME);
        // ```
        let cache = folder.join(CACHE_FOLDER_NAME);
        // What:     `match fs::metadata(&cache)` accepts only a present path that follows to a directory;
        //           a missing path, a plain file, a broken link, a link loop or a permission refusal counts as no cache here.
        // Why:      a file with the hidden folder's name is not a cache folder,
        //           and one unreadable candidate must not hide a higher cache or stop the search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (metadataIsDirectory(cache)) return cache;
        // ```
        match fs::metadata(&cache) {
            Ok(metadata) if metadata.is_dir() => {
                // What:     `return Ok(FoundCacheFolder { .. })` ends with a success record; `opened` moves into it.
                // Why:      The topmost cache wins.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { cacheFolder: cache, openedCanonical: opened, mayExist: true };
                // ```
                return Ok(FoundCacheFolder {
                    cache_folder: cache,
                    opened_canonical: opened,
                    may_exist: true,
                });
            }
            Ok(_) => continue,
            // What:     `match` on the error's kind: `NotFound` is the drive saying the name is not there.
            // Why:      Any other refusal leaves open that a cache is there, so the walk does not go ahead of it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code !== "ENOENT") mayExist = true;
            // ```
            Err(error) => may_exist = may_exist || error.kind() != io::ErrorKind::NotFound,
        }
    }
    // What:     `return Ok(opened.join(CACHE_FOLDER_NAME));` names the cache inside the opened folder with a success result and no creation.
    // Why:      a folder without any cache above it is itself the library,
    //           and the caller decides later whether its first write works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathJoin(opened, CACHE_FOLDER_NAME);
    // ```
    // `join` copies the path with the name added, so `opened` can move into the record after it.
    let cache_folder: PathBuf = opened.join(CACHE_FOLDER_NAME);
    return Ok(FoundCacheFolder {
        cache_folder,
        opened_canonical: opened,
        may_exist,
    });
}

/// What:
/// `fn candidate_folders<F>(opened: &Path, home: &Path, opened_device: u64, same_device: F) -> Vec<PathBuf>`
/// lists the folders the cache search may ask,
/// topmost first,
/// ending with `opened`.
/// `opened_device` is the opened folder's drive identifier.
/// `F: Fn(&Path, u64) -> bool` is the drive test:
/// given a parent folder and that identifier,
/// true while the parent is on the same drive.
/// `Vec<PathBuf>` is an owned growable list (siblings:
/// `&[PathBuf]`,
/// a borrowed slice,
/// and `[PathBuf; N]`,
/// a fixed array).
/// Why:
/// one pure place owns the home and drive boundaries so tests can prove a drive edge without mounting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateFolders(opened: string, home: string, openedDevice: bigint, sameDevice: (p: string, d: bigint) => boolean): string[] {
///   if (opened === home || home.startsWith(opened + "/")) return [opened];
///   const stopBeforeHome = opened.startsWith(home + "/");
///   const up = [opened];
///   for (let current = opened; ; ) {
///     const parent = dirname(current);
///     if (!parent || (stopBeforeHome && parent === home) || !sameDevice(parent, openedDevice)) break;
///     up.push(parent); current = parent;
///   }
///   return up.reverse();
/// }
/// ```
fn candidate_folders<F>(
    opened: &Path,
    home: &Path,
    opened_device: u64,
    same_device: F,
) -> Vec<PathBuf>
where
    F: Fn(&Path, u64) -> bool,
{
    // What:     `if opened == home || home.starts_with(opened)` matches the home folder itself and every folder above home.
    // Why:      through those the search would leave the user's music into their home or drive root,
    //           so only the opened folder itself counts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (opened === home || isAncestorPath(opened, home)) return [opened];
    // ```
    if opened == home || home.starts_with(opened) {
        // What:     `return vec![opened.to_path_buf()];` builds a one-element owned list `vec![...]` holding an owned copy of the opened folder
        //           (`to_path_buf` copies the borrowed path into a `PathBuf`) and returns it.
        // Why:      the opened folder is the only candidate in this case, and the returned list must outlive the borrowed input paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [opened];
        // ```
        return vec![opened.to_path_buf()];
    }
    // What:     `let stop_before_home = opened.starts_with(home);` is true when the opened folder lies strictly inside home.
    // Why:      the home folder itself must never be asked, so the upward walk stops when its next parent would be home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopBeforeHome = isDescendantPath(opened, home);
    // ```
    let stop_before_home = opened.starts_with(home);
    // What:     `let mut upward: Vec<PathBuf> = Vec::new();` stores the allowed folders from the opened folder upward before reversing.
    // Why:      collecting inward then reversing gives the topmost-first order the search needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const upward: string[] = [opened];
    // ```
    let mut upward: Vec<PathBuf> = Vec::new();
    // What:     `upward.push(opened.to_path_buf());` starts the chain with the opened folder.
    // Why:      the opened folder's own cache is always a candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // upward.push(opened);
    // ```
    upward.push(opened.to_path_buf());
    // What:     `let mut current = opened;` keeps the folder whose parent is asked next, borrowed read-only.
    // Why:      each step moves one parent up until a boundary stops it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = opened;
    // ```
    let mut current = opened;
    // What:     `loop { ... }` repeats the parent step with no fixed count because the depth is the path's length.
    // Why:      every step either adds one parent or breaks at a boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `let Some(parent) = current.parent() else { break; };` binds the parent path or exits at the filesystem root.
        // Why:      the root has no parent, which is the end of the chain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(current); if (parent === current) break;
        // ```
        let Some(parent) = current.parent() else {
            break;
        };
        // What:     `if stop_before_home && parent == home { break; }` stops before the home folder is added.
        // Why:      the home folder and everything above it are not looked at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stopBeforeHome && parent === home) break;
        // ```
        if stop_before_home && parent == home {
            break;
        }
        // What:     `if !same_device(parent, opened_device) { break; }` stops when the parent is not on the opened folder's drive.
        // Why:      the search ends at the edge of the drive and never writes into an enclosing filesystem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!sameDevice(parent, openedDevice)) break;
        // ```
        if !same_device(parent, opened_device) {
            break;
        }
        // What:     `upward.push(parent.to_path_buf());` adds the accepted parent to the chain.
        // Why:      it becomes a candidate folder to ask for the hidden cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // upward.push(parent);
        // ```
        upward.push(parent.to_path_buf());
        // What:     `current = parent;` continues from this parent on the next iteration.
        // Why:      the next parent is one level higher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current = parent;
        // ```
        current = parent;
    }
    // What:     `upward.reverse();` puts the highest allowed folder first and the opened folder last.
    // Why:      the topmost cache must win over one in the opened folder or any folder below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // upward.reverse();
    // ```
    upward.reverse();
    // What:     `return upward;` gives the topmost-first candidate list to the cache search.
    // Why:      the first folder with a hidden cache is then the topmost one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return upward;
    // ```
    return upward;
}

/// What:
/// `fn device_id(metadata: &Metadata) -> u64` reads the identifier of the drive that holds a file.
/// Why:
/// comparing this number for each parent is how the search sees a mount point without listing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceId(metadata: Stats): bigint { return metadata.dev; }
/// ```
#[cfg(unix)]
fn device_id(metadata: &Metadata) -> u64 {
    // What:     `return metadata.dev();` reads the kernel device number of the file's filesystem.
    // Why:      a different device means the candidate parent is across a mount point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return metadata.dev;
    // ```
    return metadata.dev();
}

/// What:
/// `fn device_id(metadata: &Metadata) -> u64` answers one common drive on platforms without a Unix device number.
/// Why:
/// Windows and other targets still stop at the home folder and at the path root,
/// so a constant keeps the same search shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceId(_metadata: Stats): bigint { return 0n; }
/// ```
#[cfg(not(unix))]
fn device_id(_metadata: &Metadata) -> u64 {
    return 0;
}

/// What:
/// `pub fn writer_lock_path(app_folder: &Path, number: u64) -> PathBuf` names the one lock file holding a writer number.
/// Why:
/// every place that opens,
/// creates or checks a number's lock uses the same exact name,
/// and only that exact form is read later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writerLockPath(appFolder: string, number: bigint): string {
///   return join(appFolder, `writer-number-${number.toString(16).padStart(16, "0")}.lock`);
/// }
/// ```
pub fn writer_lock_path(
    app_folder: &Path,
    number: u64,
) -> PathBuf {
    // What:     `return app_folder.join(format!("...{number:016x}..."));` builds the exact lock name and joins it under the app folder.
    // Why:      `016x` writes fixed-width lowercase hex, the one exact spelling the parser accepts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathJoin(appFolder, "writer-number-" + number.toString(16).padStart(16, "0") + ".lock");
    // ```
    return app_folder.join(format!(
        "{WRITER_LOCK_PREFIX}{number:016x}{WRITER_LOCK_SUFFIX}"
    ));
}

/// What:
/// `fn is_lowercase_hex_digit(byte: u8) -> bool` says whether one byte is `0` to `9` or `a` to `f`.
/// `u8` is one unsigned byte from 0 to 255 (siblings:
/// `char`,
/// which is a whole Unicode character,
/// and `u32`,
/// which holds any code point).
/// Why:
/// the writer-number lock name holds only these bytes,
/// so an uppercase or other byte rejects a name that is not the app's exact form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLowercaseHexDigit(byte: number): boolean { return /[0-9a-f]/.test(String.fromCharCode(byte)); }
/// ```
fn is_lowercase_hex_digit(byte: u8) -> bool {
    // What:     `(b'a'..=b'f').contains(&byte)` tests the byte against the lowercase hex letter range.
    // Why:      only `0` to `9` and `a` to `f` are the exact lowercase form the app writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (byte >= 48 && byte <= 57) || (byte >= 97 && byte <= 102);
    // ```
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// What:
/// `fn parse_writer_lock_number(name: &OsStr) -> Option<u64>` reads a number only from a lock name of the app's exact form.
/// `&OsStr` borrows one file name read-only (siblings:
/// `&str`,
/// which requires valid UTF-8,
/// and `String`,
/// which owns the name).
/// `Option<u64>` is a present number or nothing (siblings:
/// `Result<u64, _>`,
/// which carries a reason,
/// and `0`,
/// a valid number itself).
/// Why:
/// a sync program's conflict copy or a hand-made name must be ignored rather than taken as a lock to reuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWriterLockNumber(name: string): bigint | undefined {
///   const m = /^writer-number-([0-9a-f]{16})\.lock$/.exec(name);
///   return m ? BigInt("0x" + m[1]) : undefined;
/// }
/// ```
fn parse_writer_lock_number(name: &std::ffi::OsStr) -> Option<u64> {
    // What:     `let text = name.to_str()?;` borrows the name as UTF-8 text or returns None when it is not UTF-8.
    // Why:      the exact app form is ASCII, so a name with non-UTF-8 bytes cannot be one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = name; if (typeof text !== "string") return undefined;
    // ```
    let text = name.to_str()?;
    // What:     `let without_prefix = text.strip_prefix(WRITER_LOCK_PREFIX)?;` removes the prefix or returns None.
    // Why:      a file of another name in the app folder is not a number lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!text.startsWith(WRITER_LOCK_PREFIX)) return undefined;
    // ```
    let without_prefix = text.strip_prefix(WRITER_LOCK_PREFIX)?;
    // What:     `let digits = without_prefix.strip_suffix(WRITER_LOCK_SUFFIX)?;` removes the suffix or returns None;
    //           a conflict copy keeps text after `.lock` and so fails here.
    // Why:      only the exact suffix makes the whole name one the app gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!prefixRest.endsWith(WRITER_LOCK_SUFFIX)) return undefined;
    // ```
    let digits = without_prefix.strip_suffix(WRITER_LOCK_SUFFIX)?;
    // What:     `if digits.len() != WRITER_NUMBER_HEX_DIGITS { return None; }` rejects any other width.
    // Why:      the app always writes fixed-width hex, so `writer-number-7.lock` is not its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (digits.length !== WRITER_NUMBER_HEX_DIGITS) return undefined;
    // ```
    if digits.len() != WRITER_NUMBER_HEX_DIGITS {
        return None;
    }
    // What:     `digits.bytes().all(is_lowercase_hex_digit)` checks that every byte is a lowercase hex digit;
    //           `.bytes()` walks the text as bytes, and the named function answers one byte's test.
    // Why:      uppercase or other characters are not the exact lowercase form the app writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (![...digits].every(isLowercaseHexDigit)) return undefined;
    // ```
    if !digits.bytes().all(is_lowercase_hex_digit) {
        return None;
    }
    // What:     `return u64::from_str_radix(digits, 16).ok();` parses the sixteen hex digits as a number,
    //           turning the error into None with `.ok()`.
    // Why:      the caller needs the number to name the same lock file and reuse the writer number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return BigInt("0x" + digits);
    // ```
    return u64::from_str_radix(digits, 16).ok();
}

/// What:
/// `fn list_recorded_writer_numbers(app_folder: &Path) -> io::Result<Vec<u64>>` reads the app folder's entries
/// and returns the numbers of the regular files whose names have the app's exact lock form.
/// Why:
/// a later start must find a free recorded number to reuse instead of creating another lock file each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listRecordedWriterNumbers(appFolder: string): bigint[] {
///   return readdirSync(appFolder, { withFileTypes: true })
///     .filter((e) => e.isFile())
///     .map((e) => parseWriterLockNumber(e.name))
///     .filter((n) => n !== undefined);
/// }
/// ```
fn list_recorded_writer_numbers(app_folder: &Path) -> io::Result<Vec<u64>> {
    // What:     `let mut numbers = Vec::new();` starts an empty owned list of the numbers found.
    // Why:      each matching regular lock file contributes one number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers: bigint[] = [];
    // ```
    let mut numbers = Vec::new();
    // What:     `for entry in fs::read_dir(app_folder)? { ... }` lists the app folder; `?` returns a directory read error.
    // Why:      only the small app folder is listed, never a music folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(appFolder, { withFileTypes: true })) { ... }
    // ```
    for directory_entry in fs::read_dir(app_folder)? {
        // What:     `let entry = directory_entry?;` unwraps one directory entry or returns its read error.
        // Why:      an unreadable entry cannot be judged as a lock file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // entry is already read
        // ```
        let entry = directory_entry?;
        // What:     `let file_type = entry.file_type()?;` reads the entry kind without a separate path lookup.
        // Why:      a directory that happens to carry a lock-like name is not a lock file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fileType = entry.isFile();
        // ```
        let file_type = entry.file_type()?;
        // What:     `if !file_type.is_file() { continue; }` skips directories, symlinks and other non-regular entries.
        // Why:      the app creates each lock as a small regular file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!entry.isFile()) continue;
        // ```
        if !file_type.is_file() {
            continue;
        }
        // What:     `if let Some(number) = parse_writer_lock_number(&entry.file_name()) { numbers.push(number); }`
        //           pushes the number of an exact-form file; `&entry.file_name()` borrows the temporary name read-only.
        // Why:      only names the app gives are considered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = parseWriterLockNumber(entry.name); if (n !== undefined) numbers.push(n);
        // ```
        if let Some(number) = parse_writer_lock_number(&entry.file_name()) {
            numbers.push(number);
        }
    }
    // What:     `return Ok(numbers);` wraps the found numbers in a successful result.
    // Why:      the caller sorts and tries each one's lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return numbers;
    // ```
    return Ok(numbers);
}

/// What:
/// `fn duration_in_nanos(duration: Duration) -> u128` reads a span of time as whole nanoseconds.
/// `Duration` is Rust's non-negative time span (siblings:
/// `Instant`,
/// a clock reading,
/// and `SystemTime`,
/// a wall-clock moment).
/// `u128` holds the full nanosecond count a long uptime can reach (siblings:
/// `u64`,
/// which wraps the count after a few centuries of nanoseconds).
/// Why:
/// `Option::map_or` runs this named function on the clock reading that succeeded,
/// and the whole count feeds the random writer number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationInNanos(duration: bigint): bigint { return duration; }
/// ```
fn duration_in_nanos(duration: std::time::Duration) -> u128 {
    // What:     `duration.as_nanos()` reads the span as a whole number of nanoseconds.
    // Why:      all of the nanosecond count is mixed into the random writer number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return duration;
    // ```
    return duration.as_nanos();
}

/// What:
/// `fn fresh_random_number() -> u64` draws one new 64-bit random writer number.
/// Why:
/// an installation's number must not collide with another device's or another running copy's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshRandomNumber(): bigint {
///   return randomBigInt(64) ^ BigInt(Date.now()) ^ BigInt(process.pid);
/// }
/// ```
fn fresh_random_number() -> u64 {
    // What:     `let state = RandomState::new();` asks the standard library for a fresh randomly seeded hasher state.
    // Why:      its seed comes from the operating system, so two machines and two processes draw different values without a new dependency.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = randomSeed();
    // ```
    let state = RandomState::new();
    // What:     `let mut hasher = state.build_hasher();` makes a mutable hasher from that random state.
    // Why:      the time, process id and counter are then mixed into one random 64-bit value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasher = state.hasher();
    // ```
    let mut hasher = state.build_hasher();
    // What:     `let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, duration_in_nanos);`
    //           reads the clock as nanoseconds since the epoch, or zero if the clock is before it.
    // Why:      the time adds variety across separate starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = BigInt(Date.now()) * 1_000_000n;
    // ```
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, duration_in_nanos);
    // What:     `let counter = RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed);` returns this draw's unique count in the process.
    // Why:      two draws in the same nanosecond still receive different inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counter = randomCounter++;
    // ```
    let counter = RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed);
    // What:     `hasher.write_u128(now);` feeds the clock reading's 128 bits into the hasher.
    // Why:      all of the nanosecond value affects the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hasher.update(now);
    // ```
    hasher.write_u128(now);
    // What:     `hasher.write_u32(process::id());` feeds this process's id into the hasher.
    // Why:      two processes starting at the same instant differ by their ids.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hasher.update(BigInt(process.pid));
    // ```
    hasher.write_u32(process::id());
    // What:     `hasher.write_u64(counter);` feeds the per-process draw count into the hasher.
    // Why:      repeated draws in one process differ even with the same clock and id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hasher.update(counter);
    // ```
    hasher.write_u64(counter);
    // What:     `return hasher.finish();` returns the mixed 64-bit value.
    // Why:      it names this running copy's lock file and cache files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hasher.digest();
    // ```
    return hasher.finish();
}

/// What:
/// `pub fn hold_writer_number(app_folder: &Path) -> io::Result<HeldWriterNumber>`
/// locks a free recorded writer number or creates and locks a new random one in `app_folder`.
/// Why:
/// a running copy holds its number for its whole life,
/// a second copy takes its own number instead of sharing one,
/// and a third start reuses whichever recorded number is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdWriterNumber(appFolder: string): HeldWriterNumber {
///   mkdirSync(appFolder, { recursive: true });
///   while (true) {
///     for (const n of sortedLockNumbers(appFolder)) {
///       const file = openLockFile(appFolder, n);
///       if (file.tryLock()) return { number: n, lockPath: lockPath(appFolder, n), lockFile: file };
///     }
///     const n = freshRandomNumber();
///     const file = createNewLockFile(appFolder, n);
///     if (file?.tryLock()) return { number: n, lockPath: lockPath(appFolder, n), lockFile: file };
///   }
/// }
/// ```
pub fn hold_writer_number(app_folder: &Path) -> io::Result<HeldWriterNumber> {
    // What:     `fs::create_dir_all(app_folder)?;` makes the app's own folder and its parents when missing;
    //           `?` returns any permission or disk error.
    // Why:      the installation keeps its number lock there even on a first run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(appFolder, { recursive: true });
    // ```
    fs::create_dir_all(app_folder)?;
    // What:     `loop { ... }` retries the scan and draw until one number's lock is held.
    // Why:      a concurrent start can take a file between listing and opening it, so the next pass sees it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `let mut numbers = list_recorded_writer_numbers(app_folder)?;` reads the exact-form lock files and their numbers.
        // Why:      an existing free number must be reused before making a new file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const numbers = listRecordedWriterNumbers(appFolder);
        // ```
        let mut numbers = list_recorded_writer_numbers(app_folder)?;
        // What:     `numbers.sort_unstable();` orders the numbers so the same free one wins each time.
        // Why:      the choice is repeatable and tries each recorded number once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // numbers.sort((a, b) => a < b ? -1 : a > b ? 1 : 0);
        // ```
        numbers.sort_unstable();
        // What:     `numbers.dedup();` removes duplicate numbers that two differently spelled entries could produce.
        // Why:      each number's lock file is tried once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // numbers = [...new Set(numbers)];
        // ```
        numbers.dedup();
        // What:     `for number in numbers { ... }` tries every recorded number in order.
        // Why:      the first one whose lock another process does not hold is free for this copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const number of numbers) { ... }
        // ```
        for number in numbers {
            // What:     `let lock_path = writer_lock_path(app_folder, number);` names this number's exact lock file.
            // Why:      the path is both opened and kept in the returned held value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lockPath = writerLockPath(appFolder, number);
            // ```
            let lock_path = writer_lock_path(app_folder, number);
            // What:     `let lock_file = match OpenOptions...` opens the existing lock file read-write,
            //           skipping it if it vanished between listing and opening and returning any other error.
            // Why:      read-write is what an exclusive file lock needs,
            //           and a vanished file is simply retried on the next pass.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let lockFile;
            // try { lockFile = openSync(lockPath, "r+"); } catch (e) { if (e.code === "ENOENT") continue; throw e; }
            // ```
            let lock_file = match OpenOptions::new().read(true).write(true).open(&lock_path) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                // A file restored read-only or left by another account costs this number alone.
                Err(error) => {
                    tracing::warn!(?error, path = %lock_path.display(), "a writer number's lock file cannot be opened; taking another");
                    continue;
                }
            };
            // What:     `lock_file.try_lock()` asks the operating system for an exclusive, non-blocking lock on this number's file.
            // Why:      a lock is needed here because two processes that both write with one number would interleave
            //           their appended records, make sync conflict copies and compact or delete the other's file;
            //           no lock-free rule can keep one writer per number when a process is killed mid-append.
            //           The lock covers one small file for one number, the smallest unit that keeps writers apart,
            //           and the system releases it when the process ends however it ends.
            // Gotcha:   `try_lock` answers `WouldBlock` rather than waiting, so a held number is skipped at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const locked = tryLockExclusive(lockFile);
            // ```
            match lock_file.try_lock() {
                // What:     `Ok(()) => return Ok(HeldWriterNumber { ... })` keeps the open locked file and its number.
                // Why:      the caller learns the number and the lock stays held in the returned value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { number, lockPath, lockFile };
                // ```
                Ok(()) => {
                    return Ok(HeldWriterNumber {
                        number,
                        lock_path,
                        lock_file,
                    });
                }
                // What:     `Err(TryLockError::WouldBlock) => continue` moves to the next recorded number when another copy holds this one.
                // Why:      a second running copy must take another number rather than share this one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                Err(TryLockError::WouldBlock) => continue,
                // What:     `Err(TryLockError::Error(error)) => return Err(error)` reports a real I/O failure from locking.
                // Why:      a filesystem that cannot lock cannot safely keep two writers apart.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
        // What:     `let number = fresh_random_number();` draws a new number because every recorded one was held.
        // Why:      a new running copy gets a number of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = freshRandomNumber();
        // ```
        let number = fresh_random_number();
        // What:     `let lock_path = writer_lock_path(app_folder, number);` names the new number's lock file.
        // Why:      the file is created only if no file with that exact name exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockPath = writerLockPath(appFolder, number);
        // ```
        let lock_path = writer_lock_path(app_folder, number);
        // What:     `let lock_file = match OpenOptions...create_new(true).open(&lock_path)`
        //           creates the file only when absent, retrying on a name collision and returning other errors.
        // Why:      two starts that drew the same number cannot overwrite each other's lock file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lockFile;
        // try { lockFile = openSync(lockPath, "wx+"); } catch (e) { if (e.code === "EEXIST") continue; throw e; }
        // ```
        let lock_file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        // What:     `match lock_file.try_lock()` locks the freshly created file at once.
        // Why:      the same single-writer lock reason as above applies,
        //           and another start could have opened this new file in the instant before this line.
        // Gotcha:   on `WouldBlock` the created file now belongs to the copy that locked it, so this copy draws another number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tryLockExclusive(lockFile)) return { number, lockPath, lockFile }; else continue;
        // ```
        match lock_file.try_lock() {
            Ok(()) => {
                return Ok(HeldWriterNumber {
                    number,
                    lock_path,
                    lock_file,
                });
            }
            Err(TryLockError::WouldBlock) => continue,
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}

/// Unit tests of `music_folder_cache`,
/// in the sidecar file `music_folder_cache_tests.rs`.
#[cfg(test)]
#[path = "music_folder_cache_tests.rs"]
mod tests;

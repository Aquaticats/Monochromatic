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
//! so every folder of one library must agree on the topmost cache
//! folder,
//! and two running copies of the desktop app must never append to the same numbered file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cacheFolderFor(opened: string, home: string): string { /* topmost hidden folder under home and the drive */ }
//! export function holdWriterNumber(appFolder: string): HeldWriterNumber { /* lock one of the installation's number files */ }
//! ```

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
/// Imports the OS-supplied random hasher state that seeds each new random number.
use std::collections::hash_map::RandomState;
/// Imports the trait that builds a hasher from `RandomState`.
use std::hash::BuildHasher;
/// Imports the trait that feeds bytes into the hasher and finishes it.
use std::hash::Hasher;
/// Imports the error type and kind that every fallible operation in this module returns.
use std::io;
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
/// Imports the atomic replacement writer that the session file already uses for small app-folder records.
use crate::session::replace_file;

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
/// `OWN_WRITE_FILE_PREFIX` starts every per-library last-write record name in the app folder.
/// Why:
/// these records sit in the same folder as the number locks and need a name no lock parser takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_FILE_PREFIX = "own-write-";
/// ```
const OWN_WRITE_FILE_PREFIX: &str = "own-write-";

/// What:
/// `OWN_WRITE_FILE_SUFFIX` ends every per-library last-write record name.
/// Why:
/// the suffix says the file is this module's small binary state record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_FILE_SUFFIX = ".bin";
/// ```
const OWN_WRITE_FILE_SUFFIX: &str = ".bin";

/// What:
/// `OWN_WRITE_LENGTH_BYTES` is the size of the big-endian file length at the start of a state record.
/// Why:
/// writing and reading the record use the same width,
/// so the length field cannot drift from the bytes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_LENGTH_BYTES = 8;
/// ```
const OWN_WRITE_LENGTH_BYTES: usize = 8;

/// What:
/// `FNV_OFFSET_BASIS` is the starting value of the 64-bit FNV-1a hash that names a library's state file.
/// Why:
/// FNV-1a needs no dependency and gives the same name on every run and platform for one library path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET_BASIS = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// What:
/// `FNV_PRIME` is the multiplier of the 64-bit FNV-1a hash.
/// Why:
/// the standard FNV-1a prime spreads similar path names over the file-name space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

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
/// `OwnWritePosition` is the length and last record of one own cache file at its last write.
/// Why:
/// before the first write the caller compares the file on disk with this record,
/// so a changed file is treated as another device's and gets a new writer number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnWritePosition = { length: bigint; lastRecord: Uint8Array };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnWritePosition {
    /// What:
    /// `length: u64` is the file length in bytes at the last write
    /// (siblings:
    /// `usize`,
    /// which varies by platform,
    /// and `i64`,
    /// which cannot hold a huge length unsigned).
    /// Why:
    /// the comparison uses the exact byte length the file had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length: bigint;
    /// ```
    pub length: u64,
    /// What:
    /// `last_record: Vec<u8>` is the owned byte buffer of the last record written
    /// (siblings:
    /// `&[u8]`,
    /// a borrowed view,
    /// and `[u8; N]`,
    /// a fixed-size array).
    /// Why:
    /// the record format is not fixed by this module,
    /// so it stores any bytes the caller wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastRecord: Uint8Array;
    /// ```
    pub last_record: Vec<u8>,
}

/// What:
/// `OwnFileVerdict` says whether the own cache file still belongs to this running number.
/// Why:
/// the caller keeps its number only when the file matches what it wrote last;
/// otherwise it takes a new number and leaves the old file as another device's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnFileVerdict = "still-mine" | "take-new-number";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnFileVerdict {
    /// What:
    /// `StillMine` means the recorded length and last record match the file on disk.
    /// Why:
    /// the file is this installation's own and may be appended to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "still-mine"
    /// ```
    StillMine,
    /// What:
    /// `TakeNewNumber` means the file differs from what this installation last wrote,
    /// or exists without a recorded write.
    /// Why:
    /// appending here would mix two writers' records under one number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "take-new-number"
    /// ```
    TakeNewNumber,
}

/// What:
/// `pub fn cache_folder_for(opened_folder: &Path, home_folder: &Path) -> io::Result<PathBuf>`
/// finds the topmost `.monochromatic-music-player` folder between the opened folder and the allowed
/// edge,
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
    // What:     `let candidates = candidate_folders(&opened, &home, |folder| ...);` builds the allowed folder chain;
    //           the closure answers whether a parent folder lies on the opened folder's drive.
    // Why:      the chain is already ordered topmost first, so the first folder holding the hidden cache wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = candidateFolders(opened, home, (folder) => deviceId(statSync(folder)) === openedDevice);
    // ```
    let candidates = candidate_folders(&opened, &home, |folder| {
        return match fs::metadata(folder) {
            Ok(metadata) => device_id(&metadata) == opened_device,
            Err(_) => false,
        };
    });
    // What:     `for folder in candidates { ... }` walks the allowed folders from the topmost down to the opened one.
    // Why:      checking in that order makes the topmost cache win with one lookup per candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of candidates) { ... }
    // ```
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
            Ok(metadata) if metadata.is_dir() => return Ok(cache),
            Ok(_) => continue,
            Err(_) => continue,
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
    return Ok(opened.join(CACHE_FOLDER_NAME));
}

/// What:
/// `fn candidate_folders<F>(opened: &Path, home: &Path, same_device: F) -> Vec<PathBuf>`
/// lists the folders the cache search may ask,
/// topmost first,
/// ending with `opened`.
/// `F: Fn(&Path) -> bool` is the drive test:
/// true while a parent is on the same drive.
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
/// function candidateFolders(opened: string, home: string, sameDevice: (p: string) => boolean): string[] {
///   if (opened === home || home.startsWith(opened + "/")) return [opened];
///   const stopBeforeHome = opened.startsWith(home + "/");
///   const up = [opened];
///   for (let current = opened; ; ) {
///     const parent = dirname(current);
///     if (!parent || (stopBeforeHome && parent === home) || !sameDevice(parent)) break;
///     up.push(parent); current = parent;
///   }
///   return up.reverse();
/// }
/// ```
fn candidate_folders<F>(
    opened: &Path,
    home: &Path,
    same_device: F,
) -> Vec<PathBuf>
where
    F: Fn(&Path) -> bool,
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
        // What:     `let mut single: Vec<PathBuf> = Vec::new();` makes an empty owned list, then pushes the opened folder.
        // Why:      the answer type is the same list as the walking branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const single: string[] = [opened];
        // ```
        let mut single: Vec<PathBuf> = Vec::new();
        // What:     `single.push(opened.to_path_buf());` copies the borrowed path into an owned path in the list.
        // Why:      the returned list must outlive the borrowed input paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // single.push(opened);
        // ```
        single.push(opened.to_path_buf());
        // What:     `return single;` hands the one-folder list back as the function's value.
        // Why:      the opened folder is the only candidate in this case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return single;
        // ```
        return single;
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
        // What:     `if !same_device(parent) { break; }` stops when the parent is not on the opened folder's drive.
        // Why:      the search ends at the edge of the drive and never writes into an enclosing filesystem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!sameDevice(parent)) break;
        // ```
        if !same_device(parent) {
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
    // What:     `use std::os::unix::fs::MetadataExt;` brings the Unix extension trait that adds `.dev()`.
    // Why:      the standard cross-platform `Metadata` exposes no drive identifier, so Unix adds it through a trait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import type { Stats } from "node:fs";
    // ```
    use std::os::unix::fs::MetadataExt;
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
    // What:     `digits.bytes().all(|byte| ...)` checks that every byte is a lowercase hex digit;
    //           `.bytes()` walks the text as bytes, and the closure answers one byte's test.
    // Why:      uppercase or other characters are not the exact lowercase form the app writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (![...digits].every((c) => /[0-9a-f]/.test(c))) return undefined;
    // ```
    if !digits
        .bytes()
        .all(|byte| return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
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
    for entry in fs::read_dir(app_folder)? {
        // What:     `let entry = entry?;` unwraps one directory entry or returns its read error.
        // Why:      an unreadable entry cannot be judged as a lock file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // entry is already read
        // ```
        let entry = entry?;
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
    // What:     `let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |duration| return duration.as_nanos());`
    //           reads the clock as nanoseconds since the epoch, or zero if the clock is before it.
    // Why:      the time adds variety across separate starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = BigInt(Date.now()) * 1_000_000n;
    // ```
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| return duration.as_nanos());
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
pub fn hold_writer_number(
    app_folder: &Path,
) -> io::Result<HeldWriterNumber> {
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
                Err(error) => return Err(error),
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

/// What:
/// `fn fnv1a(bytes: &[u8]) -> u64` hashes bytes with the standard 64-bit FNV-1a function.
/// `&[u8]` borrows one byte slice read-only (siblings:
/// `Vec<u8>`,
/// an owned growable buffer,
/// and `[u8; N]`,
/// a fixed array).
/// Why:
/// a library path and a file name become short,
/// stable file names in the app folder without a new dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fnv1a(bytes: Uint8Array): bigint {
///   let hash = FNV_OFFSET_BASIS;
///   for (const b of bytes) { hash ^= BigInt(b); hash = (hash * FNV_PRIME) & 0xffffffffffffffffn; }
///   return hash;
/// }
/// ```
fn fnv1a(bytes: &[u8]) -> u64 {
    // What:     `let mut hash = FNV_OFFSET_BASIS;` starts the mutable 64-bit hash at the FNV basis.
    // Why:      FNV-1a mixes every byte into this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = FNV_OFFSET_BASIS;
    // ```
    let mut hash = FNV_OFFSET_BASIS;
    // What:     `for byte in bytes { ... }` visits each byte of the borrowed slice.
    // Why:      every byte of the path or file name must affect the key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of bytes) { ... }
    // ```
    for byte in bytes {
        // What:     `hash ^= u64::from(*byte);` XORs the dereferenced byte (`*byte`, reading the borrowed value) widened to 64 bits into the hash.
        // Why:      XOR is the first half of FNV-1a's per-byte mix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash ^= BigInt(byte);
        // ```
        hash ^= u64::from(*byte);
        // What:     `hash = hash.wrapping_mul(FNV_PRIME);` multiplies modulo 2^64, wrapping overflow instead of panicking.
        // Why:      the wrap is part of FNV-1a's definition and keeps the hash a fixed width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = BigInt.asUintN(64, hash * FNV_PRIME);
        // ```
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // What:     `return hash;` returns the completed 64-bit hash.
    // Why:      the caller formats it as sixteen hex digits in a file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash;
    // ```
    return hash;
}

/// What:
/// `pub fn own_write_state_path(app_folder: &Path, library_root: &Path, own_file_name: &str) -> PathBuf`
/// names the app-folder file that keeps one library's last written length and last record.
/// `library_root` borrows the library folder;
/// `own_file_name` borrows the name of the app's own cache file in that library
/// (siblings:
/// `String`,
/// an owned name,
/// and `&Path`,
/// a path with separators).
/// Why:
/// the record must live in the app folder,
/// not in the library a sync or copy can carry to another computer,
/// and each library and each of its own files needs its own record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownWriteStatePath(appFolder: string, libraryRoot: string, ownFileName: string): string {
///   return join(appFolder, `own-write-${fnv1a(libraryRoot)}-${fnv1a(ownFileName)}.bin`);
/// }
/// ```
pub fn own_write_state_path(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
) -> PathBuf {
    // What:     `let resolved = fs::canonicalize(library_root).unwrap_or_else(|_| return library_root.to_path_buf());`
    //           uses the real library path when it exists, else the given path as it is.
    // Why:      a relative and an absolute spelling of one library must share one state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = existsSync(libraryRoot) ? realpathSync(libraryRoot) : libraryRoot;
    // ```
    let resolved =
        fs::canonicalize(library_root).unwrap_or_else(|_| return library_root.to_path_buf());
    // What:     `let library_key = fnv1a(resolved.as_os_str().as_encoded_bytes());` hashes the library path's bytes.
    // `.as_encoded_bytes()` gives a consistent byte view of an OS path string (siblings: `.to_str()`, which drops non-UTF-8, and `.display()`, which is for people).
    // Why:      the path becomes a short file-name component that keeps any non-UTF-8 name distinct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const libraryKey = fnv1a(encodePath(resolved));
    // ```
    let library_key = fnv1a(resolved.as_os_str().as_encoded_bytes());
    // What:     `let file_key = fnv1a(own_file_name.as_bytes());` hashes the own cache file's name.
    // Why:      the facts file and the listening-state file of one library need separate last-write records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileKey = fnv1a(new TextEncoder().encode(ownFileName));
    // ```
    let file_key = fnv1a(own_file_name.as_bytes());
    // What:     `return app_folder.join(format!("..."));` builds `<app-folder>/own-write-<library>-<file>.bin`.
    // Why:      the exact deterministic name lets the caller find the record without listing the app folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(appFolder, `own-write-${libraryKey}-${fileKey}.bin`);
    // ```
    return app_folder.join(format!(
        "{OWN_WRITE_FILE_PREFIX}{library_key:016x}-{file_key:016x}{OWN_WRITE_FILE_SUFFIX}"
    ));
}

/// What:
/// `pub fn load_own_write_position(app_folder: &Path, library_root: &Path, own_file_name: &str) -> io::Result<Option<OwnWritePosition>>`
/// reads the recorded length and last record,
/// or `None` when the installation never recorded one.
/// Why:
/// the caller compares these two values with its own cache file before the first write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadOwnWritePosition(appFolder: string, libraryRoot: string, ownFileName: string): OwnWritePosition | null {
///   const bytes = readFileMaybe(ownWriteStatePath(appFolder, libraryRoot, ownFileName));
///   if (!bytes) return null;
///   return { length: readBigUint64BE(bytes, 0), lastRecord: bytes.subarray(8) };
/// }
/// ```
pub fn load_own_write_position(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
) -> io::Result<Option<OwnWritePosition>> {
    // What:     `let path = own_write_state_path(...);` names the library's state file in the app folder.
    // Why:      reading uses the same deterministic place storing did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
    // ```
    let path = own_write_state_path(app_folder, library_root, own_file_name);
    // What:     `let bytes = match fs::read(&path) { ... }` reads the whole record, answering `Ok(None)` when absent and returning other read errors.
    // Why:      an installation that has not written this file yet has no recorded position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes;
    // try { bytes = readFileSync(path); } catch (e) { if (e.code === "ENOENT") return null; throw e; }
    // ```
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    // What:     `if bytes.len() < OWN_WRITE_LENGTH_BYTES { return Err(...); }` refuses a truncated state record with an invalid-data error.
    // Why:      a state file too short to hold its length field cannot answer the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < OWN_WRITE_LENGTH_BYTES) throw new Error("state file is too short");
    // ```
    if bytes.len() < OWN_WRITE_LENGTH_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "the recorded write file {} is shorter than its length field",
                path.display()
            ),
        ));
    }
    // What:     `let mut length_bytes = [0u8; OWN_WRITE_LENGTH_BYTES];` makes a stack array of eight zero bytes to hold the length field.
    // Why:      `u64::from_be_bytes` takes a fixed `[u8; 8]` array rather than a slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthBytes = new Uint8Array(8);
    // ```
    let mut length_bytes = [0u8; OWN_WRITE_LENGTH_BYTES];
    // What:     `length_bytes.copy_from_slice(&bytes[..OWN_WRITE_LENGTH_BYTES]);` copies the first eight bytes into that array.
    // Why:      those are the big-endian length the store wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lengthBytes.set(bytes.subarray(0, 8));
    // ```
    length_bytes.copy_from_slice(&bytes[..OWN_WRITE_LENGTH_BYTES]);
    // What:     `let length = u64::from_be_bytes(length_bytes);` decodes the eight bytes as an unsigned 64-bit length.
    // Why:      the comparison uses the exact byte count as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = readBigUint64BE(lengthBytes, 0);
    // ```
    let length = u64::from_be_bytes(length_bytes);
    // What:     `let last_record = bytes[OWN_WRITE_LENGTH_BYTES..].to_vec();` copies every byte after the length into an owned vector.
    // Why:      the stored last record can be any length the caller wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastRecord = bytes.subarray(8);
    // ```
    let last_record = bytes[OWN_WRITE_LENGTH_BYTES..].to_vec();
    // What:     `return Ok(Some(OwnWritePosition { length, last_record }));` returns the present recorded position.
    // Why:      the caller can compare it with its file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { length, lastRecord };
    // ```
    return Ok(Some(OwnWritePosition {
        length,
        last_record,
    }));
}

/// What:
/// `pub fn store_own_write_position(app_folder: &Path, library_root: &Path, own_file_name: &str, position: &OwnWritePosition) -> io::Result<()>`
/// writes the recorded length and last record atomically into the library's state file in the app folder.
/// Why:
/// after each write the caller records what it wrote so the next first write can notice a different file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeOwnWritePosition(appFolder: string, libraryRoot: string, ownFileName: string, position: OwnWritePosition): void {
///   const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileAtomic(path, concat(bigUint64BE(position.length), position.lastRecord));
/// }
/// ```
pub fn store_own_write_position(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
    position: &OwnWritePosition,
) -> io::Result<()> {
    // What:     `let path = own_write_state_path(...);` names the state file for this library and own cache file.
    // Why:      storing writes the same place loading reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
    // ```
    let path = own_write_state_path(app_folder, library_root, own_file_name);
    // What:     `if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }` makes the app folder when absent.
    // Why:      the first save may run before the folder was made for any other reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true });
    // ```
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // What:     `let mut bytes = Vec::with_capacity(OWN_WRITE_LENGTH_BYTES + position.last_record.len());` reserves the record bytes in one owned buffer.
    // Why:      the length field and last record are written together as one complete new file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(8 + position.lastRecord.length);
    // ```
    let mut bytes = Vec::with_capacity(OWN_WRITE_LENGTH_BYTES + position.last_record.len());
    // What:     `bytes.extend_from_slice(&position.length.to_be_bytes());` appends the length's eight big-endian bytes.
    // Why:      the loader decodes exactly these bytes as the length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(bigUint64ToBytesBE(position.length), 0);
    // ```
    bytes.extend_from_slice(&position.length.to_be_bytes());
    // What:     `bytes.extend_from_slice(&position.last_record);` appends the last record's raw bytes after the length.
    // Why:      the loader returns these bytes unchanged for the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(position.lastRecord, 8);
    // ```
    bytes.extend_from_slice(&position.last_record);
    // What:     `return replace_file(&path, &bytes);` replaces the state file whole through the existing atomic writer.
    // Why:      a killed save leaves either the old or the new record, never a half record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileAtomic(path, bytes);
    // ```
    return replace_file(&path, &bytes);
}

/// What:
/// `pub fn own_file_verdict(recorded: Option<&OwnWritePosition>, file_length: u64, last_record: &[u8]) -> OwnFileVerdict`
/// says `StillMine` when the file's length and last record match what this installation recorded,
/// else `TakeNewNumber`.
/// Why:
/// this is the decision before the first write that catches a copied or synced file changed by another writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownFileVerdict(recorded: OwnWritePosition | null, fileLength: bigint, lastRecord: Uint8Array): OwnFileVerdict {
///   if (recorded) return recorded.length === fileLength && bytesEqual(recorded.lastRecord, lastRecord) ? "still-mine" : "take-new-number";
///   return fileLength === 0 && lastRecord.length === 0 ? "still-mine" : "take-new-number";
/// }
/// ```
pub fn own_file_verdict(
    recorded: Option<&OwnWritePosition>,
    file_length: u64,
    last_record: &[u8],
) -> OwnFileVerdict {
    // What:     `return match recorded { ... };` compares the optional recorded position with the observed file:
    //           a matching recorded position is still mine,
    //           any other recorded position differs and takes a new number,
    //           no record with an empty file is a first write,
    //           and no record with a nonempty file belongs to someone else.
    // Why:      both the length and the last record must match,
    //           and a fresh installation's absent cache file may be created under its first number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (recorded) return recorded.length === fileLength && equalBytes(recorded.lastRecord, lastRecord) ? StillMine : TakeNewNumber;
    // return fileLength === 0 && lastRecord.length === 0 ? StillMine : TakeNewNumber;
    // ```
    return match recorded {
        Some(position)
            if position.length == file_length && position.last_record.as_slice() == last_record =>
        {
            OwnFileVerdict::StillMine
        }
        Some(_) => OwnFileVerdict::TakeNewNumber,
        None if file_length == 0 && last_record.is_empty() => OwnFileVerdict::StillMine,
        None => OwnFileVerdict::TakeNewNumber,
    };
}

/// Unit tests of `music_folder_cache`,
/// in the sidecar file `music_folder_cache_tests.rs`.
#[cfg(test)]
#[path = "music_folder_cache_tests.rs"]
mod tests;

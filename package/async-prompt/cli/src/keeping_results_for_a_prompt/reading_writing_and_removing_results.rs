//! What:
//! Writes one result into a prompt's results folder whole by atomic rename,
//! reads every result present,
//! and removes the folder.
//! Why:
//! A reader must see either no result for a segment or the whole of it,
//! never half of a write,
//! and the folder must be gone when its owner ends.
//! Each result file holds only the text after its rewrites,
//! and its name is the encoded segment name.
//! A temporary file beside it is hidden and lacks the result suffix until it is whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_results_for_a_prompt/reading_writing_and_removing_results.ts
//! function writeResult(folder: string, segmentName: string, text: string): void;
//! function readResults(folder: string): Map<string, string>;
//! function removeResultsFolder(folder: string): void;
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` is the standard table of Rust that keeps its keys in sorted order.
/// Its sibling `HashMap` looks a key up faster but forgets the order.
/// Why:
/// Reading every result returns them by segment name in the same order on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes,
/// renames,
/// makes and removes files and folders.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Results are written by rename,
/// read back,
/// and the whole folder is removed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the kinds of file-system failure.
/// What:
/// `ErrorKind` names the common reasons an operating call failed,
/// such as `AlreadyExists` or `NotFound`.
/// Why:
/// Two writers may make the same nested folder at once,
/// and a folder already removed counts as removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // Node checks error.code === 'EEXIST' or 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the way to state a file's and folder's permission bits.
/// What:
/// `PermissionsExt` is a trait that gives `Permissions::from_mode` and the raw permission mode on Unix.
/// It is under `os::unix` because permission bits are a Unix concept;
/// Windows uses access control lists instead.
/// Why:
/// Nested folders must be `0700` and each result file `0600`,
/// which a person's umask could otherwise decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Reading,
/// writing and removing results only look at the folder paths given to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The destination path,
/// its temporary neighbour and the folders of a long segment name are put together here and kept while they are used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the integer that names each temporary file.
/// What:
/// `AtomicU64` is a whole number of 64 bits that can be changed safely from several threads at once,
/// unlike a plain `u64`,
/// and without a lock unlike `Mutex<u64>`.
/// Why:
/// Each temporary file needs a number of its own even if two writes happen together in one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// let nextTemporaryFileNumber: bigint = 0n;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory-order choice for that shared number.
/// What:
/// `Ordering` says how strictly an atomic operation orders other memory operations;
/// `Relaxed` only guarantees that the operation itself is one indivisible step.
/// Why:
/// The number only has to be different for each caller in this process,
/// so no other memory needs ordering around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS changes numbers on one thread.
/// ```
use std::sync::atomic::Ordering;

/// Import the part that encodes a segment name for a file name.
/// What:
/// `encoded_file_name_parts` turns a segment name into safe path components,
/// `decode_segment_name_from_relative_path` turns a result file's relative path back into its name,
/// and `RESULT_FILE_SUFFIX` marks a finished result file.
/// Why:
/// Both writing and reading use the same encoding,
/// so every result found under the folder maps back to the segment name it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeSegmentNameFromRelativePath, encodedFileNameParts, RESULT_FILE_SUFFIX } from './encoding_a_segment_name_as_a_file_name.ts';
/// ```
use crate::keeping_results_for_a_prompt::encoding_a_segment_name_as_a_file_name::{
    RESULT_FILE_SUFFIX,
    decode_segment_name_from_relative_path,
    encoded_file_name_parts,
};

/// What:
/// The permission bits for each nested folder of a long encoded name.
/// `u32` is the whole number type `Permissions::from_mode` takes;
/// its siblings `u64` and `i32` would need a conversion first.
/// Why:
/// Only the owner may enter any folder inside the results folder,
/// so every level is `0700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NESTED_FOLDER_MODE = 0o700;
/// ```
const NESTED_FOLDER_MODE: u32 = 0o700;

/// What:
/// The permission bits for each written result file.
/// `u32` is used for the same reason as `NESTED_FOLDER_MODE`.
/// Why:
/// Only the owner may read a result,
/// so each file is `0600` before it is renamed into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_FILE_MODE = 0o600;
/// ```
const RESULT_FILE_MODE: u32 = 0o600;

/// What:
/// The beginning of a temporary file's name beside a result file.
/// Why:
/// A dot hides it from a person's ordinary listing,
/// the name does not end in `.result`,
/// and the rest says it is a file on its way into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPORARY_FILE_PREFIX = '.temporary-';
/// ```
const TEMPORARY_FILE_PREFIX: &str = ".temporary-";

/// What:
/// The first number a temporary file can get in a process.
/// Why:
/// A counter starts at its first whole number,
/// which is named here instead of written in the static's initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_TEMPORARY_FILE_NUMBER = 0n;
/// ```
const FIRST_TEMPORARY_FILE_NUMBER: u64 = 0;

/// What:
/// How much the temporary file counter grows for each new file.
/// Why:
/// Each call must get the next number,
/// so the step is one and is named beside the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_TEMPORARY_FILE_NUMBER_STEP = 1n;
/// ```
const NEXT_TEMPORARY_FILE_NUMBER_STEP: u64 = 1;

/// What:
/// The last number given to a temporary file in this process.
/// `AtomicU64` is shared safely between threads and `Mutex<u64>` would add a lock nobody needs.
/// Why:
/// Two writes in one process must not choose the same temporary file name,
/// and with this counter the choice needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextTemporaryFileNumber = FIRST_TEMPORARY_FILE_NUMBER;
/// ```
static NEXT_TEMPORARY_FILE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_TEMPORARY_FILE_NUMBER);

/// What:
/// Sets one result folder's or file's permission bits on Unix and leaves them unchanged on Windows.
/// Why:
/// Unix requires `0700` folders and `0600` files despite a person's umask,
/// while Windows uses access lists instead of these bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void { if (process.platform !== 'win32') chmodSync(path, mode); }
/// ```
#[cfg(unix)]
fn set_private_permissions(
    path: &Path,
    mode: u32,
) -> Result<(), std::io::Error> {
    // `Permissions::from_mode(mode)` builds the exact permission bits to apply.
    return fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

/// What:
/// Leaves a Windows result folder's or file's permissions unchanged.
/// Why:
/// The write already succeeded,
/// and access lists are not Unix permission bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void {}
/// ```
#[cfg(not(unix))]
fn set_private_permissions(
    _path: &Path,
    _mode: u32,
) -> Result<(), std::io::Error> {
    // `Ok(())` reports success without changing any access list.
    return Ok(());
}

/// What:
/// Names a new temporary file beside the result files in one folder,
/// different for every call in this process.
/// Why:
/// Two writes must never share a temporary file,
/// and the temporary file must sit in the same folder as its destination so renaming is one step.
/// A temporary file left by a crash is not swept;
/// the next write replaces a stale file with the same process and number before renaming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryResultPath(folder: string): string {
///   const number = nextTemporaryFileNumber;
///   nextTemporaryFileNumber += NEXT_TEMPORARY_FILE_NUMBER_STEP;
///   return join(folder, `.temporary-${process.pid}-${number}`);
/// }
/// ```
fn temporary_result_path(folder: &Path) -> PathBuf {
    // What:
    // `.fetch_add(NEXT_TEMPORARY_FILE_NUMBER_STEP, Ordering::Relaxed)` returns the old number
    // and adds the named step in one indivisible step.
    // Why:
    // Even two threads writing at the same moment get different numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = nextTemporaryFileNumber;
    // nextTemporaryFileNumber += NEXT_TEMPORARY_FILE_NUMBER_STEP;
    // ```
    let number: u64 =
        NEXT_TEMPORARY_FILE_NUMBER.fetch_add(NEXT_TEMPORARY_FILE_NUMBER_STEP, Ordering::Relaxed);
    // `std::process::id` gives this process's number from the operating system;
    // `u32` is the type it returns on Linux.
    let process_number: u32 = std::process::id();
    // `format!` joins the prefix, the process number and the counter into one file name.
    let name: String = format!("{TEMPORARY_FILE_PREFIX}{process_number}-{number}");
    // `folder.join(name)` puts that file name in the same folder as the result file.
    return folder.join(name);
}

/// What:
/// Makes one nested folder of a long encoded name,
/// private to its owner,
/// or checks that a concurrent writer already made it.
/// Why:
/// A long segment name is split across folders,
/// and two segments sharing a beginning may try to make the same folder at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensurePrivateDirectory(folder: string): void {
///   try { mkdirSync(folder); }
///   catch (error) {
///     if (error.code !== 'EEXIST') throw error;
///     if (!statSync(folder).isDirectory()) throw new Error('not a folder');
///   }
///   chmodSync(folder, NESTED_FOLDER_MODE);
/// }
/// ```
fn ensure_private_directory(folder: &Path) -> Result<(), String> {
    // What:
    // `fs::create_dir(folder)` makes one folder and returns a `Result`.
    // `Result` has two variants: `Ok(())` holds success with no value,
    // and `Err(error)` holds what went wrong.
    // `match` reads whichever variant is present.
    // Why:
    // The folder may already exist because another writer made it,
    // and only that case is allowed to continue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let created;
    // try { mkdirSync(folder); created = { ok: true }; }
    // catch (error) { created = { ok: false, error }; }
    // ```
    let created: Result<(), std::io::Error> = fs::create_dir(folder);
    // `match created` handles success and each kind of failure.
    match created {
        Ok(()) => {}
        // What:
        // `Err(error) if error.kind() == ErrorKind::AlreadyExists` matches a failure saying the folder is already there.
        // Why:
        // A concurrent writer may have made this same folder;
        // anything else means the results cannot be stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // catch: if (error.code === 'EEXIST') { /* check it is a folder */ } else throw error;
        // ```
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            // What:
            // `fs::metadata(folder)` asks the file system about the existing path and returns a `Result`.
            // `&folder` borrows the path without moving it.
            // 'match' turns a failed metadata read into our own error message.
            // Why:
            // An existing file in a folder's place means the result cannot be written,
            // and a failed read is reported rather than hidden.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let metadata;
            // try { metadata = statSync(folder); }
            // catch (error) { throw new Error(`cannot check the results folder ${folder}: ${error}`); }
            // ```
            let metadata: fs::Metadata = match fs::metadata(folder) {
                Ok(metadata) => metadata,
                Err(read_error) => {
                    return Err(format!(
                        "cannot check the results folder {}: {read_error}",
                        folder.display()
                    ));
                }
            };
            // What:
            // `metadata.is_dir()` checks whether the existing entry is a folder.
            // Why:
            // A file where a folder belongs cannot hold the encoded name's next part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!metadata.isDirectory()) throw new Error('not a folder');
            // ```
            if !metadata.is_dir() {
                return Err(format!(
                    "the results path {} is not a folder",
                    folder.display()
                ));
            }
        }
        Err(error) => {
            return Err(format!(
                "cannot make the results folder {}: {error}",
                folder.display()
            ));
        }
    }
    // What:
    // `fs::Permissions::from_mode(NESTED_FOLDER_MODE)` builds permission bits from the named `0700` mode,
    // and `fs::set_permissions` applies them to the folder.
    // Why:
    // An existing folder could have wider permissions,
    // and a new folder takes whatever the umask leaves unless its bits are set explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(folder, NESTED_FOLDER_MODE);
    // ```
    set_private_permissions(folder, NESTED_FOLDER_MODE).map_err(|error| {
            return format!(
                "cannot keep the results folder {} private: {error}",
                folder.display()
            );
        },
    )?;
    // What:
    // `Ok(())` constructs the success variant of `Result` with no value inside.
    // Why:
    // The caller learns the folder exists and is private.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
/// Writes one segment's result text into the prompt's results folder whole,
/// replacing an older result for the same segment.
/// Why:
/// A reader sees either no result or the whole new one,
/// because the text is written to a temporary file and renamed into place in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeResult(folder: string, segmentName: string, text: string): void {
///   const parts = encodedFileNameParts(segmentName);
///   const filePart = parts.pop()!;
///   let leaf = folder;
///   for (const part of parts) { leaf = join(leaf, part); ensurePrivateDirectory(leaf); }
///   const temporary = temporaryResultPath(leaf);
///   const destination = join(leaf, filePart + RESULT_FILE_SUFFIX);
///   try {
///     writeFileSync(temporary, text, 'utf8');
///     chmodSync(temporary, RESULT_FILE_MODE);
///     renameSync(temporary, destination);
///   } catch (error) {
///     try { unlinkSync(temporary); } catch {}
///     throw error;
///   }
/// }
/// ```
pub fn write_result(
    folder: &Path,
    segment_name: &str,
    text: &str,
) -> Result<(), String> {
    // `encoded_file_name_parts` turns the segment name into safe path parts.
    let parts: Vec<String> = encoded_file_name_parts(segment_name);
    // What:
    // `.split_last()` gives the last part and the rest of the list as an `Option`,
    // and `let Some((file_part, directory_parts)) = ... else` takes both out or returns a failure.
    // Why:
    // The last part names the result file,
    // while every earlier part is a nested folder;
    // an empty list cannot happen from the encoder, and is still reported if it ever does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length === 0) throw new Error('no file name part');
    // const filePart = parts[parts.length - 1];
    // const directoryParts = parts.slice(0, -1);
    // ```
    let Some((file_part, directory_parts)) = parts.split_last() else {
        return Err(String::from(
            "the segment name gave no results file name part",
        ));
    };
    // What:
    // `folder.to_path_buf()` copies the borrowed folder path into an owned path that can grow.
    // Why:
    // The nested folder path is built onto this copy while the caller's path stays unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let leafDirectory = folder;
    // ```
    let mut leaf_directory: PathBuf = folder.to_path_buf();
    // What:
    // `for directory_part in directory_parts` walks the earlier parts borrowed from the list.
    // Why:
    // Each earlier part becomes one nested folder under the results folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of directoryParts) { leafDirectory = join(leafDirectory, part); }
    // ```
    for directory_part in directory_parts {
        // `.push(directory_part)` adds that one folder name to the path.
        leaf_directory.push(directory_part);
        // `ensure_private_directory` makes the folder or accepts one a concurrent writer made.
        ensure_private_directory(&leaf_directory)?;
    }
    // `temporary_result_path` names a hidden new file beside the destination.
    let temporary_path: PathBuf = temporary_result_path(&leaf_directory);
    // What:
    // `format!("{file_part}{RESULT_FILE_SUFFIX}")` appends the `.result` suffix to the last part.
    // Why:
    // The reader finds finished results by that suffix,
    // and the temporary file lacks it until renamed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultFileName = filePart + RESULT_FILE_SUFFIX;
    // ```
    let result_file_name: String = format!("{file_part}{RESULT_FILE_SUFFIX}");
    // `leaf_directory.join(result_file_name)` puts the result file's name in its last folder.
    let destination_path: PathBuf = leaf_directory.join(result_file_name);
    // What:
    // `fs::write(&temporary_path, text.as_bytes())` creates or truncates the temporary file
    // and writes every byte of the text.
    // `.as_bytes()` lends the text's UTF-8 bytes without copying them.
    // `&temporary_path` lends the path to the call instead of moving it.
    // Why:
    // The destination stays absent or whole while the new contents are written elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(temporaryPath, Buffer.from(text, 'utf8'));
    // ```
    if let Err(error) = fs::write(&temporary_path, text.as_bytes()) {
        // A failed write's temporary file is removed; a cleanup failure must not hide the write error.
        let _ = fs::remove_file(&temporary_path);
        return Err(format!(
            "cannot write the result file {}: {error}",
            temporary_path.display()
        ));
    }
    // What:
    // `fs::set_permissions` gives the temporary file exactly `0600` before it replaces the old file.
    // Why:
    // Only the owner may read a result file, whatever the account's umask is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(temporaryPath, RESULT_FILE_MODE);
    // ```
    if let Err(error) = set_private_permissions(&temporary_path, RESULT_FILE_MODE) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!(
            "cannot keep the result file {} private: {error}",
            temporary_path.display()
        ));
    }
    // What:
    // `fs::rename(&temporary_path, &destination_path)` moves the finished temporary file onto the result file's name
    // in one step,
    // replacing an older result there if one exists.
    // Why:
    // This is the whole write that a reader can see:
    // before it no result or the old result is there, and after it the new result is whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameSync(temporaryPath, destinationPath);
    // ```
    if let Err(error) = fs::rename(&temporary_path, &destination_path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!(
            "cannot put the result file {} into place: {error}",
            destination_path.display()
        ));
    }
    // What:
    // `Ok(())` constructs the success variant of `Result` with no value inside.
    // Why:
    // The caller learns the result is in place and whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
/// Reads every result present in a prompt's results folder into a map by segment name.
/// Why:
/// The shell asks for all results so far at any moment;
/// a missing folder,
/// a file that vanishes as the owner ends,
/// or a damaged result is skipped instead of failing the prompt.
/// An explicit work list visits nested folders without recursing,
/// because a segment name can be long enough to make many levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readResults(folder: string): Map<string, string> {
///   const results = new Map<string, string>();
///   const pending = [folder];
///   while (pending.length > 0) {
///     const directory = pending.pop()!;
///     let entries;
///     try { entries = readdirSync(directory, { withFileTypes: true }); } catch { continue; }
///     for (const entry of entries) {
///       const path = join(directory, entry.name);
///       if (entry.isDirectory()) { pending.push(path); continue; }
///       if (!entry.isFile()) continue;
///       if (!entry.name.endsWith(RESULT_FILE_SUFFIX)) continue;
///       const relative = path.slice(folder.length + 1);
///       const name = decodeSegmentNameFromRelativePath(relative);
///       if (name === undefined) continue;
///       let text;
///       try { text = readFileSync(path, 'utf8'); } catch { continue; }
///       results.set(name, text);
///     }
///   }
///   return results;
/// }
/// ```
pub fn read_results(folder: &Path) -> BTreeMap<String, String> {
    // `BTreeMap::new()` makes an empty sorted map for the results found.
    let mut results: BTreeMap<String, String> = BTreeMap::new();
    // `Vec::new()` makes an empty work list of folders still to visit.
    let mut pending: Vec<PathBuf> = Vec::new();
    // `folder.to_path_buf()` copies the starting folder into the work list.
    pending.push(folder.to_path_buf());
    // What:
    // `while let Some(directory) = pending.pop()` takes one folder from the work list
    // and repeats until the list is empty.
    // Why:
    // An explicit work list visits every nested folder without using recursion on the call stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (pending.length > 0) { const directory = pending.pop()!; /* ... */ }
    // ```
    while let Some(directory) = pending.pop() {
        // What:
        // `fs::read_dir(&directory)` lists the folder's entries and returns a `Result`.
        // `match` takes the entries on success and skips this folder on any failure,
        // such as the folder having been removed as its owner ended.
        // Why:
        // A missing results folder simply has no results yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entries;
        // try { entries = readdirSync(directory); } catch { continue; }
        // ```
        let entries: fs::ReadDir = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        // What:
        // `for entry_result in entries` walks each listed entry's `Result` one at a time.
        // Why:
        // An entry can vanish between listing and reading while the folder is being removed or written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of entries) { /* ... */ }
        // ```
        for entry_result in entries {
            // `match entry_result` skips an entry whose listing failed.
            let entry: fs::DirEntry = match entry_result {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            // What:
            // `entry.file_type()` gives whether the entry is a folder,
            // a file or a link,
            // without following a link to something else.
            // `match` skips the entry when that answer is unavailable.
            // Why:
            // Only our own folders are visited and only whole result files are read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let fileType;
            // try { fileType = entry.isDirectory() ? 'dir' : entry.isFile() ? 'file' : 'other'; }
            // catch { continue; }
            // ```
            let file_type: fs::FileType = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            // `.path()` builds the full path of this entry from its folder and name.
            let path: PathBuf = entry.path();
            // If the entry is a nested folder, add it to the work list and go on.
            if file_type.is_dir() {
                pending.push(path);
                continue;
            }
            // Anything that is not an ordinary file is skipped.
            if !file_type.is_file() {
                continue;
            }
            // What:
            // `entry.file_name()` gives the entry's name as operating system text.
            // Why:
            // The name tells whether this is a finished result file before the file is read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fileName = entry.name;
            // ```
            let file_name: std::ffi::OsString = entry.file_name();
            // What:
            // `.to_str()` lends the name as UTF-8 text and gives `None` if its bytes are not valid text.
            // `let Some(file_name_text) = ... else` skips a name that is not text.
            // Why:
            // Result files this program writes always end in the ASCII suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fileNameText = fileName;
            // if (fileNameText === undefined) continue;
            // ```
            let Some(file_name_text) = file_name.to_str() else {
                continue;
            };
            // `.ends_with(RESULT_FILE_SUFFIX)` keeps only finished result files,
            // skipping temporary files and anything else.
            if !file_name_text.ends_with(RESULT_FILE_SUFFIX) {
                continue;
            }
            // What:
            // `.strip_prefix(folder)` removes the results folder from the front of the full path
            // and gives the rest as a `Result`.
            // `match` skips an entry whose path somehow does not start with the folder.
            // Why:
            // Decoding works on the relative path inside the folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relativePath = path.slice(folder.length + 1);
            // ```
            let relative_path: &Path = match path.strip_prefix(folder) {
                Ok(relative_path) => relative_path,
                Err(_) => continue,
            };
            // What:
            // `decode_segment_name_from_relative_path(relative_path)` gives the segment name or `None`.
            // `let Some(segment_name) = ... else` skips a path this program did not encode.
            // Why:
            // A reader should never fail because of an unrelated file another program left in the folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const segmentName = decodeSegmentNameFromRelativePath(relativePath);
            // if (segmentName === undefined) continue;
            // ```
            let Some(segment_name) = decode_segment_name_from_relative_path(relative_path) else {
                continue;
            };
            // What:
            // `fs::read_to_string(&path)` reads the whole result file as UTF-8 text and returns a `Result`.
            // `match` skips the file on any failure, including it vanishing as the owner ends.
            // Why:
            // `rename` made the file whole before it appeared with the result suffix,
            // so a readable result is complete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let text;
            // try { text = readFileSync(path, 'utf8'); } catch { continue; }
            // ```
            let text: String = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => continue,
            };
            // `.insert(segment_name, text)` stores the result under its segment name,
            // replacing any earlier one for the same name.
            results.insert(segment_name, text);
        }
    }
    // `return results;` hands every result found to the caller.
    return results;
}

/// What:
/// Removes a prompt's results folder and everything inside it.
/// Why:
/// The design says the folder is removed when the worker ends,
/// and a folder already gone counts as removed so ending twice is safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeResultsFolder(folder: string): void {
///   try { rmSync(folder, { recursive: true, force: true }); }
///   catch (error) { if (error.code !== 'ENOENT') throw error; }
/// }
/// ```
pub fn remove_results_folder(folder: &Path) -> Result<(), String> {
    // What:
    // `fs::remove_dir_all(folder)` removes the folder and every entry inside it,
    // and returns a `Result`.
    // Why:
    // The owner is ending,
    // so no result in the folder is needed after this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(folder, { recursive: true });
    // ```
    let removed: Result<(), std::io::Error> = fs::remove_dir_all(folder);
    // `match removed` treats a missing folder as already removed and reports every other failure.
    match removed {
        Ok(()) => return Ok(()),
        // What:
        // `Err(error) if error.kind() == ErrorKind::NotFound` matches a failure saying the folder is already gone.
        // Why:
        // Ending twice, or a folder removed by the system when the session ended, already has the wanted state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // catch: if (error.code === 'ENOENT') return;
        // ```
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "cannot remove the results folder {}: {error}",
                folder.display()
            ));
        }
    }
}

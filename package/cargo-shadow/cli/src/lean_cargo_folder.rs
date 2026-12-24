//! What:
//! The name Cargo gives the build folder of a workspace,
//! and the record of which workspace stands behind such a name.
//! A `build.build-dir` that ends in `{workspace-path-hash}` makes one folder for each workspace,
//! and nothing inside that folder says which one.
//! Why:
//! The folder of a workspace that no longer exists can never be built in again,
//! so the cleanup removes it at once,
//! and for that it has to know whose folder it is.
//!
//! Cargo expands the template as `short_hash(canonicalize(workspace manifest))`
//! (`src/context/mod.rs` and `src/util/hex.rs` of Cargo at commit `27b02cce6f8ff92dbf8656e555562a9f7af4c850`):
//! the `u64` of rustc's stable SipHash of the path,
//! its bytes written little end first as 16 hexadecimal digits,
//! the first two naming a shard folder and the other 14 the folder in it.
//! A later Cargo may name folders differently.
//! Nothing is lost then:
//! a name computed here matches no folder,
//! no folder is made and none is removed for it.
//!
//! The record is one file for each folder name in the state directory,
//! holding the manifest's path.
//! It is not written into Cargo's folder:
//! a file made there moves the folder's own time,
//! which the age rule reads,
//! and the folder of a first build does not exist when the shadow hands over to Cargo.
//! A record proves itself,
//! because the hash of the path it holds must be its own name,
//! so a record that names another workspace is not believed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cargoFolderKey(manifest: string): string
//! export function recordWorkspace(state: string, key: string, manifest: string): boolean
//! export function readRecord(state: string, key: string): string | undefined
//! ```

/// Import the hasher Cargo names its folders with.
/// What:
///     `rustc_stable_hash` is the small library of the Rust compiler's own repository that hashes values
///     the same way on every machine.
///     `StableSipHasher128` is its hasher,
///     the one `src/util/hasher.rs` of Cargo uses.
/// Why:
///     Only the very same hash gives the very same folder name.
///     The standard library's hasher is free to change from release to release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use rustc_stable_hash::StableSipHasher128;
/// Import the trait that feeds a value to a hasher and the trait that reads the result.
/// What:
///     `Hash` is what a value implements so it can be fed to a hasher,
///     `Hasher` is what gives `finish`,
///     the number.
/// Why:
///     A path is fed to the hasher exactly as Cargo feeds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `createHash(..).update(value).digest()`
/// ```
use std::hash::{
    Hash,
    Hasher,
};
/// Import files,
/// words of a command line and paths.
/// What:
///     `fs` reads and writes files,
///     `OsString` is text as the operating system holds it,
///     which need not be valid text,
///     `Write` adds `write_all`,
///     and `Path` is a borrowed path where `PathBuf` is an owned one.
/// Why:
///     Records are read and written,
///     and the shadow passes the words it was started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, renameSync, writeFileSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::{
        Path,
        PathBuf,
    },
};

/// The folder inside the state directory that holds one record for each folder name.
pub const RECORDS_FOLDER: &str = "lean-cargo-folder-workspaces";

/// The number of hexadecimal digits of a folder name,
/// shard included:
/// the 8 bytes of a `u64`.
pub const KEY_DIGITS: usize = 16;

/// The number of those digits that name the shard folder.
const SHARD_DIGITS: usize = 2;

/// What:
/// `pub fn cargo_folder_key(manifest: &Path) -> String` is the 16 digits Cargo makes of a workspace's manifest.
/// `&Path` lends the path and `String` is new text the caller owns.
/// The path is resolved through its links first,
/// and hashed as written when it is not there,
/// as Cargo does.
/// Why:
/// The folder of a workspace is found by these digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoFolderKey(manifest: string): string
/// ```
pub fn cargo_folder_key(manifest: &Path) -> String {
    // What: `fs::canonicalize` follows every link and answers a `Result`: success with the path, or a failure.
    // `unwrap_or_else` takes the path out of a success, and for a failure calls the closure `|_| ..`
    // (an arrow function that ignores its argument), which copies the path as written.
    // Why: Cargo does exactly this, so a manifest that is gone still hashes to the name it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let real: string; try { real = realpathSync(manifest) } catch { real = manifest }
    // ```
    let real: PathBuf = fs::canonicalize(manifest).unwrap_or_else(|_| return manifest.to_path_buf());
    // With no `;` the value is what the function returns.
    return key_of_resolved(&real);
}

/// What:
/// `pub fn key_of_resolved(real: &Path) -> String` is the 16 digits of a path whose links are already followed.
/// Why:
/// The shadow has that path,
/// and following its links a second time would be work in every build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyOfResolved(real: string): string
/// ```
pub fn key_of_resolved(real: &Path) -> String {
    // What: `let mut` declares a value that changes; `new()` makes an empty hasher.
    // Why: the path is fed into it below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasher = createHash('siphash')
    // ```
    let mut hasher: StableSipHasher128 = StableSipHasher128::new();
    // `&mut hasher` lends the hasher to be changed.
    real.hash(&mut hasher);
    // What: `Hasher::finish` answers a `u64`, an unsigned 64-bit number (not `i64`, and not TS `number`, which is
    // exact only to 53 bits); `to_le_bytes` is its 8 bytes, the least significant first; `hex` spells them.
    // With no `;` the value is what the function returns.
    // Why: this is the spelling of Cargo's folder names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(littleEndian(hasher.digest())).toString('hex')
    // ```
    return crate::verify::hex(&Hasher::finish(&hasher).to_le_bytes());
}

/// What:
/// `pub fn folder_of_key(base: &Path, key: &str) -> PathBuf` is the folder a name has under a build base.
/// `&str` is borrowed text,
/// and `key[..2]` its first two bytes,
/// `key[2..]` the rest.
/// Why:
/// One place knows that the first two digits are a folder of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOfKey = (base: string, key: string): string => join(base, key.slice(0, 2), key.slice(2))
/// ```
pub fn folder_of_key(
    base: &Path,
    key: &str,
) -> PathBuf {
    return base.join(&key[..SHARD_DIGITS]).join(&key[SHARD_DIGITS..]);
}

/// What:
/// `pub fn cargo_folder(base: &Path, manifest: &Path) -> PathBuf` is the folder Cargo makes for a manifest.
/// Why:
/// It is the two steps above in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoFolder = (base: string, manifest: string): string => folderOfKey(base, cargoFolderKey(manifest))
/// ```
pub fn cargo_folder(
    base: &Path,
    manifest: &Path,
) -> PathBuf {
    return folder_of_key(base, &cargo_folder_key(manifest));
}

/// What:
/// `pub fn read_record(state: &Path, key: &str) -> Option<PathBuf>` is the manifest recorded for a folder name.
/// `Option<T>` is a `T` or nothing,
/// TS `T | undefined`.
/// Nothing is answered for no record,
/// a record that cannot be read,
/// and a record whose path does not hash to the name.
/// Why:
/// A folder whose record cannot be trusted is judged by its age,
/// as a folder with no record is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecord(state: string, key: string): string | undefined
/// ```
pub fn read_record(
    state: &Path,
    key: &str,
) -> Option<PathBuf> {
    // What: `read_small_text` reads at most the given number of bytes of a regular file and waits on nothing.
    // `.ok()?` turns success into a value and, on failure, leaves this function answering nothing.
    // Why: a pipe at the name must not hold the pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryRead(join(state, RECORDS_FOLDER, key)); if (text === undefined) return undefined
    // ```
    let text: String = crate::lean_text::read_small_text(
        &state.join(RECORDS_FOLDER).join(key),
        crate::lean_keyed_folder::LEDGER_BYTES,
    )
    .ok()?;
    // What: `strip_suffix('\n')?` takes off the newline the writer ends with, or answers nothing when there is none.
    // Why: a record cut short by a power loss has no newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!text.endsWith('\n')) return undefined
    // ```
    let manifest: PathBuf = PathBuf::from(text.strip_suffix('\n')?);
    // `!=` compares the two texts; `None` is the empty case of `Option`.
    if cargo_folder_key(&manifest) != key {
        return None;
    }
    // `Some(..)` is the filled case of `Option`.
    return Some(manifest);
}

/// What:
/// `pub fn record_workspace(state: &Path, key: &str, manifest: &Path) -> Result<bool, String>` writes the record of
/// a manifest under its folder name `key`,
/// unless it is already there.
/// `Result<bool, String>` is success saying whether a file was written,
/// or a failure saying why.
/// Why:
/// Most calls find the record written and only read it.
/// The file is not synced:
/// a record lost to a power cut costs a folder one day of waiting,
/// and the next pass or build writes it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordWorkspace(state: string, key: string, manifest: string): boolean // throws
/// ```
pub fn record_workspace(
    state: &Path,
    key: &str,
    manifest: &Path,
) -> Result<bool, String> {
    // What: `to_str()` is the path as text, or nothing when its bytes are not valid text; `let .. else` takes it
    // out or returns the failure `Err(..)`.
    // Why: the record is one line of text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = manifest
    // ```
    let Some(text) = manifest.to_str() else {
        return Err(format!("{} is not UTF-8", manifest.display()));
    };
    // A path holding a newline would be read back as another path.
    if text.contains('\n') {
        return Err(format!("{} holds a newline", manifest.display()));
    }
    let folder: PathBuf = state.join(RECORDS_FOLDER);
    // What: `read_small_text` reads the record when there is one; `matches!` is true when the read succeeded and the
    // text held is this line. `format!` builds the line.
    // Why: a record that already says this is left as it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tryRead(join(folder, key)) === `${text}\n`) return false
    // ```
    let held: std::io::Result<String> =
        crate::lean_text::read_small_text(&folder.join(key), crate::lean_keyed_folder::LEDGER_BYTES);
    if matches!(&held, Ok(line) if *line == format!("{text}\n")) {
        // `Ok(..)` is the success case of `Result`.
        return Ok(false);
    }
    // What: `write_record` below answers an `io::Result`; `map_err` turns its failure into a sentence,
    // and `?` returns that failure at once.
    // Why: the caller says why nothing was written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeRecord(folder, key, text) } catch (e) { throw new Error(`${folder}: ${e}`) }
    // ```
    write_record(&folder, key, text)
        .map_err(|error| return format!("{}: {error}", folder.display()))?;
    return Ok(true);
}

/// What:
/// `fn write_record(folder: &Path, key: &str, text: &str) -> std::io::Result<()>` writes under another name and
/// renames it into place.
/// `()` is "nothing to hand back",
/// TS `void`.
/// Why:
/// A reader sees the whole record or none,
/// with no lock between two runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecord(folder: string, key: string, text: string): void
/// ```
fn write_record(
    folder: &Path,
    key: &str,
    text: &str,
) -> std::io::Result<()> {
    // `?` returns a failure at once.
    fs::create_dir_all(folder)?;
    // What: `tempfile::NamedTempFile::new_in` makes a file with a name nobody else has, inside `folder`;
    // it removes itself when dropped unless it is persisted.
    // Why: two runs writing one record never share a half-written file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = join(folder, `.tmp-${randomUUID()}`)
    // ```
    let mut staged: tempfile::NamedTempFile = tempfile::NamedTempFile::new_in(folder)?;
    // `writeln!` writes the text and a newline into the file.
    writeln!(staged, "{text}")?;
    // What: `persist` renames the file to its final name; its failure carries the file, and `.error` takes the
    // reason out of it.
    // Why: the rename is the moment the record appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameSync(staged, join(folder, key))
    // ```
    staged.persist(folder.join(key)).map_err(|failure| return failure.error)?;
    return Ok(());
}

/// What:
/// `pub fn note_cargo_folder(base: &Path, arguments: &[OsString], working_directory: &Path)` records the workspace
/// a cargo command of the shadow is about to build,
/// when Cargo names its folder itself.
/// `&[OsString]` lends the list of words.
/// A command that compiles nothing records nothing,
/// and a failure changes nothing:
/// Cargo starts all the same.
/// Why:
/// A workspace in no checkout the cleanup knows,
/// in a temporary folder or another repository,
/// is named by nobody else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteCargoFolder(base: string, args: string[], cwd: string): void
/// ```
pub fn note_cargo_folder(
    base: &Path,
    arguments: &[OsString],
    working_directory: &Path,
) {
    // A command that compiles nothing makes no folder.
    if !crate::lean_keyed_folder::may_compile(arguments) {
        return;
    }
    let start: PathBuf = crate::shadow_step::start_dir(arguments, working_directory);
    // `let .. else`: no workspace at or above the start means nothing to record.
    let Some(root) = crate::workspace::find_cargo_root(&start) else {
        return;
    };
    let Ok(manifest) = fs::canonicalize(root.join("Cargo.toml")) else {
        return;
    };
    let Some(state) = crate::lean_progress::state_directory() else {
        return;
    };
    // A record inside the build base would be a file among Cargo's folders.
    if state.starts_with(base) {
        return;
    }
    // What: `let _ =` drops the answer on purpose.
    // Why: a record that could not be written costs the folder its early removal and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { recordWorkspace(state, manifest) } catch {}
    // ```
    let _ = record_workspace(&state, &key_of_resolved(&manifest), &manifest);
}

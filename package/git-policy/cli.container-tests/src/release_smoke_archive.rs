//! What:
//!  What a release archive must hold and how its executable is found once it is unpacked.
//! Why:
//!  A release archive either holds the one executable its crate declares or it is not a release,
//!  because an archive missing that file fails every install
//!  that does not compile.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { mkdir, mkdtemp, readdir, rm } from 'node:fs/promises';
//! import { join, resolve } from 'node:path';
//! import { answerTextOf, runReleaseSmokeCommand } from './native-release-smoke-run.ts';
//! import { NativeReleaseSmokeError } from './native-release-smoke-error.ts';
//! ```

/// What:
///  Imports the refusal value and its refused-build constructor.
///  Its sibling `ReleaseSmokeErrorKind` is not needed in this module.
/// Why:
///  An archive that cannot be unpacked or that lacks its one executable throws
///  `NativeReleaseSmokeError` in the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeReleaseSmokeError } from './native-release-smoke-error.ts';
/// ```
use crate::release_smoke_error::ReleaseSmokeError;
/// What:
///  Imports the shared lexical path resolver.
///  The sibling `std::path::absolute` would not normalize `..` and would error
///  on some inputs Node's `path.resolve` accepts.
/// Why:
///  The tar archive path and extraction folder are made absolute before tar runs,
///  as the TypeScript resolves them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use crate::release_smoke_paths::resolve_path;
/// What:
///  Imports the program runner and its answer summary.
///  The sibling `CommandOutcome` is the runner's result type,
///  used here only through its fields and `answer_text_of`.
/// Why:
///  Extraction unpacks through `tar` without a shell and quotes tar's answer
///  when it exits nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTextOf, runReleaseSmokeCommand } from './native-release-smoke-run.ts';
/// ```
use crate::release_smoke_running_a_command::{
    answer_text_of,
    run_command,
};
/// What:
///  Imports paths,
///  a queue and time and atomics for unique scratch folder names.
///  The sibling `tempfile::TempDir::new` is banned by the crate's lint and
///  would create under the system temporary directory.
/// Why:
///  The TypeScript uses `mkdtemp` with a six-character suffix;
///  the port needs a unique owner-only folder under the caller's parent without another crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(resolve(parentFolder), 'native-release-smoke-'));
/// ```
use std::collections::VecDeque;
/// What:
///  Imports formatting and error traits for this module's error enum.
///  The sibling `ReleaseSmokeError` is one variant's value,
///  not the outer enum
///  that also carries host filesystem failures.
/// Why:
///  Extraction distinguishes a refused build from a host failure while keeping the cause chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in; `rm`, `mkdir` and `readdir` reject with host errors.
/// ```
use std::fmt;
/// What:
///  Imports filesystem operations for folder creation,
///  archive listing and cleanup.
///  `DirBuilderExt` is imported below for the owner-only mode;
///  `Path` and `PathBuf` are the borrowed and owned path siblings.
/// Why:
///  Archive extraction makes folders,
///  reads the unpacked tree and removes its scratch folder afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, mkdtemp, readdir, rm } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports the Unix folder builder extension that sets the mode of newly created folders.
///  The sibling `std::fs::set_permissions` would also change an existing parent folder the caller already made.
/// Why:
///  The extraction parent and its own folder are owner-only,
///  as the TypeScript passes mode `0o700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(parentFolder, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed and owned path siblings:
/// `Path` reads the extracted folder,
/// while `PathBuf` owns the scratch folder the guard removes on drop.
use std::path::{
    Path,
    PathBuf,
};
/// Import the atomic counter and its ordering,
/// which give each scratch folder its own number within this process.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import the wall clock pieces that contribute the time part of each scratch folder's name.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  `ARCHIVE_EXECUTABLE_NAME` is the one executable name a release archive must carry.
/// Why:
///  The crate declares one `[[bin]]` and the archive repeats that name below its top folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const archiveExecutableName = 'monochromatic-git-policy-cli';
/// ```
pub const ARCHIVE_EXECUTABLE_NAME: &str = "monochromatic-git-policy-cli";

/// What:
///  `TAR_PROGRAM` is the system `tar` used to unpack an archive.
///  The sibling choice would be a tar library,
///  which adds a dependency and a second archive decoder.
/// Why:
///  Release archives are created by GNU tar,
///  and the TypeScript unpacks them with the runner's own `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tarProgram = 'tar';
/// ```
const TAR_PROGRAM: &str = "tar";

/// What:
///  `OWNER_ONLY_MODE` gives the owner alone access to the extraction folder.
/// Why:
///  A release executable is written there and no other account should read the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownerOnlyMode = 0o700;
/// ```
const OWNER_ONLY_MODE: u32 = 0o700;

/// What:
///  `EXTRACTION_DEADLINE_MILLISECONDS` bounds one archive extraction.
///  Citation:
///  the 2026-11-29 measurement of the `0.6.1-alpha.55` release archive,
///  12,928,453 bytes,
///  whose extraction took well under a second on this machine;
///  two minutes bounds a runner whose disk stopped answering without leaving the release step waiting forever.
/// Why:
///  Nothing in the release step waits without a named bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const extractionDeadlineMilliseconds = 120_000;
/// ```
const EXTRACTION_DEADLINE_MILLISECONDS: u64 = 120_000;

/// What:
///  `TEMP_COUNTER` makes each scratch folder name unique within this process
///  even when the clock and process id repeat.
/// Why:
///  A concurrent extraction must never pick a folder another extraction made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `fs.mkdtemp` asks the operating system for a unique name.
/// ```
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///  `EXTRACTION_ALPHABET` supplies the letters and digits in the six-character scratch suffix.
///  Its sibling could be hexadecimal only,
///  which would make collisions likelier.
/// Why:
///  The TypeScript `mkdtemp` suffix is six random characters from Node's alphabet;
///  this port keeps the same width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALPHABET = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';
/// ```
const EXTRACTION_ALPHABET: &[u8] =
    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// What:
///  `ExtractedArchive` is a release archive unpacked into a folder of its own,
///  holding the executable it carried.
///  `executable_path` is public so callers run it;
///  the folder is private
///  because dropping this value removes it.
/// Why:
///  The caller must not leave an extraction folder behind whether the run passes or fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExtractedArchive = AsyncDisposable & { readonly executablePath: string };
/// ```
#[derive(Debug)]
pub struct ExtractedArchive {
    /// Absolute path of the executable the archive holds.
    pub executable_path: PathBuf,
    /// The folder this extraction made,
    /// removed on drop.
    folder: PathBuf,
}

/// Removes the extraction folder and everything in it when the caller's scope ends.
impl Drop for ExtractedArchive {
    /// What:
    ///  `drop` removes the extraction folder and everything in it.
    /// Why:
    ///  The caller's disposable scope must leave no scratch folder after a passing or failing run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async [Symbol.asyncDispose]() { await rm(folder, { recursive: true, force: true }); }
    /// ```
    fn drop(&mut self) {
        // A missing folder is the passing case, so a removal error is ignored here.
        let removed = fs::remove_dir_all(self.folder.as_path());
        if let Err(_error) = removed {
            // Nothing may panic in drop; the scratch folder is already the caller's disposable.
        }
    }
}

/// What:
///  `ReleaseSmokeArchiveError` is either a refused archive or a host filesystem
///  failure while creating or reading the extraction folder.
///  `Refused` carries the stable TypeScript refusal type and `Host` its rethrown `std::io::Error` sibling.
/// Why:
///  A tar refusal is about the archive,
///  while a failed mkdir or readdir is this host's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `NativeReleaseSmokeError` for archive refusals; raw fs errors are rethrown.
/// ```
#[derive(Debug)]
pub enum ReleaseSmokeArchiveError {
    /// The archive was refused.
    Refused(
        /// The refusal naming the archive the smoke step found unfit.
        ReleaseSmokeError,
    ),
    /// A host filesystem call failed.
    Host(
        /// The host filesystem failure dropped into this archive error.
        std::io::Error,
    ),
}

/// Exposes the refused-archive error when this value is that variant,
/// so callers read its kind and sentence.
impl ReleaseSmokeArchiveError {
    /// What:
    ///  `refused` borrows the refused-archive error when this value is that variant.
    /// Why:
    ///  Tests read the captured `errorName` and sentence through this accessor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function refused(error: unknown): NativeReleaseSmokeError | undefined
    /// ```
    pub fn refused(&self) -> Option<&ReleaseSmokeError> {
        // `match` yields the refusal only for the `Refused` variant.
        return match self {
            ReleaseSmokeArchiveError::Refused(error) => Some(error),
            ReleaseSmokeArchiveError::Host(_) => None,
        };
    }
}

/// Prints the sentence of whichever refusal this archive error carries.
impl fmt::Display for ReleaseSmokeArchiveError {
    /// Writes the inner refused-build or host error's own sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `match` prints the sentence the variant carries.
        return match self {
            ReleaseSmokeArchiveError::Refused(error) => fmt::Display::fmt(error, formatter),
            ReleaseSmokeArchiveError::Host(error) => fmt::Display::fmt(error, formatter),
        };
    }
}

/// Exposes the inner host error as the cause so error chains keep why the filesystem call failed.
impl std::error::Error for ReleaseSmokeArchiveError {
    /// What:
    ///  `source` exposes the inner host error so error chains keep the cause.
    /// Why:
    ///  The sidecar error convention keeps the lower-level failure reachable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // new Error(message, { cause })
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // `match` returns the stored cause for the host variant only.
        return match self {
            ReleaseSmokeArchiveError::Refused(_) => None,
            ReleaseSmokeArchiveError::Host(error) => Some(error),
        };
    }
}

/// What:
///  `make_extraction_folder` creates an owner-only,
///  uniquely named folder under an existing parent.
///  `io::Result<PathBuf>` returns the created path or the host failure;
///  a collision retries instead of failing.
/// Why:
///  `mkdtemp` is not in the standard library and this crate adds no manifest dependency for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(resolve(parentFolder), 'native-release-smoke-'));
/// ```
fn make_extraction_folder(parent: &Path) -> std::io::Result<PathBuf> {
    // `resolve_path` owns an absolute parent so the folder name is absolute too.
    let resolved_parent: PathBuf = resolve_path(parent)?;
    loop {
        // `fetch_add` takes a unique counter value for this attempt.
        let count: u64 = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        // `SystemTime::now()` contributes time so two processes start differently.
        let now_nanos: u64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_nanos() as u64,
            Err(_) => 0,
        };
        // `std::process::id` widens to mix the process into the seed.
        let process: u64 = u64::from(std::process::id());
        // `wrapping_mul` and `wrapping_add` mix the three inputs into a seed
        // without overflow panics.
        let mut state: u64 = now_nanos.wrapping_add(count.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        state = state.wrapping_add(process.wrapping_mul(0xbf58_476d_1ce4_e5b9));
        // `String::with_capacity` holds exactly the six suffix characters.
        let mut suffix: String = String::with_capacity(6);
        let mut taken: usize = 0;
        while taken < 6 {
            // Linear congruential step from constants of the 64-bit LCG.
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            // `(state >> 32)` narrows to 32 bits before the alphabet index.
            let index: usize = ((state >> 32) as usize) % EXTRACTION_ALPHABET.len();
            suffix.push(char::from(EXTRACTION_ALPHABET[index]));
            taken += 1;
        }
        // `format!` builds the prefix the TypeScript's mkdtemp receives.
        let folder: PathBuf = resolved_parent.join(format!("native-release-smoke-{suffix}"));
        // `DirBuilder` creates the folder owner-only; an existing name retries.
        let creation = fs::DirBuilder::new()
            .mode(OWNER_ONLY_MODE)
            .create(folder.as_path());
        // `match` returns the new folder or retries on a collision.
        match creation {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

/// What:
///  `executable_files_below` lists every regular file named after the archive's executable below an unpacked folder,
///  breadth first with sorted entries.
///  `Vec<PathBuf>` owns the matching paths in a deterministic order;
///  the sibling `&[PathBuf]` cannot be built from a directory walk without allocating.
/// Why:
///  A link or directory named after the executable is not an executable,
///  and the listing must find duplicates at any depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function executableFilesBelow({ folder }) {
///   const entries = await readdir(folder, { recursive: true, withFileTypes: true });
///   return entries.filter(e => e.isFile() && e.name === archiveExecutableName).map(e => resolve(folder, e.parentPath, e.name));
/// }
/// ```
fn executable_files_below(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    // `VecDeque` holds folders still to read; the siblings `Vec` would pop from
    // the back and reverse traversal order and `HashSet` would lose order.
    let mut pending: VecDeque<PathBuf> = VecDeque::new();
    pending.push_back(folder.to_path_buf());
    // `Vec::new` collects the matching file paths.
    let mut found: Vec<PathBuf> = Vec::new();
    while let Some(directory) = pending.pop_front() {
        // `fs::read_dir` returns the entries of one folder.
        let read = fs::read_dir(directory.as_path())?;
        // `Vec::new` collects this folder's entries so they can be sorted.
        let mut entries: Vec<fs::DirEntry> = Vec::new();
        for entry in read {
            // `?` propagates an entry read failure as a host error.
            entries.push(entry?);
        }
        // `sort_by_key` orders entries by file name for deterministic outputs.
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            // `file_name` is the entry's base name inside its folder.
            let name = entry.file_name();
            // `file_type` does not follow links, so a symlink is neither file nor folder.
            let file_type = entry.file_type()?;
            if file_type.is_file() && name == ARCHIVE_EXECUTABLE_NAME {
                // `into_path` owns the entry's absolute path; the entry was read
                // from an absolute folder.
                found.push(entry.path());
                continue;
            }
            if file_type.is_dir() {
                // `path` rebuilds the folder path to read after this one.
                pending.push_back(entry.path());
            }
        }
    }
    // `found` holds only regular files of the required name.
    return Ok(found);
}

/// What:
///  `create_archive_folder` makes the resolved parent folder if needed,
///  then a unique owner-only extraction folder inside it.
///  `&Path` borrows the parent;
///  `io::Result<PathBuf>` returns the scratch path.
/// Why:
///  The archive is unpacked into a folder of its own inside a caller-named
///  parent and never into the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(parentFolder, { recursive: true, mode: ownerOnlyMode });
/// const folder = await mkdtemp(join(resolve(parentFolder), 'native-release-smoke-'));
/// ```
fn create_archive_folder(parent: &Path) -> std::io::Result<PathBuf> {
    // `DirBuilder` recursively creates missing parents with owner-only mode.
    let created_parent = fs::DirBuilder::new()
        .recursive(true)
        .mode(OWNER_ONLY_MODE)
        .create(parent);
    // `?` propagates a parent creation failure.
    created_parent?;
    // `make_extraction_folder` creates the unique folder below it.
    return make_extraction_folder(parent);
}

/// What:
///  `refused_unpacking` renders the archive refusal that quotes tar's exit status and answer.
/// Why:
///  All three captured archive refusals are refused-build errors with one sentence each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeReleaseSmokeError(
///   `the archive ${archivePath} could not be unpacked (tar exited with status ${unpacking.status}): ${answerTextOf({ outcome: unpacking })}`,
/// );
/// ```
fn refused_unpacking(
    archive_text: &str,
    status: i32,
    answer: &str,
) -> ReleaseSmokeError {
    // `format!` builds the exact captured archive unpacking sentence.
    let message: String = format!(
        "the archive {archive_text} could not be unpacked (tar exited with status {status}): {answer}"
    );
    // `refused_build` tags this as a `NativeReleaseSmokeError`.
    return ReleaseSmokeError::refused_build(message);
}

/// What:
///  `extract_into` runs tar into an existing folder and finds its one executable.
///  `&Path` borrows both paths;
///  `io::Result` is wrapped into the module error by the caller.
/// Why:
///  Keeping the folder cleanup in the caller ensures both a refusal and a tar failure remove the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unpacking = await runReleaseSmokeCommand({ program: 'tar', args: ['--extract', '--gzip', '--file', resolve(archivePath), '--directory', folder], deadlineMilliseconds: extractionDeadlineMilliseconds });
/// if (unpacking.status !== 0) throw new NativeReleaseSmokeError(...);
/// const executables = await executableFilesBelow({ folder });
/// if (executables.length === 0) throw new NativeReleaseSmokeError(...);
/// if (executables.length > 1) throw new NativeReleaseSmokeError(...);
/// return executables[0];
/// ```
fn extract_into(
    archive_path: &Path,
    folder: &Path,
) -> Result<PathBuf, ReleaseSmokeArchiveError> {
    // `to_string_lossy` spells the archive path the caller passed in messages.
    let archive_text: String = archive_path.to_string_lossy().into_owned();
    // `resolve_path` makes the archive path absolute for tar.
    let resolved_archive: PathBuf =
        resolve_path(archive_path).map_err(ReleaseSmokeArchiveError::Host)?;
    // `to_string_lossy` passes native paths as tar arguments without loss on UTF-8.
    let resolved_archive_text: String = resolved_archive.to_string_lossy().into_owned();
    // `to_string_lossy` passes the extraction folder to tar.
    let folder_text: String = folder.to_string_lossy().into_owned();
    // `vec!` builds the complete tar argument array, so no shell reads a word.
    let arguments: Vec<String> = vec![
        String::from("--extract"),
        String::from("--gzip"),
        String::from("--file"),
        resolved_archive_text,
        String::from("--directory"),
        folder_text,
    ];
    // `run_command` starts tar without a shell, with the extraction deadline.
    let unpacking = run_command(
        TAR_PROGRAM,
        arguments.as_slice(),
        std::time::Duration::from_millis(EXTRACTION_DEADLINE_MILLISECONDS),
    );
    if unpacking.status != 0 {
        // `answer_text_of` quotes tar's stdout and stderr the way the TypeScript does.
        let answer: String = answer_text_of(&unpacking);
        // `Err` returns the refused archive after quoting what tar answered.
        return Err(ReleaseSmokeArchiveError::Refused(refused_unpacking(
            archive_text.as_str(),
            unpacking.status,
            answer.as_str(),
        )));
    }
    // `?` turns a host directory read failure into the host variant.
    let executables: Vec<PathBuf> =
        executable_files_below(folder).map_err(ReleaseSmokeArchiveError::Host)?;
    if executables.is_empty() {
        // `format!` builds the exact message naming the archive and wanted file.
        let message: String = format!(
            "the archive {archive_text} holds no {ARCHIVE_EXECUTABLE_NAME}: a release of this crate carries that one executable beside its README, and an archive without it fails every install that does not compile"
        );
        // `Err` returns the refused archive that lost its executable.
        return Err(ReleaseSmokeArchiveError::Refused(
            ReleaseSmokeError::refused_build(message),
        ));
    }
    if executables.len() > 1 {
        // `Vec::new` collects the text paths for the comma-separated message.
        let mut paths: Vec<String> = Vec::new();
        for path in &executables {
            // `to_string_lossy` prints each duplicate executable path.
            paths.push(path.to_string_lossy().into_owned());
        }
        // `.join` separates paths with the TypeScript's comma and space.
        let joined: String = paths.join(", ");
        // `format!` builds the exact message naming the duplicate count and paths.
        let message: String = format!(
            "the archive {archive_text} holds {} files named {ARCHIVE_EXECUTABLE_NAME}, and a release carries one: {joined}",
            executables.len()
        );
        // `Err` returns the refused archive carrying duplicates.
        return Err(ReleaseSmokeArchiveError::Refused(
            ReleaseSmokeError::refused_build(message),
        ));
    }
    // `into_iter().next()` takes the one executable path; the empty and
    // multiple cases returned above, so this unwrap-free `ok_or_else` is the
    // remaining path-invariant branch.
    let executable: Option<PathBuf> = executables.into_iter().next();
    return match executable {
        Some(path) => Ok(path),
        None => {
            // `format!` builds the fallback sentence from the TypeScript.
            let message: String = format!("the archive {archive_text} holds no executable to run");
            // `Err` returns the fallback refusal without panicking.
            Err(ReleaseSmokeArchiveError::Refused(
                ReleaseSmokeError::refused_build(message),
            ))
        }
    };
}

/// What:
///  `extract_release_archive` unpacks one release archive and returns the
///  executable it holds inside a folder that dropping the value removes.
///  `&Path` borrows the archive and parent folder;
///  `ExtractedArchive` owns the scratch folder and executable path.
/// Why:
///  `--archive` is the release evidence's way in,
///  and every scratch folder it makes is disposable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function extractReleaseArchive({ archivePath, parentFolder }): Promise<ExtractedArchive> {
///   await mkdir(parentFolder, { recursive: true, mode: ownerOnlyMode });
///   const folder = await mkdtemp(join(resolve(parentFolder), 'native-release-smoke-'));
///   try {
///     const unpacking = await runReleaseSmokeCommand({ program: 'tar', args: [...], deadlineMilliseconds: extractionDeadlineMilliseconds });
///     if (unpacking.status !== 0) throw new NativeReleaseSmokeError(...);
///     const executables = await executableFilesBelow({ folder });
///     if (executables.length === 0) throw new NativeReleaseSmokeError(...);
///     if (executables.length > 1) throw new NativeReleaseSmokeError(...);
///     const [executablePath] = executables;
///     return { executablePath, async [Symbol.asyncDispose]() { await rm(folder, { recursive: true, force: true }); } };
///   } catch (error) {
///     await rm(folder, { recursive: true, force: true });
///     throw error;
///   }
/// }
/// ```
pub fn extract_release_archive(
    archive_path: &Path,
    parent_folder: &Path,
) -> Result<ExtractedArchive, ReleaseSmokeArchiveError> {
    // `?` propagates a parent folder creation failure as a host error.
    let folder: PathBuf =
        create_archive_folder(parent_folder).map_err(ReleaseSmokeArchiveError::Host)?;
    // `match` keeps the scratch folder only on success and removes it on failure.
    return match extract_into(archive_path, folder.as_path()) {
        Ok(executable_path) => Ok(ExtractedArchive {
            executable_path,
            folder,
        }),
        Err(error) => {
            // A failed extraction removes its folder as the TypeScript catch does.
            let removed = fs::remove_dir_all(folder.as_path());
            if let Err(_cleanup) = removed {
                // The refusal is the answer that matters; no cleanup error replaces it.
            }
            // `Err` returns the refusal or host failure unchanged.
            Err(error)
        }
    };
}

/// What:
///  Declares the test-only fixture folder and real tar archive builder shared by the archive and checks controls.
/// Why:
///  Both controls need safe real gzip archives and disposable folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-archive-for-tests.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_test_fixture_tests.rs"]
pub(crate) mod release_smoke_test_fixture_tests;

/// What:
///  Declares the sibling tests for the captured archive extraction cases.
/// Why:
///  Good archives,
///  missing or duplicate executables,
///  symlinks,
///  directories and non-archives are held by real tar fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-smoke-archive.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_archive_tests.rs"]
mod release_smoke_archive_tests;

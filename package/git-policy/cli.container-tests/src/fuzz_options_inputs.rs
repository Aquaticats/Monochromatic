//! What:
//!  Package inputs a fuzz build context holds and the PATH-selected tools copied into it.
//! Why:
//!  Only package inputs are copied,
//!  never caches,
//!  dependencies,
//!  TypeScript sources or machine-local files,
//!  and a tool is taken from PATH instead of an older unrelated Cargo-home installation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copyInputs, executable, type InputSet } from './fuzz-inputs.ts';
//! ```

/// What:
///  `copy_tree` recurses through a file,
///  folder or verbatim symlink and returns a typed copy failure.
/// Why:
///  The input copy must preserve relative symlinks and permission bits for the fixture manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyTree, type CopyProblem } from './fuzz_options_copy_entry.rs';
/// ```
use crate::fuzz_options_copy_entry::copy_tree;
/// What:
///  `path_text` and `resolve_lexically` give Node-compatible path spelling and resolution.
/// Why:
///  Executable candidates are resolved against each PATH entry and working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathText, resolveLexically } from './fuzz_options_paths.rs';
/// ```
use crate::fuzz_options_paths::{
    path_text,
    resolve_lexically,
};
/// What:
///  `fmt` supplies `Display` and `Formatter` for the exact refusal sentences.
/// Why:
///  The fixtures compare the TypeScript error name and message for each rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;
/// What:
///  `PermissionsExt` exposes the Unix permission bits of a candidate file.
/// Why:
///  Executable discovery needs to reject a regular file without any execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access, constants } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The copy and discovery functions accept borrowed paths and return owned candidates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `SnapshotEntry` is one file or folder copied from the wrapper snapshot into the build context.
/// Why:
///  The wrapper snapshot list belongs to another module,
///  so the frontend passes its entries into the fuzz input copy as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotEntry = { readonly from: string; readonly to: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotEntry {
    /// Source path on the host.
    pub from: PathBuf,
    /// Destination path inside the build context.
    pub to: PathBuf,
}

/// What:
///  `InputSet` describes one source folder,
///  its destination folder and the named entries copied from it.
/// Why:
///  The fuzz package's inputs are a named list rather than every file in the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputSet = { readonly from: string; readonly to: string; readonly names: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputSet {
    /// Source relative folder.
    pub from: &'static str,
    /// Destination relative folder inside the build context.
    pub to: &'static str,
    /// Entry names copied from the source folder.
    pub names: &'static [&'static str],
}

/// What:
///  `FUZZ_INPUT_NAMES` is the ordered list of cli.fuzz entries copied into the build context.
/// Why:
///  The corpus `seed` folder is read back through `CARGO_MANIFEST_DIR` in a generator control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = ['Cargo.toml', 'Cargo.lock', 'src', 'fuzz_targets', 'seed'];
/// ```
pub const FUZZ_INPUT_NAMES: &[&str] = &["Cargo.toml", "Cargo.lock", "src", "fuzz_targets", "seed"];

/// What:
///  `FuzzInputsError` is the typed refusal of executable discovery or input copying.
/// Why:
///  Callers can inspect the failure kind while the message and name stay equal to TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzInputsError =
///   | { kind: 'executable-not-found'; name: string }
///   | { kind: 'snapshot-entries-failed'; count: number; context: string }
///   | { kind: 'copy-failed'; message: string }
///   | { kind: 'candidate-unreadable'; path: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FuzzInputsError {
    /// No PATH entry held a usable executable with the requested name.
    ExecutableNotFound {
        /// Name searched in PATH.
        name: String,
    },
    /// One or more wrapper snapshot entries failed to copy.
    SnapshotEntriesFailed {
        /// Number of entries whose copy failed.
        count: usize,
        /// Build context directory named in the refusal.
        context: PathBuf,
    },
    /// Copying a fuzz package input failed.
    CopyFailed {
        /// Exact failure sentence for the frontend.
        message: String,
    },
    /// An access or metadata call on a candidate failed with a non-ignored error.
    CandidateUnreadable {
        /// Candidate path whose inspection failed.
        path: PathBuf,
        /// Operating system error text.
        message: String,
    },
}

/// What:
///  `impl FuzzInputsError` names and explains each input copy refusal:
///  `name` gives the TypeScript class name and `message` the sentence without it.
/// Why:
///  the captured output prints both,
///  and the corpus compares them for each accepted and rejected path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FuzzInputsError {
    /// What:
    ///  Return the TypeScript error class name for this refusal.
    /// Why:
    ///  Missed executables and snapshot copy failures are `NativeVerificationError`,
    ///  while plain input copy failures are `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError' or 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match the refusal kind to its error class name.
        // Why:  The fixtures compare name and message separately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'executable-not-found' || kind === 'snapshot-entries-failed') return 'NativeVerificationError';
        // return 'Error';
        // ```
        match self {
            FuzzInputsError::ExecutableNotFound {
                ..
            }
            | FuzzInputsError::SnapshotEntriesFailed {
                ..
            } => {
                return "NativeVerificationError";
            }
            FuzzInputsError::CopyFailed {
                ..
            }
            | FuzzInputsError::CandidateUnreadable {
                ..
            } => {
                return "Error";
            }
        }
    }
}

/// What:
///  `impl Display for FuzzInputsError` writes the exact sentence for the refusal kind.
/// Why:
///  a caller or test comparing the message prints the error with `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for FuzzInputsError {
    /// What:
    ///  Write the exact message for the refusal kind.
    /// Why:
    ///  The TypeScript fixture pins each message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the refusal kind to its sentence.
        // Why:  The message names the executable,
        //  the failure count and context,
        //  or the copy error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (error.kind) { ... }
        // ```
        match self {
            FuzzInputsError::ExecutableNotFound {
                name,
            } => {
                return write!(formatter, "Executable {name} was not found on PATH.");
            }
            FuzzInputsError::SnapshotEntriesFailed {
                count,
                context,
            } => {
                return write!(
                    formatter,
                    "Copying {count} snapshot entries into {} failed.",
                    path_text(context)
                );
            }
            FuzzInputsError::CopyFailed {
                message,
            } => {
                return formatter.write_str(message);
            }
            FuzzInputsError::CandidateUnreadable {
                path,
                message,
            } => {
                return write!(formatter, "{message}: '{}'", path_text(path));
            }
        }
    }
}

/// What:
///  `impl Error for FuzzInputsError` makes the input copy refusal a standard Rust error so `?` accepts it.
/// Why:
///  the input copy answers `Result<_, FuzzInputsError>` and the command lifts it into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for FuzzInputsError {}

/// What:
///  `fuzz_input_sets` returns the list of package input sets copied into a fuzz build context.
/// Why:
///  The frontend uses the same single set as the TypeScript `copyInputs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sets: readonly InputSet[] = [{
///   from: '.',
///   to: 'package/git-policy/cli.fuzz',
///   names: ['Cargo.toml', 'Cargo.lock', 'src', 'fuzz_targets', 'seed'],
/// }];
/// ```
pub fn fuzz_input_sets() -> Vec<InputSet> {
    // What: Return one owned list holding the fuzz package input set.
    // Why:  The caller may iterate over more sets later without changing the constant table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ from: '.', to: 'package/git-policy/cli.fuzz', names }];
    // ```
    return vec![InputSet {
        from: ".",
        to: "package/git-policy/cli.fuzz",
        names: FUZZ_INPUT_NAMES,
    }];
}

/// What:
///  `is_executable_file` tells whether a candidate path is an executable regular file.
/// Why:
///  A PATH entry may hold a directory,
///  a non-executable file or a broken symlink,
///  and each of those is skipped instead of returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isExecutableFile(candidate: string): Promise<boolean> {
///   try { await access(candidate, constants.X_OK); return (await stat(candidate)).isFile(); }
///   catch (error) {
///     if (['ENOENT', 'ENOTDIR', 'EACCES'].includes(error.code)) return false;
///     throw error;
///   }
/// }
/// ```
fn is_executable_file(candidate: &Path) -> Result<bool, FuzzInputsError> {
    // What: `metadata` follows symlinks and reports the candidate's type and permissions.
    // Why:  Node's `access` then `stat` behaves that way for links.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = await stat(candidate);
    // ```
    let metadata = match std::fs::metadata(candidate) {
        Ok(metadata) => metadata,
        Err(error) => {
            // What: Treat missing, non-directory and unreadable candidates as unusable.
            // Why:  A later PATH entry may still hold the executable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (['ENOENT', 'ENOTDIR', 'EACCES'].includes(error.code)) return false;
            // throw error;
            // ```
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound
                    | std::io::ErrorKind::NotADirectory
                    | std::io::ErrorKind::PermissionDenied
            ) {
                return Ok(false);
            }
            return Err(FuzzInputsError::CandidateUnreadable {
                path: candidate.to_path_buf(),
                message: error.to_string(),
            });
        }
    };
    if !metadata.is_file() {
        return Ok(false);
    }
    // What: `mode` holds the Unix permission bits of the regular file.
    // Why:  A file without any execute bit is not a usable executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await access(candidate, constants.X_OK);
    // ```
    let mode: u32 = metadata.permissions().mode();
    return Ok(mode & 0o111 != 0);
}

/// What:
///  `executable` resolves the first PATH entry holding a named executable file.
/// Why:
///  The fuzz build copies the PATH-selected tool rather than an older installation elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function executable(name: string): Promise<string> {
///   const candidates = (process.env.PATH ?? '').split(':').map((directory) => resolve(directory, name));
///   const usable = await Promise.all(candidates.map(isExecutableFile));
///   const found = candidates[usable.indexOf(true)];
///   if (found === undefined) throw new NativeVerificationError(`Executable ${name} was not found on PATH.`);
///   return found;
/// }
/// ```
pub fn executable(
    name: &str,
    path_environment: Option<&str>,
    working_directory: &Path,
) -> Result<PathBuf, FuzzInputsError> {
    // What: `search_path` is the PATH text or an empty string when the variable is absent.
    // Why:  The TypeScript code uses `process.env.PATH ?? ''`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = process.env.PATH ?? '';
    // ```
    let search_path: &str = path_environment.unwrap_or("");
    for directory in search_path.split(':') {
        // What: `candidate` resolves the executable name inside this PATH entry.
        // Why:  An empty or relative PATH entry resolves against the working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = resolve(directory, name);
        // ```
        let candidate: PathBuf =
            resolve_lexically(working_directory, &Path::new(directory).join(name));
        // What: Match usableness and return the first executable candidate.
        // Why:  Only the first usable PATH entry wins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (await isExecutableFile(candidate)) return candidate;
        // ```
        if is_executable_file(&candidate)? {
            return Ok(candidate);
        }
    }
    // What: Return the typed not-found refusal when no entry was usable.
    // Why:  The frontend reports the same sentence as TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new NativeVerificationError(`Executable ${name} was not found on PATH.`);
    // ```
    return Err(FuzzInputsError::ExecutableNotFound {
        name: String::from(name),
    });
}

/// What:
///  `copy_inputs` copies the wrapper snapshot entries and then the fuzz package inputs.
/// Why:
///  Building the fuzz image needs the wrapper crates beside the fuzz package inputs,
///  and every missing input must leave a named failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyInputs({ source, context }): Promise<void> {
///   await copySnapshotEntries({ context, entries: wrapperSnapshotEntries({ context }) });
///   await Promise.all(sets.flatMap(({ from, to, names }) => names.map((name) => cp(resolve(source, from, name), join(context, to, name), { recursive: true }))));
/// }
/// ```
pub fn copy_inputs(
    source: &Path,
    context: &Path,
    wrapper_entries: &[SnapshotEntry],
) -> Result<(), FuzzInputsError> {
    // What: `failed_entries` counts wrapper entry copies that failed.
    // Why:  Node settles every copy before throwing one refusal naming the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failedEntries = 0;
    // ```
    let mut failed_entries: usize = 0;
    for entry in wrapper_entries {
        // What: Match a copy failure to increment the counter.
        // Why:  Every entry is attempted before the refusal is returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await cp(entry.from, entry.to, { recursive: true, verbatimSymlinks: true }); }
        // catch { failedEntries += 1; }
        // ```
        if copy_tree(&entry.from, &entry.to, true).is_err() {
            failed_entries += 1;
        }
    }
    if failed_entries > 0 {
        // What: Return the typed snapshot refusal naming the count and context.
        // Why:  This matches `copySnapshotEntries`'s thrown message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Copying ${failedEntries} snapshot entries into ${context} failed.`);
        // ```
        return Err(FuzzInputsError::SnapshotEntriesFailed {
            count: failed_entries,
            context: context.to_path_buf(),
        });
    }
    for set in fuzz_input_sets() {
        for name in set.names {
            // What: `from` is the source entry path resolved against the package folder.
            // Why:  The source may be any absolute package directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = resolve(source, set.from, name);
            // ```
            let from: PathBuf = resolve_lexically(source, &Path::new(set.from).join(name));
            // What: `to` is the destination below the build context.
            // Why:  The repository layout lets the copied manifests resolve path dependencies.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const to = join(context, set.to, name);
            // ```
            let to: PathBuf = context.join(set.to).join(name);
            // What: Match a copy failure to its typed refusal.
            // Why:  The first failed input stops the copy and reports its sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { await cp(from, to, { recursive: true }); }
            // catch (error) { throw error; }
            // ```
            if let Err(problem) = copy_tree(&from, &to, false) {
                let message: String = problem.message();
                // What: Wrap the copy problem's sentence in the typed error.
                // Why:  The caller compares the exact TypeScript error name and message.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(FuzzInputsError::CopyFailed {
                    message,
                });
            }
        }
    }
    return Ok(());
}

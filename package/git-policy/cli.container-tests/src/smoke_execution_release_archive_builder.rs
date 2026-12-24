//! What:
//!  Builds a release-shaped gzip tar archive for the release smoke controls:
//!  one folder named after the archive holds the staged entries,
//!  an executable keeps mode 0755 and text keeps its bytes.
//! Why:
//!  A release control needs a real gzip archive laid out as the packaging step lays one out,
//!  and a tar refusal must report tar's own status and answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function createReleaseArchive({ parentFolder, archiveName, entries }): Promise<StagedReleaseArchive> { ... }
//! ```

/// What:
///  Imports the shared command runner and its answer summary.
///  The sibling `std::process::Command` would have no deadline and no bounded output;
///  this module packs through the existing release smoke runner.
/// Why:
///  The TypeScript builder packs with `runReleaseSmokeCommand` and reports its answer on failure.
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
///  Imports formatting and error traits for the builder's refusal type.
///  The sibling `std::io::Error` cannot carry the formatted tar refusal sentence;
///  `fmt` lets the custom error print it.
/// Why:
///  Tests compare the builder's thrown sentence on a tar refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the fixture's tar exited with status ${status}: ${answer}`);
/// ```
use std::fmt;
/// What:
///  Imports filesystem operations for staging entries and removing a stale stage folder.
///  `PermissionsExt` is imported below for the executable mode;
///  `fs` covers plain file writes and directories.
/// Why:
///  Each control stages its entries in a disposable parent before tar packs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readFile, rm, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports Unix permission bits so an executable entry keeps mode 0755.
///  The sibling `fs::Permissions` alone cannot set an exact mode without this extension trait.
/// Why:
///  A release executable must stay startable after extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(stagedPath, bytes, { mode: 0o755 });
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports `Path` and `PathBuf` for the parent and staged paths.
///  The sibling `&str` cannot represent native paths without lossy conversion;
///  `PathBuf` owns the archive path the caller keeps.
/// Why:
///  The builder joins parent,
///  folder and entry paths without shell spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, dirname, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports `Duration` for the tar deadline.
///  Its sibling `u64` milliseconds would lose the unit;
///  `run_command` takes a typed `Duration`.
/// Why:
///  One fixture tar call is bounded instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tarDeadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// What:
///  `EXECUTABLE_MODE` is the permission mode staged executables receive.
///  `u32` is the mode type `PermissionsExt::from_mode` takes;
///  the sibling `u16` would need a conversion at the call.
/// Why:
///  A release archive's executable is started by its path after extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const executableMode = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
///  `ARCHIVE_SUFFIX` is the suffix removed from the archive name for the folder inside it.
///  `&'static str` is fixed text searched at the end of one name;
///  the sibling `String` would allocate a constant copy.
/// Why:
///  The packaging step names both from the release archive file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archiveSuffix = '.tar.gz';
/// ```
const ARCHIVE_SUFFIX: &str = ".tar.gz";

/// What:
///  `TAR_DEADLINE_MILLISECONDS` bounds one fixture archive packing call.
///  `u64` matches `Duration::from_millis`;
///  the sibling `i64` would allow negative durations.
/// Why:
///  A fixture of a few files answers at once,
///  and nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tarDeadlineMilliseconds = 60_000;
/// ```
const TAR_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `ReleaseArchiveEntry` is one entry staged into the archive's top folder:
///  an executable from bytes or a text file.
///  An enum keeps the two staging rules exclusive;
///  the sibling struct with both optional `bytes` and `text` could describe an entry with neither.
/// Why:
///  Controls stage a wrapper executable and README files with typed rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArchiveEntry =
///   | { kind: 'executable'; relativePath: string; bytes: readonly number[] }
///   | { kind: 'text'; relativePath: string; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReleaseArchiveEntry {
    /// An executable entry written with mode 0755.
    Executable {
        /// Path inside the archive's top folder.
        relative_path: String,
        /// Exact executable file bytes.
        bytes: Vec<u8>,
    },
    /// A text entry written with the process's ordinary file mode.
    Text {
        /// Path inside the archive's top folder.
        relative_path: String,
        /// Exact text content.
        text: String,
    },
}

/// What:
///  `StagedReleaseArchive` is one archive the builder made:
///  its absolute or caller-given path and the folder inside it.
///  `String` owns the folder name because the caller keeps it after the builder returns;
///  the sibling `&str` would borrow from the temporary archive name argument.
/// Why:
///  A control compares the folder inside the archive and uses the archive path to extract it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedReleaseArchive = { archivePath: string; folderName: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedReleaseArchive {
    /// Path of the archive file the builder packed.
    pub archive_path: PathBuf,
    /// Name of the one folder inside the archive.
    pub folder_name: String,
}

/// What:
///  `ReleaseArchiveBuilderError` carries the refusal sentence when staging or tar fails.
///  `String` owns the formatted message;
///  the sibling `std::io::Error` cannot carry tar's status and answer sentence.
/// Why:
///  The TypeScript builder throws an Error whose message the fixture compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseArchiveBuilderError {
    /// Complete user-facing refusal sentence.
    message: String,
}

/// What:
///  `impl ReleaseArchiveBuilderError` holds the builder error's constructor and its TypeScript class name.
/// Why:
///  staging failures and tar refusals share this type,
///  and the captured fixture checks the class name it reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseArchiveBuilderError extends Error {}
/// ```
impl ReleaseArchiveBuilderError {
    /// What:
    ///  `new` owns a refusal sentence for the builder to return.
    /// Why:
    ///  Both filesystem staging failures and tar refusals use one error type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            // `.into()` owns the caller's text in the error field.
            message: message.into(),
        };
    }

    /// What:
    ///  `typescript_name` answers the error class name the TypeScript builder threw.
    /// Why:
    ///  The captured refusal fixture records `errorName: "Error"`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn typescript_name(&self) -> &'static str {
        // `Error` is the built-in class the TypeScript builder throws.
        return "Error";
    }
}

/// What:
///  `impl fmt::Display for ReleaseArchiveBuilderError` prints the error as its stored refusal sentence alone.
/// Why:
///  a printed refusal must match the sentence the builder built,
///  with no type name in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for ReleaseArchiveBuilderError {
    /// What:
    ///  `fmt` writes the stored refusal sentence into the formatter unchanged.
    /// Why:
    ///  callers print the builder error with `{}` and expect its own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write_str` prints the stored sentence unchanged.
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for ReleaseArchiveBuilderError` makes the builder error a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the builder's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseArchiveBuilderError extends Error {}
/// ```
impl std::error::Error for ReleaseArchiveBuilderError {}

/// What:
///  `archive_folder_name` computes Node's `basename(archiveName, '.tar.gz')`.
///  It returns an owned `String` because the result is stored in the staged record;
///  the sibling `&str` would borrow from the passed archive name.
/// Why:
///  The one folder inside the archive is the archive's own base name without its suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderName = basename(archiveName, '.tar.gz');
/// ```
fn archive_folder_name(archive_name: &str) -> String {
    // `rsplit('/').next()` takes Node's base-name component.
    let base_component: &str = archive_name.rsplit('/').next().unwrap_or(archive_name);
    // `strip_suffix` removes the release archive suffix when present.
    let without_suffix: &str = base_component
        .strip_suffix(ARCHIVE_SUFFIX)
        .unwrap_or(base_component);
    // `.to_owned()` owns the derived folder name.
    return without_suffix.to_owned();
}

/// What:
///  `stage_one_entry` writes one entry inside the staged top folder.
///  `entry: &ReleaseArchiveEntry` borrows the entry because staging only reads its path and content.
/// Why:
///  Both text and executable entries share parent-folder creation before their own write rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of entries) { await mkdir(dirname(stagedPath), { recursive: true }); ... }
/// ```
fn stage_one_entry(
    stage_folder: &Path,
    entry: &ReleaseArchiveEntry,
) -> Result<(), ReleaseArchiveBuilderError> {
    // `match` reads the relative path both entry variants hold.
    let relative: &str = match entry {
        ReleaseArchiveEntry::Executable {
            relative_path,
            ..
        } => relative_path.as_str(),
        ReleaseArchiveEntry::Text {
            relative_path,
            ..
        } => relative_path.as_str(),
    };
    // `join` places the entry under the archive's top folder.
    let staged_path: PathBuf = stage_folder.join(relative);
    if let Some(parent) = staged_path.parent() {
        // `create_dir_all` makes intermediate folders and the top folder.
        fs::create_dir_all(parent)
            .map_err(|error| return ReleaseArchiveBuilderError::new(error.to_string()))?;
    }
    // `match` applies each variant's write rule.
    match entry {
        ReleaseArchiveEntry::Text {
            text,
            ..
        } => {
            // `write` stores the text entry's exact bytes.
            fs::write(staged_path.as_path(), text.as_bytes())
                .map_err(|error| return ReleaseArchiveBuilderError::new(error.to_string()))?;
            return Ok(());
        }
        ReleaseArchiveEntry::Executable {
            bytes,
            ..
        } => {
            // `write` stores the executable entry's exact bytes.
            fs::write(staged_path.as_path(), bytes.as_slice())
                .map_err(|error| return ReleaseArchiveBuilderError::new(error.to_string()))?;
            // `from_mode` sets the executable bits regardless of umask.
            let mode = fs::Permissions::from_mode(EXECUTABLE_MODE);
            // `set_permissions` applies the executable mode to the staged entry.
            fs::set_permissions(staged_path.as_path(), mode)
                .map_err(|error| return ReleaseArchiveBuilderError::new(error.to_string()))?;
            return Ok(());
        }
    }
}

/// What:
///  `create_release_archive` stages entries under one folder and packs them with GNU tar into a real gzip archive.
///  `parent_folder: &Path` and `entries: &[ReleaseArchiveEntry]` are borrowed
///  because the builder only reads them;
///  the sibling owned parameters would copy every staged file's bytes.
/// Why:
///  Every archive control packs a real archive instead of describing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function createReleaseArchive({ parentFolder, archiveName, entries }) {
///   const folderName = basename(archiveName, '.tar.gz');
///   const stageFolder = join(parentFolder, folderName);
///   await rm(stageFolder, { recursive: true, force: true });
///   for (const entry of entries) { ... }
///   const packing = await runReleaseSmokeCommand({ program: 'tar', args: ['--create', '--gzip', '--file', archivePath, '--directory', parentFolder, folderName], deadlineMilliseconds: 60_000 });
///   if (packing.status !== 0) throw new Error(...);
///   return { archivePath, folderName };
/// }
/// ```
pub fn create_release_archive(
    parent_folder: &Path,
    archive_name: &str,
    entries: &[ReleaseArchiveEntry],
) -> Result<StagedReleaseArchive, ReleaseArchiveBuilderError> {
    // `archive_folder_name` derives the one folder the archive holds.
    let folder_name: String = archive_folder_name(archive_name);
    // `join` places the stage folder directly under the caller's parent.
    let stage_folder: PathBuf = parent_folder.join(folder_name.as_str());
    // `remove_dir_all` clears a stale stage folder as Node's `rm force` does.
    match fs::remove_dir_all(stage_folder.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            // `Err` returns a host staging failure sentence.
            return Err(ReleaseArchiveBuilderError::new(error.to_string()));
        }
    }
    for entry in entries {
        // `?` propagates a staging failure to the caller.
        stage_one_entry(stage_folder.as_path(), entry)?;
    }
    // `join` names the archive file the release would publish.
    let archive_path: PathBuf = parent_folder.join(archive_name);
    // `to_string_lossy` passes native paths to tar as argument text.
    let archive_text: String = archive_path.to_string_lossy().into_owned();
    // `to_string_lossy` passes the parent folder to tar.
    let parent_text: String = parent_folder.to_string_lossy().into_owned();
    // `vec!` builds tar's complete argument array with no shell.
    let arguments: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        archive_text,
        String::from("--directory"),
        parent_text,
        folder_name.clone(),
    ];
    // `run_command` packs the fixture through the bounded supervisor.
    let packing = run_command(
        "tar",
        arguments.as_slice(),
        Duration::from_millis(TAR_DEADLINE_MILLISECONDS),
    );
    if packing.status != 0 {
        // `answer_text_of` quotes tar's streams the way the TypeScript does.
        let answer: String = answer_text_of(&packing);
        // `format!` builds the exact fixture refusal sentence.
        let message: String = format!(
            "the fixture's tar exited with status {}: {answer}",
            packing.status
        );
        // `Err` returns the tar refusal sentence.
        return Err(ReleaseArchiveBuilderError::new(message));
    }
    return Ok(StagedReleaseArchive {
        archive_path,
        folder_name,
    });
}

/// What:
///  Declares the sibling tests for the captured archive builder cases.
/// Why:
///  Staging,
///  mode and tar refusal behavior is held by those tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-archive-for-tests.ts';
/// ```
#[cfg(test)]
#[path = "smoke_execution_release_archive_builder_tests.rs"]
mod smoke_execution_release_archive_builder_tests;

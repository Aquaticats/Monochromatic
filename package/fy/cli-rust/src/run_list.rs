//! What:
//!     Lists one crate's public free function paths from rustdoc's JSON output.
//! Why:
//!     `--list` runs on demand under the crate's entry lock and prints no partial list on failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runList(crateArgument: string): ExitCode
//! ```

/// What:
///     `CrateTarget` and `locate_crate` find the crate whose rustdoc JSON is built.
/// Why:
///     The manifest path,
///     library target name and Cargo directories all come from Cargo metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locateCrate, type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::{
    CrateTarget,
    locate_crate,
};
/// What:
///     The entry helpers create the crate's entry folder and take its advisory lock.
/// Why:
///     A list run and a call build for the same crate stay serialized while rustdoc writes its JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createEntryDirectory, entryPaths, lockEntry, type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::{
    EntryPaths,
    create_entry_directory,
    entry_paths,
    lock_entry,
};
/// What:
///     `CliError` carries every failure message the list step prints.
/// Why:
///     `?` returns a plain message instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `collect_public_function_paths` extracts callable free functions from the parsed rustdoc crate.
/// Why:
///     The list includes public modules and re-exports in the order and names a caller writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectPublicFunctionPaths } from './public_function_paths.ts';
/// ```
use crate::public_function_paths::collect_public_function_paths;
/// What:
///     `run_rustdoc` builds the JSON file and `read_rustdoc_crate` checks its format version and parses it.
/// Why:
///     Building on demand keeps the list current,
///     and the version check refuses a mismatched schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRustdocCrate, runRustdoc } from './rustdoc_json.ts';
/// ```
use crate::rustdoc_json::{
    read_rustdoc_crate,
    run_rustdoc,
};
/// What:
///     `File` is the open entry-lock descriptor held until the JSON file is read.
///     Its sibling `PathBuf` names only the lock path and cannot hold the lock.
/// Why:
///     The advisory lock stays held while rustdoc writes and the tool reads the JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     The crate argument is borrowed while the JSON path is owned for reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `ExitCode` is the status handed back to the shell.
/// Why:
///     A completed listing ends successfully and failures end through the entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = 0
/// ```
use std::process::ExitCode;

/// What:
///     `run_list` locates the crate,
///     builds its rustdoc JSON under the entry lock,
///     and prints each public function path on its own line.
/// Why:
///     `main` calls it for `--list` and prints any tool failure before returning a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runList(crateArgument: string): number {
///   const target = locateCrate(crateArgument);
///   const paths = entryPaths(target);
///   createEntryDirectory(paths);
///   const guard = lockEntry(paths);
///   const jsonPath = runRustdoc(target);
///   const krate = readRustdocCrate(jsonPath);
///   closeSync(guard);
///   for (const path of collectPublicFunctionPaths(krate)) console.log(path);
///   return 0;
/// }
/// ```
pub(crate) fn run_list(crate_argument: &Path) -> Result<ExitCode, CliError> {
    // `&` lends the crate argument to the lookup without moving it.
    let target: CrateTarget = locate_crate(crate_argument)?;
    // The entry paths hang under the crate's target directory beside its call entries.
    let paths: EntryPaths = entry_paths(&target);
    // The entry folder may not exist before the first list or call.
    create_entry_directory(&paths)?;
    // `lock_entry` returns the open guard descriptor that holds the advisory lock.
    let guard: File = lock_entry(&paths)?;
    // `&target` lends the crate facts; `?` returns a rustdoc failure before any list output.
    let json_path: PathBuf = run_rustdoc(&target)?;
    // `&json_path` lends the path; `?` returns a version or parse error before any list output.
    let krate = read_rustdoc_crate(&json_path)?;
    // The JSON file is read, so another call may build again without racing this read.
    drop(guard);
    // `&krate` lends the parsed document to the path collector.
    let function_paths: Vec<String> = collect_public_function_paths(&krate)?;
    // Each path is one line so shell tools can read the list directly.
    for function_path in function_paths {
        println!("{function_path}");
    }
    // `ExitCode::SUCCESS` reports that the listing finished.
    return Ok(ExitCode::SUCCESS);
}

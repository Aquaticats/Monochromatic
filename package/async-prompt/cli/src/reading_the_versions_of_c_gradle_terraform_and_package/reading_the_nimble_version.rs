//! What:
//! Reads a Nimble package's version by running `nimble dump --json` and parsing its `version` field,
//! as Starship 1.28.0's package module does when the working folder holds a `.nimble` file.
//! Why:
//! A `.nimble` file is not parsed by Starship;
//! the package manager itself is asked for JSON,
//! so this is the one package getter that starts a child command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheNimbleVersion(folder: string, machine: MachineThePromptRunsOn, timeoutMs: number, cancellation: ChildCancellation): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is scanned and is the child's current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a monotonic clock point,
/// and `SystemTime`,
/// a wall-clock point.
/// Why:
/// The caller decides how long the `nimble` child may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the JSON parser.
/// What:
/// `serde_json` is the Rust ecosystem's JSON library;
/// `Value` is a parsed JSON value of any shape.
/// Why:
/// `nimble dump --json` prints a JSON object and the version is its string `version` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JSON.parse returns a value.
/// ```
use serde_json::Value;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the switch that ends running children.
/// Why:
/// A cancelled package reading ends the `nimble` child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the folder scan.
/// What:
/// `read_what_the_working_folder_holds` reads direct entries into the name sets Starship's scan uses.
/// Why:
/// Starship checks for an extension `nimble` before running `nimble`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWhatTheWorkingFolderHolds } from './what_the_working_folder_holds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::what_the_working_folder_holds::read_what_the_working_folder_holds;

/// Import the single-command runner.
/// What:
/// `run_a_child_command` starts one program with Starship's precautions and returns its output.
/// Why:
/// The nimble getter runs exactly one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAChildCommand } from './running_a_child_command.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::running_a_child_command::run_a_child_command;

/// Import the shared version cleaner.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`.
/// Why:
/// The JSON version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and search path.
/// Why:
/// The `nimble` program is looked up and started from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The extension whose presence starts the nimble getter,
/// from Starship v1.28.0 `src/modules/package.rs:346-349`.
/// Why:
/// Starship runs `nimble` only when the folder scan sees this extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NIMBLE_EXTENSION = 'nimble';
/// ```
const NIMBLE_EXTENSION: &str = "nimble";

/// What:
/// The program Starship runs for a Nimble package.
/// Why:
/// The package manager prints the manifest's data as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NIMBLE_PROGRAM = 'nimble';
/// ```
const NIMBLE_PROGRAM: &str = "nimble";

/// What:
/// The arguments that ask Nimble for JSON data.
/// Why:
/// `dump --json` is the invocation Starship v1.28.0 `src/modules/package.rs:354` runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NIMBLE_DUMP_ARGUMENTS = ['dump', '--json'];
/// ```
const NIMBLE_DUMP_ARGUMENTS: &[&str] = &["dump", "--json"];

/// What:
/// Reads the Nimble package version through one `nimble dump --json` command.
/// Why:
/// The package module tries this getter after `Cargo.toml` and before `package.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheNimbleVersion(folder: string, machine: MachineThePromptRunsOn, timeout: number, cancellation: ChildCancellation): string | undefined
/// ```
pub fn read_the_nimble_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<String> {
    // What:
    // The folder scan returns `Option<WhatTheWorkingFolderHolds>`, and `?` ends with `None` on an unreadable folder.
    // Why:
    // Starship's `try_begin_scan()?` gives no match for an unreadable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = readWhatTheWorkingFolderHolds(working_folder);
    // if (contents === undefined) return undefined;
    // ```
    let contents = read_what_the_working_folder_holds(working_folder)?;
    if !contents.has_extension(NIMBLE_EXTENSION) {
        return None;
    }
    // What:
    // `run_a_child_command` returns `Option<CommandOutput>`, and `?` ends with `None` when the command failed,
    // was ended or timed out, or wrote invalid UTF-8.
    // Why:
    // Starship's `exec_cmd` gives no result for any of those.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = runAChildCommand(NIMBLE_PROGRAM, NIMBLE_DUMP_ARGUMENTS, working_folder, machine, timeout, cancellation);
    // if (output === undefined) return undefined;
    // ```
    let output = run_a_child_command(
        NIMBLE_PROGRAM,
        NIMBLE_DUMP_ARGUMENTS,
        working_folder,
        machine,
        timeout,
        cancellation,
    )?;
    // What:
    // `serde_json::from_str::<Value>(&output.stdout)` parses JSON from stdout,
    // `.ok()` turns the result into `Option`, and `?` returns `None` for malformed JSON.
    // Why:
    // Starship parses only the child's stdout,
    // and malformed JSON gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nimbleJson;
    // try { nimbleJson = JSON.parse(output.stdout); } catch { return undefined; }
    // ```
    let nimble_json: Value = serde_json::from_str(&output.stdout).ok()?;
    // What:
    // `.get("version")` lends the field as `Option<&Value>`,
    // `.as_str()` gives `Option<&str>` for a string, and `?` returns `None` when absent or not a string.
    // Why:
    // A manifest without a string version gives no package version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = nimbleJson.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = nimble_json.get("version")?.as_str()?;
    // What:
    // `starship_package_version(raw_version)` returns the owned cleaned text,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller gets the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(raw_version));
}

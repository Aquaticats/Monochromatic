//! What:
//!     Builds rustdoc's JSON output for one crate and reads it with a format-version check.
//! Why:
//!     `--list` asks rustdoc for the crate's public items on demand,
//!     and a format version mismatch must fail before a partial list is printed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runRustdoc(target: CrateTarget): string;
//! function readRustdocCrate(path: string): Crate;
//! ```

/// What:
///     `CrateTarget` carries the crate folder,
///     manifest path,
///     library target name and Cargo directories.
/// Why:
///     The rustdoc command runs in the crate folder and the JSON file sits under the target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `CliError` carries every failure message this step prints.
/// Why:
///     `?` returns a plain message for a failed command or unreadable JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `lockfile_refusal` turns Cargo's stale-lock refusal into the shared plain update message.
/// Why:
///     `--list` gives the same stale-lock fix as the call path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockfileRefusal } from './source_lock.ts';
/// ```
use crate::source_lock::lockfile_refusal;
/// What:
///     `Crate` is the parsed rustdoc JSON document,
///     while `FORMAT_VERSION` is the one rustdoc format this build of `rustdoc-types` reads.
///     Their sibling shape is parsing raw JSON objects by hand.
/// Why:
///     The tool uses the same typed schema that rustdoc emits and checks its version first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Crate, FORMAT_VERSION } from 'rustdoc-types';
/// ```
use rustdoc_types::{
    Crate,
    FORMAT_VERSION,
};
/// What:
///     `Deserialize` derives a reader for the small top-level format-version probe.
///     Its sibling `Serialize` writes JSON rather than reading it.
/// Why:
///     The probe reads `format_version` without building the whole crate document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.parse(text)` into a small object type.
/// ```
use serde::Deserialize;
/// What:
///     `Value` is one untyped JSON value.
/// Why:
///     Items of a neighboring format are taken out before the typed read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///     `fs` removes a stale JSON file before rustdoc runs,
///     and `File` opens the fresh rustdoc JSON file for reading.
///     Their sibling `fs::read` would copy the whole file into memory before parsing.
/// Why:
///     Streaming keeps one copy of the parsed crate and a stale file cannot hide a failed run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, unlinkSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};
/// What:
///     `BufReader` wraps a reader with an in-memory byte buffer.
///     Its sibling `String` would hold the whole file text at once.
/// Why:
///     `serde_json::from_reader` reads the JSON file in chunks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a buffered file reader.
/// ```
use std::io::BufReader;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     The JSON path is built from the target directory and returned for reading.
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
///     `Command` starts Cargo's rustdoc subcommand and captures its output.
/// Why:
///     Cargo writes the JSON file and its diagnostic text is kept for a plain failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     The top-level field shape needed before the full rustdoc document is deserialized.
/// Why:
///     A breaking format change can stop the full parser before it reads the version field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FormatVersionProbe = { format_version: number };
/// ```
#[derive(Deserialize)]
struct FormatVersionProbe {
    /// Top-level rustdoc JSON format version written by rustdoc.
    format_version: u32,
}

/// What:
///     `rustdoc_json_path` names the JSON file Cargo rustdoc writes under the crate's target directory.
/// Why:
///     Matching rustdoc's crate-name rule finds the file without parsing Cargo's messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustdocJsonPath(target: CrateTarget): string {
///   return join(target.targetDirectory, 'doc', `${target.libraryName.replaceAll('-', '_')}.json`);
/// }
/// ```
fn rustdoc_json_path(target: &CrateTarget) -> PathBuf {
    // Cargo passes the library target name to rustdoc with hyphens turned into underscores.
    let crate_name: String = target.library_name.replace('-', "_");
    // `join` puts the JSON file in Cargo's doc folder under the target directory.
    return target
        .target_directory
        .join("doc")
        .join(format!("{crate_name}.json"));
}

/// What:
///     `remove_stale_rustdoc_json` deletes an old JSON file before rustdoc runs.
/// Why:
///     A failed rustdoc run must not leave an older list for `--list` to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeStaleRustdocJson(path: string): void {
///   try { unlinkSync(path); } catch (error) { if (error.code !== 'ENOENT') throw error; }
/// }
/// ```
fn remove_stale_rustdoc_json(path: &Path) -> Result<(), CliError> {
    // `fs::remove_file` removes the old JSON or reports why it could not.
    match fs::remove_file(path) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot remove the stale rustdoc JSON at {}: {error}",
                path.display()
            )));
        }
    }
}

/// What:
///     `run_rustdoc` runs `cargo rustdoc` with the JSON output format for the crate's library.
/// Why:
///     The list reflects the current source and dependencies because Cargo checks freshness on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRustdoc(target: CrateTarget): string {
///   const jsonPath = rustdocJsonPath(target);
///   removeStaleRustdocJson(jsonPath);
///   const command = buildRustdocCommand(target);
///   runOrThrow(command);
///   return jsonPath;
/// }
/// ```
pub(crate) fn run_rustdoc(target: &CrateTarget) -> Result<PathBuf, CliError> {
    // The JSON output file for this crate is removed before Cargo decides whether to run.
    let json_path: PathBuf = rustdoc_json_path(target);
    remove_stale_rustdoc_json(&json_path)?;
    // `Command::new("cargo")` builds the Cargo process that will run rustdoc.
    let mut command: Command = Command::new("cargo");
    // `&` borrows the crate folder so Cargo reads its own `.cargo/config.toml`.
    command.current_dir(&target.crate_directory);
    // Cargo's diagnostic lines keep plain text so the lock classifier sees the same text on every terminal.
    command.env("CARGO_TERM_COLOR", "never");
    // The called crate's target directory receives rustdoc's doc folder and JSON file.
    command.env("CARGO_TARGET_DIR", &target.target_directory);
    // Metadata reports the build directory when the Cargo version knows that setting.
    if let Some(build_directory) = &target.build_directory {
        // The called crate's build directory receives intermediate build output.
        command.env("CARGO_BUILD_BUILD_DIR", build_directory);
    }
    // `--locked` keeps rustdoc from rewriting the called crate's Cargo.lock.
    command
        .arg("rustdoc")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(&target.manifest_path)
        .arg("--lib")
        .arg("--")
        .arg("-Z")
        .arg("unstable-options")
        .arg("--output-format")
        .arg("json");
    // `&mut command` lends the prepared command to the runner that starts and checks it.
    run_rustdoc_command(&mut command, target)?;
    // The freshly written JSON file sits at Cargo's deterministic doc path.
    return Ok(json_path);
}

/// What:
///     `run_rustdoc_command` starts the prepared Cargo command and turns its failure into a message.
/// Why:
///     The spawn failure,
///     stale-lock refusal and rustdoc failure each need a plain error naming the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRustdocCommand(command: ChildProcess, target: CrateTarget): void {
///   const output = runCaptured(command);
///   if (output.status !== 0) throw rustdocFailure(target, output.status, output.stderr);
/// }
/// ```
fn run_rustdoc_command(
    command: &mut Command,
    target: &CrateTarget,
) -> Result<(), CliError> {
    // `output` collects Cargo's captured streams and its exit status.
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot start cargo to build rustdoc JSON for {}: {error}",
                target.manifest_path.display()
            )));
        }
    };
    // A successful Cargo run wrote the JSON file and needs no further output.
    if output.status.success() {
        return Ok(());
    }
    // `from_utf8_lossy` turns Cargo's diagnostic bytes into readable text without failing.
    let stderr: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&output.stderr);
    // `trim` drops the trailing newline so the error message stays one block of text.
    return Err(rustdoc_failure_message(
        target,
        output.status,
        stderr.trim(),
    ));
}

/// What:
///     `rustdoc_failure_message` turns a nonzero rustdoc command into a plain explanation and diagnostics.
/// Why:
///     A stale lock and a compiler failure each need their own fix without Cargo's internal flag names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustdocFailure(target: CrateTarget, status: ExitStatus, stderr: string): Error {
///   if (stderr includes lock refusal) return staleLockError(target);
///   return new Error(`cargo rustdoc failed for ${target.manifestPath} (${status}):\n${stderr}`);
/// }
/// ```
fn rustdoc_failure_message(
    target: &CrateTarget,
    status: std::process::ExitStatus,
    stderr: &str,
) -> CliError {
    if let Some(error) = lockfile_refusal(target, stderr) {
        return error;
    }
    return CliError::new(format!(
        "cargo rustdoc failed for {} ({status}):\n{stderr}",
        target.manifest_path.display()
    ));
}

/// What:
///     `open_rustdoc_file` opens the JSON file with a buffered reader.
/// Why:
///     Both the version probe and the full parse stream from the same file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openRustdocFile(path: string): FileReader {
///   return openSync(path, 'r');
/// }
/// ```
fn open_rustdoc_file(path: &Path) -> Result<BufReader<File>, CliError> {
    // `File::open` returns a read-only file handle or the operating system's error.
    let file: File = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot open rustdoc JSON at {}: {error}",
                path.display()
            )));
        }
    };
    // `BufReader::new` wraps the file so serde_json reads it in chunks.
    return Ok(BufReader::new(file));
}

/// What:
///     The format version that changed statics and extern types and nothing else.
/// Why:
///     A nightly can write a format days before `rustdoc-types` publishes the matching release.
///     Rust commit `db471ee58a7d` of 2026-12-24 made this version:
///     it gave `Static` and `ExternType` an `extern_abi` and made a static's `expr` optional.
///     The listing reads neither kind,
///     so a document of this version and one of the version before it list the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORMAT_THAT_CHANGED_ONLY_STATICS_AND_EXTERN_TYPES = 62;
/// ```
const FORMAT_THAT_CHANGED_ONLY_STATICS_AND_EXTERN_TYPES: u32 = 62;

/// What:
///     Whether a document of format `written` differs from the format this build reads only in statics and extern types.
/// Why:
///     Only these two neighbors were compared,
///     so every other pair of versions stays refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const differs = (written) => Math.abs(written - FORMAT_VERSION) === 1 && Math.max(written, FORMAT_VERSION) === CHANGED;
/// ```
fn differs_only_in_statics_and_extern_types(written: u32) -> bool {
    return written.abs_diff(FORMAT_VERSION) == 1
        && written.max(FORMAT_VERSION) == FORMAT_THAT_CHANGED_ONLY_STATICS_AND_EXTERN_TYPES;
}

/// What:
///     Whether one item of the document's index is a static or an extern type.
/// Why:
///     Rustdoc writes an item's kind as the one key of `inner`,
///     and an extern type of the older format as a plain word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isStaticOrExternType = ({ inner }) => inner === 'extern_type' || 'static' in inner || 'extern_type' in inner;
/// ```
fn is_static_or_extern_type(item: &Value) -> bool {
    return match item.get("inner") {
        Some(Value::Object(kind)) => {
            kind.contains_key("static") || kind.contains_key("extern_type")
        }
        Some(Value::String(kind)) => kind == "extern_type",
        _ => false,
    };
}

/// What:
///     Reads the document without its statics and extern types.
/// Why:
///     Their fields are the ones the neighboring format writes in another shape,
///     and the listing passes over both kinds and over an id the index does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(text);
/// document.index = Object.fromEntries(Object.entries(document.index).filter(([, item]) => !isStaticOrExternType(item)));
/// ```
fn crate_without_statics_and_extern_types(
    reader: BufReader<File>
) -> Result<Crate, serde_json::Error> {
    // `from_reader` reads the document as untyped JSON first.
    let mut document: Value = serde_json::from_reader(reader)?;
    // `get_mut` borrows the index so entries can be taken out of it.
    if let Some(Value::Object(index)) = document.get_mut("index") {
        index.retain(|_id, item| return !is_static_or_extern_type(item));
    }
    // `from_value` turns what is left into the typed crate.
    return serde_json::from_value(document);
}

/// What:
///     `read_rustdoc_crate` checks the JSON format version and then reads the whole rustdoc crate.
/// Why:
///     A mismatched format fails with both versions and both fixes instead of a partial list or a serde error,
///     unless the two formats differ only in what the listing never reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRustdocCrate(path: string): Crate {
///   const probe = JSON.parse(readFileSync(path));
///   if (differsOnlyInStaticsAndExternTypes(probe.format_version)) return crateWithoutStaticsAndExternTypes(path);
///   if (probe.format_version !== FORMAT_VERSION) throw new FormatMismatchError(probe.format_version, FORMAT_VERSION);
///   return JSON.parse(readFileSync(path));
/// }
/// ```
pub(crate) fn read_rustdoc_crate(path: &Path) -> Result<Crate, CliError> {
    // Open the file for the small probe that reads only the top-level format version.
    let probe_reader: BufReader<File> = open_rustdoc_file(path)?;
    // `from_reader` deserializes the probe from the streaming reader.
    let probe: FormatVersionProbe = match serde_json::from_reader(probe_reader) {
        Ok(probe) => probe,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read the format_version of rustdoc JSON at {}: {error}",
                path.display()
            )));
        }
    };
    // The format version must match the schema this build was compiled with.
    let bridged: bool = differs_only_in_statics_and_extern_types(probe.format_version);
    if probe.format_version != FORMAT_VERSION && !bridged {
        return Err(CliError::new(format!(
            concat!(
                "rustdoc JSON at {} has format_version {}, but this build of rust-cli-fy uses rustdoc-types FORMAT_VERSION {}. ",
                "To fix it, either:\n",
                "- raise the rustdoc-types floor in rust-catalog.toml to a release whose FORMAT_VERSION is {}, ",
                "then run `file-enforcer write` and update package/fy/cli-rust/Cargo.lock; or\n",
                "- select a nightly toolchain whose rustdoc writes format_version {}: ",
                "install a candidate dated nightly with `rustup toolchain install nightly-YYYY-MM-DD`, ",
                "check the format_version its rustdoc writes for the crate with ",
                "`cargo +nightly-YYYY-MM-DD rustdoc --manifest-path <manifest> --lib -- -Z unstable-options --output-format json`, ",
                "then run rust-cli-fy with that toolchain (for example `RUSTUP_TOOLCHAIN=nightly-YYYY-MM-DD`)."
            ),
            path.display(),
            probe.format_version,
            FORMAT_VERSION,
            probe.format_version,
            FORMAT_VERSION
        )));
    }
    // Reopen the file for the full crate parse now that the version is known to be readable.
    let crate_reader: BufReader<File> = open_rustdoc_file(path)?;
    // `from_reader` deserializes the whole rustdoc document into the typed crate.
    let parsed: Result<Crate, serde_json::Error> = if bridged {
        crate_without_statics_and_extern_types(crate_reader)
    } else {
        serde_json::from_reader(crate_reader)
    };
    let krate: Crate = match parsed {
        Ok(krate) => krate,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot parse rustdoc JSON at {} as rustdoc-types format version {FORMAT_VERSION}: {error}",
                path.display()
            )));
        }
    };
    // `Ok(krate)` wraps the parsed document as the successful answer.
    return Ok(krate);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "rustdoc_json_tests.rs"]
mod tests;

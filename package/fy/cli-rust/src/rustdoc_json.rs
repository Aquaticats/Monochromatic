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
///     `File` opens the rustdoc JSON file and `BufReader` buffers its bytes for `serde_json`.
///     Their sibling `fs::read` would copy the whole file into memory before parsing.
/// Why:
///     Streaming the document keeps one copy of the parsed crate instead of also holding the raw file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readFileSync } from 'node:fs';
/// ```
use std::fs::File;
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
pub(crate) fn rustdoc_json_path(target: &CrateTarget) -> PathBuf {
    // Cargo passes the library target name to rustdoc with hyphens turned into underscores.
    let crate_name: String = target.library_name.replace('-', "_");
    // `join` puts the JSON file in Cargo's doc folder under the target directory.
    return target
        .target_directory
        .join("doc")
        .join(format!("{crate_name}.json"));
}

/// What:
///     `run_rustdoc` runs `cargo rustdoc` with the JSON output format for the crate's library.
/// Why:
///     The list reflects the current source and dependencies because Cargo checks freshness on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRustdoc(target: CrateTarget): string {
///   const command = buildRustdocCommand(target);
///   runOrThrow(command);
///   return rustdocJsonPath(target);
/// }
/// ```
pub(crate) fn run_rustdoc(target: &CrateTarget) -> Result<PathBuf, CliError> {
    // `Command::new("cargo")` builds the Cargo process that will run rustdoc.
    let mut command: Command = Command::new("cargo");
    // `&` borrows the crate folder so Cargo reads its own `.cargo/config.toml`.
    command.current_dir(&target.crate_directory);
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
    run_rustdoc_command(&mut command, &target.manifest_path)?;
    // The JSON file sits at Cargo's deterministic doc path after a successful run.
    return Ok(rustdoc_json_path(target));
}

/// What:
///     `run_rustdoc_command` starts the prepared Cargo command and turns its failure into a message.
/// Why:
///     Both the spawn failure and a nonzero rustdoc run need a plain error naming the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRustdocCommand(command: ChildProcess, manifestPath: string): void {
///   const output = runCaptured(command);
///   if (output.status !== 0) throw new Error(`cargo rustdoc failed ...\n${output.stderr}`);
/// }
/// ```
pub(crate) fn run_rustdoc_command(
    command: &mut Command,
    manifest_path: &Path,
) -> Result<(), CliError> {
    // `output` collects Cargo's captured streams and its exit status.
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot start cargo to build rustdoc JSON for {}: {error}",
                manifest_path.display()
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
    return Err(CliError::new(format!(
        "cargo rustdoc failed for {} ({}):\n{}",
        manifest_path.display(),
        output.status,
        stderr.trim()
    )));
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
///     `read_rustdoc_crate` checks the JSON format version and then reads the whole rustdoc crate.
/// Why:
///     A mismatched format fails with both versions and both fixes instead of a partial list or a serde error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRustdocCrate(path: string): Crate {
///   const probe = JSON.parse(readFileSync(path));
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
    if probe.format_version != FORMAT_VERSION {
        return Err(CliError::new(format!(
            "rustdoc JSON at {} has format_version {}, but this build of rust-cli-fy reads rustdoc-types FORMAT_VERSION {}; to fix it, either update the rustdoc-types dependency of rust-cli-fy to a release whose FORMAT_VERSION is {} (change the floor in package/fy/cli-rust/Cargo.toml and regenerate package/fy/cli-rust/Cargo.lock), or select a nightly toolchain whose rustdoc emits format_version {}, then retry",
            path.display(),
            probe.format_version,
            FORMAT_VERSION,
            probe.format_version,
            FORMAT_VERSION
        )));
    }
    // Reopen the file for the full crate parse now that the version is known to match.
    let crate_reader: BufReader<File> = open_rustdoc_file(path)?;
    // `from_reader` deserializes the whole rustdoc document into the typed crate.
    let krate: Crate = match serde_json::from_reader(crate_reader) {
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

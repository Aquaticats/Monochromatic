//! What:
//!  Cargo command arguments,
//!  refusal line selection and one directory's Cargo resolution.
//! Why:
//!  The sidecar check asks Cargo for the subject's normal and build dependency graph
//!  and each sidecar's locked metadata,
//!  fetches a sidecar's locked packages when the offline read finds one missing,
//!  then treats a nonzero exit as a refusal line.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readResolution, refusalLine } from './native-sidecar-lock-check.ts';
//! ```

/// Import Cargo label and metadata readers.
use crate::sidecar_locks_packages::{
    dependency_packages,
    locked_packages,
};
/// Import the shared resolution and refusal records.
use crate::sidecar_locks_types::{
    Resolution,
    SidecarLockError,
};
/// Import the program supervisor's bounded captured run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import JSON values for metadata output.
use serde_json::Value;
/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// Import process command construction and captured output.
use std::process::{
    Command,
    Output,
};
/// Import path types for directories and the Cargo program seam.
use std::path::{
    Path,
    PathBuf,
};
/// Import duration for the Cargo query bound.
use std::time::Duration;

/// What:
///  How long one Cargo metadata or dependency tree query may run.
/// Why:
///  `package/git-policy/cli/bin/native-lock-check.ts` records a locked resolution of this package taking
///  2.4 seconds on 2026-11-10 and keeps ten minutes for a host under load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_QUERY_BOUND = 600_000;
/// ```
pub const CARGO_QUERY_BOUND: Duration = Duration::from_secs(600);

/// What:
///  Remove surrounding JavaScript whitespace,
///  including a byte-order mark,
///  from one line.
/// Why:
///  `refusalLine` trims each line before selecting Cargo's first error line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsTrim(line: string): string { return line.trim(); }
/// ```
fn js_trim(text: &str) -> &str {
    return text.trim_matches(|character: char| -> bool {
        return character.is_whitespace() || character == '\u{feff}';
    });
}

/// What:
///  The first `error:` line Cargo printed,
///  or its first non-empty line,
///  or empty text.
/// Why:
///  Cargo prints progress,
///  lock waits and warnings before its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalLine({ stderr }: { stderr: string }): string { ... }
/// ```
pub fn refusal_line(stderr: &str) -> String {
    let mut first_non_empty: Option<&str> = None;
    for line in stderr.split('\n') {
        let trimmed: &str = js_trim(line);
        if trimmed.is_empty() {
            continue;
        }
        if first_non_empty.is_none() {
            first_non_empty = Some(trimmed);
        }
        if trimmed.starts_with("error:") {
            return trimmed.to_string();
        }
    }
    match first_non_empty {
        Some(line) => {
            return line.to_string();
        }
        None => {
            return String::new();
        }
    }
}

/// What:
///  Whether Cargo's refusal says a locked package is not on this computer.
/// Why:
///  A cold cargo cache refuses with the same nonzero status as a stale lock,
///  so the sidecar reader fetches that lock before reporting a problem and the
///  diagnostic names a download rather than recording versions again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalNamesMissingDownload(refusal: string): boolean { ... }
/// ```
pub fn refusal_names_missing_download(refusal: &str) -> bool {
    return refusal.contains("no matching package named `")
        || refusal.contains("failed to download `");
}

/// What:
///  The Cargo arguments after the program name that fetch one directory's lock.
/// Why:
///  `--locked` downloads only the packages the sidecar's existing lock names and
///  makes Cargo refuse a lock its manifest moved past instead of writing a new one;
///  the fetch never writes to the sidecar's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fetchArguments(directory: string): string[] { ... }
/// ```
pub fn fetch_arguments(directory: &Path) -> Vec<String> {
    let manifest_path: PathBuf = directory.join("Cargo.toml");
    return vec![
        "fetch".to_string(),
        "--locked".to_string(),
        "--manifest-path".to_string(),
        manifest_path.to_string_lossy().into_owned(),
    ];
}

/// What:
///  Run one Cargo argument array in one directory with the caller's environment.
/// Why:
///  The resolution read and the locked fetch share the same bound,
///  current directory and explicit environment handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoOutput(directory, program, args, environment, step): CargoOutput { ... }
/// ```
fn cargo_output_with_environment(
    directory: &Path,
    program: &Path,
    arguments: &[String],
    environment: Option<&BTreeMap<String, String>>,
    step: &str,
) -> Result<Output, SidecarLockError> {
    let mut command: Command = Command::new(program);
    command.args(arguments);
    command.current_dir(directory);
    if let Some(provided) = environment {
        command.env_clear();
        for (name, value) in provided {
            command.env(name, value);
        }
    }
    return output_of_within_bound(&mut command, CARGO_QUERY_BOUND).map_err(
        |source| -> SidecarLockError {
            return SidecarLockError::CargoRunFailed {
                step: step.to_string(),
                source,
            };
        },
    );
}

/// What:
///  Download the packages one sidecar's existing lock names,
///  through the named
///  Cargo program and environment.
/// Why:
///  The check gets what it needs itself without depending on another task's
///  downloads,
///  and `--locked` leaves the sidecar's lock unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fetchLockedPackages({ directory, program, environment }): Promise<string> { ... }
/// ```
pub fn fetch_locked_packages_with_program_and_environment(
    directory: &Path,
    program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<String, SidecarLockError> {
    let arguments: Vec<String> = fetch_arguments(directory);
    let output = cargo_output_with_environment(
        directory,
        program,
        arguments.as_slice(),
        environment,
        "cargo fetch",
    )?;
    if output.status.success() {
        return Ok(String::new());
    }
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    return Ok(refusal_line(stderr.as_str()));
}

/// What:
///  Read one sidecar's locked metadata through a named Cargo program and
///  environment,
///  fetching its lock first when the offline read reports a missing
///  package.
/// Why:
///  The offline read stays read-only for a stale lock,
///  while a cold cargo cache
///  gets exactly the packages the sidecar lock names before the comparison runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readSidecarResolution({ directory, program, environment }): Promise<Resolution> { ... }
/// ```
pub fn read_sidecar_resolution_with_program_and_environment(
    directory: &Path,
    program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<Resolution, SidecarLockError> {
    let resolution =
        read_resolution_with_program_and_environment(directory, false, program, environment)?;
    if resolution.refusal.is_empty() || !refusal_names_missing_download(resolution.refusal.as_str())
    {
        return Ok(resolution);
    }
    let fetch_refusal =
        fetch_locked_packages_with_program_and_environment(directory, program, environment)?;
    if !fetch_refusal.is_empty() {
        return Ok(Resolution {
            packages: Vec::new(),
            refusal: fetch_refusal,
        });
    }
    return read_resolution_with_program_and_environment(directory, false, program, environment);
}

/// What:
///  The Cargo arguments after the program name for one resolution query.
/// Why:
///  The record fixes whether the subject asks for its normal and build graph across all targets or
///  whether a sidecar asks for locked metadata,
///  both with `--locked --offline`:
///  `--locked` makes Cargo refuse a lock its manifest moved past instead of writing a new one,
///  and `--offline` keeps the read off the network,
///  so a package this computer lacks is refused rather than downloaded here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolutionArguments(directory: string, asDependency: boolean): string[] { ... }
/// ```
pub fn resolution_arguments(
    directory: &Path,
    as_dependency: bool,
) -> Vec<String> {
    let manifest_path: PathBuf = directory.join("Cargo.toml");
    let mut arguments: Vec<String> = Vec::new();
    if as_dependency {
        arguments.extend(
            [
                "tree",
                "--edges",
                "normal,build",
                "--target",
                "all",
                "--prefix",
                "none",
                "--format",
                "{p}",
                "--color",
                "never",
            ]
            .iter()
            .map(|argument| -> String {
                return argument.to_string();
            }),
        );
    } else {
        arguments.extend(
            ["metadata", "--format-version", "1"]
                .iter()
                .map(|argument| -> String {
                    return argument.to_string();
                }),
        );
    }
    arguments.extend(["--locked", "--offline", "--manifest-path"].iter().map(
        |argument| -> String {
            return argument.to_string();
        },
    ));
    arguments.push(manifest_path.to_string_lossy().into_owned());
    return arguments;
}

/// What:
///  Read one directory's resolution through the named Cargo program.
/// Why:
///  Tests use a disposable Cargo stand-in without changing process-wide `PATH`,
///  while the public reader uses `cargo` from the inherited environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readResolutionWithProgram(directory: string, asDependency: boolean, program: string): Promise<Resolution> { ... }
/// ```
pub fn read_resolution_with_program(
    directory: &Path,
    as_dependency: bool,
    program: &Path,
) -> Result<Resolution, SidecarLockError> {
    return read_resolution_with_program_and_environment(directory, as_dependency, program, None);
}

/// Read one directory's resolution through a named Cargo program in an explicit environment.
///
/// What:
///  clears the inherited environment when one is supplied,
///  copies every supplied pair,
///  and otherwise runs exactly as the inherited reader does.
/// Why:
///  the gate workflow hands every child its local closed PATH and must not
///  leak the calling process's tools into the sidecar check.
///
pub fn read_resolution_with_program_and_environment(
    directory: &Path,
    as_dependency: bool,
    program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<Resolution, SidecarLockError> {
    let step: &str = if as_dependency {
        "cargo tree"
    } else {
        "cargo metadata"
    };
    let arguments: Vec<String> = resolution_arguments(directory, as_dependency);
    let output =
        cargo_output_with_environment(directory, program, arguments.as_slice(), environment, step)?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        return Ok(Resolution {
            packages: Vec::new(),
            refusal: refusal_line(stderr.as_str()),
        });
    }
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let packages = if as_dependency {
        dependency_packages(stdout.as_str())?
    } else {
        let document: Value =
            serde_json::from_str(stdout.as_str()).map_err(|source| -> SidecarLockError {
                return SidecarLockError::InvalidMetadataJson {
                    source,
                };
            })?;
        locked_packages(&document)?
    };
    return Ok(Resolution {
        packages,
        refusal: String::new(),
    });
}

/// What:
///  Read one directory's resolution through `cargo` from the inherited environment.
/// Why:
///  Callers compare a subject and its sidecars with the Cargo the task selected on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readResolution({ directory, asDependency = false }): Promise<Resolution> { ... }
/// ```
pub fn read_resolution(
    directory: &Path,
    as_dependency: bool,
) -> Result<Resolution, SidecarLockError> {
    return read_resolution_with_program(directory, as_dependency, Path::new("cargo"));
}

/// Sidecar tests for the captured refusal,
/// argument and stand-in resolution cases.
#[cfg(test)]
#[path = "sidecar_locks_cargo_tests.rs"]
mod cargo_tests;

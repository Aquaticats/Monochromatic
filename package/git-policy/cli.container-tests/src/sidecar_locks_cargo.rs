//! What:
//!  Cargo command arguments,
//!  refusal line selection and one directory's Cargo resolution.
//! Why:
//!  The sidecar check asks Cargo for the subject's normal and build dependency graph
//!  and each sidecar's locked metadata,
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
/// Import process command construction.
use std::process::Command;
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
    let mut command: Command = Command::new(program);
    command.args(&arguments);
    command.current_dir(directory);
    if let Some(provided) = environment {
        command.env_clear();
        for (name, value) in provided {
            command.env(name, value);
        }
    }
    let output = output_of_within_bound(&mut command, CARGO_QUERY_BOUND).map_err(
        |source| -> SidecarLockError {
            return SidecarLockError::CargoRunFailed {
                step: step.to_string(),
                source,
            };
        },
    )?;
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

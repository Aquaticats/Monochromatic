//! What:
//!  The Rust toolchain the gate's Clippy step mounts,
//!  read from the repository's lock and checked for its runnable programs.
//! Why:
//!  Taking the lock's dated toolchain keeps one compiler for the step,
//!  and a missing Clippy component is refused with its install sentence.
//!  Captured from `package/git-policy/cli/bin/native-gate-clippy-toolchain.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { missingClippyToolchainPrograms, rustupToolchainSysroot, gateClippyToolchain } from './native-gate-clippy-toolchain.ts';
//! ```

/// Import the shared locked-toolchain parser.
use crate::container_image_base_image::locked_rust_toolchain_from_text;
/// Import the lock file name shared with the base image helpers.
use crate::container_image_base_image_constants::LOCK_FILE_NAME;
/// Import the Clippy refusal type.
use crate::gate_arguments_error::NativeVerificationError;
/// Import JavaScript-compatible trimming for rustup's captured output.
use crate::installation_javascript_text::javascript_trimmed;
/// Import the missing-path and non-directory error tests.
use crate::scope_accounting_file_error_codes::{
    is_missing,
    is_not_a_directory,
};
/// Import Node-compatible directory naming.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the shared bounded child runner.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import ordered environment maps for an injected child environment.
use std::collections::BTreeMap;
/// Import formatting for the Clippy error.
use std::fmt;
/// Import permission bits for runnable checks.
use std::os::unix::fs::PermissionsExt;
/// Import path joining for sysroot programs and lock files.
use std::path::Path;
/// Import process command construction.
use std::process::Command;
/// Import the query bound and duration type.
use std::time::Duration;

/// Programs the mounted sysroot must hold beside its `rustc`.
pub const CLIPPY_TOOLCHAIN_PROGRAMS: [&str; 5] = [
    "cargo",
    "cargo-clippy",
    "clippy-driver",
    "rustc",
    "rustdoc",
];
/// The two programs the toolchain's Clippy component installs.
const CLIPPY_COMPONENT_PROGRAMS: [&str; 2] = ["cargo-clippy", "clippy-driver"];
/// Permission bits any runnable program needs.
const EXECUTABLE_PERMISSION_BITS: u32 = 0o111;
/// How long asking rustup may take.
const RUSTUP_QUERY_BOUND: Duration = Duration::from_secs(600);

/// What:
///  The chosen toolchain name and the sysroot the container mounts.
/// Why:
///  The Clippy step reads both values from one resolved record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClippyToolchain = { toolchain: string; sysroot: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClippyToolchain {
    /// The dated toolchain name the lock records.
    pub toolchain: String,
    /// The installed toolchain's sysroot.
    pub sysroot: String,
}

/// What:
///  A Clippy toolchain refusal or an unexpected filesystem failure.
/// Why:
///  The TypeScript classifies expected refusals as `NativeVerificationError`
///  and lets other filesystem errors through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await readLockedRustToolchain(startDirectory); } catch (error) { ... }
/// ```
#[derive(Debug)]
pub enum GateClippyToolchainError {
    /// A refusal the TypeScript raises as `NativeVerificationError`.
    Refusal(
        /// The refusal with its class name and sentence.
        NativeVerificationError,
    ),
    /// A filesystem error the TypeScript lets through.
    Filesystem(
        /// The operating-system error,
        /// keeping its kind and message.
        std::io::Error,
    ),
}

/// Helpers that name and print the Clippy error.
impl GateClippyToolchainError {
    /// Answer the TypeScript class name.
    pub fn name(&self) -> &'static str {
        return match self {
            GateClippyToolchainError::Refusal(_error) => "NativeVerificationError",
            GateClippyToolchainError::Filesystem(_error) => "Error",
        };
    }

    /// Answer the refusal sentence or filesystem message.
    pub fn message(&self) -> String {
        return match self {
            GateClippyToolchainError::Refusal(error) => error.message().to_string(),
            GateClippyToolchainError::Filesystem(error) => error.to_string(),
        };
    }
}

/// Print the error sentence.
impl fmt::Display for GateClippyToolchainError {
    /// Write the sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the Clippy error as a standard error.
impl std::error::Error for GateClippyToolchainError {
    /// Return the wrapped source error when there is one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            GateClippyToolchainError::Refusal(error) => Some(error),
            GateClippyToolchainError::Filesystem(error) => Some(error),
        };
    }
}

/// Whether one program is a runnable file in a sysroot's `bin` directory.
fn is_program_in(
    sysroot: &str,
    program: &str,
) -> Result<bool, std::io::Error> {
    let path = Path::new(sysroot).join("bin").join(program);
    match std::fs::metadata(&path) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Ok(false);
            }
            return Ok((metadata.permissions().mode() & EXECUTABLE_PERMISSION_BITS) != 0);
        }
        Err(error) => {
            if is_missing(&error) || is_not_a_directory(&error) {
                return Ok(false);
            }
            return Err(error);
        }
    }
}

/// Programs the sysroot's `bin` directory lacks,
/// in the order the gate needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function missingClippyToolchainPrograms({ sysroot }): Promise<readonly string[]>
/// ```
pub fn missing_clippy_toolchain_programs(sysroot: &str) -> Result<Vec<String>, std::io::Error> {
    let mut missing: Vec<String> = Vec::new();
    for program in CLIPPY_TOOLCHAIN_PROGRAMS {
        if !is_program_in(sysroot, program)? {
            missing.push(program.to_string());
        }
    }
    return Ok(missing);
}

/// What asking rustup which `rustc` a toolchain holds answered.
enum RustupAnswer {
    /// rustup ended and printed its answer.
    Answered {
        /// The exit status rustup returned;
        /// a nonzero status with an empty `rustc` is the failure the caller reports.
        status: i32,
        /// The `rustc` path rustup printed on standard output,
        /// trimmed.
        rustc: String,
        /// What rustup wrote to standard error,
        /// quoted in the refusal sentence.
        stderr: String,
    },
    /// rustup could not be started or its output could not be read.
    CouldNotAsk {
        /// The start or read failure's message,
        /// quoted in the refusal sentence.
        reason: String,
    },
}

/// Ask rustup for one toolchain's `rustc`,
/// quoting its output and never throwing.
fn rustup_which(
    toolchain: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> RustupAnswer {
    let mut command = Command::new("rustup");
    command.args(["which", "--toolchain", toolchain, "rustc"]);
    if let Some(environment_map) = environment {
        command.env_clear();
        command.envs(environment_map);
    }
    match output_of_within_bound(&mut command, RUSTUP_QUERY_BOUND) {
        Ok(output) => {
            let stdout_text = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
            let stderr_text = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
            let status: i32 = output.status.code().unwrap_or(1);
            return RustupAnswer::Answered {
                status,
                rustc: javascript_trimmed(stdout_text.as_str()).to_string(),
                stderr: javascript_trimmed(stderr_text.as_str()).to_string(),
            };
        }
        Err(_error) => {
            return RustupAnswer::CouldNotAsk {
                reason: String::from(
                    "NativeVerificationError: rustup which could not start or its output could not be read.",
                ),
            };
        }
    }
}

/// The sysroot of one installed rustup toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rustupToolchainSysroot({ toolchain, environment }): Promise<string>
/// ```
pub fn rustup_toolchain_sysroot(
    toolchain: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<String, NativeVerificationError> {
    let answer: RustupAnswer = rustup_which(toolchain, environment);
    match answer {
        RustupAnswer::CouldNotAsk {
            reason,
        } => {
            return Err(NativeVerificationError::new(format!(
                "The gate's Clippy step asks the repository's locked Rust toolchain for its sysroot with `rustup which --toolchain {toolchain} rustc`, which could not run: {reason}. Install rustup and the lock's tools with `pants --no-pantsd run //:chromapm.install`, then run the gate again."
            )));
        }
        RustupAnswer::Answered {
            status,
            rustc,
            stderr,
        } => {
            if status != 0 {
                return Err(NativeVerificationError::new(format!(
                    "The gate's Clippy step needs the repository's locked Rust toolchain {toolchain}, and rustup could not name a `rustc` for it (`rustup which --toolchain {toolchain} rustc` exited {status}): {stderr}. Install the toolchain with `pants --no-pantsd run //:chromapm.install`, which installs every tool and component chromapm.lock.json records, then run the gate again."
                )));
            }
            if rustc.is_empty() {
                return Err(NativeVerificationError::new(format!(
                    "The gate's Clippy step needs the sysroot of the repository's locked Rust toolchain {toolchain}, and `rustup which --toolchain {toolchain} rustc` printed no path. Install the toolchain with `pants --no-pantsd run //:chromapm.install`, then run the gate again."
                )));
            }
            let bin_directory: String = dirname_of(rustc.as_str());
            return Ok(dirname_of(bin_directory.as_str()));
        }
    }
}

/// Read the named toolchain from the nearest lock at or above a directory.
fn locked_toolchain(start_directory: &str) -> Result<String, GateClippyToolchainError> {
    let mut directory: String = start_directory.to_string();
    loop {
        let lock_path = Path::new(directory.as_str()).join(LOCK_FILE_NAME);
        match std::fs::read_to_string(&lock_path) {
            Ok(lock_text) => {
                return match locked_rust_toolchain_from_text(lock_text.as_str()) {
                    Ok(toolchain) => Ok(toolchain),
                    Err(error) => Err(GateClippyToolchainError::Refusal(
                        NativeVerificationError::new(format!(
                            "The gate's Clippy step takes the Rust toolchain from the repository's chromapm.lock.json rather than from the environment it was started in, and no lock was usable: {error}. Run the gate from inside the repository that holds the lock."
                        )),
                    )),
                };
            }
            Err(error) => {
                if !is_missing(&error) {
                    return Err(GateClippyToolchainError::Filesystem(error));
                }
            }
        }
        let parent: String = dirname_of(directory.as_str());
        if parent == directory {
            return Err(GateClippyToolchainError::Refusal(
                NativeVerificationError::new(format!(
                    "The gate's Clippy step takes the Rust toolchain from the repository's chromapm.lock.json rather than from the environment it was started in, and no lock was usable: no {LOCK_FILE_NAME} in {start_directory} or any directory above it. Run the gate from inside the repository that holds the lock."
                )),
            ));
        }
        directory = parent;
    }
}

/// The repository's locked Rust toolchain,
/// its sysroot and the refusal when that sysroot holds no Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gateClippyToolchain({ startDirectory, environment }): Promise<ClippyToolchain>
/// ```
pub fn gate_clippy_toolchain(
    start_directory: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<ClippyToolchain, GateClippyToolchainError> {
    let toolchain: String = locked_toolchain(start_directory)?;
    let sysroot: String = match rustup_toolchain_sysroot(toolchain.as_str(), environment) {
        Ok(found) => found,
        Err(error) => {
            return Err(GateClippyToolchainError::Refusal(error));
        }
    };
    let missing: Vec<String> = match missing_clippy_toolchain_programs(sysroot.as_str()) {
        Ok(found) => found,
        Err(error) => {
            return Err(GateClippyToolchainError::Filesystem(error));
        }
    };
    if !missing.is_empty() {
        let mut clippy_missing: bool = false;
        for program in &missing {
            if CLIPPY_COMPONENT_PROGRAMS.contains(&program.as_str()) {
                clippy_missing = true;
                break;
            }
        }
        let remedy: String = if clippy_missing {
            format!(
                "Install the Clippy component with `rustup component add clippy --toolchain {toolchain}`, or every tool and component chromapm.lock.json records with `pants --no-pantsd run //:chromapm.install`, then run the gate again."
            )
        } else {
            String::from(
                "Install the toolchain with `pants --no-pantsd run //:chromapm.install`, which installs every tool and component chromapm.lock.json records, then run the gate again.",
            )
        };
        let component_note: &str = if clippy_missing {
            ": the toolchain's Clippy component is not installed"
        } else {
            ""
        };
        return Err(GateClippyToolchainError::Refusal(
            NativeVerificationError::new(format!(
                "The gate's Clippy step mounts the repository's locked Rust toolchain {toolchain} at {sysroot}, but that sysroot's bin directory holds no runnable {}{component_note}. {remedy}",
                missing.join(", ")
            )),
        ));
    }
    return Ok(ClippyToolchain {
        toolchain,
        sysroot,
    });
}

/// Sidecar unit controls for the Clippy toolchain helpers.
#[cfg(test)]
#[path = "gate_arguments_clippy_toolchain_tests.rs"]
mod tests;

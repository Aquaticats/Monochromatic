//! What:
//!  The typed refusals of the gate syscall profile reader and container profile writer.
//! Why:
//!  Every refusal branch keeps the inputs it names and prints the exact sentence the TypeScript classes print,
//!  with the stable class name fixtures record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class NativeVerificationError extends Error {}
//! // class CommandStoppedAtItsDeadlineError extends NativeVerificationError {}
//! ```

/// Import formatting so each refusal can print its sentence.
///
/// What:
///     `std::fmt` is Rust's formatting module;
///     `Formatter` is the destination a `Display` implementation writes into.
/// Why:
///     `format!` and tests print the refusal through `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `${error.message}` prints the stored sentence.
/// ```
use std::fmt;

/// Import the constants the refusal sentences name.
///
/// What:
///     the calls list as one line and the TypeScript module path appear in fixed sentences.
/// Why:
///     a message and its source of truth cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theCallsAsOneLineNamesThem, thisFile } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_constants::{
    THE_CALLS_AS_ONE_LINE_NAMES_THEM,
    THIS_FILE,
};
/// Import the signal name lookup for a signal-ended podman query.
///
/// What:
///     `signal_name` maps a Unix signal number to Node's `SIG...` word.
///     Its sibling formatting the number alone would not match the TypeScript message.
/// Why:
///     a podman query ended by a signal names that signal as the TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.signal ?? 'none')
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;

/// One refused syscall profile operation,
/// with the inputs its sentence names.
///
/// What:
///     `GateProfileError` carries one variant per failure branch.
///     Its sibling a bare message string would lose which branch was refused.
/// Why:
///     tests and callers compare the TypeScript class name and the exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateProfileError {
    /// The profile text was not JSON;
    /// `said` is the parser's message.
    SeccompProfileNotJson {
        /// The file the text came from,
        /// named in the refusal.
        profile_path: String,
        /// What the JSON parser said.
        said: String,
    },
    /// The JSON value was not a seccomp profile shape this reader accepts.
    SeccompProfileNotProfile {
        /// The file the text came from,
        /// named in the refusal.
        profile_path: String,
    },
    /// No unconditional `SCMP_ACT_ALLOW` rule naming mount was found.
    NoUnconditionalMountRule {
        /// The file the text came from,
        /// named in the refusal.
        profile_path: String,
    },
    /// Podman's printed security report was not JSON;
    /// `said` is the parser's message.
    PodmanSecurityNotJson {
        /// The trimmed text podman printed.
        printed: String,
        /// What the JSON parser said.
        said: String,
    },
    /// Podman's printed security report parsed but had the wrong field types.
    PodmanSecurityNotReport {
        /// The trimmed text podman printed.
        printed: String,
    },
    /// Podman applies a seccomp filter and reported no profile path.
    PodmanAppliesFilterWithoutProfile,
    /// The podman query could not start or its output could not be read.
    PodmanCommandCouldNotStartOrRead {
        /// The step name printed in the refusal.
        step: String,
    },
    /// One captured podman output stream exceeded the capture limit.
    PodmanCommandProducedTooMuch {
        /// The step name printed in the refusal.
        step: String,
        /// The byte limit the stream passed.
        capture_limit_bytes: usize,
    },
    /// The podman query's deadline stopped the command.
    PodmanCommandStoppedAtDeadline {
        /// The step name printed in the refusal.
        step: String,
        /// The millisecond bound the command met.
        deadline_milliseconds: u64,
    },
    /// The podman query ended nonzero or by a signal.
    PodmanCommandFailed {
        /// The step name printed in the refusal.
        step: String,
        /// The exit code when the command exited by itself.
        status_code: Option<i32>,
        /// The signal number when a signal ended the command.
        signal_number: Option<i32>,
        /// The captured standard error the TypeScript message appends.
        stderr: String,
    },
    /// A host file operation failed;
    /// the message names every path it touched.
    HostIo {
        /// The sentence naming the operation,
        /// paths and operating-system error.
        message: String,
    },
}

/// Methods on one refusal.
impl GateProfileError {
    /// Return the TypeScript class name the refusal stands for.
    ///
    /// What:
    ///     `&'static str` is a borrowed static class name;
    ///     its sibling `String` would allocate on every comparison.
    /// Why:
    ///     fixture rejection cases compare the captured `errorName`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            GateProfileError::PodmanCommandStoppedAtDeadline {
                step: _step,
                deadline_milliseconds: _deadline_milliseconds,
            } => "CommandStoppedAtItsDeadlineError",
            GateProfileError::HostIo {
                message: _message,
            } => "Error",
            _ => "NativeVerificationError",
        };
    }
}

/// Print each refusal as the exact sentence the TypeScript prints.
///
/// What:
///     implements `Display` by matching each branch and formatting its fields.
/// Why:
///     tests and callers compare the sentence without the class name prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.message}`
/// ```
impl fmt::Display for GateProfileError {
    /// Write the refusal sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            GateProfileError::SeccompProfileNotJson {
                profile_path,
                said,
            } => write!(
                formatter,
                "The seccomp profile {} is not JSON this gate can read: {}",
                profile_path, said
            ),
            GateProfileError::SeccompProfileNotProfile {
                profile_path,
            } => write!(
                formatter,
                "The seccomp profile {} is not a seccomp profile this gate can read",
                profile_path
            ),
            GateProfileError::NoUnconditionalMountRule {
                profile_path,
            } => write!(
                formatter,
                "The seccomp profile {} holds no unconditional SCMP_ACT_ALLOW rule that names mount, so this gate cannot tell where to allow {}; give the host's podman a containers-common profile, or teach {} where the mount family's rule is.",
                profile_path, THE_CALLS_AS_ONE_LINE_NAMES_THEM, THIS_FILE
            ),
            GateProfileError::PodmanSecurityNotJson {
                printed,
                said,
            } => write!(
                formatter,
                "podman reported its security settings in a form this gate cannot read: {} ({})",
                printed, said
            ),
            GateProfileError::PodmanSecurityNotReport {
                printed,
            } => write!(
                formatter,
                "podman reported its security settings in a form this gate cannot read: {}",
                printed
            ),
            GateProfileError::PodmanAppliesFilterWithoutProfile => write!(
                formatter,
                "podman reports that it applies a seccomp filter and names no profile file, so this gate cannot derive one that allows {}; state the profile in the host's containers.conf, or teach {} where podman keeps it.",
                THE_CALLS_AS_ONE_LINE_NAMES_THEM, THIS_FILE
            ),
            GateProfileError::PodmanCommandCouldNotStartOrRead {
                step,
            } => write!(
                formatter,
                "{} could not start or its output could not be read.",
                step
            ),
            GateProfileError::PodmanCommandProducedTooMuch {
                step,
                capture_limit_bytes,
            } => write!(
                formatter,
                "{} produced more than {} bytes on one output stream.",
                step, capture_limit_bytes
            ),
            GateProfileError::PodmanCommandStoppedAtDeadline {
                step,
                deadline_milliseconds,
            } => write!(
                formatter,
                "{} was still running after {} ms, the bound it is given, so it and everything it started were stopped.",
                step, deadline_milliseconds
            ),
            GateProfileError::PodmanCommandFailed {
                step,
                status_code,
                signal_number,
                stderr,
            } => {
                let status_text: String = match status_code {
                    Some(code) => code.to_string(),
                    None => "none".to_string(),
                };
                let signal_text: String = match signal_number {
                    Some(number) => match signal_name(*number) {
                        Some(name) => name.to_string(),
                        None => format!("SIG{}", number),
                    },
                    None => "none".to_string(),
                };
                return write!(
                    formatter,
                    "{} failed (status {}, signal {}). {}",
                    step, status_text, signal_text, stderr
                );
            }
            GateProfileError::HostIo {
                message,
            } => formatter.write_str(message.as_str()),
        };
    }
}

/// Mark the refusal as a standard error value.
///
/// What:
///     implements `std::error::Error` so `?` and generic error bounds accept it.
/// Why:
///     the library functions return this error through `Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error is already throwable.
/// ```
impl std::error::Error for GateProfileError {}

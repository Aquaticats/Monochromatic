//! What:
//!  The typed refusals of the sidecar compile check.
//! Why:
//!  Cargo can fail to start or lose its output,
//!  a compile can pass its deadline,
//!  and sidecar traversal can return a lock reading error.
//!  Each branch keeps the TypeScript error class name in `name` so the command can print the
//!  same first error line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class NativeVerificationError extends Error {}
//! // class CommandStoppedAtItsDeadlineError extends NativeVerificationError {}
//! ```

/// Import the shared sidecar lock refusal type for traversal errors.
/// What:
///     `SidecarLockError` is this crate's refusal enum for sidecar discovery and Cargo resolution.
/// Why:
///     `sidecar_directories` returns it,
/// and the compile check reuses that traversal unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SidecarLockError } from './sidecar_locks_types.rs';
/// ```
use crate::sidecar_locks_types::SidecarLockError;
/// Import `Display` and `Formatter` to render the exact refusal sentences.
/// What:
///     `fmt` is the Rust formatting module;
/// its siblings are `Debug` and `std::string::ToString`.
/// Why:
///     The command prints a refusal through `Display`,
///     and the TypeScript class messages are fixed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.message
/// ```
use std::fmt;
/// Import `io::Error` for the underlying start,
/// read or deadline failure.
/// What:
///     `io::Error` is the operating-system error record;
/// its siblings are `clap::Error` and this enum.
/// Why:
///     The supervisor returns an `io::Error` when Cargo cannot start or reaches its ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // caught SystemError from child_process.spawn
/// ```
use std::io;

/// What:
///  One refusal of the sidecar compile check.
/// Why:
///  Each failure branch carries its own TypeScript class name and sentence,
///  so the command prints the same first line as an uncaught TypeScript error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarCompileError =
///   | { kind: 'cargo-run-failed'; source: Error }
///   | { kind: 'stopped-at-deadline'; milliseconds: number }
///   | { kind: 'lock-reading'; error: NativeVerificationError | Error | SyntaxError };
/// ```
#[derive(Debug)]
pub enum SidecarCompileError {
    /// What:
    ///  Cargo could not start or its output could not be read.
    /// Why:
    ///  The TypeScript process runner throws `NativeVerificationError` with this sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError('cargo check could not start or its output could not be read.');
    /// ```
    CargoRunFailed {
        /// What:
        ///  The operating-system error behind the failed start or read.
        /// Why:
        ///  It is kept as the error's source for diagnostics and callers.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // error.cause
        /// ```
        source: io::Error,
    },
    /// What:
    ///  Cargo was still running when the compile deadline passed.
    /// Why:
    ///  The TypeScript process runner throws `CommandStoppedAtItsDeadlineError` naming the bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CommandStoppedAtItsDeadlineError(
    ///   `cargo check was still running after ${String(bound)} ms, the bound it is given, so it and everything it started were stopped.`,
    /// );
    /// ```
    StoppedAtDeadline {
        /// What:
        ///  The compile bound in milliseconds.
        ///  `u64` is the unsigned whole-number type wide enough for a day in milliseconds
        ///  (siblings `u32`,
        ///  `usize`,
        ///  `i32`).
        /// Why:
        ///  The refusal sentence prints the exact bound the compile was given.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const bound: number = 1_800_000;
        /// ```
        milliseconds: u64,
        /// What:
        ///  The supervisor's deadline error,
        ///  kept as the cause.
        /// Why:
        ///  The caught error is preserved instead of being discarded while formatting the refusal.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // error.released() -> timeout error
        /// ```
        source: io::Error,
    },
    /// What:
    ///  Sidecar directory traversal failed with a lock-reading refusal.
    /// Why:
    ///  The compile check discovers sidecars through the shared traversal and reports its errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // sidecarDirectories throws the filesystem error unchanged
    /// ```
    LockReading {
        /// What:
        ///  The refusal returned by sidecar directory discovery.
        /// Why:
        ///  Its name and message are preserved when the compile command reports it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // caught error
        /// ```
        error: SidecarLockError,
    },
}

/// What:
///  The TypeScript error class name each compile refusal stands for.
/// Why:
///  Captured command cases compare the first error line's class prefix and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameOf(error: Error): string { return error.name; }
/// ```
impl SidecarCompileError {
    /// What:
    ///  Return the stable TypeScript class name of this refusal.
    /// Why:
    ///  The binary prints `<name>: <message>` like an uncaught Node error's first line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            SidecarCompileError::CargoRunFailed {
                source: _,
            } => {
                return "NativeVerificationError";
            }
            SidecarCompileError::StoppedAtDeadline {
                milliseconds: _,
                source: _,
            } => {
                return "CommandStoppedAtItsDeadlineError";
            }
            SidecarCompileError::LockReading {
                error,
            } => {
                return error.name();
            }
        }
    }
}

/// What:
///  Render the exact refusal sentence of each branch.
/// Why:
///  The command's standard error and captured fixtures compare this sentence byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl fmt::Display for SidecarCompileError {
    /// What:
    ///  Format one compile refusal.
    /// Why:
    ///  `eprintln!("{}: {}", error.name(), error)` prints the captured first line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            SidecarCompileError::CargoRunFailed {
                source: _,
            } => {
                return write!(
                    formatter,
                    "cargo check could not start or its output could not be read."
                );
            }
            SidecarCompileError::StoppedAtDeadline {
                milliseconds,
                source: _,
            } => {
                return write!(
                    formatter,
                    "cargo check was still running after {milliseconds} ms, the bound it is given, so it and everything it started were stopped."
                );
            }
            SidecarCompileError::LockReading {
                error,
            } => {
                return write!(formatter, "{error}");
            }
        }
    }
}

/// What:
///  Return the underlying operating-system or lock-reading error.
/// Why:
///  Callers that inspect a refusal can reach the source without parsing its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return error.cause;
/// ```
impl std::error::Error for SidecarCompileError {
    /// What:
    ///  Return the wrapped source of the branches that carry one.
    /// Why:
    ///  Standard error chaining keeps the cause available.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.cause;
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SidecarCompileError::CargoRunFailed {
                source,
            } => {
                return Some(source);
            }
            SidecarCompileError::StoppedAtDeadline {
                milliseconds: _,
                source,
            } => {
                return Some(source);
            }
            SidecarCompileError::LockReading {
                error,
            } => {
                return Some(error);
            }
        }
    }
}

/// What:
///  Wrap a sidecar discovery error into the compile refusal.
/// Why:
///  `?` on `sidecar_directories` keeps the code short while preserving the original error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<SidecarLockError> for SidecarCompileError {
    /// What:
    ///  Convert a lock-reading refusal into a compile refusal.
    /// Why:
    ///  The compile check reuses sidecar discovery and reports its failure through one type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return new SidecarCompileError('lock-reading', { error });
    /// ```
    fn from(error: SidecarLockError) -> Self {
        return SidecarCompileError::LockReading {
            error,
        };
    }
}

//! What:
//!     The error of a `run-commit` that gave up because no machine could be
//!     rented.
//! Why:
//!     The failure report of every `mvm` command reads it to end with status
//!     `120`,
//!     and the command never started,
//!     so it may run elsewhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // no-machine-error.ts: RunCommitNoMachineError
//! ```

/// What:
///     A `run-commit` refusal that gave up before any machine was rented.
/// Why:
///     The caller tells it from every other error by its type and reads its
///     message,
///     and may keep the provider error that caused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunCommitNoMachineError extends Error {
///   constructor({ message, cause }) { super(message, { cause }); this.name = 'RunCommitNoMachineError'; }
/// }
/// ```
#[derive(Debug)]
pub struct RunCommitNoMachineError {
    /// What:
    ///     What refused and why,
    ///     in words a person reads.
    /// Why:
    ///     The failure report prints this text.
    pub message: String,
    /// What:
    ///     The provider error this refusal was made from,
    ///     when there was one.
    /// Why:
    ///     A verbose report can print the cause chain behind the refusal.
    pub cause: Option<Box<dyn std::error::Error + Send + Sync>>,
}

/// What:
///     Builds a no-machine error from its message and optional cause.
/// Why:
///     One constructor keeps every refusal's shape the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new RunCommitNoMachineError({ message, cause })
/// ```
impl RunCommitNoMachineError {
    /// Build a refusal from its message alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RunCommitNoMachineError({ message })
    /// ```
    pub fn new(message: String) -> RunCommitNoMachineError {
        return RunCommitNoMachineError {
            message,
            cause: None,
        };
    }

    /// Build a refusal from its message and the provider error it was made from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RunCommitNoMachineError({ message, cause })
    /// ```
    pub fn with_cause(
        message: String,
        cause: Box<dyn std::error::Error + Send + Sync>,
    ) -> RunCommitNoMachineError {
        return RunCommitNoMachineError {
            message,
            cause: Some(cause),
        };
    }
}

/// What:
///     Prints the refusal's message as the error's text.
/// Why:
///     The failure report prints `{error}` and must show the message alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.toString() // the message
/// ```
impl std::fmt::Display for RunCommitNoMachineError {
    /// Write the message alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message)
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///     Makes the refusal an error value and exposes its cause.
/// Why:
///     Rust callers use the standard error trait for causes and reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error && error.cause
/// ```
impl std::error::Error for RunCommitNoMachineError {
    /// Answer the cause this refusal was made from,
    /// when there was one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.cause;
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return self
            .cause
            .as_deref()
            .map(|cause| return cause as &(dyn std::error::Error + 'static));
    }
}

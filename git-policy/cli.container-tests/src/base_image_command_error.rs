//! What:
//!  The typed errors the base image command group returns.
//! Why:
//!  The TypeScript throws NativeVerificationError,
//!  CommandStoppedAtItsDeadlineError,
//!  NoAlpineVariantError and ordinary Error values,
//!  and callers branch on the deadline ending while tests compare the stable name and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! // import { CommandStoppedAtItsDeadlineError } from './native-verification-process.ts';
//! ```

/// Import formatting so one error renders its diagnostic sentence.
///
/// What:
///     `fmt` provides `Display` and `Formatter`,
///     the Rust vocabulary for a type's printable sentence;
///     `Debug` is derived separately.
/// Why:
///     every refusal is printed to standard error as one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
use std::fmt;

/// What:
///  `BaseImageCommandError` is one refusal or deadline ending of the base image commands.
///  Its siblings are plain `io::Error` (loses the TypeScript class name)
///  and separate error enums per module (callers would need four signatures).
/// Why:
///  Callers inspect the stable name and whether a deadline stopped the command,
///  while tests compare the exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error { name = 'NativeVerificationError'; }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseImageCommandError {
    /// The TypeScript error class name this error stands for.
    name: String,
    /// The sentence the command or refusal reports.
    message: String,
    /// Whether a caller's own deadline ended the command.
    stopped_at_deadline: bool,
}

/// What:
///  `BaseImageCommandError` construction and inspection.
/// Why:
///  Every module creates the one error shape and callers read name,
///  sentence and deadline flag without matching private fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl BaseImageCommandError {
    /// What:
    ///  Builds a `NativeVerificationError` with its message.
    /// Why:
    ///  A failed verification step keeps the TypeScript class name and sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError(message);
    /// ```
    pub fn native_verification(message: String) -> BaseImageCommandError {
        // What: `String::from` owns the class name inside the error.
        // Why:  The name outlives the call that made the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'NativeVerificationError'
        // ```
        return BaseImageCommandError {
            name: String::from("NativeVerificationError"),
            message,
            stopped_at_deadline: false,
        };
    }

    /// What:
    ///  Builds the `CommandStoppedAtItsDeadlineError` shape.
    /// Why:
    ///  The fuzz base image tells a deadline ending apart from a registry refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CommandStoppedAtItsDeadlineError(message);
    /// ```
    pub fn stopped_at_deadline(message: String) -> BaseImageCommandError {
        // What: `String::from` owns the deadline class name.
        // Why:  Callers compare the captured error class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'CommandStoppedAtItsDeadlineError'
        // ```
        return BaseImageCommandError {
            name: String::from("CommandStoppedAtItsDeadlineError"),
            message,
            stopped_at_deadline: true,
        };
    }

    /// What:
    ///  Builds a `NoAlpineVariantError` refusal for a non-x86-64 host.
    /// Why:
    ///  The fuzz sidecar's resolver has no Alpine variant and reports this class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NoAlpineVariantError({ imageName, arch });
    /// ```
    pub fn no_alpine_variant(message: String) -> BaseImageCommandError {
        // What: `String::from` owns the resolver refusal class name.
        // Why:  The name stays a String beside the other class names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'NoAlpineVariantError'
        // ```
        return BaseImageCommandError {
            name: String::from("NoAlpineVariantError"),
            message,
            stopped_at_deadline: false,
        };
    }

    /// What:
    ///  Builds a `LoaderUnavailableError` refusal for loader probes.
    /// Why:
    ///  The resolver treats only this failure as a missing loader and falls back to plain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new LoaderUnavailableError(detail);
    /// ```
    pub fn loader_unavailable(message: String) -> BaseImageCommandError {
        // What: `String::from` owns the loader class name.
        // Why:  The resolver compares this class name before falling back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'LoaderUnavailableError'
        // ```
        return BaseImageCommandError {
            name: String::from("LoaderUnavailableError"),
            message,
            stopped_at_deadline: false,
        };
    }

    /// What:
    ///  Builds an error with an explicit TypeScript class name.
    /// Why:
    ///  Shared container option errors keep their own captured class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message);
    /// ```
    pub fn named(
        name: &str,
        message: String,
    ) -> BaseImageCommandError {
        // What: `to_owned` copies the borrowed class name into the error.
        // Why:  The error keeps the name after the caller's temporary ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { name, message }
        // ```
        return BaseImageCommandError {
            name: name.to_owned(),
            message,
            stopped_at_deadline: false,
        };
    }

    /// What:
    ///  Builds an ordinary `Error` shape for a filesystem problem.
    /// Why:
    ///  A Node file read failure is a plain Error rather than a verification refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn other(message: String) -> BaseImageCommandError {
        // What: `String::from` owns the generic Error class name.
        // Why:  The message is still available to the command's standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'Error'
        // ```
        return BaseImageCommandError {
            name: String::from("Error"),
            message,
            stopped_at_deadline: false,
        };
    }

    /// What:
    ///  Returns the stable TypeScript error class name.
    /// Why:
    ///  Fixture tests compare both class name and message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &str {
        // What: `as_str` borrows the owned name without copying.
        // Why:  Callers compare the name without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.name;
        // ```
        return self.name.as_str();
    }

    /// What:
    ///  Returns the error's diagnostic sentence.
    /// Why:
    ///  Commands print the sentence and tests compare it with the fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        // What: `as_str` borrows the owned message without copying.
        // Why:  The caller prints or compares it without cloning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return self.message.as_str();
    }

    /// What:
    ///  Reports whether a caller's deadline stopped the command.
    /// Why:
    ///  The fuzz pull keeps a deadline ending apart from a failed registry pull.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error instanceof CommandStoppedAtItsDeadlineError
    /// ```
    pub fn was_stopped_at_deadline(&self) -> bool {
        // What: returns the stored boolean by value.
        // Why:  The flag is a Copy primitive and decides the fallback sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.stoppedAtDeadline;
        // ```
        return self.stopped_at_deadline;
    }
}

/// What:
///  `Display` renders the error as its sentence.
/// Why:
///  `eprintln!` and other standard formatting use the message alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl fmt::Display for BaseImageCommandError {
    /// What:
    ///  Writes the stored diagnostic sentence.
    /// Why:
    ///  The command's standard error shows the sentence a person acts on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(error.message)
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `write_str` borrows the message into the formatter.
        // Why:  No extra copy is needed for the printed line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(self.message);
        // ```
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `Error` lets callers propagate the base image error like any Rust error.
/// Why:
///  The question mark operator keeps command bodies flat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error
/// ```
impl std::error::Error for BaseImageCommandError {}

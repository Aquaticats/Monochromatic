//! What:
//!  The typed refusals of the runnable fuzz controls executable.
//! Why:
//!  The CLI prints one `Name: message` line to standard error and exits one,
//!  while tests can inspect the refused stage and its TypeScript error class.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // try { await runPlantedControls(...); } catch (error) { console.error(`${error.name}: ${error.message}`); }
//! ```

/// What:
///  `FuzzControlsExecutableLocationError` is the typed failure of reading the process locations.
/// Why:
///  The binary prints those failures with the plain `Error` class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.cwd() or process.execPath failure
/// ```
use crate::fuzz_controls_executable_location::FuzzControlsExecutableLocationError;
/// What:
///  `PlantedControlsError` is the workflow's typed refusal,
///  including edit,
///  source,
///  controls,
///  copy and evidence failures.
///  Its sibling a plain string would lose the error class name.
/// Why:
///  The executable reports the same workflow refusals the tested planted workflow returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::fuzz_controls_planted_run::PlantedControlsError;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the refusal sentences.
/// Why:
///  Each refusal prints its class name and sentence through one interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;

/// What:
///  `FuzzControlsExecutableError` is the executable's one refusal type.
///  `Arguments` covers a clap collection failure,
///  `Location` a process location read failure,
///  and `Planted` any planted workflow refusal.
/// Why:
///  Branching on the variant keeps the refused stage typed while display keeps the captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecutableError =
///   | { kind: 'arguments'; message: string }
///   | { kind: 'location'; error: Error }
///   | { kind: 'planted'; error: NativeVerificationError | Error };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FuzzControlsExecutableError {
    /// Clap could not collect the command words.
    Arguments {
        /// Clap's own diagnostic text.
        message: String,
    },
    /// Reading the executable path or working directory failed.
    Location {
        /// The typed location read refusal.
        error: FuzzControlsExecutableLocationError,
    },
    /// The planted workflow refused the run.
    Planted {
        /// The workflow's typed refusal.
        error: PlantedControlsError,
    },
}

/// What:
///  `impl FuzzControlsExecutableError` builds one refusal from clap's argument diagnostic
///  and names or explains each refusal kind.
/// Why:
///  the CLI prints `Name: message`,
///  and the captured corpus compares both parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FuzzControlsExecutableError {
    /// What:
    ///  Build the argument-collection refusal with clap's diagnostic sentence.
    /// Why:
    ///  The arguments module returns this one variant on a clap error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(clapError);
    /// ```
    pub fn arguments(message: String) -> FuzzControlsExecutableError {
        // What: Store the clap diagnostic in the arguments variant.
        // Why:  Callers print it with the plain Error class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'arguments', message };
        // ```
        return FuzzControlsExecutableError::Arguments {
            message,
        };
    }

    /// What:
    ///  Return the TypeScript error class name this refusal stands for.
    /// Why:
    ///  The CLI prints the name before the sentence and fixtures compare both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match each refusal stage to its error class name.
        // Why:  Workflow errors carry their own class while local failures use Error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'planted') return error.name;
        // return 'Error';
        // ```
        match self {
            FuzzControlsExecutableError::Arguments {
                ..
            } => {
                return "Error";
            }
            FuzzControlsExecutableError::Location {
                error,
            } => {
                return error.name();
            }
            FuzzControlsExecutableError::Planted {
                error,
            } => {
                return error.name();
            }
        }
    }

    /// What:
    ///  Render the one standard error line the binary prints for this refusal.
    /// Why:
    ///  The TypeScript uncaught error prints `Name: message`,
    ///  which the captured fixtures pin.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${error.name}: ${error.message}`);
    /// ```
    pub fn report(&self) -> String {
        // What: Join the refused class name with its sentence.
        // Why:  The process contract is one stderr line on every refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${this.name}: ${this}`;
        // ```
        return format!("{}: {}", self.name(), self);
    }
}

/// What:
///  `impl Display for FuzzControlsExecutableError` writes the refusal sentence without the class prefix.
/// Why:
///  a test or caller that compares the sentence alone prints with `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for FuzzControlsExecutableError {
    /// What:
    ///  Write the refusal sentence without its class prefix.
    /// Why:
    ///  Callers that already printed a name and tests reading one message compare the sentence alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match each stage to its stored sentence.
        // Why:  Wrapped failures keep their own exact sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (kind) { ... }
        // ```
        match self {
            FuzzControlsExecutableError::Arguments {
                message,
            } => {
                return formatter.write_str(message);
            }
            FuzzControlsExecutableError::Location {
                error,
            } => {
                return write!(formatter, "{error}");
            }
            FuzzControlsExecutableError::Planted {
                error,
            } => {
                return write!(formatter, "{error}");
            }
        }
    }
}

/// What:
///  `impl Error for FuzzControlsExecutableError` makes the refusal a standard Rust error so `?` accepts it.
/// Why:
///  the planted-controls entry point answers `Result<(), FuzzControlsExecutableError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for FuzzControlsExecutableError {}

/// What:
///  `impl From<FuzzControlsExecutableLocationError>` wraps a location read failure in the executable error.
/// Why:
///  the entry point resolves the executable's locations with `?`,
///  so one error type covers the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<FuzzControlsExecutableLocationError> for FuzzControlsExecutableError {
    /// What:
    ///  Wrap a location read refusal in the executable error.
    /// Why:
    ///  The binary maps location failures into the same report path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: FuzzControlsExecutableLocationError) -> FuzzControlsExecutableError {
        // What: Store the location refusal in its variant.
        // Why:  Its class name stays Error while its sentence is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'location', error };
        // ```
        return FuzzControlsExecutableError::Location {
            error,
        };
    }
}

/// What:
///  `impl From<PlantedControlsError>` wraps a planted-workflow refusal in the executable error.
/// Why:
///  the run that plants each defect answers its own error type,
///  and the executable entry lifts it with `?` into this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<PlantedControlsError> for FuzzControlsExecutableError {
    /// What:
    ///  Wrap a planted workflow refusal in the executable error.
    /// Why:
    ///  The runner turns a workflow failure into the executable's one error value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: PlantedControlsError) -> FuzzControlsExecutableError {
        // What: Store the workflow refusal in its variant.
        // Why:  Its class name and sentence print unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'planted', error };
        // ```
        return FuzzControlsExecutableError::Planted {
            error,
        };
    }
}

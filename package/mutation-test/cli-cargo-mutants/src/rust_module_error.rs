//! What:
//!  The error every Rust source scanner function returns when its input cannot be used.
//! Why:
//!  The TypeScript scanner raises one error class with an exact sentence for each refusal,
//!  and callers print that sentence without a stack trace.
//!  The fixture cases record the sentences,
//!  so the Rust type carries the same branches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class CargoMutantsToolingError extends Error {}
//! ```

/// Import formatting so errors can implement the standard display trait.
use std::fmt;

/// One refusal or unreadable input of the Rust module scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {
///   constructor(message: string) { super(message); this.name = 'CargoMutantsToolingError'; }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CargoMutantsToolingError {
    /// The crate manifest has no `[package] name`.
    MissingPackageName,
    /// The crate manifest could not be read.
    UnreadableManifest {
        /// Absolute path of the manifest that failed.
        path: String,
        /// The operating system's explanation.
        cause: String,
    },
    /// A Rust source file could not be read for the module scan.
    UnreadableSource {
        /// Absolute path of the source file that failed.
        path: String,
        /// The operating system's explanation.
        cause: String,
    },
    /// A declaration chain exceeds the scan's depth limit.
    ModuleNestingTooDeep {
        /// Deepest module path length the scan follows.
        maximum: usize,
        /// Absolute path of the target's root file.
        root: String,
        /// Absolute path of the file reached when the scan stopped.
        file: String,
    },
    /// A module or test target name is not a plain filterset identifier.
    InvalidFiltersetName {
        /// The rejected name.
        name: String,
    },
}

/// Helpers shared by every refusal branch.
impl CargoMutantsToolingError {
    /// The TypeScript error class name this enum stands for.
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// Render the refusal as the exact sentence the fixtures record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CargoMutantsToolingError(message);
/// ```
impl fmt::Display for CargoMutantsToolingError {
    /// Write the sentence for this branch to the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            CargoMutantsToolingError::MissingPackageName => {
                return write!(
                    formatter,
                    "Cargo.toml has no [package] name, so the crate's targets cannot be read."
                );
            }
            CargoMutantsToolingError::UnreadableManifest {
                path,
                cause,
            } => {
                return write!(
                    formatter,
                    "Cannot read the crate manifest {path} for the module scan: {cause}"
                );
            }
            CargoMutantsToolingError::UnreadableSource {
                path,
                cause,
            } => {
                return write!(
                    formatter,
                    "Cannot read the Rust source {path} for the module scan: {cause}"
                );
            }
            CargoMutantsToolingError::ModuleNestingTooDeep {
                maximum,
                root,
                file,
            } => {
                return write!(
                    formatter,
                    "Module declarations nest deeper than {maximum} below {root}; the scan stopped at {file}."
                );
            }
            CargoMutantsToolingError::InvalidFiltersetName {
                name,
            } => {
                return write!(
                    formatter,
                    "The name {name} is not a plain identifier, so it cannot go into a nextest filterset."
                );
            }
        }
    }
}

/// The standard error trait for callers that propagate the refusal.
impl std::error::Error for CargoMutantsToolingError {}

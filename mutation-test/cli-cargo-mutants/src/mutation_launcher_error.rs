//! What:
//!  The typed failure record of the parallel launcher flow.
//! Why:
//!  Option parsing,
//!  unit preparation,
//!  directory creation and unit launching fail in different modules,
//!  while the launcher prints only tooling messages plainly and reports other failures with their class name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // CargoMutantsToolingError | TypeError | Error
//! ```

/// Import formatting so a failure renders as its diagnostic.
use std::fmt;

/// Import the shared Node-style system failure record for directory errors.
use crate::claim_identity_errors::SystemError;
/// Import the option parser rejection type.
use crate::mutation_arguments_launcher_options::LauncherOptionsError;
/// Import the launcher failure question the launcher main asks.
use crate::mutation_units_failure::{
    LauncherFailure,
    MutationUnitsError,
};

/// What:
///  `LauncherRunError` covers every failure the launcher flow can return.
///  `Options` carries a rejected command line,
///  `Units` carries a planning,
///  image or launch failure,
///  and `Directory` carries a Node-style failure from making a log or temporary directory.
/// Why:
///  The executable separates operator-fixable tooling refusals from parser and host failures with one match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherRunError =
///   | { kind: 'options'; error: CargoMutantsToolingError | TypeError }
///   | { kind: 'units'; error: CargoMutantsToolingError | Error }
///   | { kind: 'directory'; error: Error };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherRunError {
    /// What:
    ///  `Options` wraps the option parser rejection,
    ///  either a tooling refusal or a clap parser error.
    /// Why:
    ///  Parse failures happen before planning and keep their own class name.
    Options(/** The option parser rejection with its own class name. */ LauncherOptionsError),
    /// What:
    ///  `Units` wraps a plan,
    ///  image or launch failure from the shared mutation unit helpers.
    /// Why:
    ///  Those helpers already distinguish tooling refusals from host failures.
    Units(/** The failure from planning images or launching units. */ MutationUnitsError),
    /// What:
    ///  `Directory` wraps a Node-style filesystem failure from creating a directory.
    /// Why:
    ///  The launcher lets that failure propagate as an unexpected error rather than printing it as advice.
    Directory(/** The Node-style filesystem failure from creating a directory. */ SystemError),
}

/// What:
///  Construction and field readers for `LauncherRunError`.
/// Why:
///  The binary prints the error class and message and the main boundary asks whether it is tooling advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message; error instanceof CargoMutantsToolingError;
/// ```
impl LauncherRunError {
    /// What:
    ///  Convert a launcher option rejection into the flow failure.
    /// Why:
    ///  The parser's error enum already carries the tooling or parser branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw parseLauncherOptions(input);
    /// ```
    pub fn options(error: LauncherOptionsError) -> Self {
        return Self::Options(error);
    }

    /// What:
    ///  Convert a mutation unit failure into the flow failure.
    /// Why:
    ///  Planning,
    ///  image preparation and launching share one failure type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    pub fn units(error: MutationUnitsError) -> Self {
        return Self::Units(error);
    }

    /// What:
    ///  Build a directory failure from its Node-style system record.
    /// Why:
    ///  The directory failure keeps the exact code and message rendered by Node's `mkdir`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(message);
    /// ```
    pub fn directory(error: SystemError) -> Self {
        return Self::Directory(error);
    }

    /// What:
    ///  The JavaScript error class name of this failure.
    /// Why:
    ///  Tooling refusals name `CargoMutantsToolingError`,
    ///  parser rejections name `TypeError`,
    ///  and other failures name `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        return match self {
            Self::Options(error) => error.name(),
            Self::Units(error) => error.name(),
            Self::Directory(error) => error.name(),
        };
    }

    /// What:
    ///  The exact diagnostic message without the class prefix.
    /// Why:
    ///  Tooling refusals print only this text while other failures print it after their name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            Self::Options(error) => error.message(),
            Self::Units(error) => error.message(),
            Self::Directory(error) => error.message.as_str(),
        };
    }
}

/// What:
///  Convert a parser rejection into the flow failure for `?` propagation.
/// Why:
///  The launcher flow calls the parser directly and returns its error unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<LauncherOptionsError> for LauncherRunError {
    /// Wrap the parser rejection in the options branch.
    fn from(error: LauncherOptionsError) -> Self {
        return Self::Options(error);
    }
}

/// What:
///  Convert a mutation unit failure into the flow failure for `?` propagation.
/// Why:
///  Planning,
///  image preparation and launching return the shared unit failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<MutationUnitsError> for LauncherRunError {
    /// Wrap the unit failure in the units branch.
    fn from(error: MutationUnitsError) -> Self {
        return Self::Units(error);
    }
}

/// What:
///  Answer whether the launcher main should print only a tooling message.
/// Why:
///  Only `CargoMutantsToolingError` branches become message-only output and status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error.message : undefined;
/// ```
impl LauncherFailure for LauncherRunError {
    /// Return the tooling message exactly for tooling branches.
    fn tooling_message(&self) -> Option<&str> {
        return match self {
            Self::Options(LauncherOptionsError::Tooling(error)) => Some(error.message()),
            Self::Options(LauncherOptionsError::Parser {
                ..
            }) => None,
            Self::Units(MutationUnitsError::Tooling(error)) => Some(error.message()),
            Self::Units(MutationUnitsError::Unexpected {
                ..
            }) => None,
            Self::Directory(_) => None,
        };
    }
}

/// What:
///  Render the failure the way the TypeScript errors print.
/// Why:
///  Tooling refusals print their message only while other failures include their class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isTooling ? error.message : `${error.name}: ${error.message}`;
/// ```
impl fmt::Display for LauncherRunError {
    /// Write the branch's diagnostic text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            Self::Options(LauncherOptionsError::Tooling(error)) => {
                formatter.write_str(error.message())
            }
            Self::Units(MutationUnitsError::Tooling(error)) => formatter.write_str(error.message()),
            _ => write!(formatter, "{}: {}", self.name(), self.message()),
        };
    }
}

/// The standard error trait lets callers use `?` and inspect the failure.
impl std::error::Error for LauncherRunError {}

//! What:
//!  What one wrapper invocation of the gate checks may fail with,
//!  with the name and sentence of each failure.
//! Why:
//!  Every operation keeps its own failure type,
//!  and the command prints each through this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type CheckWrapperError = { name: string; message: string };
//! ```

/// Import the gate check refusal.
///
/// What:
///     the refusal of the check pair.
/// Why:
///     one variant holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NativeVerificationError } from './gate_checks_error.ts';
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the checks start failure.
///
/// What:
///     the refusal or unexpected failure of starting the checks.
/// Why:
///     one variant holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartChecksError } from './gate_checks_start.ts';
/// ```
use crate::gate_checks_start::StartChecksError;
/// Import the download control failure.
///
/// What:
///     the refusal of the download-step control.
/// Why:
///     one variant holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DownloadControlError } from './gate_checks_test_base_download_control.ts';
/// ```
use crate::gate_checks_test_base_download_control::DownloadControlError;
/// Import the test base failure.
///
/// What:
///     the refusal of building the test base image.
/// Why:
///     one variant holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestBaseError } from './gate_checks_test_base_layers.ts';
/// ```
use crate::gate_checks_test_base_layers::TestBaseError;
/// Import the formatting traits.
///
/// What:
///     `std::fmt` holds the traits that write a value as text.
/// Why:
///     a failure is printed as its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString();
/// ```
use std::fmt;

/// What one wrapper invocation may fail with.
///
/// What:
///  `CheckWrapperError` keeps each ported operation's own failure type;
///  its sibling a single string would lose the refusal class name.
/// Why:
///  the command prints each sentence through the same boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckWrapperError = NativeVerificationError | StartChecksError | CargoMutantsToolingError | TestBaseError | DownloadControlError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckWrapperError {
    /// A gate check pair refusal.
    Pair(/** The refusal with its class name and sentence. */ NativeVerificationError),
    /// A checks start failure.
    Start(
        /** The start's refusal or unexpected failure with its own class name. */ StartChecksError,
    ),
    /// A pass-one tooling refusal.
    PassOne {
        /// The tooling refusal sentence.
        message: String,
    },
    /// A test base failure.
    TestBase(
        /** The base image refusal keeping a verification refusal apart from a filesystem error. */
        TestBaseError,
    ),
    /// A download control failure.
    Download(/** The control's verification tooling or base refusal. */ DownloadControlError),
    /// An assembled live gate refusal with its captured class name and sentence.
    Live {
        /// The TypeScript-style error class name.
        name: String,
        /// The refusal sentence.
        message: String,
    },
}

/// Methods that name and read one wrapper failure.
impl CheckWrapperError {
    /// Answer the TypeScript-style error class name.
    pub fn name(&self) -> &str {
        return match self {
            Self::Pair(_) => "NativeVerificationError",
            Self::Start(error) => error.name(),
            Self::PassOne {
                ..
            } => "CargoMutantsToolingError",
            Self::TestBase(error) => error.name(),
            Self::Download(error) => error.name(),
            Self::Live {
                name,
                ..
            } => name.as_str(),
        };
    }

    /// Answer the error message text.
    pub fn message(&self) -> String {
        return match self {
            Self::Pair(error) => String::from(error.message()),
            Self::Start(error) => error.message(),
            Self::PassOne {
                message,
            } => message.clone(),
            Self::TestBase(error) => error.message(),
            Self::Download(error) => error.message(),
            Self::Live {
                message,
                ..
            } => message.clone(),
        };
    }
}

/// Render the wrapper failure as its sentence.
impl fmt::Display for CheckWrapperError {
    /// Write the error's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the wrapper failure as a standard error value.
impl std::error::Error for CheckWrapperError {}

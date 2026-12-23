//! What:
//!  The refusals of reading a library's lifted paths and lift state.
//! Why:
//!  The reading composes the placement data,
//!  source reader,
//!  file placement and package source count readers,
//!  and each reports its own typed failure.
//!  One enum keeps the TypeScript error name,
//!  sentence,
//!  code and path a captured rejection compares.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw Error | SyntaxError | PlacementError from liftedLibraryReadingsOf
//! ```

/// Import the source reader refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the placement data refusal.
use crate::split_placement_tree_error::SplitPlacementTreeError;
/// Import the file placement refusal.
use crate::split_file_placement_types::PlacementError;
/// Import formatting for the refusal text.
use std::fmt;
/// Import the borrowed path type for failed reads.
use std::path::Path;

/// What:
///  Why a lifted path reading could not answer.
/// Why:
///  Callers branch on the TypeScript class name,
///  and the corpus compares the name,
///  sentence,
///  code and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftPathClaimsError =
///   | SplitPlacementTreeError
///   | SplitPlacementInputsError
///   | PlacementError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiftPathClaimsError {
    /// The placement data or tree facts could not be read.
    PlacementData(
        /// The refusal naming the tree facts or data the reader could not read.
        SplitPlacementTreeError,
    ),
    /// A source file,
    /// manifest or package folder could not be read.
    Inputs(
        /// The refusal naming the file or folder the reader could not read.
        SplitPlacementInputsError,
    ),
    /// One file's placement was refused.
    Placement(
        /// The refusal naming the file and why no rule placed it.
        PlacementError,
    ),
}

/// The inherent methods that name,
/// print and describe the refusal.
impl LiftPathClaimsError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejection outcomes compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::PlacementData(error) => error.name(),
            Self::Inputs(error) => error.name(),
            Self::Placement(error) => error.name(),
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print one sentence and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::PlacementData(error) => error.message(),
            Self::Inputs(error) => error.message(),
            Self::Placement(error) => error.message(),
        };
    }

    /// What:
    ///  The Node error code for a failed file read,
    ///  when this refusal has one.
    /// Why:
    ///  Captured rejections keep the stable code beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return match self {
            Self::PlacementData(error) => error.code(),
            Self::Inputs(error) => error.code(),
            Self::Placement(_) => None,
        };
    }

    /// What:
    ///  The failed path,
    ///  when this refusal carries one.
    /// Why:
    ///  Captured rejections compare the path with the disposable root replaced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.path;
    /// ```
    pub fn path(&self) -> Option<&Path> {
        return match self {
            Self::PlacementData(error) => error.path(),
            Self::Inputs(error) => error.path(),
            Self::Placement(_) => None,
        };
    }

    /// What:
    ///  The I/O kind when a file read or folder listing failed.
    /// Why:
    ///  Callers can treat missing paths separately from directory errors without inspecting text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT';
    /// ```
    pub fn io_kind(&self) -> Option<std::io::ErrorKind> {
        return match self {
            Self::PlacementData(SplitPlacementTreeError::Inputs(error)) => {
                error.io_kind()
            }
            Self::Inputs(error) => error.io_kind(),
            Self::PlacementData(_) | Self::Placement(_) => None,
        };
    }
}

/// What:
///  Write the refusal sentence.
/// Why:
///  Display prints the same text `message` returns.
impl fmt::Display for LiftPathClaimsError {
    /// Writes the sentence `message` returns.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let message: String = self.message();
        return formatter.write_str(message.as_str());
    }
}

/// What:
///  Mark the refusal as a standard error.
/// Why:
///  Callers propagate it with `?`.
impl std::error::Error for LiftPathClaimsError {}

/// Lift a placement data refusal into this reading's refusal.
impl From<SplitPlacementTreeError> for LiftPathClaimsError {
    /// Wraps the tree refusal in the `PlacementData` arm.
    fn from(error: SplitPlacementTreeError) -> Self {
        return Self::PlacementData(error);
    }
}

/// Lift a source reader refusal into this reading's refusal.
impl From<SplitPlacementInputsError> for LiftPathClaimsError {
    /// Wraps the source reader refusal in the `Inputs` arm.
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Inputs(error);
    }
}

/// Lift a file placement refusal into this reading's refusal.
impl From<PlacementError> for LiftPathClaimsError {
    /// Wraps the placement refusal in the `Placement` arm.
    fn from(error: PlacementError) -> Self {
        return Self::Placement(error);
    }
}

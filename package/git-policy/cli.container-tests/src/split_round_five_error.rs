//! What:
//!  The typed refusal of round five's reading of the crate split.
//! Why:
//!  Round five reads placement data,
//!  one file's placement,
//!  lifted library sources and library manifests,
//!  and each reader has its own refusal type.
//!  One typed channel keeps the TypeScript error class name,
//!  sentence,
//!  code and path for callers and captured rejection tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // thrown errors from placementDataOf, placements.rowOf,
//! // readLiftedLibrarySources and libraryManifestUsesOf
//! ```

/// Import the one-file placement refusal.
use crate::split_file_placement::PlacementError;
/// Import the lifted source and manifest reader refusal.
use crate::split_placement_inputs::SplitPlacementInputsError;
/// Import the placement data and tree refusal.
use crate::split_placement_tree::SplitPlacementTreeError;
/// Import formatting for the refusal sentence.
use std::fmt;
/// Import the borrowed path type for a read refusal.
use std::path::Path;

/// What:
///  Why round five could not read its input tree or a lifted library's manifest.
/// Why:
///  The placement data,
///  placement and lifted library readers each return their own refusal,
///  and round five preserves the TypeScript class name and sentence through one channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RoundFiveError =
///   | SplitPlacementTreeError
///   | PlacementError
///   | SplitPlacementInputsError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundFiveError {
    /// The placement data,
    /// tree or manifest test target reader refused the tree.
    PlacementData(
        /// The refusal naming the tree facts or data the reader could not read.
        SplitPlacementTreeError,
    ),
    /// One file's placement refused the tree.
    Placement(
        /// The refusal naming the file and why no rule placed it.
        PlacementError,
    ),
    /// The lifted source or manifest reader refused a file.
    Inputs(
        /// The refusal naming the file or folder the reader could not read.
        SplitPlacementInputsError,
    ),
}

/// What:
///  Helpers on the round five refusal.
/// Why:
///  Callers compare the TypeScript class name,
///  sentence,
///  code and path without matching every wrapped variant.
impl RoundFiveError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejections compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::PlacementData(error) => error.name(),
            Self::Placement(error) => error.name(),
            Self::Inputs(error) => error.name(),
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print it and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::PlacementData(error) => error.message(),
            Self::Placement(error) => error.message(),
            Self::Inputs(error) => error.message(),
        };
    }

    /// What:
    ///  The Node error code for a failed file operation,
    ///  when this refusal has one.
    /// Why:
    ///  Captured rejections keep `ENOENT`,
    ///  `EACCES` and `EISDIR` beside the normalized sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return match self {
            Self::PlacementData(error) => error.code(),
            Self::Placement(_) => None,
            Self::Inputs(error) => error.code(),
        };
    }

    /// What:
    ///  The path of a failed read or parse,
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
            Self::Placement(_) => None,
            Self::Inputs(error) => error.path(),
        };
    }
}

/// What:
///  Render the refusal as its sentence.
/// Why:
///  Display prints the same text `message` returns.
impl fmt::Display for RoundFiveError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Display prints the same text `message` returns.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // The sentence this refusal prints.
        let sentence: String = self.message();
        return formatter.write_str(sentence.as_str());
    }
}

/// What:
///  Mark the refusal as a standard error.
/// Why:
///  Callers propagate it with `?`.
impl std::error::Error for RoundFiveError {}

/// What:
///  Lift a placement data refusal into the round five channel.
/// Why:
///  The placement data reader is the first step of round five.
impl From<SplitPlacementTreeError> for RoundFiveError {
    /// What:
    ///  Wrap the placement data refusal.
    /// Why:
    ///  Placement data and tree reads share one refusal arm.
    fn from(error: SplitPlacementTreeError) -> Self {
        return Self::PlacementData(error);
    }
}

/// What:
///  Lift a one-file placement refusal into the round five channel.
/// Why:
///  Reading each file's placement can refuse a tree whose path stands twice.
impl From<PlacementError> for RoundFiveError {
    /// What:
    ///  Wrap the placement refusal.
    /// Why:
    ///  Placement reads share one refusal arm.
    fn from(error: PlacementError) -> Self {
        return Self::Placement(error);
    }
}

/// What:
///  Lift a lifted source or manifest refusal into the round five channel.
/// Why:
///  The lifted source and manifest readers share the shared source reader error.
impl From<SplitPlacementInputsError> for RoundFiveError {
    /// What:
    ///  Wrap the source reader refusal.
    /// Why:
    ///  Lifted source and manifest reads share one refusal arm.
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Inputs(error);
    }
}

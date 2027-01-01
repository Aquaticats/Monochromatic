//! What:
//!  The typed refusals of the program dependency lines and round thirteen readers.
//! Why:
//!  Round thirteen reads the program manifest,
//!  the placement data,
//!  the source walk and each lifted package's manifest,
//!  and each of those owners reports its own typed refusal.
//!  One error channel keeps the TypeScript class name,
//!  sentence,
//!  code and path available to callers and fixture comparisons.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw Error | SyntaxError from roundThirteen and dependencyLinesTheProgramKeeps
//! ```

/// Import the placement reading refusal.
use crate::split_file_placement_types::PlacementError;
/// Import the shared source reader refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the placement data reading refusal.
use crate::split_placement_tree_error::SplitPlacementTreeError;
/// Import formatting for the combined refusal display.
use std::fmt;
/// Import the I/O error kind so callers can branch without parsing sentences.
use std::io;
/// Import the borrowed path type returned by the refusal.
use std::path::Path;

/// What:
///  Why a program dependency or round thirteen reading could not answer.
/// Why:
///  The TypeScript reader lets a missing manifest or malformed placement data throw,
///  while a manifest that stands and declares no package is an ordinary red reading.
///  This enum carries those thrown refusals without turning them into findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitProgramDependenciesError =
///   | SplitPlacementTreeError
///   | PlacementError
///   | SplitPlacementInputsError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitProgramDependenciesError {
    /// The placement data,
    /// its tree facts or a source read failed.
    PlacementTree(
        /// The refusal naming the tree facts or data the reader could not read.
        SplitPlacementTreeError,
    ),
    /// Placing one file refused the tree.
    Placement(
        /// The refusal naming the file and why no rule placed it.
        PlacementError,
    ),
    /// A manifest or source file could not be read.
    Inputs(
        /// The refusal naming the file or folder the reader could not read.
        SplitPlacementInputsError,
    ),
}

/// What:
///  Helpers on the combined program dependency refusal.
/// Why:
///  Callers and fixtures read the TypeScript error class name and sentence
///  without matching every wrapped owner's variant.
impl SplitProgramDependenciesError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejected readings compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::PlacementTree(error) => error.name(),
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
            Self::PlacementTree(error) => error.message(),
            Self::Placement(error) => error.message(),
            Self::Inputs(error) => error.message(),
        };
    }

    /// What:
    ///  The Node error code of a failed read,
    ///  when the refusal carries one.
    /// Why:
    ///  The captured corpus keeps `ENOENT` and `EACCES` beside a normalized operating-system sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return match self {
            Self::PlacementTree(error) => error.code(),
            Self::Inputs(error) => error.code(),
            Self::Placement(_) => None,
        };
    }

    /// What:
    ///  The path of a failed read,
    ///  when the refusal carries one.
    /// Why:
    ///  Fixtures compare the failing path with the disposable root replaced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.path;
    /// ```
    pub fn path(&self) -> Option<&Path> {
        return match self {
            Self::PlacementTree(error) => error.path(),
            Self::Inputs(error) => error.path(),
            Self::Placement(_) => None,
        };
    }

    /// What:
    ///  The standard I/O error kind of a failed read,
    ///  when the refusal carries one.
    /// Why:
    ///  A fixture runner needs to distinguish a missing or unreadable file from
    ///  a JSON parse refusal without parsing the display sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT' || error.code === 'EACCES';
    /// ```
    pub fn io_kind(&self) -> Option<io::ErrorKind> {
        return match self {
            Self::PlacementTree(SplitPlacementTreeError::Inputs(error)) => error.io_kind(),
            Self::PlacementTree(_) | Self::Placement(_) => None,
            Self::Inputs(error) => error.io_kind(),
        };
    }
}

/// What:
///  Render the refusal as its sentence.
/// Why:
///  Display prints the same text `message` returns.
impl fmt::Display for SplitProgramDependenciesError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Display prints the same text `message` returns.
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
///  Callers propagate it with the question mark operator.
impl std::error::Error for SplitProgramDependenciesError {}

/// What:
///  Lift a placement data reading refusal into this channel.
/// Why:
///  Placement data reads return the placement tree refusal directly.
impl From<SplitPlacementTreeError> for SplitProgramDependenciesError {
    /// What:
    ///  Wrap the placement tree refusal.
    /// Why:
    ///  One error channel serves every reader round thirteen calls.
    fn from(error: SplitPlacementTreeError) -> Self {
        return Self::PlacementTree(error);
    }
}

/// What:
///  Lift a placement error into this channel.
/// Why:
///  Placing one file returns its own typed refusal.
impl From<PlacementError> for SplitProgramDependenciesError {
    /// What:
    ///  Wrap the placement error.
    /// Why:
    ///  One file's placement refusal reaches the caller unchanged.
    fn from(error: PlacementError) -> Self {
        return Self::Placement(error);
    }
}

/// What:
///  Lift a source reader refusal into this channel.
/// Why:
///  Manifest and source reads return the shared refusal directly.
impl From<SplitPlacementInputsError> for SplitProgramDependenciesError {
    /// What:
    ///  Wrap the source reader refusal.
    /// Why:
    ///  A missing program manifest or unreadable library manifest stays a thrown refusal.
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Inputs(error);
    }
}

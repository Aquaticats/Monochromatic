//! What:
//!  The typed refusal of the rounds three,
//!  nine,
//!  ten and eleven readings.
//! Why:
//!  The rounds compose the shared source,
//!  lifted-library decision,
//!  standing-package and lifted-path readers,
//!  and each reports its own typed failure.
//!  One enum keeps the TypeScript error class name,
//!  sentence,
//!  code and path a captured rejection compares.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw Error | SyntaxError | PlacementError from roundThree, roundNine, roundTen and roundEleven
//! ```

/// Import the lifted library names refusal.
use crate::split_lifted_crate_names_error::LiftedCrateNamesError;
/// Import the lifted path claims refusal.
use crate::split_lifted_path_claims_error::LiftPathClaimsError;
/// Import the shared source and file refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import formatting for the refusal display.
use std::fmt;
/// Import the standard I/O error kind for callers that branch on it.
use std::io;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Why one of the four rounds could not read its tree.
/// Why:
///  A source read,
///  the standing-package walk and the lifted-library readings each name their own refusal;
///  keeping the arms apart preserves the captured class name and evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitFileAndLibraryReadingsError =
///   | SplitPlacementInputsError
///   | LiftedCrateNamesError
///   | LiftPathClaimsError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitFileAndLibraryReadingsError {
    /// A source,
    /// allow list or manifest read refused the tree.
    Inputs(
        /// The shared file read refusal naming the path and its sentence.
        SplitPlacementInputsError,
    ),
    /// The standing lifted package reader refused a manifest.
    LiftedCrateNames(
        /// The refusal naming the manifest or crate name that could not be read.
        LiftedCrateNamesError,
    ),
    /// The lifted library readings refused the placement or manifest.
    LiftPathClaims(
        /// The refusal naming the lifted library path or manifest that could not be read.
        LiftPathClaimsError,
    ),
}

/// The inherent methods naming and printing the refusal of each round.
impl SplitFileAndLibraryReadingsError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejection envelopes compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Inputs(error) => error.name(),
            Self::LiftedCrateNames(error) => error.name(),
            Self::LiftPathClaims(error) => error.name(),
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print one sentence and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Inputs(error) => error.message(),
            Self::LiftedCrateNames(error) => error.message().to_string(),
            Self::LiftPathClaims(error) => error.message(),
        };
    }

    /// What:
    ///  The Node error code for a failed file read,
    ///  when this refusal has one.
    /// Why:
    ///  Captured rejections keep the stable code beside the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return match self {
            Self::Inputs(error) => error.code(),
            Self::LiftedCrateNames(_) => None,
            Self::LiftPathClaims(error) => error.code(),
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
    /// error.path
    /// ```
    pub fn path(&self) -> Option<&Path> {
        return match self {
            Self::Inputs(error) => error.path(),
            Self::LiftedCrateNames(_) => None,
            Self::LiftPathClaims(error) => error.path(),
        };
    }

    /// What:
    ///  The failed path as an owned value,
    ///  when this refusal carries one.
    /// Why:
    ///  A caller that stores the refusal keeps a path it owns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.path
    /// ```
    pub fn owned_path(&self) -> Option<PathBuf> {
        // The borrowed path is copied into an owned one.
        let found: &Path = self.path()?;
        return Some(found.to_path_buf());
    }

    /// What:
    ///  The I/O kind of a failed read,
    ///  when this refusal has one.
    /// Why:
    ///  Callers branch on missing files without reading the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT'
    /// ```
    pub fn io_kind(&self) -> Option<io::ErrorKind> {
        return match self {
            Self::Inputs(error) => error.io_kind(),
            Self::LiftedCrateNames(_) => None,
            Self::LiftPathClaims(error) => error.io_kind(),
        };
    }
}

/// What:
///  Render the refusal as its message sentence.
/// Why:
///  Display prints the same text `message` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.message}`
/// ```
impl fmt::Display for SplitFileAndLibraryReadingsError {
    /// What:
    ///  Write the stored refusal sentence.
    /// Why:
    ///  Makes the refusal readable in logs and test messages.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // The refusal sentence from the active arm.
        let sentence: String = self.message();
        return formatter.write_str(sentence.as_str());
    }
}

/// What:
///  Mark the refusal as a standard error.
/// Why:
///  The round functions propagate it with `?`.
impl std::error::Error for SplitFileAndLibraryReadingsError {}

/// What:
///  Wrap a shared file read refusal.
/// Why:
///  The allow-list and source readers return this shared refusal.
impl From<SplitPlacementInputsError> for SplitFileAndLibraryReadingsError {
    /// What:
    ///  Build the inputs arm from the shared refusal.
    /// Why:
    ///  Keeps the name,
    ///  message,
    ///  path and code unchanged.
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Inputs(error);
    }
}

/// What:
///  Wrap a standing lifted package refusal.
/// Why:
///  Rounds three and nine read the standing packages through that reader.
impl From<LiftedCrateNamesError> for SplitFileAndLibraryReadingsError {
    /// What:
    ///  Build the lifted crate names arm.
    /// Why:
    ///  Keeps the plain Error name and sentence.
    fn from(error: LiftedCrateNamesError) -> Self {
        return Self::LiftedCrateNames(error);
    }
}

/// What:
///  Wrap a lifted path claims refusal.
/// Why:
///  Rounds ten and eleven read each library's lift through that reader.
impl From<LiftPathClaimsError> for SplitFileAndLibraryReadingsError {
    /// What:
    ///  Build the lift path claims arm.
    /// Why:
    ///  Keeps the captured placement,
    ///  parse and read evidence.
    fn from(error: LiftPathClaimsError) -> Self {
        return Self::LiftPathClaims(error);
    }
}

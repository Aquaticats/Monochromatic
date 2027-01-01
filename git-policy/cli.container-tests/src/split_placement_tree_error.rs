//! What:
//!  The refusal of reading the placement data and its tree facts,
//!  keeping the TypeScript class name,
//!  sentence,
//!  code and path of each failure.
//! Why:
//!  `placementDataOf` reads the data file,
//!  the decided rows,
//!  the program manifest,
//!  the source walk and the mover facts in one sequence,
//!  and each reader reports its own typed failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw Error | SyntaxError from placementDataOf({ root })
//! ```

/// Import the shared source reader refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the manifest test target refusal.
use crate::split_rust_source_paths_sidecar_subjects::TestTargetsError;
/// Import formatting for the refusal text.
use std::fmt;
/// Import the borrowed path type.
use std::path::Path;

/// What:
///  Why one placement data reading could not answer.
/// Why:
///  Callers branch on the TypeScript class name,
///  and fixtures compare the name,
///  sentence,
///  code and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitPlacementTreeError =
///   | SplitPlacementInputsError
///   | TestTargetsError
///   | { name: 'Error'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitPlacementTreeError {
    /// The source walk,
    /// decided row reader or data JSON parse failed.
    Inputs(
        /// The refusal naming the file or folder the reader could not read.
        SplitPlacementInputsError,
    ),
    /// The manifest test target reader failed.
    TestTargets(
        /// The refusal naming the manifest the test target reader could not read.
        TestTargetsError,
    ),
    /// The planning data lacks a map this reading needs.
    Shape(
        /// The sentence naming the missing map of the planning data.
        String,
    ),
}

/// What:
///  Helpers on the placement data reading refusal.
/// Why:
///  Every caller reads the TypeScript class name and exact sentence.
impl SplitPlacementTreeError {
    /// What:
    ///  Build the refusal for a planning data map that is missing or not an object.
    /// Why:
    ///  The TypeScript reader throws a plain `Error` naming the data file and map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(`${PLACEMENT_DATA} holds no ${name} map`);
    /// ```
    pub fn shape(message: impl Into<String>) -> Self {
        return Self::Shape(message.into());
    }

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
            Self::Inputs(error) => error.name(),
            Self::TestTargets(_) | Self::Shape(_) => "Error",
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
            Self::Inputs(error) => error.message(),
            Self::TestTargets(error) => error.message().to_string(),
            Self::Shape(message) => message.clone(),
        };
    }

    /// What:
    ///  The Node error code for a failed file read,
    ///  when this refusal has one.
    /// Why:
    ///  Captured rejections keep `ENOENT`,
    ///  `EISDIR` and `ENOTDIR` beside the normalized sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return match self {
            Self::Inputs(error) => error.code(),
            Self::TestTargets(_) | Self::Shape(_) => None,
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
            Self::Inputs(error) => error.path(),
            Self::TestTargets(_) | Self::Shape(_) => None,
        };
    }
}

/// What:
///  Render the refusal as its sentence.
/// Why:
///  Display prints the same text `message` returns.
impl fmt::Display for SplitPlacementTreeError {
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
///  Callers propagate it with `?`.
impl std::error::Error for SplitPlacementTreeError {}

/// What:
///  Lift a source reader refusal into the placement data reading refusal.
/// Why:
///  Data reads,
///  decided row reads and source walks return this shared refusal.
impl From<SplitPlacementInputsError> for SplitPlacementTreeError {
    /// What:
    ///  Wrap the source reader refusal.
    /// Why:
    ///  Data reads and source walks share one failure channel.
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Inputs(error);
    }
}

/// What:
///  Lift a test target reader refusal into the placement data reading refusal.
/// Why:
///  The manifest reader returns its own refusal type.
impl From<TestTargetsError> for SplitPlacementTreeError {
    /// What:
    ///  Wrap the manifest test target refusal.
    /// Why:
    ///  The manifest reader returns its own refusal type.
    fn from(error: TestTargetsError) -> Self {
        return Self::TestTargets(error);
    }
}

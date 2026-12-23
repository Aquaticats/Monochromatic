//! What:
//!  The one typed failure of the repair layout readers.
//! Why:
//!  The readers walk the tree,
//!  read the planning data and read the shared layout,
//!  and each underlying failure keeps the class name its own module raised.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw PlacementDataError | SourceLayoutError | TheGroupOfEachTargetFolderError | Error;
//! ```

/// Import formatting for the failure display.
use std::fmt;
/// Import the planning data refusal.
use crate::source_placement::PlacementDataError;
/// Import the layout refusal and full-read failure.
use crate::source_layout_error::{
    SourceLayoutError,
    SourceLayoutReadError,
};
/// Import the group record refusal.
use crate::source_placement_reading_the_group_record::GroupRecordError;

/// What:
///  One failure while reading the placement facts of a repair fixture.
/// Why:
///  Callers see the underlying class and sentence without losing which file failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairLayoutError = PlacementDataError | SourceLayoutError | TheGroupOfEachTargetFolderError | Error;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairLayoutError {
    /// The planning data was refused.
    PlacementData(PlacementDataError),
    /// The source layout was refused.
    SourceLayout(SourceLayoutError),
    /// The group record file was refused.
    GroupRecord(GroupRecordError),
    /// A file could not be read or written.
    Io {
        // The path that failed.
        path: String,
        // The operating system's reason.
        reason: String,
    },
    /// Any other refusal sentence.
    Message(String),
}

impl RepairLayoutError {
    /// What:
    ///  The TypeScript error class name this failure stands for.
    /// Why:
    ///  Error outcomes compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            RepairLayoutError::PlacementData(error) => error.name(),
            RepairLayoutError::SourceLayout(error) => error.name(),
            RepairLayoutError::GroupRecord(error) => error.name(),
            RepairLayoutError::Io { .. } => "Error",
            RepairLayoutError::Message(_) => "Error",
        };
    }

    /// What:
    ///  The failure sentence.
    /// Why:
    ///  Callers print one sentence naming what failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            RepairLayoutError::PlacementData(error) => error.message().to_string(),
            RepairLayoutError::SourceLayout(error) => error.message().to_string(),
            RepairLayoutError::GroupRecord(error) => error.to_string(),
            RepairLayoutError::Io {
                path,
                reason,
            } => format!("{path}: {reason}"),
            RepairLayoutError::Message(message) => message.clone(),
        };
    }
}

impl fmt::Display for RepairLayoutError {
    /// What:
    ///  Write the failure sentence.
    /// Why:
    ///  Logs and test outcomes print one sentence.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

impl std::error::Error for RepairLayoutError {}

impl From<PlacementDataError> for RepairLayoutError {
    /// What:
    ///  Keep the planning data refusal's class and sentence.
    /// Why:
    ///  Placement failures are recognized by their own class.
    fn from(error: PlacementDataError) -> Self {
        return RepairLayoutError::PlacementData(error);
    }
}

impl From<SourceLayoutError> for RepairLayoutError {
    /// What:
    ///  Keep the layout refusal's class and sentence.
    /// Why:
    ///  Layout failures are recognized by their own class.
    fn from(error: SourceLayoutError) -> Self {
        return RepairLayoutError::SourceLayout(error);
    }
}

impl From<SourceLayoutReadError> for RepairLayoutError {
    /// What:
    ///  Map a full layout read failure to the same class the layout module raises.
    /// Why:
    ///  The repair readers use the same names and sentences.
    fn from(error: SourceLayoutReadError) -> Self {
        return match error {
            SourceLayoutReadError::PlacementData(inner) => {
                RepairLayoutError::PlacementData(inner)
            }
            SourceLayoutReadError::Layout(inner) => RepairLayoutError::SourceLayout(inner),
            SourceLayoutReadError::ManifestRead {
                path,
                reason,
            } => RepairLayoutError::Io {
                path,
                reason,
            },
        };
    }
}

//! What:
//!  The refusal class and typed failures the source-folder mover's readers return.
//! Why:
//!  The captured rejections compare a stable name and sentence,
//!  while callers also need one typed error that can carry a placement-data refusal,
//!  a group-record refusal,
//!  a layout failure or an operating-system error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { SourceFolderMoveRefusalError } from './native-source-folder-move-types.ts';
//! ```

/// Import formatting for the error's display text.
use std::fmt;

/// Import the placement-data refusal the readers share.
use crate::source_placement::PlacementDataError;

/// Import the group-record refusal the placement reader shares.
use crate::source_placement_reading_the_group_record::GroupRecordError;

/// What:
///  What the mover refuses on,
///  which no later step of the same run mends.
/// Why:
///  A refusal names the file or line and keeps the exact sentence a captured rejection compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class SourceFolderMoveRefusalError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFolderMoveRefusalError {
    /// The refusal sentence naming the file or line and what is wrong.
    message: String,
}

/// Helpers on the mover's refusal sentence.
impl SourceFolderMoveRefusalError {
    /// What:
    ///  Build one refusal from its sentence.
    /// Why:
    ///  Every reader reports a refusal through this one constructor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceFolderMoveRefusalError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // The owned sentence kept for Display and fixture comparison.
        let owned: String = message.into();
        return Self {
            message: owned,
        };
    }

    /// What:
    ///  The TypeScript error class name this error stands for.
    /// Why:
    ///  Captured rejection outcomes record this exact name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name = 'SourceFolderMoveRefusalError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "SourceFolderMoveRefusalError";
    }

    /// What:
    ///  The refusal sentence stored in this error.
    /// Why:
    ///  Callers and fixture comparisons read the sentence without parsing Display.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render the refusal as its exact diagnostic sentence.
impl fmt::Display for SourceFolderMoveRefusalError {
    /// Write the stored sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${message}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// The standard error trait for the refusal sentence.
impl std::error::Error for SourceFolderMoveRefusalError {}

/// What:
///  A named failure an integration seam returned.
/// Why:
///  Sibling readers own their own error classes,
///  so the shared error keeps a typed name and sentence for them without depending on their crate module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedFailure = { name: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMoveFailure {
    /// The TypeScript error class name reported to the caller.
    pub name: String,
    /// The exact sentence the failure reported.
    pub message: String,
}

/// Helpers on a named failure.
impl SourceMoveFailure {
    /// What:
    ///  Build a named failure from its class name and sentence.
    /// Why:
    ///  Integration seams produce typed failures without sharing a class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { name, message };
    /// ```
    pub fn new(
        name: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        // The owned class name kept for outcome comparison.
        let owned_name: String = name.into();
        // The owned failure sentence kept for outcome comparison.
        let owned_message: String = message.into();
        return Self {
            name: owned_name,
            message: owned_message,
        };
    }
}

/// What:
///  The one error shape this group's readers return.
/// Why:
///  The placement reader,
///  the leaving reader and the path planner each meet data,
///  group,
///  refusal and seam failures through one typed channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceMoveError = PlacementDataError | TheGroupOfEachTargetFolderError | SourceFolderMoveRefusalError | NamedFailure | Error;
/// ```
#[derive(Debug)]
pub enum SourceMoveError {
    /// The planning data or a source folder could not be read.
    PlacementData(
        /// The placement-data refusal with its own class name and sentence,
        /// passed on unchanged rather than rebuilt as a move refusal.
        PlacementDataError,
    ),
    /// The group record could not be read.
    GroupRecord(
        /// The group-record refusal naming the shelf or row that broke the shape,
        /// kept typed so its class name survives to the caller.
        GroupRecordError,
    ),
    /// The mover refused the input with its own stable sentence.
    Refusal(
        /// The mover's own refusal with its class name and sentence,
        /// kept typed so callers can tell it from an integration failure.
        SourceFolderMoveRefusalError,
    ),
    /// An integration seam reported a named failure.
    Failure(
        /// The named failure the seam returned,
        /// carried so its name and sentence reach the caller.
        SourceMoveFailure,
    ),
    /// A filesystem read failed with the operating system's error.
    Io(
        /// The operating system's own error from the failed read,
        /// passed on so its kind and message reach the caller.
        std::io::Error,
    ),
}

/// Helpers shared by every variant of the mover error.
impl SourceMoveError {
    /// What:
    ///  The TypeScript error class name of the wrapped failure.
    /// Why:
    ///  Captured outcomes compare the class name before the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        return match self {
            Self::PlacementData(error) => error.name(),
            Self::GroupRecord(error) => error.name(),
            Self::Refusal(error) => error.name(),
            Self::Failure(error) => error.name.as_str(),
            Self::Io(_) => "Error",
        };
    }

    /// What:
    ///  The exact terminal sentence of the wrapped failure.
    /// Why:
    ///  Captured outcomes compare the sentence after normalizing the fixture root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::PlacementData(error) => error.message().to_string(),
            Self::GroupRecord(error) => error.to_string(),
            Self::Refusal(error) => error.message().to_string(),
            Self::Failure(error) => error.message.clone(),
            Self::Io(error) => error.to_string(),
        };
    }
}

/// Render the failure as its exact sentence.
impl fmt::Display for SourceMoveError {
    /// Write the wrapped failure's sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.message}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message());
    }
}

/// The standard error trait for the mover error.
impl std::error::Error for SourceMoveError {}

/// Lift a placement-data refusal into the shared mover error.
impl From<PlacementDataError> for SourceMoveError {
    /// Wrap the refusal in its typed variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: PlacementDataError) -> Self {
        return Self::PlacementData(error);
    }
}

/// Lift a group-record refusal into the shared mover error.
impl From<GroupRecordError> for SourceMoveError {
    /// Wrap the refusal in its typed variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: GroupRecordError) -> Self {
        return Self::GroupRecord(error);
    }
}

/// Lift a mover refusal into the shared mover error.
impl From<SourceFolderMoveRefusalError> for SourceMoveError {
    /// Wrap the refusal in its typed variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: SourceFolderMoveRefusalError) -> Self {
        return Self::Refusal(error);
    }
}

/// Lift a named seam failure into the shared mover error.
impl From<SourceMoveFailure> for SourceMoveError {
    /// Wrap the named failure in its typed variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: SourceMoveFailure) -> Self {
        return Self::Failure(error);
    }
}

/// Lift an operating-system error into the shared mover error.
impl From<std::io::Error> for SourceMoveError {
    /// Wrap the operating-system error in its typed variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: std::io::Error) -> Self {
        return Self::Io(error);
    }
}

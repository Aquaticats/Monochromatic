//! What:
//!  The typed failure one sweep,
//!  file runner or folder runner propagates,
//!  and the refusal classification the walk records.
//! Why:
//!  The TypeScript command catches only the move refusal and the placement data error,
//!  prints their sentence and stops,
//!  and rethrows every other value whole.
//!  A typed failure keeps that boundary explicit for callers connecting concrete movers.
//!  Captured from `native-move-every-source-folder-a-refusal-this-walk-records.ts`.

/// Import the placement data refusal type already in this crate.
use crate::source_placement::PlacementDataError;
/// Import the group record refusal type already in this crate.
use crate::source_placement_reading_the_group_record::GroupRecordError;
/// Import display formatting for the failure sentence.
use std::fmt;

/// One failure crossing the sweep and runner boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SourceFolderMoveRefusalError | PlacementDataError | TheGroupOfEachTargetFolderError | Error
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SweepFailure {
    /// A move refusal the command records and prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceFolderMoveRefusalError(message)
    /// ```
    Refusal(
        /// The refusal sentence the mover composed,
        /// printed after the program name.
        String,
    ),
    /// A placement data refusal extending the caught refusal class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlacementDataError(message)
    /// ```
    PlacementData(
        /// The placement-data refusal sentence,
        /// printed after the program name like a move refusal.
        String,
    ),
    /// A group record refusal the TypeScript command rethrows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new TheGroupOfEachTargetFolderError(findings)
    /// ```
    GroupRecord(
        /// The group-record refusal sentence naming what the parsing check says,
        /// rethrown whole rather than printed as a move refusal.
        String,
    ),
    /// Any other failure,
    /// which the command rethrows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    Other(
        /// The failure sentence of the other error,
        /// rethrown whole rather than printed as a move refusal.
        String,
    ),
}

/// Helpers on the boundary failure.
impl SweepFailure {
    /// The failure's sentence without its error-class wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            SweepFailure::Refusal(message)
            | SweepFailure::PlacementData(message)
            | SweepFailure::GroupRecord(message)
            | SweepFailure::Other(message) => message.as_str(),
        };
    }

    /// The refusal sentence the commands catch,
    /// when this is one of their refusals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (error instanceof SourceFolderMoveRefusalError || error instanceof PlacementDataError) ? error.message : undefined
    /// ```
    pub fn refusal_message(&self) -> Option<&str> {
        return match self {
            SweepFailure::Refusal(message) | SweepFailure::PlacementData(message) => {
                Some(message.as_str())
            }
            SweepFailure::GroupRecord(_message) | SweepFailure::Other(_message) => None,
        };
    }
}

/// Render the failure's sentence.
impl fmt::Display for SweepFailure {
    /// Write the stored sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.message}`
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message());
    }
}

/// The standard error trait for the boundary failure.
impl std::error::Error for SweepFailure {}

/// Convert a placement data refusal into the boundary failure.
impl From<PlacementDataError> for SweepFailure {
    /// Wrap the placement data sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (error) => error
    /// ```
    fn from(error: PlacementDataError) -> Self {
        return Self::PlacementData(error.message().to_string());
    }
}

/// Convert a group record refusal into the boundary failure.
impl From<GroupRecordError> for SweepFailure {
    /// Wrap the group record sentence as its Display writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (error) => error
    /// ```
    fn from(error: GroupRecordError) -> Self {
        return Self::GroupRecord(error.to_string());
    }
}

/// One caught failure read for the refusal a walk records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly kind: 'refused'; readonly message: string } | { readonly kind: 'not-a-refusal' }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaughtRefusal {
    /// The failure is a move or placement data refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'refused', message: error.message }
    /// ```
    Refused {
        /// The sentence the refusal gave.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// error.message
        /// ```
        message: String,
    },
    /// The failure belongs to a caller further up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not-a-refusal' }
    /// ```
    NotARefusal,
}

/// Reads one caught value as the refusal a walk records or as another caller's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOf({ error }) {
///   if (error instanceof SourceFolderMoveRefusalError || error instanceof PlacementDataError) return { kind: 'refused', message: error.message };
///   return { kind: 'not-a-refusal' };
/// }
/// ```
pub fn refusal_of(error: &SweepFailure) -> CaughtRefusal {
    // The refusal sentence this command records, when the failure carries one.
    let message: Option<&str> = error.refusal_message();
    return match message {
        Some(sentence) => CaughtRefusal::Refused {
            message: sentence.to_string(),
        },
        None => CaughtRefusal::NotARefusal,
    };
}

//! What:
//!  Maps every sibling source-move error family into the sweep boundary failure.
//! Why:
//!  The composition layer joins readers,
//!  planners and appliers whose error types
//!  differ,
//!  while the three commands and callbacks branch on `SweepFailure`.
//!  Refusals and placement data stay caught;
//!  other failures stay rethrown.

/// Import the sweep boundary failure the callbacks return.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the shared model error family.
use crate::source_move_model_error::{
    SourceMoveError,
    SourceMoveFailure,
};
/// Import the index planner error family.
use crate::source_move_index_types::SourceMoveIndexError;
/// Import the path rewrite error family.
use crate::source_move_path_types::SourceMovePathError;
/// Import the apply error family.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the visibility error family.
use crate::source_move_visibility_types::SourceMoveVisibilityError;
/// Import the layout error family.
use crate::source_layout_error::SourceLayoutReadError;

/// What:
///  Converts a named sibling failure by its TypeScript error class name.
/// Why:
///  Commands catch refusals and placement data errors and rethrow every other class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof PlacemementDataError ? placementData : commandError
/// ```
pub fn from_named(
    name: &str,
    message: &str,
) -> SweepFailure {
    return match name {
        "SourceFolderMoveRefusalError" => SweepFailure::Refusal(message.to_string()),
        "PlacementDataError" | "SourceLayoutError" => {
            SweepFailure::PlacementData(message.to_string())
        }
        _ => SweepFailure::Other(message.to_string()),
    };
}

/// Convert one named seam failure into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(failure.name, failure.message);
/// ```
pub fn from_failure(failure: SourceMoveFailure) -> SweepFailure {
    return from_named(failure.name.as_str(), failure.message.as_str());
}

/// Convert one shared model error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
pub fn from_model(error: SourceMoveError) -> SweepFailure {
    return match error {
        SourceMoveError::PlacementData(found) => {
            SweepFailure::PlacementData(found.message().to_string())
        }
        SourceMoveError::GroupRecord(found) => SweepFailure::GroupRecord(found.to_string()),
        SourceMoveError::Refusal(found) => {
            SweepFailure::Refusal(found.message().to_string())
        }
        SourceMoveError::Failure(found) => from_failure(found),
        SourceMoveError::Io(found) => SweepFailure::Other(found.to_string()),
    };
}

/// Convert one index planner error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(error.name, error.message);
/// ```
pub fn from_index(error: SourceMoveIndexError) -> SweepFailure {
    return from_named(error.name(), error.message().as_str());
}

/// Convert one path rewrite error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(error.name, error.message);
/// ```
pub fn from_path(error: SourceMovePathError) -> SweepFailure {
    // The sibling path error's class name.
    let name: &str = error.name();
    // The sibling path error's whole sentence.
    let message: String = error.to_string();
    return from_named(name, message.as_str());
}

/// Convert one apply error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(error.name, error.message);
/// ```
pub fn from_apply(error: SourceMoveApplyError) -> SweepFailure {
    return from_named(error.name(), error.message());
}

/// Convert one visibility error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(error.name, error.message);
/// ```
pub fn from_visibility(error: SourceMoveVisibilityError) -> SweepFailure {
    return from_named(error.name(), error.message());
}

/// Convert one layout read error into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromNamed(error.name, error.message);
/// ```
pub fn from_layout(error: SourceLayoutReadError) -> SweepFailure {
    // The layout error's class name.
    let name: &str = error.name();
    // The layout error's whole sentence.
    let message: String = error.message();
    return from_named(name, message.as_str());
}

/// Convert one operating system failure into the sweep boundary failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(error.message);
/// ```
pub fn from_io(error: std::io::Error) -> SweepFailure {
    return SweepFailure::Other(error.to_string());
}

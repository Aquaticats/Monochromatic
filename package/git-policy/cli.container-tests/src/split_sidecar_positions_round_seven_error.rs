//! What:
//!  Why round 7 could not read its input tree.
//! Why:
//!  The round wraps the placement data,
//!  placement and manifest test target refusals with one typed channel.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // thrown errors from placementDataOf, placementsIn and testTargetsOf
//! ```

/// Import the placement data and tree refusal.
use crate::split_placement_tree::SplitPlacementTreeError;
/// Import the one-file placement refusal.
use crate::split_file_placement::PlacementError;
/// Import the sidecar reading refusal.
use crate::split_sidecar_positions_leftovers::LeftoversError;
/// Import formatting for the round refusal.
use std::fmt;

/// Why round 7 could not read its input tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Placeholder; // placementDataOf error | placementsIn error | testTargetsOf error
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundSevenError {
    /// The placement data,
    /// tree or manifest reader refused the tree.
    PlacementData(
        /// The refusal naming the tree facts or data the reader could not read.
        SplitPlacementTreeError,
    ),
    /// One file's placement refused the tree.
    Placement(
        /// The refusal naming the file and why no rule placed it.
        PlacementError,
    ),
    /// The manifest test target reader refused the tree.
    Leftovers(
        /// The refusal naming the manifest or test target the reader could not read.
        LeftoversError,
    ),
}

/// The inherent methods that name,
/// print and describe the round seven refusal.
impl RoundSevenError {
    /// The TypeScript error class name this refusal stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::PlacementData(error) => error.name(),
            Self::Placement(err) => err.name(),
            Self::Leftovers(error) => error.name(),
        };
    }

    /// The refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::PlacementData(error) => error.message(),
            Self::Placement(error) => error.message(),
            Self::Leftovers(error) => error.message(),
        };
    }
}

/// Prints the refusal as its one sentence.
impl fmt::Display for RoundSevenError {
    /// Write the refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Marks the refusal as a standard error,
/// so callers can propagate it with `?`.
impl std::error::Error for RoundSevenError {}

/// Wraps the placement data refusal in the round seven refusal.
impl From<SplitPlacementTreeError> for RoundSevenError {
    /// Wrap the placement data refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: SplitPlacementTreeError) -> Self {
        return Self::PlacementData(error);
    }
}

/// Wraps the placement refusal in the round seven refusal.
impl From<PlacementError> for RoundSevenError {
    /// Wrap the placement refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: PlacementError) -> Self {
        return Self::Placement(error);
    }
}

/// Wraps the sidecar reading refusal in the round seven refusal.
impl From<LeftoversError> for RoundSevenError {
    /// Wrap the sidecar reading refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: LeftoversError) -> Self {
        return Self::Leftovers(error);
    }
}

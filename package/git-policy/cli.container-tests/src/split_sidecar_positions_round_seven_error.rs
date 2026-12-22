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
    PlacementData(SplitPlacementTreeError),
    /// One file's placement refused the tree.
    Placement(PlacementError),
    /// The manifest test target reader refused the tree.
    Leftovers(LeftoversError),
}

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

impl std::error::Error for RoundSevenError {}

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

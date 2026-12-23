//! What:
//!  The placement rule,
//!  one file's answer,
//!  the placement refusal and the prepared folder file record.
//! Why:
//!  A caller of one file's placement reads where the file goes through a typed record and a named refusal.
//!  The placement reader collects the files for the same tree it places.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements.ts
//! ```

/// Import the placement row and data error.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the refusal the planning data itself reports.
///
/// What:
///     `PlacementDataError` is the refusal the planning data answers when it cannot answer at all;
///     its sibling a bare `String` would lose the JavaScript error class name fixtures compare.
/// Why:
///     the mover's data reader refuses a placement with this error,
///     wrapped in `PlacementError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlacementDataError } from './source-placement.ts';
/// ```
use crate::source_placement::PlacementDataError;
/// Import the row rule the destination module owns.
use crate::split_placement_destinations::RowRule;
/// Import formatting for the error and rule sentences.
use std::fmt;

/// The rule one file's placement came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementRule = RowRule | 'the sidecar rule, following its subject' | 'the folder the move already wrote, where the file stands';
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementRule {
    /// One of the plan data's own row rules.
    Row(
        /// The row rule the destination module names.
        RowRule,
    ),
    /// The sidecar rule that follows the file's subject.
    SidecarFollowingSubject,
    /// The folder a move already wrote,
    /// where the file stands.
    FolderTheMoveAlreadyWrote,
}

/// The inherent method that prints one rule's sentence.
impl PlacementRule {
    /// The rule sentence a report prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placementRule;
    /// ```
    pub fn text(&self) -> String {
        return match self {
            Self::Row(rule) => rule.text(),
            Self::SidecarFollowingSubject => {
                "the sidecar rule, following its subject".to_string()
            }
            Self::FolderTheMoveAlreadyWrote => {
                "the folder the move already wrote, where the file stands"
                    .to_string()
            }
        };
    }
}

/// Prints a placement rule as its sentence,
/// so reports can write it directly.
impl fmt::Display for PlacementRule {
    /// Write the rule sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(placementRule);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let sentence: String = self.text();
        return formatter.write_str(sentence.as_str());
    }
}

/// One file's placed row and rule,
/// each absent when no rule places it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { row?: PlacementRow; rule?: PlacementRule };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementOfFile {
    /// Where the plan puts the file,
    /// when a rule places it.
    pub row: Option<PlacementRow>,
    /// The rule that placed the file,
    /// when a rule places it.
    pub rule: Option<PlacementRule>,
}

/// The two constructors that answer a placed file and one no rule places.
impl PlacementOfFile {
    /// The answer for a file no rule places.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {};
    /// ```
    pub fn none() -> Self {
        return Self {
            row: None,
            rule: None,
        };
    }

    /// The answer for a file a rule places.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { row, rule };
    /// ```
    pub fn placed(
        row: PlacementRow,
        rule: PlacementRule,
    ) -> Self {
        return Self {
            row: Some(row),
            rule: Some(rule),
        };
    }
}

/// Why one file's placement could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error | PlacementDataError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementError {
    /// One key names a file standing both under the level and one level up.
    StandingTwice {
        /// The level-bearing path of the same file.
        under_the_level: String,
        /// The path the reading asked about.
        path_under_source: String,
    },
    /// The mover's own data reader refused the placement.
    PlacementData {
        /// The shared data refusal.
        error: PlacementDataError,
    },
}

/// The inherent methods that name and print the placement refusal.
impl PlacementError {
    /// The TypeScript error class name this refusal stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::StandingTwice {
                ..
            } => "Error",
            Self::PlacementData {
                error,
            } => error.name(),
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
            Self::StandingTwice {
                under_the_level,
                path_under_source,
            } => format!(
                "'{under_the_level}' and '{path_under_source}' both stand under the crate's sources: a row keyed by the first names the second one level up, so the placing cannot say which file that row places"
            ),
            Self::PlacementData {
                error,
            } => error.message().to_string(),
        };
    }
}

/// Prints the refusal as its one sentence.
impl fmt::Display for PlacementError {
    /// Write the refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${this.message()}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let sentence: String = self.message();
        return formatter.write_str(sentence.as_str());
    }
}

/// Marks the refusal as a standard error,
/// so callers can propagate it with `?`.
impl std::error::Error for PlacementError {}

/// Wraps the mover's data refusal in this reading's refusal.
impl From<PlacementDataError> for PlacementError {
    /// Wrap the mover's data refusal in this reading's refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: PlacementDataError) -> Self {
        return Self::PlacementData {
            error,
        };
    }
}

/// The mover and the reporting commands use the same per-folder file lists.
pub use crate::split_placement_tree::FilesOfEachFolder as PlacementFolderFiles;

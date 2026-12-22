//! What:
//!  The placement rule,
//!  one file's answer,
//!  the placement refusal and the prepared folder file record.
//! Why:
//!  A caller of one file's placement reads where the file goes through a
//!  typed record and a named refusal,
//!  and the folder file input is a public integration point for the pending
//!  per-folder file reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements.ts
//! ```

/// Import the shared placement row and source file records.
use crate::crate_loop_reading_steps::PlacementRow;
use crate::source_placement::{
    PlacementDataError,
    SourceFile,
};
/// Import the row rule the destination module owns.
use crate::split_placement_destinations::RowRule;
/// Import ordered maps for the folder file lists.
use std::collections::BTreeMap;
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
    Row(RowRule),
    /// The sidecar rule that follows the file's subject.
    SidecarFollowingSubject,
    /// The folder a move already wrote,
    /// where the file stands.
    FolderTheMoveAlreadyWrote,
}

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

impl std::error::Error for PlacementError {}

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

/// Each source folder's files as the pending per-folder reader answers them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { own: ReadonlyMap<string, readonly SourceFile[]>; below: ReadonlyMap<string, readonly SourceFile[]> };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlacementFolderFiles {
    /// Each folder's own files,
    /// keyed by its path under `src`.
    pub own: BTreeMap<String, Vec<SourceFile>>,
    /// Each folder's own files and every file below it,
    /// keyed by its path under `src`.
    pub below: BTreeMap<String, Vec<SourceFile>>,
}

//! What:
//!     The small record types shared by the report steps:
//!     one current passage,
//!     one scored pair,
//!     one group and what the report says beside the groups.
//! Why:
//!     Scanning,
//!     scoring,
//!     grouping and printing pass these records to each other
//!     without importing one another's work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportModel.ts
//! type ReportPassage = { path: string; startLine: number; text: string; textSha256: Uint8Array };
//! ```

/// What:
///     One listed passage with its current path,
///     first source line,
///     text and text hash.
/// Why:
///     The report prints the path and line,
///     groups by the passage's identity and hashes its path and text into the group identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportPassage = { path: string; startLine: number; text: string; textSha256: Uint8Array };
/// ```
pub(crate) struct ReportPassage {
    /// Repository-relative path of the Markdown file that holds the passage.
    pub(crate) path: String,
    /// Inclusive 1-based first source line of the passage.
    pub(crate) start_line: usize,
    /// Passage text with line breaks joined by single spaces.
    pub(crate) text: String,
    /// The 32-byte SHA-256 of the passage text,
    /// which keys its vector and every stored rerank score.
    pub(crate) text_sha256: [u8; 32],
}

/// What:
///     One pair of passages whose deciding score reaches the report threshold.
/// Why:
///     Grouping takes these edges and their scores,
///     and the group keeps the highest score of its edges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScoredPair = { first: number; second: number; score: number };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct ScoredPair {
    /// Index into the scanned passage list of the lower passage.
    pub(crate) first: usize,
    /// Index into the scanned passage list of the higher passage.
    pub(crate) second: usize,
    /// The averaged `rerank-2.5` score with the plan's instruction,
    /// or the equal-text score of two passages with the same text.
    pub(crate) score: f64,
}

/// What:
///     One connected group of passages that say the same thing,
///     with its identifier and ranking facts.
/// Why:
///     The report prints one group at a time and dismisses groups by their identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportGroup = { id: string; score: number; folderDistance: number; passages: number[] };
/// ```
pub(crate) struct ReportGroup {
    /// Twelve lowercase hexadecimal digits hashed from the group's paths and texts.
    pub(crate) id: String,
    /// The highest pair score inside the group.
    pub(crate) score: f64,
    /// The largest folder-tree distance between two passages' files in the group.
    pub(crate) folder_distance: usize,
    /// Passage indexes of the group,
    /// sorted by path and source line.
    pub(crate) passages: Vec<usize>,
}

/// What:
///     What the report tells a reader beside the groups themselves.
/// Why:
///     Hidden groups,
///     stale dismissals and passages without a score all change how the list must be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportNotes = { dismissed: number; unmatched: string[]; passagesNotScored: number; pairsNotScored: number };
/// ```
pub(crate) struct ReportNotes {
    /// How many groups are left out because the file of dismissals names them.
    pub(crate) dismissed: usize,
    /// Dismissed identifiers that belong to no group any more.
    pub(crate) unmatched: Vec<String>,
    /// The passages `score` has not compared yet.
    pub(crate) passages_not_scored: usize,
    /// The pairs of texts that wait for the second model.
    pub(crate) pairs_not_scored: usize,
}

//! What:
//!     The small record types shared by the report steps:
//!     one current place,
//!     one scored pair,
//!     one group and what the report says beside the groups.
//! Why:
//!     Scanning,
//!     scoring,
//!     grouping and printing pass these records to each other without importing one another's work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportModel.ts
//! type ReportPlace = { path: string; startLine: number; text: string; textSha256: Uint8Array };
//! ```

/// What:
///     One listed place with its current path,
///     first source line,
///     text and text hash.
/// Why:
///     The report prints the path and line,
///     groups by the place's identity and hashes its path and text into the group identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportPlace = { path: string; startLine: number; text: string; textSha256: Uint8Array };
/// ```
pub(crate) struct ReportPlace {
    /// Repository-relative path of the Markdown file that holds the place.
    pub(crate) path: String,
    /// Inclusive 1-based first source line of the place's first paragraph.
    pub(crate) start_line: usize,
    /// Place text with its paragraphs joined by line breaks.
    pub(crate) text: String,
    /// The 32-byte SHA-256 of the place text,
    /// which keys its vector and every stored rerank score.
    pub(crate) text_sha256: [u8; 32],
}

/// What:
///     The heading titles and paragraph starting lines the report prints for one place.
/// Why:
///     The shared `ReportPlace` record is also built by the check command without these fields,
///     so the report keeps the display details in this sibling record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceDetail = { titles: string; paragraphFirstLines: number[] };
/// ```
pub(crate) struct PlaceDetail {
    /// The heading titles from the outermost heading down to this place's heading,
    /// joined by ` > `,
    /// or `(top)` above the first heading.
    pub(crate) titles: String,
    /// The 1-based first source line of each paragraph that makes up the place.
    pub(crate) paragraph_first_lines: Vec<usize>,
}

/// What:
///     One pair of places whose deciding score reaches the report threshold.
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
    /// Index into the scanned place list of the lower place.
    pub(crate) first: usize,
    /// Index into the scanned place list of the higher place.
    pub(crate) second: usize,
    /// The rule's people-facing score between 0 and 1,
    /// or the equal-text score of two places with the same text.
    pub(crate) score: f64,
}

/// What:
///     One connected group of places that say the same thing,
///     with its identifier and ranking facts.
/// Why:
///     The report prints one group at a time and dismisses groups by their identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportGroup = { id: string; score: number; folderDistance: number; places: number[] };
/// ```
pub(crate) struct ReportGroup {
    /// Twelve lowercase hexadecimal digits hashed from the group's paths and texts.
    pub(crate) id: String,
    /// The highest pair score inside the group.
    pub(crate) score: f64,
    /// The largest folder-tree distance between two places' files in the group.
    pub(crate) folder_distance: usize,
    /// Place indexes of the group,
    /// sorted by path and source line.
    pub(crate) places: Vec<usize>,
}

/// What:
///     What the report tells a reader beside the groups themselves.
/// Why:
///     Hidden groups,
///     stale dismissals and places without a score all change how the list must be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportNotes = { dismissed: number; unmatched: string[]; placesNotScored: number; pairsNotScored: number };
/// ```
pub(crate) struct ReportNotes {
    /// How many groups are left out because the file of dismissals names them.
    pub(crate) dismissed: usize,
    /// Dismissed identifiers that belong to no group any more.
    pub(crate) unmatched: Vec<String>,
    /// The places whose answers of the three score steps are missing.
    pub(crate) places_not_scored: usize,
    /// The pairs whose answers of any of the three score steps are missing.
    pub(crate) pairs_not_scored: usize,
}

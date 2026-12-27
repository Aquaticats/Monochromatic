//! What:
//!     The named settings of the `report` command:
//!     the small folder-distance bonus,
//!     the readable place length,
//!     the identifier width and the dismissal file name.
//! Why:
//!     The accepted plan,
//!     the brief and slopo's ideas each name one value,
//!     and tests and code read them from named constants instead of repeating numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportSettings.ts
//! export const FOLDER_DISTANCE_BONUS = 0.001;
//! ```

/// What:
///     The people-facing score of the shared place-rule cut-off,
///     kept crate-private only because the unmodified `check_pairs.rs` still imports this old name.
/// Why:
///     The report now reads the shared cut-off through `PLACE_RULE_SHOW_CUTOFF`,
///     while the check command's concurrent writer removes its use of this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPORT_THRESHOLD = PLACE_RULE_SHOW_CUTOFF.peopleScore;
/// ```
pub(crate) const REPORT_THRESHOLD: f64 = crate::place_rule::PLACE_RULE_SHOW_CUTOFF.people_score;

/// What:
///     The score added for each folder step between two files of a group.
/// Why:
///     The accepted plan's step 6 takes slopo's idea that copies lying far apart rank higher;
///     the bonus stays small so it only breaks nearly equal scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_DISTANCE_BONUS = 0.001;
/// ```
pub const FOLDER_DISTANCE_BONUS: f64 = 0.001;

/// What:
///     The most characters of one place that the plain-text report shows.
/// Why:
///     The brief suggests showing 300 characters for a person,
///     long enough to know the place and short enough to read a line at a time;
///     `--json` keeps the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPORT_PASSAGE_TEXT_CHARS = 300;
/// ```
pub const REPORT_PASSAGE_TEXT_CHARS: usize = 300;

/// What:
///     How many hexadecimal digits a group identifier carries.
/// Why:
///     The brief suggests twelve digits as slopo uses,
///     enough to tell groups apart while staying short enough to type in the dismissal file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP_ID_HEX_DIGITS = 12;
/// ```
pub const GROUP_ID_HEX_DIGITS: usize = 12;

/// What:
///     How many groups the report prints when neither `--all` nor `--limit` is given.
/// Why:
///     The brief asks the plain report to start with the twenty highest groups
///     and then say how many more there are and how to see them,
///     because the first real run of the repository is expected to find thousands of groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REPORT_LIMIT = 20;
/// ```
pub const DEFAULT_REPORT_LIMIT: usize = 20;

/// What:
///     The file at the repository root where a person dismisses groups.
/// Why:
///     Every command message and the ignore reader name this one relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IGNORE_FILE_NAME = 'duplicate-prose.ignore.txt';
/// ```
pub const IGNORE_FILE_NAME: &str = "duplicate-prose.ignore.txt";

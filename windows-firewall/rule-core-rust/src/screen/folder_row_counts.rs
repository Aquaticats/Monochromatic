//! What:
//!     The numbers behind a folder in the list of decisions.
//! Why:
//!     A decision about a folder can hold for hundreds of programs.
//!     Their names would fill the screen,
//!     and the numbers say how far the decision reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function folderSummaryText(summary: FolderSummary): string
//! ```

/// What:
///     `crate::screen::text::format_plural` writes a number with the word for one or for several.
/// Why:
///     A folder with a single program says "1 program".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural } from './text.ts';
/// ```
use crate::screen::text::format_plural;
/// What:
///     `crate::screen::values::FolderSummary` holds the three numbers.
/// Why:
///     The command counts them,
///     and this file only puts them into words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderSummary } from './values.ts';
/// ```
use crate::screen::values::FolderSummary;

/// What:
///     `folder_summary_text` writes how many programs a folder has,
///     how many of them follow their own decision and how many are new today.
///     A number that is zero is left out.
/// Why:
///     A folder row says `267 programs, 1 new today` so the person sees how much the rule covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderSummaryText(summary: FolderSummary): string
/// ```
pub(crate) fn folder_summary_text(summary: &FolderSummary) -> String {
    let mut text: String = format_plural(summary.program_count, "program", "programs");
    if summary.with_own_decision > 0 {
        let whose: &str = if summary.with_own_decision == 1 {
            "its"
        } else {
            "their"
        };
        text.push_str(&format!(
            ", {} with {whose} own decision",
            summary.with_own_decision
        ));
    }
    if summary.new_today > 0 {
        text.push_str(&format!(", {} new today", summary.new_today));
    }
    return text;
}

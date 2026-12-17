//! What:
//!  The diagnostic line that says why a drawn member was refused.
//! Why:
//!  A tree was the wrapper's own cache,
//!  so a person can neither cause nor fix the refusal,
//!  and the commit that would have taken it takes the pool or the creation instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noteRefusal(path, reason); // one debug line
//! ```

/// What:
///  Says in the diagnostic log why a drawn member was refused,
///  and nothing on the terminal.
/// Why:
///   The tree was the wrapper's own cache,
///  so a person can neither cause nor fix the refusal,
///  and the commit that would have taken it takes the pool or the creation instead
///  (`shadow_pool.rs`,
///  `note_refusal`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteRefusal(path, reason); // one debug line
/// ```
pub(super) fn note_refusal(
    drawn: &Path,
    reason: &str,
) {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "shadowDrawn",
        format!("refused the drawn shadow {}: {reason}", drawn.display()).as_str(),
    );
}

/// Paths the diagnostic line names.
use std::path::Path;

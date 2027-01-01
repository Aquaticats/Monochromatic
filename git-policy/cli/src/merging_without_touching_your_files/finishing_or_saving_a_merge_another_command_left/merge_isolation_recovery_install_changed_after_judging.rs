//! What:
//!  The refusal for a merge whose files changed after it judged them.
//! Why:
//!  Nothing of the merge is written when a file it would write moved after the judgement,
//!  and the line tells the person what to save and that a later command finishes the merge.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! `A merge in ${root} was interrupted, and these files changed after this command judged them: ${paths}. ...`
//! ```

/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The refusal for a merge whose files changed after it judged them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `A merge in ${root} was interrupted, and these files changed after this command judged them: ${paths}. ...`
/// ```
pub(crate) fn changed_after_judging(
    root: &Path,
    paths: &[String],
) -> RecoveryError {
    return RecoveryError(format!(
        "A merge in {} was interrupted while Git updated these files, and they changed after this command judged them: {}. \
         Nothing was changed by this command and the merge is still unfinished; writing the merge over them would have \
         discarded that edit. Save those edits elsewhere, restore the files with `git restore --no-enforce-worktree -- <path>`, then run any git \
         command again so recovery can finish the merge.",
        root.display(),
        paths.join(", ")
    ));
}

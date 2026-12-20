//! What:
//!  Wait for the merge another command left open in this checkout,
//!  before a command this wrapper does not complete goes to Git unchanged.
//! Why:
//!   Native Git refuses every merge of a checkout that holds unmerged files,
//!  so without this wait such a command ends at once on that refusal however soon the open merge ends (issue 6908).
//!   The owner chose the wait on 2026-12-04,
//!   and the record is
//!   `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!   section "A merge typed with an option the wrapper passes to Git waits for the open merge first".
//!   Nothing of such a command is saved,
//!   and the lines of its wait say so;
//!   a line that makes no merge of its own,
//!   which is a command on the open merge or a help request,
//!   does not wait for one.
//!  The commands of a round that calls this are in `merge_isolation_round.rs`,
//!  which is at its code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function waitBeforeAForwardedCommand(region, session, gitDir) { if (runsNoMergeOfItsOwn(region)) return; wait({ what: forwarded(theCommandAsTyped(region)) }); }
//! ```

/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The merge another command left open in this checkout,
/// and the bounded wait for it.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_open_merge::the_forwarded_command_that_outlasted_its_wait;
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    runs_no_merge_of_its_own,
    the_command_as_typed,
};
/// Owned operating-system text (sibling `&OsStr` borrows it),
/// which a Git start's arguments are.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Wait for the merge another command left open in this checkout,
///  before a command this wrapper does not complete goes to Git unchanged.
/// Why:
///   Native Git refuses every merge of a checkout that holds unmerged files,
///  so without this wait such a command ends at once on that refusal however soon the open merge ends (issue 6908).
///   The owner chose the wait on 2026-12-04,
///   and the record is
///   `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///   section "A merge typed with an option the wrapper passes to Git waits for the open merge first".
///   Nothing of such a command is saved,
///   and the lines of its wait say so;
///   a line that makes no merge of its own,
///   which is a command on the open merge or a help request,
///   does not wait for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitBeforeAForwardedCommand(region, session, gitDir) { if (runsNoMergeOfItsOwn(region)) return; wait({ what: forwarded(theCommandAsTyped(region)) }); }
/// ```
pub(crate) fn wait_before_a_forwarded_command(
    region: &[OsString],
    session: &Session,
    git_dir: &Path,
) {
    if runs_no_merge_of_its_own(region) {
        return;
    }
    // The whole command as the person typed it, which is what the wait's lines name.
    let typed: String = the_command_as_typed(region);
    let _ = the_forwarded_command_that_outlasted_its_wait(typed.as_str(), session, git_dir);
}

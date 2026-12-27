//! What:
//!  The records a settlement reads before it decides anything about a held commit:
//!  the batch's own intent,
//!  the finished record of a batch whose intent is gone,
//!  and whether the branch already holds the commit the batch made.
//! Why:
//!   The intent is the batch's own record of where the branch was and where it goes;
//!  without it nothing is decided about the commit,
//!  and a record that cannot be read is said rather than guessed at.
//!  A kill between the end of a batch and the removal of its record leaves one whose intent is gone,
//!  and the branch says whether the commit is on it:
//!  a comparison that read only the commit the batch started with would say for ever that it ended without landing
//!  (`held_commit_settle_carrying_the_change.rs`).
//!  These reads sit in a file of their own because the settlement was over the limit the repository linter
//!  enforces (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const intent = intentOf(held); // { intent } | { absent: true } | { damaged: true }
//! ```

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    DONE_EXTENSION,
    OPEN_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::{
    Intent,
    parse_intent,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use std::path::{
    Path,
    PathBuf,
};

/// The exit status `git merge-base --is-ancestor` gives when the first commit is not below the second.
const NOT_AN_ANCESTOR: i32 = 1;

/// What:
///  The intent of a held batch,
///  `Ok(None)` when it is gone,
///  and the reason when it cannot be read.
/// Why:
///   The intent is the batch's own record of where the branch was and where it goes;
///  without it nothing is decided about the commit,
///  and a record that cannot be read is said rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readIntent(journal, seq) // { intent } | { absent: true } | { damaged: true }
/// ```
pub(crate) fn intent_of(held: &Held) -> Result<Option<Intent>, String> {
    let path: PathBuf = batch_path(held.journal.as_path(), held.seq, OPEN_EXTENSION);
    let Ok(text) = std::fs::read_to_string(path.as_path()) else {
        return Ok(None);
    };
    return match parse_intent(text.as_str()) {
        Some(intent) => Ok(Some(intent)),
        None => Err(format!(
            "the record of the batch at `{}` cannot be read",
            path.display()
        )),
    };
}

/// Whether the commit the branch names is the batch's own or lies above it,
/// so the batch landed and only its index update is owed.
pub(crate) fn landed_below(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    current: &str,
) -> bool {
    let request: GitRequest = GitRequest::new(
        held.repository.as_path(),
        &["merge-base", "--is-ancestor", intent.new.as_str(), current],
    );
    let Ok(output) = run_git(git, &request) else {
        return false;
    };
    if output.succeeded() {
        return true;
    }
    return output.code != Some(NOT_AN_ANCESTOR) && current == intent.new;
}

/// What:
///  The record of the batch this held record belongs to once that batch ended,
///  nothing when no finished record is there.
/// Why:
///   A settlement that carries the batch onto a branch that moved writes the commit it made in the batch's own record
///  before it moves the branch (`carry`),
///  and the finished record is what names that commit after the branch moved.
///  A kill between the finished record and the removal of this one leaves this one naming the commit the batch started
///  with,
///  so the finished record is the only place the commit that landed is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = readIntent(batchPath(journal, seq, 'done'))
/// ```
pub(crate) fn finished_of(held: &Held) -> Option<Intent> {
    return finished_intent_of(held.journal.as_path(), held.seq);
}

/// What:
///  The finished record of batch `seq` in `journal`,
///  nothing when none is there.
/// Why:
///   A held commit behind earlier held batches needs the commit an earlier batch landed after carrying it,
///  which only
///   that batch's finished record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = finishedIntentOf(journal, seq)
/// ```
pub(crate) fn finished_intent_of(
    journal: &Path,
    seq: u64,
) -> Option<Intent> {
    let path: PathBuf = batch_path(journal, seq, DONE_EXTENSION);
    let text: String = std::fs::read_to_string(path.as_path()).ok()?;
    return parse_intent(text.as_str());
}

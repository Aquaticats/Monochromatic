//! What:
//!  The one journal entry a command owes for a line it printed once:
//!  that line as the entry's message,
//!  and the facts the caller states as the entry's fields.
//! Why:
//!  The wrapper is no service:
//!  its standard error is a person's terminal or an agent's capture,
//!  and both are gone when the command ends,
//!  so a line a command printed once is recoverable afterwards only from the journal
//!  (`keeping_a_line_the_wrapper_printed_in_the_journal/client_journal.rs`,
//!  `journalctl --identifier=monochromatic-git-policy-cli`).
//!  A command whose work ends a process has more to lose than a notice:
//!  the project made the account's journal the record of who a forced removal ended
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:108-110`),
//!  so that act's lines go out through this file.
//!  It is one function because the send is the whole of it:
//!  the client is unconnected and non-blocking,
//!  and nothing of a command waits for the journal or fails on it.
//!  It lives here rather than beside the act that first needed it
//!  because a folder of the crate may not take up a new use of another folder
//!  whose two ends already sit in a loop the folder rule tolerates
//!  (`package/git-policy/cli/layout-allow-list/folder-rule.txt`),
//!  and this folder's own use of the client's folder is recorded there already.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheLineInTheJournal(line, fields); // one datagram, and nothing waits for it
//! ```

/// Records one entry under the wrapper's identifier and answers whether the journal took it.
use crate::keeping_a_line_the_wrapper_printed_in_the_journal::client_journal::record_entry;
/// The priority an entry carries,
/// warning for a line the person was shown.
use crate::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;

/// What:
///  Send one printed line as one journal entry of the wrapper's own identifier,
///  with the fields its caller states,
///  and answer whether the journal took it.
/// Why:
///  A line a person was told once has to be findable afterwards,
///  and a caller that reached the journal client itself would take up a use of that client's folder;
///  one call here keeps that use in one place.
///  The answer is for a control and the debug log:
///  neither a command's decision nor its status depends on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheLineInTheJournal(line: string, fields: [string, string][]): boolean {
///   return recordEntry('warning', line, fields);
/// }
/// ```
pub fn keep_the_line_in_the_journal(
    line: &str,
    fields: &[(&str, String)],
) -> bool {
    // What: the one send, whose false answer says an absent, restarting or full journal took none.
    // Why:  the caller may log that answer and may not act on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recordEntry('warning', line, fields);
    // ```
    return record_entry(Priority::Warning, line, fields);
}

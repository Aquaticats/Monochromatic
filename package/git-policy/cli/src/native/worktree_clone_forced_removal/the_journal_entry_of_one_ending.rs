//! What:
//!  The one journal entry a forced removal owes for an ending it made:
//!  the `blocker-ended` line that ending prints as the entry's message,
//!  and every fact that line carries as a field of the entry.
//! Why:
//!  The project's answer is that the account's journal is the record of who a forced removal ended
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:108-110`),
//!  and the design that answer came from put the act in a handler of a root service
//!  while this build's act runs in the wrapper's own process,
//!  so the wrapper's own client sends the entry.
//!  Two acts of one removal build that line,
//!  the one that ends the holders in place before the plan and the one that ends the rest after it,
//!  and both ask this file for the line,
//!  so an ending can no longer leave its line in the report and file nothing.
//!  The one place both would have met is `TheActsJournal::a_blocker_ended` itself
//!  (`the_acts_journal_lines.rs`),
//!  whose file this build may not change,
//!  so the two callers ask this file instead.
//!  A round that ends a unit files its own line here too,
//!  through `file_the_entry_of`,
//!  without a change to this file's shape.
//!  Nothing waits for the journal and nothing fails on it:
//!  an absent journal,
//!  or one restarting or full,
//!  costs a removal that has already ended a process nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theLineAndItsEntry({ dataset, nonce }, { namespace, mountId, pid, started, session, foundBy, signals, result });
//! ```

use crate::foundation::a_line_a_command_printed_once_kept_in_the_journal::keep_the_line_in_the_journal;
use crate::worktree_clone_forced_removal::the_acts_journal_lines::{
    ABlockersEnd,
    TheActsJournal,
};

/// What:
///  The `blocker-ended` line of one ending,
///  and the one journal entry that records the same ending,
///  which is sent before this answers.
/// Why:
///  A caller that prints the line and files nothing leaves the project's record of who a forced removal
///  ended with a hole in it,
///  so the line comes from here and the entry goes out with it;
///  a caller cannot reach one without the other.
///  The entry is what outlives the terminal the report is printed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAndItsEntry(journal: TheActsJournal, ended: ABlockersEnd): string {
///   const line = journal.blockerEnded(ended);
///   fileTheEntryOf(line, theFieldsOfOneEnding(journal, ended));
///   return line;
/// }
/// ```
pub(super) fn the_line_and_its_entry(
    journal: &TheActsJournal<'_>,
    ended: &ABlockersEnd<'_>,
) -> String {
    // What: the line the report prints, which is also the entry's message.
    // Why:  one string for the two places, so a reader finds the same words in both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = journal.blockerEnded(ended);
    // ```
    let line: String = journal.a_blocker_ended(ended);
    // What: the facts of that line, as the entry's own fields.
    // Why:  the entry can then be asked for the process, the namespace or the result by name,
    //       rather than by a reader parsing the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = theFieldsOfOneEnding(journal, ended);
    // ```
    let fields: [(&str, String); 10] = the_fields_of_one_ending(journal, ended);
    // What: the one send, whose answer is thrown away because this removal has already ended the process.
    // Why:  a journal that took none changes no decision the removal still makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fileTheEntryOf(line, fields);
    // ```
    file_the_entry_of(line.as_str(), fields.as_slice());
    // What: the line, as the report prints it and as the child files it.
    // Why:  the caller pushes it where its own report reads from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line;
    // ```
    return line;
}

/// What:
///  Send one of this act's lines as one journal entry of the warning priority,
///  with the fields its caller states.
/// Why:
///  A line whose fact a person has to find afterwards is worth one entry,
///  and every such line of this folder goes out through this one call,
///  so a caller files a line here rather than reaching the journal itself.
///  A round that ends a unit files its `unit-stopped` line through here without touching this file,
///  as `the_acts_journal_lines`'s `a_stopped_unit` builds it.
///  The answer says whether the journal took the entry and never what the removal does,
///  so it is thrown away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileTheEntryOf(line: string, fields: [string, string][]): void {
///   keepTheLineInTheJournal(line, fields);
/// }
/// ```
pub(super) fn file_the_entry_of(
    line: &str,
    fields: &[(&str, String)],
) {
    // What: the one send, whose answer is for a control and the debug log and for no decision here.
    // Why:  nothing in this folder waits for the journal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sent = keepTheLineInTheJournal(line, fields);
    // ```
    let _sent: bool = keep_the_line_in_the_journal(line, fields);
}

/// What:
///  One ending's facts,
///  each under the name a reader asks the journal for,
///  in the order the `blocker-ended` line prints them.
/// Why:
///  The names carry the line's own keys,
///  so a person who read the line and a person who asks the journal reach the same fact,
///  and the values are the ones the line was built from,
///  so the two cannot disagree about who was ended.
/// Gotcha:
///  The mount and the signals are spelled here as `a_blocker_ended` spells them,
///  and that agreement is held by the controls of the two acts that print this line:
///  each reads its entry back from a socket of its own and compares every field with the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFieldsOfOneEnding(journal: TheActsJournal, ended: ABlockersEnd): [string, string][] {
///   return [['CLI_GIT_FORCED_DATASET', journal.dataset], /* … */];
/// }
/// ```
fn the_fields_of_one_ending(
    journal: &TheActsJournal<'_>,
    ended: &ABlockersEnd<'_>,
) -> [(&'static str, String); 10] {
    // What: the mount the copy sat at, in the line's own spelling: the kernel's number, or `none`.
    // Why:  a reader filtering either place for an ending has to find the same fact in both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mount = ended.mountId === undefined ? 'none' : String(ended.mountId);
    // ```
    let mount: String = match ended.mount_id {
        Some(id) => id.to_string(),
        None => String::from("none"),
    };
    // What: the signals one ending was sent, comma-separated and in the order they went, as the line prints them.
    // Why:  a holder that took the ask and a holder that needed the kill are told apart by this one field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signals = ended.signals.join(',');
    // ```
    let mut signals: String = String::with_capacity(8);
    for signal in ended.signals {
        if !signals.is_empty() {
            signals.push(',');
        }
        signals.push_str(signal);
    }
    // What: one field per fact of the line, and the line's own keys as their names.
    // Why:  the entry is the record, so each fact a person may ask about has a name to ask it by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [['CLI_GIT_FORCED_DATASET', journal.dataset], /* … */];
    // ```
    return [
        ("CLI_GIT_FORCED_DATASET", String::from(journal.dataset)),
        ("CLI_GIT_FORCED_NONCE", String::from(journal.nonce.as_str())),
        ("CLI_GIT_FORCED_NAMESPACE", String::from(ended.namespace)),
        ("CLI_GIT_FORCED_MOUNT", mount),
        ("CLI_GIT_FORCED_PID", ended.pid.to_string()),
        ("CLI_GIT_FORCED_STARTED", ended.started.to_string()),
        ("CLI_GIT_FORCED_SESSION", ended.session.to_string()),
        ("CLI_GIT_FORCED_FOUND_BY", String::from(ended.found_by)),
        ("CLI_GIT_FORCED_SIGNALS", signals),
        ("CLI_GIT_FORCED_RESULT", String::from(ended.result.word())),
    ];
}

//! What:
//!  The lines `git monochromatic-git-policy-cli doctor` prints for the owed index records a worktree holds:
//!  one for each record,
//!  saying which index the record owes and whether that index can still be updated here,
//!  and one for each record that cannot be read.
//! Why:
//!  A record of an owed index update is written by a landing,
//!  and the commit service settles it when the update is installed.
//!  Nothing else removes one,
//!  so a record whose index is not this worktree's,
//!  a record left by a checkout that has since moved,
//!  stands for as long as the person leaves it there,
//!  and no command says it exists.
//!  The person who asks what stands on disk is asking `doctor`,
//!  and the answer must name the record,
//!  what it owes,
//!  and that nothing of it was discarded.
//!  These lines are written here,
//!  beside the shape they are read from,
//!  because the report's own folder may not name the folder that holds the record:
//!  a folder that names it joins a loop of three folders,
//!  which the crate's layout forbids (`AGENTS.md`,
//! LYL).
//!  The report that prints them changes nothing:
//!  a record read here stays byte for byte as it was,
//!  because it is the only statement of which index entries its landing left,
//!  and removing it forgets them (`SPEC.md`,
//! "What never discarding a person's data means").
//!  The doctor's exit status never depends on these lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = owedIndexRecordLines(gitDir); // one line per record, one per unreadable record
//! ```

/// The records one Git directory holds,
/// read without removing the remains of a settled obligation and without writing a log line.
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::{
    Owed,
    records_and_unreadable_read_only,
};

/// What:
///  The text `doctor` prints on standard error for the owed index records a worktree's Git directory holds:
///  one line for each record,
///  one line for each record that cannot be read,
///  and nothing at all when there is neither.
///  This commit states the controls and the shape of the report;
///  the lines themselves are written in the commit after it,
///  and the controls named here fail until they are.
/// Why:
///   A worktree that owes nothing says nothing,
///  and a worktree that holds a record of a checkout that has moved is the one this report is for:
///  the record must be named with what it owes and left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const owed of records) text += lineOf(gitDir, owed); for (const [path, why] of unreadable) text += `${PREFIX}the record of an owed index update at ${path} ${why}, so nothing here knows what that landing left.\n`;
/// ```
pub fn owed_index_record_lines(git_dir: &std::path::Path) -> String {
    let (records, unreadable): (Vec<Owed>, Vec<(std::path::PathBuf, String)>) =
        records_and_unreadable_read_only(git_dir);
    let _ = (records, unreadable);
    return String::new();
}

/// The report's lines are read by this folder's controls and by the report that prints them.
#[cfg(test)]
#[path = "owed_index_record_report_tests.rs"]
mod tests;

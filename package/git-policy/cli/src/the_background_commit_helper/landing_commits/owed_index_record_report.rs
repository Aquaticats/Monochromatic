//! What:
//!  The lines `git monochromatic-git-policy-cli doctor` prints for the owed index records a worktree holds:
//!  one for each record,
//!  saying which index the record owes and whether that index can still be updated here,
//!  and one for each record that cannot be read.
//! Why:
//!  A record of an owed index update is written by a landing,
//!  and the commit service settles it when the update is installed,
//!  and when the index it names is gone and its landing is already on the branch.
//!  It settles nothing else and no other program settles one,
//!  so a record whose index file still stands and is not this worktree's,
//!  a record whose branch cannot be read,
//!  and every record a repository's `keepOrphanedOwedIndexRecords` keeps
//!  stand for as long as the person leaves them there,
//!  and no command says they exist.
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
    index_entry_is_absent,
    path_of,
    records_and_unreadable_read_only,
};
/// The prefix every line of the report is written with,
/// which is the command the person typed.
const DOCTOR_PREFIX: &str = "git monochromatic-git-policy-cli doctor: ";

/// The branch a record names,
/// or the one phrase that stands where a record names none.
fn branch_of(owed: &Owed) -> &str {
    if owed.reference.is_empty() {
        return "a branch the record does not name";
    }
    return owed.reference.as_str();
}

/// What:
///  Why nothing in this worktree can update the index a record owes,
///  or the sentence that says this worktree is the one it owes.
/// Why:
///   A record is written under the Git directory it names,
///  so a record whose own Git directory is not the one it stands in came from a checkout that
///  stood elsewhere,
///  and only a commit service running there settles it.
///  A record of this worktree's own Git directory is settled here or nowhere,
///  and which index it names decides whether a command of this worktree can still pay it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingOf(gitDir, owed): string;
/// ```
fn standing_of(
    git_dir: &std::path::Path,
    owed: &Owed,
) -> String {
    if owed.git_dir != git_dir {
        let there: &str = if owed.git_dir.is_dir() {
            "that Git directory is still there"
        } else {
            "that Git directory is not there any more"
        };
        return format!(
            "its landing belongs to the checkout whose Git directory was {}, and {there}, so no index it names is installed here; this worktree's commit service settles the record when its index file is gone and the branch already holds that landing, unless the repository's `keepOrphanedOwedIndexRecords` keeps it",
            owed.git_dir.display()
        );
    }
    let owned_index: std::path::PathBuf = git_dir.join("index");
    if owed.index == owned_index {
        return String::from(
            "the index it owes is this worktree's own, so the next commit records nothing about the paths its landing left, \
and this worktree's commit service settles the record once that index is installed",
        );
    }
    if index_entry_is_absent(owed.index.as_path()) {
        return format!(
            "the index it names, {}, is not there any more, so nothing can install the update it owes; the commit service settles the record once the branch holds the landing it names, unless the repository's `keepOrphanedOwedIndexRecords` keeps it, and until then the record is kept as it is",
            owed.index.display()
        );
    }
    return format!(
        "the index it names, {}, is not this worktree's default index, so only a command that works in that index settles the record",
        owed.index.display()
    );
}

/// What:
///  One line for a record of an owed index update:
///  the batch,
///  the branch and the commits it landed between,
///  whether its index can still be updated here,
///  and the file the record is.
/// Why:
///   The batch and the branch are what a person finds the landing by,
///  and the file is what they open to read the paths it names.
///  The last sentence says what removing it would forget,
///  because a person who meets a record of an old checkout has no other way to learn that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${PREFIX}batch ${owed.seq} still holds the index update of ${branch}, which landed between ${owed.old} and ${owed.new}: ${standing}. The record is ${path}, and removing it forgets which index entries that landing left.\n`;
/// ```
fn line_of(
    git_dir: &std::path::Path,
    owed: &Owed,
) -> String {
    let standing: String = standing_of(git_dir, owed);
    return format!(
        "{DOCTOR_PREFIX}batch {} still holds the index update of {}, which landed between {} and {}: {standing}. \
The record is {}, and removing it forgets which index entries that landing left.\n",
        owed.seq,
        branch_of(owed),
        owed.old,
        owed.new,
        path_of(git_dir, owed.seq).display()
    );
}

/// What:
///  The text `doctor` prints on standard error for the owed index records a worktree's Git directory holds:
///  one line for each record,
///  one line for each record that cannot be read,
///  and nothing at all when there is neither.
/// Why:
///   A worktree that owes nothing says nothing,
///  and a worktree that holds a record of a checkout that has moved is the one this report is for:
///  the record is named with what it owes and left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const owed of records) text += lineOf(gitDir, owed); for (const [path, why] of unreadable) text += `${PREFIX}the record of an owed index update at ${path} ${why}, so nothing here knows what that landing left.\n`;
/// ```
pub fn owed_index_record_lines(git_dir: &std::path::Path) -> String {
    let (records, unreadable): (Vec<Owed>, Vec<(std::path::PathBuf, String)>) =
        records_and_unreadable_read_only(git_dir);
    let mut text: String = String::new();
    for owed in &records {
        text.push_str(line_of(git_dir, owed).as_str());
    }
    for (path, clause) in &unreadable {
        text.push_str(
            format!(
                "{DOCTOR_PREFIX}the record of an owed index update at {} {clause}, so nothing here knows which index entries \
that landing left; the record is kept as it is.\n",
                path.display()
            )
            .as_str(),
        );
    }
    return text;
}

/// The report's lines are read by this folder's controls and by the report that prints them.
#[cfg(test)]
#[path = "owed_index_record_report_tests.rs"]
mod tests;

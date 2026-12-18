//! What:
//! What a record says about a second attempt at the copy it names,
//! and what every record of one standing worktree says together.
//! Why:
//! A copy can end in two ways that cost a later command very differently:
//! a failure while staging costs what the cause costs,
//! and a failure after the stage was whole costs the whole stage again,
//! so the record says which one it was and no command guesses.
//! One worktree can hold a record named after its journal and another named after its claim,
//! and both must be read together,
//! or a record that leaves a second attempt open hides behind one that refuses it;
//! the record a line about the worktree is made from is one whose own answer is the answer the two give together,
//! because a name beginning with a random identifier says nothing about which record was written first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await second_attempt_of(commonDir, destination); // undefined unless a record names the worktree
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::{
    read_unfilled,
    unfilled_names,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::Ended;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::UnfilledCopy;
use std::path::Path;
use std::path::PathBuf;

/// What:
/// Whether a copy that ended is tried again by the next command run in its worktree.
/// Why:
/// Only one cause of an end is the copy's own ceiling,
/// which no later attempt escapes,
/// so the record says which of the two ends this one is:
/// a copy the ceiling stopped is never staged again,
/// and a copy that ended for any other reason is tried again,
/// because the cause is the world's and the person may have mended it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnotherAttempt = 'never' | 'by-the-next-command';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AnotherAttempt {
    /// Nothing tries this copy again.
    Never,
    /// The next command run in the worktree tries the same copy again.
    ByTheNextCommand,
}

/// What:
/// What the records one worktree holds say about a second attempt at its copy,
/// Why:
/// The pass that finishes a copy an interrupted add owes asks one question of the records:
/// may it stage this source for this worktree again;
/// a record the ceiling stopped answers no,
/// a record this release wrote for another cause answers yes,
/// and an earlier release's record answers "not by this release's own path",
/// which is "name it and finish nothing".
/// An earlier release's record standing beside this release's is still that release's answer:
/// it names a copy whose staging stopped for a cause of its own,
/// and no command here stages a source under a record that says nothing finishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecondAttempt = 'stage-it' | 'never' | 'only-if-an-earlier-record-stands';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SecondAttempt {
    /// The records this release wrote name a cause that may have gone:
    /// the next command run in the worktree stages the copy again.
    StageIt,
    /// A record says nothing tries this copy again.
    Never,
    /// Only a record an earlier release wrote stands for this worktree:
    /// it is named,
    /// and nothing of this release finishes the copy it describes.
    NothingOfThisReleaseFinishesIt,
}

/// What:
/// What a copy that failed under this bound says about a second attempt.
/// Why:
/// Both doors a copy fails at ask the same question of the same clock,
/// so one function answers it for the staging step and for the installation,
/// and the two records they write cannot disagree about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = ceiling.reached() ? AnotherAttempt.Never : AnotherAttempt.ByTheNextCommand;
/// ```
pub(crate) fn another_attempt_of(
    ceiling: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling
) -> AnotherAttempt {
    // `if` keeps the two answers on the one fact the clock decides.
    if ceiling.reached() {
        return AnotherAttempt::Never;
    }
    return AnotherAttempt::ByTheNextCommand;
}

/// What:
/// What the records of one standing worktree say about a second attempt,
/// and the record a line about it is made from,
/// or nothing when no record names the worktree.
/// Why:
/// One worktree's copy leaves a record named after its journal and,
/// when the pass that ends a copy another command left settles it,
/// a second named after its claim;
/// both name the worktree,
/// so a caller must read them together rather than take the first the directory lists.
/// The record a line is made from is the earliest of the records that give the answer the records give together,
/// by the moment each record's own file holds,
/// because a record's name begins with a random identifier and says nothing about which was written first;
/// two records whose files hold the same moment are read in record-name order,
/// so one worktree always has one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await second_attempt_of(commonDir, destination); // undefined unless a record names the worktree
/// ```
pub(crate) fn second_attempt_of(
    common_dir: &Path,
    destination: &Path,
) -> Result<Option<(SecondAttempt, UnfilledCopy)>, WorktreeCopyError> {
    let records: Vec<(PathBuf, UnfilledCopy)> = records_of(common_dir, destination)?;
    let Some((answer, chosen)) = answer_and_the_record_a_line_is_made_from(&records) else {
        return Ok(None);
    };
    return Ok(Some((answer, chosen.1.clone())));
}

/// What:
/// What the records of one worktree say together about a second attempt at its copy,
/// and the record a line about it is made from.
/// Why:
/// One copy leaves a record named after its journal and,
/// when the pass that ends a copy another command left settles it,
/// one named after its claim,
/// and the two can answer differently:
/// a staging failure the next command may try again can stand beside a record nothing tries again.
/// The answer is what every later command does,
/// so the record a line is made from must be one whose own answer is that answer,
/// or the line would promise an attempt no command makes or deny one that comes;
/// of the records that give it,
/// the line is made from the earliest written,
/// which is the one the command that first saw that end wrote,
/// and of two that hold one moment the first in record-name order is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = answerAndTheRecordALineIsMadeFrom(records); // undefined when no record names the worktree
/// ```
pub(crate) fn answer_and_the_record_a_line_is_made_from(
    records: &[(PathBuf, UnfilledCopy)]
) -> Option<(SecondAttempt, &(PathBuf, UnfilledCopy))> {
    let answer: SecondAttempt = the_answer_the_records_give_together(records);
    // What: the earliest record whose own answer is that answer, by the moment its file holds.
    // Why: two records that answer alike still give two reasons, and the name of a record is a random identifier: the
    // moment it was written is the one thing on disk that says which of them a command saw first. Two files of one
    // moment keep record-name order, which `min_by_key` keeps as the first of the two.
    let mut chosen: Option<&(PathBuf, UnfilledCopy)> = None;
    let mut chosen_moment: Option<(bool, Option<std::time::SystemTime>)> = None;
    for candidate in records.iter() {
        if answer_of_one_record(&candidate.1) != answer {
            continue;
        }
        let moment = moment_last_when_unknown(
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::written_at(
                candidate.0.as_path(),
            ),
        );
        let earlier = match chosen_moment {
            Some(best) => moment < best,
            None => true,
        };
        if earlier {
            chosen = Some(candidate);
            chosen_moment = Some(moment);
        }
    }
    let Some(chosen) = chosen else {
        return None;
    };
    return Some((answer, chosen));
}

/// What:
/// What the records of one worktree say together about a second attempt,
/// whichever of them a line is made from.
/// Why:
/// A record that says nothing tries the copy again outranks one only the next command tries,
/// which outranks a record an earlier release wrote,
/// and no command may stage a source under a record that says nothing finishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = records.some((record) => record.ended === 'nothing-tries-it-again') ? 'never' : records.some((record) => record.ended === 'the-next-command-tries-it') ? 'stage-it' : 'only-an-earlier-release';
/// ```
fn the_answer_the_records_give_together(records: &[(PathBuf, UnfilledCopy)]) -> SecondAttempt {
    let mut answer: SecondAttempt = SecondAttempt::NothingOfThisReleaseFinishesIt;
    for (_, record) in records {
        // `match` on each record: this release's own answers decide, and a refusal of every attempt is the strongest.
        match record.ended {
            Ended::NothingTriesItAgain => return SecondAttempt::Never,
            Ended::TheNextCommandTriesIt => answer = SecondAttempt::StageIt,
            Ended::AnEarlierReleaseWroteIt => {}
        }
    }
    return answer;
}

/// What:
/// What one record says about a second attempt,
/// on its own.
/// Why:
/// The three answers a record can hold are the three answers a caller acts on,
/// so the choice among records compares them rather than their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = ended === 'nothing-tries-it-again' ? 'never' : ended === 'the-next-command-tries-it' ? 'stage-it' : 'only-an-earlier-release';
/// ```
fn answer_of_one_record(record: &UnfilledCopy) -> SecondAttempt {
    return match record.ended {
        Ended::NothingTriesItAgain => SecondAttempt::Never,
        Ended::TheNextCommandTriesIt => SecondAttempt::StageIt,
        Ended::AnEarlierReleaseWroteIt => SecondAttempt::NothingOfThisReleaseFinishesIt,
    };
}

/// What:
/// A write moment as a key that sorts a moment nobody could read after every moment that was read.
/// Why:
/// A record whose file reports no moment is no proof of being written first,
/// so it stands behind the records whose moment is on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const momentLastWhenUnknown = (moment) => [moment === undefined, moment];
/// ```
fn moment_last_when_unknown(
    moment: Option<std::time::SystemTime>
) -> (bool, Option<std::time::SystemTime>) {
    return (moment.is_none(), moment);
}

/// What:
/// Every record the journal root holds for the one standing worktree at this path,
/// in record-name order,
/// with the file each was read from.
/// Why:
/// A worktree removed and made again at the same path is another object,
/// so the identity the record captured is what decides whether it still describes this worktree;
/// and one copy can leave more than one record,
/// which every caller must see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = (await unfilledNames(root)).map(read).filter((record) => record.destinationIdentity === identityAt(destination));
/// ```
pub(crate) fn records_of(
    common_dir: &Path,
    destination: &Path,
) -> Result<Vec<(PathBuf, UnfilledCopy)>, WorktreeCopyError> {
    // A worktree whose identity cannot be read matches no record: nothing would prove the record still describes it.
    let Some(asked) =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination)
    else {
        return Ok(Vec::new());
    };
    let root: PathBuf = journal_root(common_dir);
    let mut found: Vec<(PathBuf, UnfilledCopy)> = Vec::new();
    for name in unfilled_names(root.as_path())? {
        let path: PathBuf = root.join(name.as_str());
        let Some(copy) = read_unfilled(path.as_path())? else {
            continue;
        };
        if copy.destination_identity == asked {
            found.push((path, copy));
        }
    }
    return Ok(found);
}

/// What:
/// The record of a copy into this worktree that nothing tries again,
/// while the worktree it names still stands,
/// or nothing when no record says that.
/// Why:
/// Such a copy would end the same way again,
/// so no command stages the source for it a second time:
/// the record already names the worktree,
/// what ended the copy,
/// and the way that loses nothing,
/// and one line about it is all a later command owes the person.
/// A record a kill cut off is not one of these,
/// and neither is one this release wrote for a cause that may have gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await endedCopyOf(commonDir, destination); // undefined unless a record for that worktree says nothing tries it again
/// ```
pub(crate) fn ended_copy_of(
    common_dir: &Path,
    destination: &Path,
) -> Result<Option<UnfilledCopy>, WorktreeCopyError> {
    // `match` on the two answers: only the one that refuses every second attempt names the worktree here.
    return match second_attempt_of(common_dir, destination)? {
        Some((SecondAttempt::Never, record)) => Ok(Some(record)),
        Some(_) | None => Ok(None),
    };
}

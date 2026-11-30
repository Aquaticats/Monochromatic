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
//! or a record that leaves a second attempt open hides behind one that refuses it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await second_attempt_of(commonDir, destination); // undefined unless a record names the worktree
//! ```

use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_copy_journal::journal_root;
use crate::worktree_copy_unfilled_record_reading::UnfilledCopy;
use crate::worktree_copy_unfilled_record_reading::read_unfilled;
use crate::worktree_copy_unfilled_record_reading::unfilled_names;
use crate::worktree_copy_unfilled_record_words::Ended;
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
    ceiling: &crate::worktree_copy_ceiling::CopyCeiling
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
/// The record a line is made from is the earliest,
/// because that is the one the command that first saw the end wrote.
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
    let Some((_, first)) = records.first() else {
        return Ok(None);
    };
    // What: the answer the records give together.
    // Why: any record that says nothing tries it again is enough, and a record an earlier release wrote is the weakest
    // answer, which gives way to either of this release's own.
    let mut answer: SecondAttempt = SecondAttempt::NothingOfThisReleaseFinishesIt;
    for (_, record) in &records {
        // `match` on each record: this release's own answers decide, and the earliest of them wins over an older one.
        match record.ended {
            Ended::NothingTriesItAgain => return Ok(Some((SecondAttempt::Never, first.clone()))),
            Ended::TheNextCommandTriesIt => answer = SecondAttempt::StageIt,
            Ended::AnEarlierReleaseWroteIt => {}
        }
    }
    return Ok(Some((answer, first.clone())));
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
    let Some(asked) = crate::worktree_add_binding::path_identity(destination) else {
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

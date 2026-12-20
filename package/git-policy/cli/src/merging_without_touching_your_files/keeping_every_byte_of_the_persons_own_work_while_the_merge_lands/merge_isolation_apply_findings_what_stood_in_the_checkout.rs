//! What:
//!  What stood in this checkout against a merge's write,
//!  and the lines for a merge whose save could not be kept or recorded:
//!  another program's index lock,
//!  the daily update's run lock,
//!  or a merge another command left open.
//! Why:
//!   A line naming what held the checkout must name the right file and the right way to end it;
//!  the index lock's removal is not the daily update's,
//!  and an open merge is neither lock.
//!  The saved-merge lines these lines serve are in `merge_isolation_apply_findings.rs`,
//!  which holds the bytes and the reasons a merge is saved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = aMergeThatCouldNotBeKept(reference, held, bytes);
//! ```

/// The merge another command left open in this checkout,
/// which a line names instead of a lock.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The sentence that names the open merge,
/// its `MERGE_HEAD` and its unmerged paths.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_open_merge_words::the_merge_that_is_open;
/// What the files the merge changes hold and where the person's own bytes are,
/// as the settle read it.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::BytesAfterAFailedMerge;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  What stood in this checkout against a merge's write:
///  another program's index lock,
///  the daily update's run lock,
///  or a merge another command left open.
/// Why:
///  A line naming what held the checkout must name the right file and the right way to end it;
///  the index lock's removal is not the daily update's,
///  and an open merge is neither lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatStoodInTheCheckout = { kind: 'index-lock'; lock: string } | { kind: 'daily-update-run-lock'; lock: string; pid: number } | { kind: 'open-merge'; open: AnOpenMerge };
/// ```
pub(crate) enum WhatStoodInTheCheckout<'a> {
    /// Another program holds Git's index lock at this path.
    TheIndexLock(&'a Path),
    /// The daily update holds its run lock at this path,
    /// naming this live process number.
    TheDailyUpdateRunLock {
        /// The path of the daily update's run lock.
        lock: &'a Path,
        /// The live process number the lock names.
        pid: u64,
    },
    /// A merge another command left open in this checkout has not concluded.
    AnOpenMerge(&'a AnOpenMerge),
}

/// What:
///  The clause a line opens with,
///  naming what stood in this checkout.
/// Why:
///  The three are different things to end,
///  and a line that named the index lock for each sent a person to remove a lock that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatStoodInTheWay = (held) => held.kind === 'open-merge' ? `${theMergeThatIsOpen(held.open)} has not concluded` : held.kind === 'daily-update-run-lock' ? `the daily update holds this repository's run lock (${held.lock}, process ${held.pid})` : `another program holds this repository's index (${held.lock})`;
/// ```
fn what_stood_in_the_way(held: &WhatStoodInTheCheckout<'_>) -> String {
    return match held {
        WhatStoodInTheCheckout::TheIndexLock(lock) => format!(
            "another program holds this repository's index ({})",
            lock.display()
        ),
        WhatStoodInTheCheckout::TheDailyUpdateRunLock {
            lock,
            pid,
        } => format!(
            "the daily update holds this repository's run lock ({}, process {pid})",
            lock.display()
        ),
        WhatStoodInTheCheckout::AnOpenMerge(merge) => {
            format!("{} has not concluded", the_merge_that_is_open(merge))
        }
    };
}

/// What:
///  The clause that says when the next command can put the person's own bytes back.
/// Why:
///  The bytes wait for whatever stood in the checkout:
///  the lock's release,
///  the daily update's lock release,
///  or the open merge's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whenTheBytesComeBack = (held) => held.kind === 'open-merge' ? 'once that merge has ended' : held.kind === 'daily-update-run-lock' ? 'once the daily update releases its lock' : 'once that lock is free';
/// ```
fn when_the_bytes_come_back(held: &WhatStoodInTheCheckout<'_>) -> &'static str {
    return match held {
        WhatStoodInTheCheckout::TheIndexLock(_) => "once that lock is free",
        WhatStoodInTheCheckout::TheDailyUpdateRunLock {
            ..
        } => "once the daily update releases its lock",
        WhatStoodInTheCheckout::AnOpenMerge(_) => "once that merge has ended",
    };
}

/// What:
///  The sentence that says how a person ends what stood in the checkout.
/// Why:
///  A lock is cleared by removing the file and an open merge by concluding or aborting it,
///  and neither instruction works for the other state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const howAPersonEndsIt = (held) => held.kind === 'open-merge' ? 'Finish that merge with `git merge --continue` or `git commit`, or drop it with `git merge --abort`.' : held.kind === 'daily-update-run-lock' ? 'The daily update removes its lock when its run ends; if no daily update process is running, its lock was left behind and removing it lets a command run.' : 'If no program is using this repository, removing that lock lets a command run.';
/// ```
fn how_a_person_ends_it(held: &WhatStoodInTheCheckout<'_>) -> &'static str {
    return match held {
        WhatStoodInTheCheckout::TheIndexLock(_) => {
            "If no program is using this repository, removing that lock lets a command run."
        }
        WhatStoodInTheCheckout::TheDailyUpdateRunLock {
            ..
        } => {
            "The daily update removes its lock when its run ends; if no daily update process is running, its lock was left behind and removing it lets a command run."
        }
        WhatStoodInTheCheckout::AnOpenMerge(_) => {
            "Finish that merge with `git merge --continue` or `git commit`, or drop it with `git merge --abort`."
        }
    };
}

/// What:
///  The line for a merge that is not saved because its commit could not be kept on a side ref.
/// Why:
///   Without that name a collection can drop the commit,
/// so nothing is promised for a later finish;
/// the branch has not moved,
/// nothing of the merge is in the checkout,
/// the person's own bytes are kept on the capture's ref,
/// and the next command puts them back,
/// which is what the line says instead of claiming nothing changed.
///  It names what held the checkout,
///  a lock or the merge another command left open,
/// because the two are different things to end,
///  and neither part of the save stands in this ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ...`
/// ```
pub(crate) fn a_merge_that_could_not_be_kept(
    reference: &str,
    held: &WhatStoodInTheCheckout<'_>,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {stood}, and this merge is not saved for a later command: no side \
         reference keeps its commit and no record finishes it later. The branch has not moved and nothing of the merge is in the \
         checkout. {where} The next git command in this worktree puts your own bytes back {waits_for}, and the merge is yours to \
         run again then: `git merge {operand_reference}`. {ending}\n",
        stood = what_stood_in_the_way(held),
        where = bytes.where_your_bytes_are(),
        waits_for = when_the_bytes_come_back(held),
        ending = how_a_person_ends_it(held),
        operand_reference = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(reference.as_bytes())
    );
}

/// What:
///  The line for a merge whose save could not be recorded,
/// with its commit already kept on a side ref.
/// Why:
///   The ref names the commit and nothing removes it,
/// so the person is told how to land the merge with it or to drop it,
/// and the next command puts their own bytes back from the record this command kept.
///  It names what held the checkout,
///  a lock or the merge another command left open,
///  so no line offers the removal of a lock that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ...`
/// ```
pub(crate) fn a_merge_whose_save_could_not_be_recorded(
    reference: &str,
    held: &WhatStoodInTheCheckout<'_>,
    side_ref: &str,
    merge_oid: &str,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {stood}, and the record that would finish this merge later could not be \
         written. The branch has not moved and nothing of the merge is in the checkout. \
         {where} Its commit is kept on {side_ref}, which nothing removes: `git merge {merge_oid}` lands it {waits_for}, or \
         `git update-ref -d {operand_side_ref}` drops it once you have decided. The next git command in this worktree puts your own bytes back. \
         {ending}\n",
        stood = what_stood_in_the_way(held),
        where = bytes.where_your_bytes_are(),
        waits_for = when_the_bytes_come_back(held),
        ending = how_a_person_ends_it(held),
        operand_side_ref = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(side_ref.as_bytes())
    );
}

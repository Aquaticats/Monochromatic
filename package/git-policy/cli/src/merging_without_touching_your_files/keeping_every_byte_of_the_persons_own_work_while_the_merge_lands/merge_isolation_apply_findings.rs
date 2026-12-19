//! What:
//!  The words an isolated merge prints when it could not be finished now:
//!  a merge saved on a side ref because another program holds the index,
//!  one that could not be saved at all,
//!  and the carry back that stopped.
//! Why:
//!   Each ending keeps the merge made and the branch where it is,
//!  so the person reads where their work is and what finishes it;
//!  the merge that prints them is `merge_isolation_apply.rs`,
//!  which is at its code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stderr.write(aDeferredSaveFinding(reference, lock, sideRef, heldFor));
//! ```

/// The merge another command left open in this checkout,
/// which a saved merge's own line names.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;
/// The sentence that names the open merge,
/// its `MERGE_HEAD` and its unmerged paths.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_open_merge_words::the_merge_that_is_open;
use std::path::Path;
use std::time::Duration;

/// What:
///  What the files the merge changes hold and where the person's own bytes are,
///  as the settle read it.
/// Why:
///   A lock can stop a merge before the clear wrote anything,
/// after the clear wrote the branch's content over the person's own bytes,
/// or after Git wrote the merge's own files.
///  The sentence that says where their bytes are is built from the reading,
/// so no ending promises a checkout the command did not leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BytesAfterAFailedMerge = { thePathsWereCleared: boolean; keptOn?: string };
/// ```
pub(crate) struct BytesAfterAFailedMerge<'a> {
    /// The clear put the paths the merge changes back to the branch's content.
    pub(crate) the_paths_were_cleared: bool,
    /// The ref the person's own bytes are kept on,
    /// or nothing when this merge captured none.
    pub(crate) kept_on: Option<&'a str>,
}

impl BytesAfterAFailedMerge<'_> {
    /// The sentence that says what the files hold and where the person's bytes are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const where = (bytes) => bytes.thePathsWereCleared ? `the files hold the branch's content; your bytes are on ${kept}` : `every byte is on ${kept}`;
    /// ```
    fn where_your_bytes_are(&self) -> String {
        return match (self.the_paths_were_cleared, self.kept_on) {
            (true, Some(kept)) => {
                format!(
                    "The files this merge changes hold the branch's content where your own bytes were; those bytes are kept on {kept}."
                )
            }
            (true, None) => String::from("The files this merge changes hold the branch's content."),
            (false, Some(kept)) => {
                format!("Every byte the files held before this command is kept on {kept}.")
            }
            (false, None) => String::from("This merge wrote nothing to your files."),
        };
    }
}

/// What:
///  The sentence that says what a lock left in the way and how a command found it.
/// Why:
///   A merge that gave up waiting and one that never waited read differently to a person,
/// and only the first may say it waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyTheMergeIsSaved = { kind: 'the-wait-ended'; waited: Duration } | { kind: 'not-the-commands-to-clear' } | { kind: 'another-program-holds-it'; holder: string } | { kind: 'another-program-took-it' } | { kind: 'the-daily-update-holds-its-run-lock'; pid: number } | { kind: 'the-lock-stopped-the-settle' };
/// ```
#[derive(Clone, Debug)]
pub(crate) enum WhyTheMergeIsSaved {
    /// The wait reached its ceiling with the lock still held.
    TheWaitEnded(Duration),
    /// The lock stayed where it was through this command's removal,
    /// which only a lock this command may not clear does.
    NotTheCommandsToClear,
    /// Another program's command holds the lock,
    /// and the merge did not wait for it.
    AnotherProgramHoldsIt(String),
    /// Another program took the lock after this merge looked,
    /// so nothing of the clear was written.
    AnotherProgramTookIt,
    /// Another program took the lock after this merge looked,
    /// and it stopped both Git's own update of the checkout and the putting back of the person's own bytes.
    TheLockStoppedTheSettle,
    /// The daily update holds its run lock in this checkout,
    /// with this live process number,
    /// and the merge did not wait for it.
    TheDailyUpdateHoldsItsRunLock(u64),
}

impl WhyTheMergeIsSaved {
    /// The clause that says what the lock did,
    /// for the line that names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const blocked = (why) => ...;
    /// ```
    fn blocked(&self) -> String {
        return match self {
            WhyTheMergeIsSaved::TheWaitEnded(waited) => {
                format!("did not let go within {} seconds", waited.as_secs())
            }
            WhyTheMergeIsSaved::NotTheCommandsToClear => {
                String::from("is not one this command may clear")
            }
            // The merge is not made to wait for another program's command, which is the owner's rule, so the line must not read
            //  as one that waited.
            WhyTheMergeIsSaved::AnotherProgramHoldsIt(holder) => {
                format!("is held by {holder} and this merge does not wait for it")
            }
            WhyTheMergeIsSaved::AnotherProgramTookIt => {
                String::from("was taken by another program in the instant before this merge wrote")
            }
            WhyTheMergeIsSaved::TheLockStoppedTheSettle => String::from(
                "was taken by another program after this merge looked, and it stopped both Git's own update of the checkout and the putting back of your own bytes",
            ),
            // This variant's line is `a_deferred_save_behind_the_daily_update`, which names the run lock and its holder itself.
            WhyTheMergeIsSaved::TheDailyUpdateHoldsItsRunLock(_pid) => {
                String::from("is held by the daily update and this merge does not wait for it")
            }
        };
    }
}

/// What:
///  The line for a merge that is saved on a side ref because another program holds the index.
/// Why:
///   The command exits 0 and the branch has not moved,
/// so the person must be told where the merge is,
/// what finishes it,
/// what the checkout holds meanwhile,
/// where their own bytes are when a lock stopped the putting back of them,
/// and how to clear a lock no program uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ...`
/// ```
pub(crate) fn a_deferred_save_finding(
    reference: &str,
    lock: &Path,
    side_ref: &str,
    why: &WhyTheMergeIsSaved,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: another program holds this repository's index ({lock}) and {blocked}, so the \
         merge is saved on {side_ref} and this command exits 0. The branch has not moved and nothing of the merge is in the checkout. \
         {where} The next git command in this worktree finishes the checkout once that lock is free. If no program is using this \
         repository, the lock was left by a program that was killed, and removing it lets a command run.\n",
        blocked = why.blocked(),
        where = bytes.where_your_bytes_are(),
        lock = lock.display()
    );
}

/// What:
///  The line for a merge that is saved on a side ref because the daily update holds its run lock.
/// Why:
///   The command exits 0 and the branch has not moved,
///  so the person must be told that the update,
///  not the index lock,
///  held the checkout,
///  where the merge is,
///  what finishes it once the update releases the lock,
///  what the checkout holds meanwhile,
///  and how a stale update lock is cleared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: the daily update holds this repository's run lock ...`
/// ```
pub(crate) fn a_deferred_save_behind_the_daily_update(
    reference: &str,
    lock: &Path,
    side_ref: &str,
    pid: u64,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: the daily update holds this repository's run lock ({lock}, process {pid}), and \
         this merge does not wait for it, so the merge is saved on {side_ref} and this command exits 0. The branch has not moved and \
         nothing of the merge is in the checkout. {where} The next git command in this worktree finishes the checkout once the daily \
         update has released that lock; a saved merge is not installed while that lock lives. The daily update removes its lock when \
         its run ends; if no daily update process is running, its lock was left behind and removing it lets a command run.\n",
        where = bytes.where_your_bytes_are(),
        lock = lock.display()
    );
}

/// What:
///  The line for a merge that is saved on a side ref because another merge is installing in the same worktree.
/// Why:
///   The command exits 0 and nothing of the checkout changed,
/// so the person must be told where the merge is,
/// what finishes it,
///  and that nothing of theirs was touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: another merge is installing ...`
/// ```
pub(crate) fn a_deferred_save_behind_a_merge(
    reference: &str,
    holder_pid: i64,
    side_ref: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: another merge is installing its result in this worktree (process {holder_pid}), and one merge installs in a worktree at a time, so this merge is saved on {side_ref} and this command exits 0. Nothing of this merge is in the checkout and nothing of yours was changed. The next git command in this worktree finishes it where the branch has not moved; where the branch moved, that command merges the branch you typed again on the head the other merge made if it can, and keeps this merge on {side_ref} and names it if it cannot.\n"
    );
}

/// What:
///  The line for a merge that could not be saved because another merge is installing in the same worktree.
/// Why:
///   A save that could not be made is refused with its reason and what still stands,
///  so the person learns why nothing was written and that nothing of theirs changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: another merge is installing ... could not be saved ...`
/// ```
pub(crate) fn a_merge_behind_an_install_that_could_not_be_saved(
    reference: &str,
    holder_pid: i64,
    guard_path: &Path,
    detail: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: another merge is installing its result in this worktree (process {holder_pid}, {}), and this merge could not be saved for a later finish: {detail}. Nothing of this merge is in the checkout and nothing of yours was changed.\n",
        guard_path.display()
    );
}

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
///  The line for a merge that is saved on a side ref because a merge another command left open in this checkout has not
///  concluded.
/// Why:
///   The command exits 0 and the branch has not moved,
/// so the person must be told that the merge is held,
/// what holds it,
/// where the merge is,
/// what the checkout holds meanwhile,
/// and what finishes it:
/// the next git command here lands it once that merge is aborted,
/// and merges the branch that was typed again on the head the open one concluded at,
/// keeping the saved merge on its side reference,
/// named,
/// wherever that merge cannot be made again,
/// which is the behaviour the owner's answer gives a merge that meets a lock another program holds
/// (`SPEC.md`,
/// "Merges and commits never fail").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ...`
/// ```
pub(crate) fn a_save_behind_an_open_merge(
    reference: &str,
    side_ref: &str,
    open: &AnOpenMerge,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {held} has not concluded, so this merge is saved on {side_ref} and this \
         command exits 0. The branch has not moved and nothing of this merge is in the checkout. {where} The next git command in \
         this worktree lands this merge and the side reference goes if that merge is aborted. If that merge is concluded, the next \
         git command here merges the branch you typed again on the head it made, and the side reference goes where that merge can \
         be made again; where it cannot (what you typed would conflict there, names nothing any more, or is already in the head it \
         made, would only fast-forward, your own bytes stand at a path it writes, the saved commit is signed or cannot be read, or \
         another program holds the index; or another reason the command finds), it keeps this merge on {side_ref} and names that \
         reference.\n",
        held = the_merge_that_is_open(open),
        where = bytes.where_your_bytes_are()
    );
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

/// What:
///  The line for a merge whose branch moved while it was prepared and whose own bytes the lock kept in the capture.
/// Why:
///   That merge cannot be applied as it was saved,
/// so nothing is kept on a side ref;
/// the branch moved,
/// nothing of the merge is in the checkout,
/// and the next command puts the person's bytes back and leaves the merge to them,
/// which the line says instead of claiming the branch has not moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ...`
/// ```
pub(crate) fn a_merge_the_branch_moved_under(
    reference: &str,
    lock: &Path,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: another program holds this repository's index ({lock}), and the branch moved \
         while this merge was prepared, so this merge does not land. Nothing of the merge is in the checkout. {where} The next git \
         command in this worktree puts your own bytes back once that lock is free, and running the merge again is safe: it merges \
         {reference} onto the branch as it is now. If no program is using this repository, removing that lock lets a command run.\n",
        where = bytes.where_your_bytes_are(),
        lock = lock.display()
    );
}

/// What:
///  The line for a merge whose branch moved while it was prepared,
///  so it cannot be saved for a later command either.
/// Why:
///   A save promises that the next command finishes this very merge,
/// and a merge built on a head the branch no longer names can never be finished as it was saved,
/// so saving it would report a merge that never lands (issue 6473);
/// the command refuses instead,
/// with nothing of the merge and nothing of the person's changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ${branch} moved while this merge was prepared, ...`
/// ```
pub(crate) fn a_merge_the_branch_moved_before_its_save(
    reference: &str,
    branch: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {branch} moved while this merge was prepared, so this merge does not \
         land and nothing of the merge is in the checkout. Nothing of yours was changed, and running the merge again is safe: it \
         merges {reference} onto {branch} as it is now.\n"
    );
}

/// What:
///  The same line for a merge whose record a lock kept from being settled,
/// so the next command still has the person's own bytes to put back.
/// Why:
///   The lock that stopped Git's own update stopped the putting back of the person's bytes as well,
/// so the line must say what the files hold and where those bytes are,
/// and must not claim the checkout is as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: ${branch} moved while this merge was prepared, ...`
/// ```
pub(crate) fn a_merge_the_branch_moved_before_its_save_behind_the_lock(
    reference: &str,
    branch: &str,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {branch} moved while this merge was prepared, so this merge does not \
         land. Nothing of the merge is in the checkout. {where} The record of this merge was kept, and the next git command in this \
         worktree puts your own bytes back; running the merge again is safe and merges {reference} onto {branch} as it is now.\n",
        where = bytes.where_your_bytes_are()
    );
}

/// What:
///  The line for a merge that is in the branch while a lock keeps the person's own bytes out of the files.
/// Why:
///   The merge landed,
/// so nothing is left to apply;
/// only the carry waits,
/// and the line says where their bytes are and that the next command carries them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: the merge is in the branch ...`
/// ```
pub(crate) fn a_merge_in_the_branch_whose_carry_waits(
    reference: &str,
    lock: &Path,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: the merge is in the branch, and another program holds this repository's \
         index ({lock}), so your own changes could not be carried into the files yet. {where} The next git command in this worktree \
         carries them into the files once that lock is free. Nothing of yours was removed.\n",
        where = bytes.where_your_bytes_are(),
        lock = lock.display()
    );
}

/// What:
///  The line for a merge whose entries are partly in the checkout while a lock keeps the rest out.
/// Why:
///   Part of the merge is installed and only this record can finish it,
/// so the command exits 0 and says what stands,
/// rather than refusing a checkout it changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: part of the merge is in the checkout ...`
/// ```
pub(crate) fn a_merge_partly_installed_behind_the_lock(
    reference: &str,
    lock: &Path,
    bytes: &BytesAfterAFailedMerge<'_>,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: part of the merge is in the index and the worktree, and another program \
         holds this repository's index ({lock}) so the rest waits. {where} The next git command in this worktree finishes it once that \
         lock is free. Nothing of yours was lost.\n",
        where = bytes.where_your_bytes_are(),
        lock = lock.display()
    );
}

/// What:
///  The line a merge prints when the carry back could not be written now.
/// Why:
///   The merge is made and the branch moved,
/// so the command exits 0;
/// the person's bytes are in the objects the capture names,
/// and the record is kept,
/// so the next command in the worktree carries them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: git merge ${reference}: the merge is made, and your changes could not be carried back (${detail}) ...`
/// ```
pub(crate) fn a_carry_that_stopped(
    reference: &str,
    failure: &CarryFailure,
    capture: &Capture,
) -> String {
    let detail: String = match failure {
        CarryFailure::IndexHeld(lock) => {
            format!("another program holds this repository's index ({lock})")
        }
        CarryFailure::Failed(text) => String::from(text.as_str()),
        CarryFailure::Foreign(path) | CarryFailure::Changed(path) => {
            format!(
                "{} holds something else now",
                String::from_utf8_lossy(path.as_slice())
            )
        }
    };
    let kept: &str = capture
        .reference
        .as_deref()
        .unwrap_or("the record this merge wrote");
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: the merge is made, and your own changes could not be carried back yet because \
         {detail}. They are kept in {kept}, and the next git command in this worktree carries them into the files. Nothing of yours was \
         removed.\n"
    );
}

/// What:
///  The text of a failure a carry or a clear reports.
/// Why:
///   Recovery's refusal takes text,
/// and a failure a person reads names what the step was doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureText = (failure: CarryFailure) => failure.detail;
/// ```
pub(crate) fn failure_text(failure: &CarryFailure) -> String {
    return match failure {
        CarryFailure::IndexHeld(lock) => {
            format!("another program held {lock} until this merge had waited its longest")
        }
        CarryFailure::Failed(detail) => String::from(detail.as_str()),
        CarryFailure::Foreign(path) | CarryFailure::Changed(path) => format!(
            "{} was written after this merge captured it, so the merge was not written over it",
            String::from_utf8_lossy(path.as_slice())
        ),
    };
}

/// What:
///  The line a merge prints when it is finished and a ref its record keeps could not be removed.
/// Why:
///   The merge is made and the person's work is in the checkout,
/// so the command exits `0`;
/// the record stays because it is the only thing that still names that ref,
/// and the next command's recovery removes both,
/// which is what the line promises
/// (`a cross-vendor audit of alpha.12`,
/// "Capture-ref cleanup is never retried after a transient failure").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (record) => `... the record ${record} was kept and the next git command here tries again ...`;
/// ```
pub(crate) fn a_refused_cleanup(record: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge is made, and a ref its record keeps could not be removed yet, so the record {} was \
         kept and the next git command in this worktree tries again. Nothing of yours was removed or left in an object nothing names.\n",
        record.display()
    );
}

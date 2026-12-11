//! What:
//!  The three sentences a removal prints about holders it never ended:
//!  the two a fresh scan still finds the clone held by,
//!  and the one the handler's own read answered when it found a holder before
//!  an ordinary removal's first mount call.
//! Why:
//!  Each names what stands,
//!  that nothing was destroyed,
//!  and the way forward,
//!  and the last says which of the two ways the person's own force count opens.
//!  They live in a file of their own because the stop's own sentences had
//!  reached the crate's line limit,
//!  and the stop asks them from one arm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theHoldersSentence(stop);   // the words of whichever of the two it is
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;

/// What:
///  The sentence of whichever of the two holder stops this is.
/// Why:
///  The stop's own match reaches one arm for both,
///  so the words each prints are chosen here rather than there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theHoldersSentence(stop);
/// ```
pub(super) fn the_holders_sentence(stop: &RemovalStop) -> String {
    return match stop {
        RemovalStop::HoldersSeeTheClone {
            ..
        } => the_holders_see_the_clone(stop),
        _ => the_forced_act_ended_the_holders_first(stop),
    };
}

/// What:
///  The sentence a removal prints when the handler stopped before its first
///  mount call over a holder its scan named,
///  the removal carrying fewer than two forces.
/// Why:
///  The handler files the scan beside its receipt and this sentence is all a
///  person sees of it,
///  so the sentence says what the file holds and the two ways forward:
///  end the holder,
///  or run the removal with the two forces that hand the holders to the forced
///  arm.
///  An ordinary removal ends no holder,
///  so the stop is the clone's own protection and not a fault of the machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theHolderTheHandlerNamed();
/// ```
pub(super) fn the_holder_the_handler_named() -> String {
    return String::from(
        "the handler read every mount namespace before its first mount call and found a holder of the clone, and this removal ends no holder, because fewer than two forces were given. Nothing was destroyed, every snapshot and bookmark stands, and the clone stays at its slot. The scan file the handler filed beside its receipt names every namespace that keeps a copy, the mount point, and the task each was read through, and `doctor` prints the holders it finds. Ways forward: end the process or unit that file names and run the removal again, or run the removal with two forces, which hands the holders a fresh all-namespace scan names to the forced arm, apart from the processes no force count ends: the removal's own command, this account's user manager and the control groups above the command's own unit, and the machine's first process.",
    );
}

/// What:
///  The sentence the scan a smaller force count makes prints.
/// Why:
///  It is the one a removal prints when a fresh scan still sees the clone held
///  and no forced act ran,
///  and it says what stands,
///  that nothing was destroyed,
///  and the command that puts the clone back while the plan records nothing
///  destroyed.
///  It lives here rather than beside the other sentences because the stop's
///  own file had reached the crate's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// the_holders_see_the_clone(stop);
/// ```
pub(super) fn the_holders_see_the_clone(stop: &RemovalStop) -> String {
    let RemovalStop::HoldersSeeTheClone {
        slot,
        holders,
        incomplete,
    } = stop
    else {
        panic!("the_holders_see_the_clone is asked only of its own stop");
    };
    // What: the slot as one shell word, quoted where the sentence becomes a command and nowhere earlier, after the
    //       mark that ends the wrapper's own options before it.
    // Why:   a slot is a folder name a person typed and may hold a space, a quote, a `$` or a `;`, so printed bare it
    //        reaches a shell as several words or as shell syntax, and one that begins with a dash reaches
    //        `cancel-worktree-removal` as an option rather than as its slot.
    // Gotcha: this folder may not take `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command` itself, because `rust/folder-uses-links` closes it against
    //        the folder that holds the quoter, so the line asks the delegation the crate keeps beside it,
    //        `waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote`, which takes a path's own bytes to the one quoter and decides
    //        no spelling of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancelSlot = shellQuote(Path.from(slot));
    // ```
    let cancel_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
    return format!(
        "a fresh all-namespace scan still sees this clone held, in {} namespace(s):\n{}\n{incomplete} further read(s) could not be completed. Nothing was destroyed for those holders, the plan keeps every line it had, and the clone stays unmounted. Ways forward: release the holders and run the removal again, which adopts that plan and proves every name in it again before it destroys anything; `git monochromatic-git-policy-cli cancel-worktree-removal -- {cancel_slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended. A scan that sees no holder never proves there is none, this removal carried fewer than two forces, and two forces are the count that hands the holders to the forced arm.",
        holders.len(),
        holders.join("\n"),
        cancel_slot = cancel_slot
    );
}

/// What:
///  The sentence this stop prints.
/// Why:
///  It is one of the two stops a removal makes about the holders a fresh scan
///  found,
///  and both say what stands,
///  that nothing was destroyed,
///  and the command that puts the clone back while the plan records nothing
///  destroyed.
///  They live here rather than beside the other sentences because the stop's
///  own file had reached the crate's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// the_forced_act_ended_the_holders_first(stop);
/// ```
pub(super) fn the_forced_act_ended_the_holders_first(stop: &RemovalStop) -> String {
    let RemovalStop::TheForcedActEndedTheHoldersFirst {
        slot,
        holders,
        incomplete,
    } = stop
    else {
        panic!("the_forced_act_ended_the_holders_first is asked only of its own stop");
    };
    // What: the slot as one shell word, after the mark that ends `cancel-worktree-removal`'s options before it.
    // Why:  the sentence names the way back, and a slot printed bare reaches a shell as several words or as syntax,
    //        while one that begins with a dash reaches the command as an option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancelSlot = shellQuote(Path.from(slot));
    // ```
    let cancel_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
    return format!(
        "a fresh all-namespace scan sees this clone held again, in {} namespace(s), and this removal asked the forced act once, before this scan ran:\n{}\n{incomplete} further read(s) could not be completed. Nothing was destroyed and nothing further was ended: the plan keeps every line it had, and the clone stays unmounted. The scan names a mount namespace that keeps a copy, and it does not say whether the act ended a task there and another took the copy afterwards, or whether the act never named that namespace at all. Ways forward: run `git worktree remove --force --force` again, which asks the holders a fresh scan sees to be ended, and release anything a person holds inside a folder of the clone: no scan of this release names a process that holds the clone through its working directory or an open file in this command's own mount namespace, and no force count ends one; `git monochromatic-git-policy-cli cancel-worktree-removal -- {cancel_slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended.",
        holders.len(),
        holders.join("\n"),
        cancel_slot = cancel_slot
    );
}

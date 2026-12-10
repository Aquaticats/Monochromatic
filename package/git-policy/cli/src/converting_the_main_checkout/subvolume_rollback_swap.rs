//! What:
//!  The exchange that turns the checkout back into the original tree,
//!  the proof that every byte of the subvolume it deletes stands in the original tree,
//!  and its seamed form a control takes over at the moment before the exchange.
//! Why:
//!  The swap is the one step that cannot be undone by reading files afterwards,
//!  so the two directories are proved to be the pair the journal recorded first,
//!  the carry-back is finished before it,
//!  and the journal records it beginning and ending.
//!  The name the exchange works under is the one the pair was proved at,
//!  so a path swapped in between cannot redirect it.
//!  What the carry-back could not place is moved beside the checkout before the exchange,
//!  so the subvolume this rollback deletes holds no byte that stands nowhere else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! swapBack(run); // the seamed form lets a control act right before the exchange
//! ```

use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::converting_the_main_checkout::subvolume_preflight_refusal::Refusal;
use crate::converting_the_main_checkout::subvolume_preflight_rollback_refusals::INSTALLED_ROOT;
use crate::converting_the_main_checkout::subvolume_rollback_carry_back::{
    carry_back_left_out,
    drop_the_loose_refs_the_checkout_packed,
    what_the_rollback_puts_back,
};
use crate::converting_the_main_checkout::subvolume_rollback_identity::{
    PairLook,
    object_form,
    pair_refusal,
    resumed_old_tree_refusal,
};
use crate::converting_the_main_checkout::subvolume_rollback_refusals::{
    old_tree_missing,
    trees_are_already_swapped_back,
};
use crate::converting_the_main_checkout::subvolume_rollback_removal::nothing_at_all;
use crate::converting_the_main_checkout::subvolume_run::Run;
use crate::converting_the_main_checkout::subvolume_sync_pass_state_and_checks::SyncStats;
use crate::converting_the_main_checkout::subvolume_what_a_deletion_keeps::{
    keep_what_the_deletion_does_not_prove,
    refusal_of_entries_that_could_not_be_kept,
    what_was_kept,
};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// What:
///  The swap of the rollback:
/// carry back what is newer in the new root,
/// exchange the trees once,
/// rename the new
///  subvolume to its own name,
/// and record it.
///  `Ok(Some(refusals))` means nothing was changed.
/// Why:
///   The exchange cannot be repeated:
/// after it the checkout path holds the original directory,
/// and a second exchange
///  would put the new subvolume back and then delete the original.
/// The journal step `rollback-swap` is recorded before
///  the call,
/// and a rerun reads the checkout path to learn whether the call took effect:
/// a subvolume root there means
///  it did not,
/// anything else means it did and only the rename and the record are left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = await swapBack(run);
/// ```
pub(super) fn swap_back(
    run: &mut Run<'_>,
    discard_unreadable: bool,
    discard_left_out: bool,
) -> Result<Option<Vec<Refusal>>, MigrateError> {
    return swap_back_seamed(
        run,
        discard_unreadable,
        discard_left_out,
        &mut nothing_at_all,
    );
}

/// What:
///  `swap_back`,
/// with a call after the carry-back and before the last look at the two directories,
/// where a control
///  moves the checkout aside and puts another directory at its path.
/// Why:
///   The exchange takes two names,
/// so nothing binds it to the directories that were checked;
/// the last look
///  immediately before it keeps a replacement from being exchanged and deleted,
/// and a test can only enter that window
///  through a seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// swapBackSeamed(run, discardUnreadable, beforeExchange);
/// ```
pub(super) fn swap_back_seamed(
    run: &mut Run<'_>,
    discard_unreadable: bool,
    discard_left_out: bool,
    before_exchange: &mut dyn FnMut(),
) -> Result<Option<Vec<Refusal>>, MigrateError> {
    let root: PathBuf = run.layout.root.clone();
    let new_path: PathBuf = run.layout.new_path.clone();
    let old_path: PathBuf = run.layout.old_path.clone();
    let swapped: bool = trees_are_already_swapped_back(run);
    if swapped {
        // A resumed rollback renames what the old tree's name holds to the new subvolume's name and then deletes it, so that
        // object must be the one the journal recorded installing: a kill alone leaves this state, and a directory the person
        // put there while the command was down is theirs.
        if let Some(refusal) = resumed_old_tree_refusal(run, old_path.as_path(), new_path.as_path())
        {
            return Ok(Some(vec![refusal]));
        }
    }
    if !swapped {
        if !old_path.exists() {
            return Ok(Some(vec![old_tree_missing(run)]));
        }
        let carried: SyncStats = run.pass_unrecorded(
            "carry back (files newer in the new root)",
            root.as_path(),
            old_path.as_path(),
            false,
            true,
        )?;
        if !carried.unreadable.is_empty() && !discard_unreadable {
            let mut shown: Vec<String> = Vec::new();
            for path in carried.unreadable.iter().take(10) {
                shown.push(path.display().to_string());
            }
            return Ok(Some(vec![Refusal {
                cause: format!(
                    "{} file(s) that this user may not read exist only in the new subvolume {} and cannot be carried back: {}",
                    carried.unreadable.len(),
                    root.display(),
                    shown.join(", ")
                ),
                remedy: String::from(
                    "Copy them out with the privilege they need (for example `sudo cp --archive`), or pass --discard-unreadable together with --rollback to delete them with the new subvolume.",
                ),
            }]));
        }
        if let Some(refusal) = carry_back_left_out(run, &carried, discard_left_out) {
            return Ok(Some(vec![refusal]));
        }
        // A ref the checkout packed has no loose file there, and the original tree's loose file would shadow the packed
        //  value, so the restored tree would read an old commit for a branch that has moved (issue 6420).
        for line in drop_the_loose_refs_the_checkout_packed(root.as_path(), old_path.as_path())? {
            run.line(line.as_str());
        }
        // What the restored tree keeps and the checkout no longer holds is what a person deleted there after the
        //  migration: the rollback restores the directory as it was, and it says what comes back.
        for line in what_the_rollback_puts_back(&carried, root.as_path(), old_path.as_path()) {
            run.line(line.as_str());
        }
        // The rollback deletes the new subvolume, so every byte of it must stand in the original tree first: the
        //  carry-back judges by modification time, and a person can set that with `touch`, `cp --preserve` or `tar
        //  --extract`. An entry the proof cannot place is moved beside the checkout rather than deleted (issue 6420).
        let mut accepted: BTreeSet<PathBuf> = BTreeSet::new();
        if discard_unreadable {
            accepted.extend(carried.unreadable.iter().cloned());
        }
        if discard_left_out {
            accepted.extend(carried.left_out.iter().cloned());
            accepted.extend(carried.conflicts.iter().cloned());
        }
        let kept = keep_what_the_deletion_does_not_prove(
            root.as_path(),
            old_path.as_path(),
            &accepted,
            run.layout.kept_path.as_path(),
            run.journal.started_at(),
        )?;
        if !kept.left.is_empty() {
            return Ok(Some(vec![refusal_of_entries_that_could_not_be_kept(
                root.as_path(),
                run.layout.kept_path.as_path(),
                kept.left.as_slice(),
            )]));
        }
        for line in what_was_kept(run.layout.kept_path.as_path(), &kept) {
            run.line(line.as_str());
        }
        run.checkpoint("rollback-before-exchange")?;
        before_exchange();
        // The last look before the exchange, and the identities it reads are what the exchange must produce.
        let before: (Option<String>, Option<String>) =
            (object_form(root.as_path()), object_form(old_path.as_path()));
        let installed: Option<&str> = run.journal.value(INSTALLED_ROOT);
        if let Some(refusal) = pair_refusal(PairLook {
            root: root.as_path(),
            old_path: old_path.as_path(),
            at_root: before.0.clone(),
            at_old: before.1.clone(),
            installed,
            what: "before",
        }) {
            return Ok(Some(vec![refusal]));
        }
        run.journal.mark("rollback-swap", "started")?;
        run.platform.exchange(root.as_path(), old_path.as_path())?;
        run.checkpoint("rollback-after-swap")?;
        // An exchange of names can take a directory put there in the moment before it, so what went where is read back: a
        // wrong one is exchanged back and nothing is deleted.
        let after: (Option<String>, Option<String>) =
            (object_form(root.as_path()), object_form(old_path.as_path()));
        if after.0 != before.1 || after.1 != before.0 {
            let undone: Result<(), crate::linux_file_and_disk_calls::the_failure_of_one_linux_filesystem_call::fs_primitive_error::PrimitiveError> =
                run.platform.exchange(root.as_path(), old_path.as_path());
            let note: &str = if undone.is_ok() {
                "The exchange was undone"
            } else {
                "The exchange could not be undone, so read the paths named here before you run anything else"
            };
            return Ok(Some(vec![Refusal {
                cause: format!(
                    "{} and {} did not exchange their directories: they held {} and {}, and after the exchange they hold {} and {}. {note}.",
                    root.display(),
                    old_path.display(),
                    before.0.as_deref().unwrap_or("a name that leads nowhere"),
                    before.1.as_deref().unwrap_or("a name that leads nowhere"),
                    after.0.as_deref().unwrap_or("a name that leads nowhere"),
                    after.1.as_deref().unwrap_or("a name that leads nowhere")
                ),
                remedy: String::from(
                    "Check both paths, move the directory the migration installed back to the checkout's path, and run the command again. Nothing was deleted.",
                ),
            }]));
        }
    }
    if old_path.exists() && !new_path.exists() {
        MigrateError::from_io_result(
            std::fs::rename(&old_path, &new_path),
            "rename",
            old_path.as_path(),
        )?;
    }
    run.checkpoint("rollback-after-rename")?;
    run.journal.mark("exchange", "rolled-back")?;
    run.checkpoint("rollback-after-exchange")?;
    return Ok(None);
}

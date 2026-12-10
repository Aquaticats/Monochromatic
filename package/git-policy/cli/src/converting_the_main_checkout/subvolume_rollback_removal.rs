//! What:
//!  Deleting the old tree once the person asks for it:
//!  the refusals first,
//!  then the late-write carry into the checkout,
//!  then the proof that every byte of what is left stands in the checkout,
//!  then the removal of the tree and of the subvolume,
//!  and its seamed form a control takes over at the moment before either.
//! Why:
//!  The old tree is the only copy of the files this user could not read,
//!  and of anything not yet carried over,
//!  so it is deleted only after a verified migration,
//!  only when the person asks,
//!  and only after what is newer in it has been carried into the checkout,
//!  and every other entry it still holds has been proved to stand there,
//!  byte for byte.
//!  An entry that proof cannot place is moved beside the checkout rather than deleted,
//!  because the carry judges by modification time and a person can set that.
//!  A remove that cannot prove a subvolume is the migration's leaves it and says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await removeOldTree(run, { discardUnreadable });
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::converting_the_main_checkout::subvolume_arguments::MIGRATE_RISK_NOTICE;
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::converting_the_main_checkout::subvolume_preflight_refusal::Refusal;
use crate::converting_the_main_checkout::subvolume_preflight_rollback_refusals::remove_old_refusals;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_after_making_folders_writable::remove_tree;
use crate::converting_the_main_checkout::subvolume_rollback_carry_back::carry_late_writes;
use crate::converting_the_main_checkout::subvolume_rollback_identity::{
    PinnedRoot,
    pin_root,
    pinned_root_moved,
    uncarried_cause,
    uncarried_remedy,
};
use crate::converting_the_main_checkout::subvolume_rollback_refusals::{
    old_tree_is_a_link,
    unreadable_only_in_the_old_tree,
};
use crate::converting_the_main_checkout::subvolume_rollback_subvolume_removal::remove_if_present;
use crate::converting_the_main_checkout::subvolume_run::Run;
use crate::converting_the_main_checkout::subvolume_what_a_deletion_keeps::{
    keep_what_the_deletion_does_not_prove,
    refusal_of_entries_that_could_not_be_kept,
    what_was_kept,
};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// What:
///  Delete the old tree of a finished migration.
///  `Ok(None)` means it ran;
/// `Ok(Some(refusals))` means nothing was changed.
/// Why:
///   Two kinds of entry exist only there and are never deleted without the person's word:
/// the files this user may not read,
///  and the entries the late-write carry left out because the checkout lacks them and they are older than the
///  catch-up,
/// which may be files restored into the old tree or files deleted from the checkout on purpose.
/// The refusal names both kinds,
///  and each is deleted only with its own flag.
/// The deletion (`remove_tree`) unlinks entries,
/// makes directories the user owns writable on the way,
/// and never follows symbolic links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = await removeOldTree(run, { discardUnreadable, discardLeftOut });
/// ```
pub fn remove_old_tree(
    run: &mut Run<'_>,
    discard_unreadable: bool,
    discard_left_out: bool,
) -> Result<Option<Vec<Refusal>>, MigrateError> {
    return remove_old_tree_seamed(
        run,
        discard_unreadable,
        discard_left_out,
        &mut nothing_at_all,
    );
}

/// A step that does nothing,
/// for the run between the checkout being pinned and the carry.
pub(super) fn nothing_at_all() {}

/// What:
///  `remove_old_tree`,
/// with a call right after the checkout was opened and judged to be the installed one,
/// where a control
///  moves it aside and puts another directory at its name.
/// Why:
///   The window between the identity check and the writes is the defect the pin closes,
/// and a test of it can only
///  enter that window through a seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeOldTreeSeamed(run, flags, afterPinned);
/// ```
pub fn remove_old_tree_seamed(
    run: &mut Run<'_>,
    discard_unreadable: bool,
    discard_left_out: bool,
    after_pinned: &mut dyn FnMut(),
) -> Result<Option<Vec<Refusal>>, MigrateError> {
    let mut refusals: Vec<Refusal> = remove_old_refusals(run.layout, &run.journal);
    let old_path: PathBuf = run.layout.old_path.clone();
    let mut pinned: Option<PinnedRoot> = None;
    // The tree that is kept: the checkout as it was opened for the carry, whose identity the deletion is compared with
    //  again once the bytes are proved; nothing may redirect these writes through the name.
    let mut written_into: PathBuf = run.layout.root.clone();
    if refusals.is_empty() {
        // The examination of the old tree is what the preview also reads, so a path that cannot be examined is an error here.
        MigrateError::from_io_result(
            std::fs::symlink_metadata(&old_path),
            "examine",
            old_path.as_path(),
        )?;
        if let Some(refusal) = old_tree_is_a_link(run) {
            return Ok(Some(vec![refusal]));
        }
        // The carry is the first step that writes; the refusal below comes after it, so the risk is said from here on.
        run.line(MIGRATE_RISK_NOTICE);
        match pin_root(run, after_pinned)? {
            Ok(found) => {
                let destination: PathBuf = handle_path(&found.directory);
                carry_late_writes(run, destination.as_path(), run.layout.root.as_path())?;
                written_into = destination;
                pinned = Some(found);
            }
            Err(refusal) => return Ok(Some(vec![refusal])),
        }
    }
    // The files went into the directory that was pinned; the old tree is deleted only while the name still leads to it.
    if let Some(found) = pinned.as_ref()
        && let Some(refusal) = pinned_root_moved(run, found)
    {
        return Ok(Some(vec![refusal]));
    }
    if refusals.is_empty()
        && (!run.left_out.is_empty() || !run.conflicts.is_empty())
        && !discard_left_out
    {
        refusals.push(Refusal {
            cause: uncarried_cause(run),
            remedy: uncarried_remedy(),
        });
    }
    if refusals.is_empty()
        && let Some(refusal) = unreadable_only_in_the_old_tree(run, discard_unreadable)
    {
        refusals.push(refusal);
    }
    if !refusals.is_empty() {
        return Ok(Some(refusals));
    }
    // The carry judges by modification time, and a person can set that with `touch`, `cp --preserve` or `tar --extract`:
    //  so an entry it left in the old tree may hold the only copy of what stands there (issue 6420). Every entry written
    //  since the migration began is read against the checkout, and one whose bytes the checkout does not hold is moved
    //  beside the checkout rather than deleted with it.
    let mut accepted: BTreeSet<PathBuf> = BTreeSet::new();
    if discard_unreadable {
        accepted.extend(run.unreadable.iter().cloned());
    }
    if discard_left_out {
        accepted.extend(run.left_out.iter().cloned());
        accepted.extend(run.conflicts.iter().cloned());
    }
    let kept = keep_what_the_deletion_does_not_prove(
        old_path.as_path(),
        written_into.as_path(),
        &accepted,
        run.layout.kept_path.as_path(),
        run.journal.started_at(),
    )?;
    if !kept.left.is_empty() {
        return Ok(Some(vec![refusal_of_entries_that_could_not_be_kept(
            old_path.as_path(),
            run.layout.kept_path.as_path(),
            kept.left.as_slice(),
        )]));
    }
    for line in what_was_kept(run.layout.kept_path.as_path(), &kept) {
        run.line(line.as_str());
    }
    run.line(
        "proved every byte of what the old tree still holds to stand in the checkout"
            .to_string()
            .as_str(),
    );
    run.line(
        format!(
            "deleting {} (every file is unlinked; this can take minutes)",
            old_path.display()
        )
        .as_str(),
    );
    MigrateError::from_io_result(remove_tree(&old_path), "delete", old_path.as_path())?;
    run.journal.delete()?;
    remove_if_present(run.layout.unreadable_path.as_path())?;
    remove_if_present(run.layout.left_out_path.as_path())?;
    run.line("the old tree is deleted and the migration journal is removed.");
    return Ok(None);
}

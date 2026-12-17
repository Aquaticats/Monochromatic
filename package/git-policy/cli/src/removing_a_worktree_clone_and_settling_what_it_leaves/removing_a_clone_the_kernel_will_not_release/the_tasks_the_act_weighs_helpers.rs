//! What:
//!  The holder task kind,
//!  account check,
//!  mount points and refusal sentence of the weighing.
//! Why:
//!  The weighing keeps the reads and the shape of a proven holder,
//!  and its helpers name the rows and sentences here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kind = theKindOf(recordsRoot, task, locked, ofOurUnit);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    AHolderTheScanNamed,
};
use std::path::Path;

/// What:
///  Whether one holder's control-group line names a unit of this account's own user manager.
/// Why:
///  A locked holder that is such a unit is stopped through that manager first,
///  and only a stop that failed or a unit that came back has its tasks ended
///  (`holder_endings.rs`,
///  `HolderKind::LockedUnitHolder`),
///  so the read that says it is one decides which of the two locked rows the task takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = theUnitOfTheAccountsManager(line, geteuid()).isOk();
/// ```
pub(super) fn names_the_accounts_own_unit(line: &str) -> bool {
    // SAFETY: `geteuid` reads this process's credentials and cannot fail.
    let ours: u32 = unsafe { libc::geteuid() };
    return the_unit_of_the_accounts_manager(line, ours).is_ok();
}

/// What:
///  Which row of the act's table one task falls in.
/// Why:
///  A task of a locked namespace takes one of the two locked rows,
///  chosen by the read that says whether its unit is this account's own,
///  and every other task is told by the account it runs as,
///  which is the one fact a scan of this account may read about a task it did not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = locked ? (ofOurUnit ? 'locked-unit-holder' : 'locked-holder') : sameAccount(task) ? 'session-task' : 'other-account-task';
/// ```
pub(super) fn the_kind_of(
    records_root: &Path,
    task: &Path,
    locked: bool,
    of_the_accounts_own_unit: bool,
) -> HolderKind {
    if locked {
        return if of_the_accounts_own_unit {
            HolderKind::LockedUnitHolder
        } else {
            HolderKind::LockedHolder
        };
    }
    return if same_account(records_root, task) {
        HolderKind::SessionTask
    } else {
        HolderKind::OtherAccountTask
    };
}

/// What:
///  Whether one holder's task runs as this account.
/// Why:
///  The account is what tells the table's same-account kind from another account's,
///  and a read that fails answers the narrower kind so the act refuses a signal it could not justify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = stat(recordsRoot + '/self').uid === stat(task).uid;
/// ```
pub(super) fn same_account(
    records_root: &Path,
    task: &Path,
) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let Ok(ours) = std::fs::metadata(records_root.join("self")) else {
        return false;
    };
    let Ok(theirs) = std::fs::metadata(task) else {
        return false;
    };
    return ours.uid() == theirs.uid();
}
/// What:
///  The mount points of one holder namespace,
///  as that namespace spells them,
///  for a sentence.
/// Why:
///  A person reads where the copy stands rather than a namespace's number alone,
///  and a namespace with several mounts needs every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((m) => m.mountPoint).join(', ');
/// ```
pub(super) fn the_mount_points(holder: &AHolderTheScanNamed) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return points.join(", ");
}

/// What:
///  One refusal sentence about one holder namespace.
/// Why:
///  Every refusal here names the namespace and the read that stopped the act,
///  so a person knows which holder to look at and why nothing was ended.
///  The sentence says nothing about the slot,
///  because this read answers twice in one removal and the two answers leave different states:
///  before the unmount the worktree stands at its slot with no plan written,
///  and after it the clone has left its slot with its destruction plan standing.
///  A sentence that named either state would be false in the other,
///  so each caller states the one its own read leaves:
///  `the_refusal_before_the_unmount` names the clone standing at its slot,
///  and `the_refusal_after_the_plan` names the clone gone from it.
///  The state each leaves is `the_refusal_sentences.rs`'s
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = cannotEnd(namespace, 'the reason');
/// ```
pub(super) fn cannot_end(
    namespace: &str,
    reason: &str,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal could not name the processes that hold the clone in mount namespace {namespace}: {reason}. Nothing was ended."
        ),
    };
}

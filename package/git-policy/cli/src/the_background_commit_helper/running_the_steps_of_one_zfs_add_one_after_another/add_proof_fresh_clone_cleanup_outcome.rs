//! What:
//!  Combining the kept-tree shortcut and the comparison with the cleanup of a comparison clone.
//! Why:
//!  A kill after the kept-path record is written leaves the compare-clone record behind,
//!  so a later command clears what is left before the shortcut answers;
//!  a cleanup that fails beside a kept tree or a difference is named in the same sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! clearTheCompareCloneBeforeTheKeptTreeShortcut(cleanup, commonDir, home, slot, record, cloneRoot, worktreesParent, device);
//! ```
use super::add_proof_compare_clone_cleanup::CleansUpTheCompareClone;
use super::add_proof_kept_path::kept_tree_shortcut;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;

/// What:
///  Clear the comparison clone an earlier command left,
///  then answer whether the kept path still keeps this tree.
/// Why:
///  A kill after the kept-path record is written leaves the compare-clone record and slot behind;
///  cleaning them before the shortcut answers keeps the tree without leaving that clone for good,
///  and with no compare-clone record the check costs one missing-file look and no pool call.
///
/// # Errors
/// A cleanup refuses,
/// or the recorded path still keeps the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearTheCompareCloneBeforeTheKeptTreeShortcut(cleanup, commonDir, home, slot, record, cloneRoot, worktreesParent, device): void {
///   const cleaned = cleanup.clearTheCompareClone(commonDir, home, slot, record, worktreesParent, device);
///   const reason = keptTreeShortcut(cloneRoot, home, slot, record.nonce);
///   if (reason !== undefined) throw theFailureAndItsCleanup(reason, cleaned);
///   if (!cleaned.ok) throw theFailureAndItsCleanup('', cleaned);
/// }
/// ```
pub(super) fn clear_the_compare_clone_before_the_kept_tree_shortcut<C: CleansUpTheCompareClone>(
    cleanup: &C,
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    clone_root: &Path,
    worktrees_parent: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    let cleaned: Result<(), String> = cleanup.clear_the_compare_clone(
        common_dir,
        home,
        slot,
        record,
        worktrees_parent,
        device,
    );
    let kept_reason: Option<String> = kept_tree_shortcut(clone_root, home, slot, &record.nonce);
    return match kept_reason {
        Some(reason) => Err(the_failure_and_its_cleanup(reason, cleaned)),
        None => match cleaned {
            Ok(()) => Ok(()),
            Err(failure) => Err(the_failure_and_its_cleanup(String::new(), Err(failure))),
        },
    };
}

/// What:
///  Combine the comparison's answer and its cleanup's answer.
/// Why:
///  When the trees differ and the cleanup also fails,
///  both belong in the sentence so the person learns the tree was kept and what still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theComparisonAndItsCleanup(compared: Result, cleaned: Result): Result {
///   if (!compared.ok) return cleaned.ok ? compared : new Error(`${compared.message}; the second clone could not be removed after the comparison (${cleaned.message})`);
///   return cleaned.ok ? ok : new Error(`the second clone could not be removed after the comparison (${cleaned.message})`);
/// }
/// ```
pub(super) fn the_comparison_and_its_cleanup(
    mounted_and_compared: Result<(), String>,
    cleaned: Result<(), String>,
) -> Result<(), String> {
    return match mounted_and_compared {
        Ok(()) => match cleaned {
            Ok(()) => Ok(()),
            Err(reason) => Err(the_failure_and_its_cleanup(String::new(), Err(reason))),
        },
        Err(reason) => Err(the_failure_and_its_cleanup(reason, cleaned)),
    };
}

/// What:
///  Put a cleanup failure into the sentence of the failure that ended the comparison.
/// Why:
///  The caller receives one sentence that names both what ended the comparison and what still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFailureAndItsCleanup(reason: string, cleaned: Result): string {
///   if (cleaned.ok) return reason;
///   return reason === '' ? `the second clone could not be removed after the comparison (${cleaned.error})` : `${reason}; the second clone could not be removed after the comparison (${cleaned.error})`;
/// }
/// ```
pub(super) fn the_failure_and_its_cleanup(
    reason: String,
    cleaned: Result<(), String>,
) -> String {
    return match cleaned {
        Ok(()) => reason,
        Err(cleanup) if reason.is_empty() => format!(
            "the second clone could not be removed after the comparison ({cleanup})"
        ),
        Err(cleanup) => format!(
            "{reason}; the second clone could not be removed after the comparison ({cleanup})"
        ),
    };
}

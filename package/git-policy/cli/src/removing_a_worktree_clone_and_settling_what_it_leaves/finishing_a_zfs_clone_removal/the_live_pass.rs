//! What:
//!  The finish pass as a command runs it:
//!  the plan folder,
//!  the start-time gate,
//!  the pool reader and the Git settle this machine answers with.
//! Why:
//!  The pass is written against four seams,
//!  and every caller that is not a control hands the live ones,
//!  so the one place they are chosen sits beside the pass rather than in the command that runs it
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The finish pass that settles a registration").
//!  A repository with no plan folder is the healthy state and costs one `stat`:
//!  the pool is asked and the device opened only when a plan stands,
//!  so a command in a repository the route never served opens nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = finishTheRemovalPlansLive(commonDir);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::LiveGate;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_over_the_plans::finish_the_removal_plans;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_pass_seams::FinishPass;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::TheLiveOwedCloneDestroyer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::TheLiveHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_folder::{
    FolderLook,
    TheLivePlansFolder,
    ThePlansFolder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::TheLiveSettle;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every line the pass prints for one repository,
///  over this machine's own seams.
/// Why:
///  A command calls it before its own work,
///  and a repository with no plan folder costs one `stat` and prints nothing.
///  The device is opened only when a plan stands,
///  and a device that cannot be opened answers one line rather than finishing nothing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = finishTheRemovalPlansLive(commonDir);
/// ```
pub fn finish_the_removal_plans_live(common_dir: &Path) -> Vec<String> {
    return finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir,
        reader: &TheLiveDatasetReader,
        watch_owed: false,
    });
}

/// What:
///  The pass as the commit service runs it,
///  with a waiter on any holder the owed plan still has.
/// Why:
///  The service destroys the clone when the last copy is gone without staying alive for the wait:
///  the waiter is a thread of its own that wakes on the holders' pidfds and ends when the service ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = finishTheRemovalPlansLiveAndWatch(commonDir);
/// ```
pub fn finish_the_removal_plans_live_and_watch(common_dir: &Path) -> Vec<String> {
    return finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir,
        reader: &TheLiveDatasetReader,
        watch_owed: true,
    });
}

/// What:
///  How the pass gets the reader that proves a clone's absence.
/// Why:
///  Opening the reader opens this machine's ZFS device,
///  which no control may do,
///  so the opener is a seam:
///  the release hands the live reader,
///  and a control hands one that records it was asked and opens nothing.
///  The guard in the pass is then shown failing without any run touching the device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheDatasetReaderOpener { open(): Reader }
/// ```
trait TheDatasetReaderOpener {
    /// The reader the absence proof reads the pool through.
    fn open(&self) -> Result<ZfsDatasetReader, String>;
}

/// The release answer:
/// the typed reader over this machine's ZFS device.
struct TheLiveDatasetReader;
impl TheDatasetReaderOpener for TheLiveDatasetReader {
    fn open(&self) -> Result<ZfsDatasetReader, String> {
        return match ZfsDatasetReader::open() {
            Ok(reader) => Ok(reader),
            Err(error) => Err(error.to_string()),
        };
    }
}

/// What:
///  The pass over the reader opener a caller hands it,
///  which is the release's own shape of the guard that keeps a forwarded command off the device.
/// Why:
///  A repository with no plan folder must cost one `stat` and no open,
///  and only a control that replaces the opener can show that guard missing
///  without opening the machine's device itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = finishTheRemovalPlansOver({ commonDir, receipts, reader });
/// ```
fn finish_the_removal_plans_over(ask: &TheLivePassOneCommandRuns<'_>) -> Vec<String> {
    let folder: TheLivePlansFolder = TheLivePlansFolder;
    let at: PathBuf = plans_folder(ask.common_dir);
    if let FolderLook::NoFolder = folder.look(at.as_path()) {
        return Vec::new();
    }
    let gate: LiveGate = LiveGate;
    let probe: ZfsDatasetReader = match ask.reader.open() {
        Ok(probe) => probe,
        Err(error) => {
            return vec![format!(
                "the removal plans of this repository could not be finished, because the pool could not be read ({error}); the command that reads such a plan next tries again."
            )];
        }
    };
    let owed: TheLiveOwedCloneDestroyer = TheLiveOwedCloneDestroyer {
        watch_holders: ask.watch_owed,
        finish_pass: finish_the_removal_plans_live,
    };
    let pass: FinishPass<'_> = FinishPass {
        common_dir: ask.common_dir,
        folder: &folder,
        gate: &gate,
        probe: &probe,
        settle: &TheLiveSettle,
        holders: &TheLiveHolderScan,
        owed: &owed,
    };
    // What: the folder this repository's forced acts file their answers in.
    // Why:  the answer lives in the account's own record home,
    //  so the pass reads the place the act wrote rather than a folder of the handler's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const traces = ForcedActTraces.home(ask.commonDir);
    // ```
    let traces: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces::home(
            ask.common_dir,
        );
    return finish_the_removal_plans(&pass, &traces);
}

/// What:
///  The repository and the reader one command's pass runs over.
/// Why:
///  The release names this machine's own reader and folder,
///  and a control names a fixture folder and an opener that opens no device,
///  so the three travel as one value,
///  and no caller can pair a fixture's plans with this machine's receipts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheLivePassOneCommandRuns = { commonDir: string; receipts: ReceiptsFolder; reader: TheDatasetReaderOpener };
/// ```
struct TheLivePassOneCommandRuns<'a> {
    /// The repository's common Git directory.
    common_dir: &'a Path,
    /// Whether an owed plan's live holders get a waiter thread.
    watch_owed: bool,
    /// The folder the act's child files its receipt in.
    /// The opener that proves a clone's absence through the pool.
    reader: &'a dyn TheDatasetReaderOpener,
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_live_pass_tests.rs"]
mod tests;

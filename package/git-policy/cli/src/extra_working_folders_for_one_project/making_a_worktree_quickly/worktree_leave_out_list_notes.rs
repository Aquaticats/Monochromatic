//! What:
//!  Writing one add's kept leave-out list,
//!  turning a whole walk's left-out folders into that list,
//!  and noting the list route in the add's timing record.
//! Why:
//!  The list is written before the trash exists,
//!  so a kill at the list write leaves no trash the clone cannot explain,
//!  and the timing record says which way the leave-outs were chosen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noteTheWalkedList(route, list); noteTheListRoute(followed);
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    AfterTheWrite,
    tracked_dirs_digest,
    write_kept_list_atomically_with,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
    leave_out_list_file_name,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_follow_a_list::{
    EarlierListPool,
    Followed,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::AskingClock;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::TreeOfTheSnapshot;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_counts::WalkWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_walk::{
    LeftOut,
    walk_for_left_out,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note;
use std::collections::HashSet;
use std::path::{
    Path,
    PathBuf,
};

/// A control's stop after the kept list is written,
/// before its rename.
struct StopAfterTheWrite<'a> {
    /// The active stop switch.
    stops: Option<&'a crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops>,
}

impl AfterTheWrite for StopAfterTheWrite<'_> {
    fn after_the_write(&mut self) {
        if let Some(stops) = self.stops {
            stops.after("leave-out-list-writing");
        }
    }
}

/// Turn a whole walk's left-out folders into pairs of path and checkout flag.
fn pairs_of_left_out(left_out: &[LeftOut]) -> Vec<(Vec<u8>, bool)> {
    let mut pairs: Vec<(Vec<u8>, bool)> = Vec::with_capacity(left_out.len());
    for left in left_out {
        pairs.push((left.relative.clone(), left.checkout));
    }
    return pairs;
}

/// Write the walked list when the route has one,
/// and log why when it cannot be written.
pub(crate) fn note_the_walked_list(
    route: Option<&ZfsLeaveOutRoute<'_>>,
    list: Option<&KeptList>,
) {
    let (Some(active_route), Some(walked_list)) = (route, list) else {
        return;
    };
    if let Some(stops) = active_route.stops {
        stops.after("leave-out-list");
    }
    let path: PathBuf = active_route.home.join(leave_out_list_file_name(
        active_route.slot,
        active_route.origin_identity,
    ));
    let mut after_write: StopAfterTheWrite<'_> = StopAfterTheWrite {
        stops: active_route.stops,
    };
    if let Err(error) =
        write_kept_list_atomically_with(path.as_path(), walked_list, &mut after_write)
    {
        debug(
            "worktreeLeaveOutsFollowAList",
            format!(
                "the leave-out list for {} cannot be written ({error})",
                active_route.slot
            )
            .as_str(),
        );
    }
}

/// What one ZFS add gives the leave-out to follow an earlier kept list.
pub(crate) struct ZfsLeaveOutRoute<'a> {
    /// The wrapper's record home,
    /// where list files stand.
    pub(crate) home: &'a Path,
    /// This add's slot.
    pub(crate) slot: &'a str,
    /// This add's origin snapshot name.
    pub(crate) origin_snapshot: &'a str,
    /// This add's origin snapshot identity.
    pub(crate) origin_identity: SnapshotIdentity,
    /// The live pool or a control's stand-in.
    pub(crate) pool: &'a mut dyn EarlierListPool,
    /// Milliseconds elapsed since asking the pool began.
    pub(crate) clock: &'a mut dyn AskingClock,
    /// The control's stop switch,
    /// when one names this add.
    pub(crate) stops: Option<&'a crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops>,
}

/// Turn a whole walk's left-out folders into a list for this add,
/// or answer nothing and log why when any folder's identity cannot be read.
pub(crate) fn list_from_whole_walk(
    route: &ZfsLeaveOutRoute<'_>,
    left_out: &[(Vec<u8>, bool)],
    folders_walked: u64,
    walk_ms: u64,
    walked_at_seconds: u64,
    tracked: &HashSet<Vec<u8>>,
    tree: &mut dyn TreeOfTheSnapshot,
) -> Option<KeptList> {
    let mut entries: Vec<KeptLeftOut> = Vec::with_capacity(left_out.len());
    let relatives: Vec<&[u8]> = left_out
        .iter()
        .map(|(relative, _checkout)| return relative.as_slice())
        .collect();
    let identities = tree.identities_of(relatives.as_slice());
    for ((relative, checkout), read_identity) in left_out.iter().zip(identities) {
        let identity = match read_identity {
            Ok(found) => found,
            Err(reason) => {
                debug(
                    "worktreeLeaveOutsFollowAList",
                    format!(
                        "the leave-out list for {} is not written because the identity of {} cannot be read ({reason})",
                        route.slot,
                        String::from_utf8_lossy(relative.as_slice())
                    )
                    .as_str(),
                );
                return None;
            }
        };
        entries.push(KeptLeftOut {
            relative: relative.clone(),
            checkout: *checkout,
            identity,
        });
    }
    return Some(KeptList {
        snapshot: route.origin_identity,
        rules_version: LEAVE_OUT_RULES_VERSION,
        folders_walked,
        walk_ms,
        walked_at_seconds,
        tracked_dirs_digest: tracked_dirs_digest(tracked),
        entries,
    });
}

/// Walk the snapshot and make this add's kept list when every left-out folder has an identity,
/// or answer no list and leave the add to go on.
pub(crate) fn walk_and_list_for_a_zfs_add(
    stage: &Path,
    tracked: &HashSet<Vec<u8>>,
    prune: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune,
    route: &ZfsLeaveOutRoute<'_>,
    tree: &mut dyn TreeOfTheSnapshot,
    now_seconds: u64,
) -> Result<(Vec<LeftOut>, WalkWork, u64, Option<KeptList>), String> {
    let walk_began: std::time::Instant = std::time::Instant::now();
    let found = walk_for_left_out(stage, tracked, prune)?;
    let walk_ms: u64 = walk_began.elapsed().as_millis() as u64;
    let pairs: Vec<(Vec<u8>, bool)> = pairs_of_left_out(found.left_out.as_slice());
    let list: Option<KeptList> = list_from_whole_walk(
        route,
        pairs.as_slice(),
        found.work.folders_listed as u64,
        walk_ms,
        now_seconds,
        tracked,
        tree,
    );
    return Ok((found.left_out, found.work, walk_ms, list));
}

/// Write the route's notes into the add's timing record.
pub(crate) fn note_the_list_route(followed: &Followed) {
    note("leaveOutWay", followed.way);
    if let Some(slot) = followed.list_slot.as_deref() {
        note("leaveOutListSlot", slot);
    }
    if let Some(age) = followed.list_age_ms {
        note("leaveOutListAgeMs", &age.to_string());
    }
    note(
        "leaveOutPoolRequests",
        &followed.pool_work.pool_requests.to_string(),
    );
    note(
        "leaveOutPoolObjectsAsked",
        &followed.pool_work.objects_asked.to_string(),
    );
    note("leaveOutAskingMs", &followed.asking_ms.to_string());
    if let Some(note_text) = followed.note.as_deref() {
        note("leaveOutPoolAskNote", note_text);
        warn("worktreeLeaveOutsFollowAList", note_text);
    }
}

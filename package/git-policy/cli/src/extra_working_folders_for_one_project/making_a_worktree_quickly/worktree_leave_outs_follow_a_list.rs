//! What:
//!  The leave-out of one ZFS add following the kept list an earlier add wrote
//!  beside its slot's record:
//!  finding the newest list whose snapshot still stands,
//!  asking the pool for the difference between that snapshot and this add's own,
//!  and turning the two into this add's leave-outs,
//!  or answering the walk when a list cannot serve or asking costs too long.
//! Why:
//!  Every add already takes an origin snapshot that stands as long as its worktree lives,
//!  so no second snapshot or service job is needed to carry the list;
//!  the walk is about 65,000 folders and 27 % of the add's time.
//!  Any damaged,
//!  foreign,
//!  other-rules,
//!  gone or too-slow list answers the full walk,
//!  so a wrong list never moves a folder the walk keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const followed = followAnEarlierList({ home, to, pool, tree, elapsedMs });
//! // { way: 'list', answer: { kind: 'from-list', ... } } | { way: 'walk', answer: { kind: 'walk', reason } }
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    KeptLeftOut,
    KeptList,
    LEAVE_OUT_RULES_VERSION,
    SnapshotIdentity,
    leave_out_list_file_name,
    list_file_owner,
    read_kept_list,
    tracked_dirs_digest,
    write_kept_list_atomically_with,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    DifferenceRefusal,
    DiffRecord,
    ObjectsOfTwoSnapshots,
    PoolDifference,
    asking_budget_ms,
    changes_from_pool_records_until,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    LeaveOutAnswer,
    TreeOfTheSnapshot,
    leave_outs_from_kept_list_and_changes,
};
use std::collections::HashSet;
use std::path::{
    Path,
    PathBuf,
};

/// Write this add's list beside its slot's record,
/// keyed by the origin snapshot's GUID and creation transaction group.
pub(crate) fn write_this_adds_list(
    home: &Path,
    slot: &str,
    origin_identity: SnapshotIdentity,
    list: &KeptList,
) -> Result<(), String> {
    let path: PathBuf = home.join(leave_out_list_file_name(slot, origin_identity));
    return write_kept_list_atomically_with(path.as_path(), list, &mut || {});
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
    let mut after_write = || {
        if let Some(stops) = active_route.stops {
            stops.after("leave-out-list-writing");
        }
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
    pub(crate) clock: &'a mut dyn FnMut() -> u64,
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
    for (relative, checkout) in left_out {
        let identity = match tree.identity_of(relative.as_slice()) {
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

/// How many lists an add tries before it walks.
/// Why:
///  a few damaged or gone newest lists should not turn every add into a scan of
///  every record;
/// three covers the latest lists of the usual slots.
const LISTS_TRIED_AT_MOST: usize = 3;

/// How many list files an add reads before it walks.
/// Why:
///  a list passed over for its rules version or tracked-folder digest costs one small read,
///  and an upgrade or a changed tracked set can leave many such lists beside earlier slots;
/// sixty-four covers the latest lists of a usual record folder without scanning every record.
const LISTS_READ_AT_MOST: usize = 64;

/// The pool questions the kept-list route asks.
pub(crate) trait EarlierListPool: ObjectsOfTwoSnapshots {
    /// The earlier snapshot's name when that identity still stands on this checkout's dataset.
    fn snapshot_that_stands(
        &mut self,
        slot: &str,
        snapshot: SnapshotIdentity,
    ) -> Result<Option<String>, String>;

    /// The pool's range records between the two snapshots.
    fn difference_records(
        &mut self,
        earlier: &str,
        later: &str,
    ) -> Result<(Vec<DiffRecord>, DifferenceWork), DifferenceRefusal>;
}

/// What following an earlier list answered,
/// with what the timing record needs.
#[derive(Debug)]
pub(crate) struct Followed {
    /// The leave-outs or the reason the walk must run.
    pub(crate) answer: LeaveOutAnswer,
    /// `list` or `walk`,
    /// the way the leave-outs were chosen.
    pub(crate) way: &'static str,
    /// The slot whose list was used or attempted.
    pub(crate) list_slot: Option<String>,
    /// How old the list used or attempted was,
    /// in milliseconds.
    pub(crate) list_age_ms: Option<u64>,
    /// What the pool's difference cost.
    pub(crate) pool_work: DifferenceWork,
    /// How long the add spent asking the pool,
    /// in milliseconds.
    pub(crate) asking_ms: u64,
    /// One note for the timing record when asking was refused or skipped.
    pub(crate) note: Option<String>,
}

/// What one candidate list file holds in its name.
struct Candidate {
    /// The slot whose record the list sits beside.
    slot: String,
    /// The snapshot identity the file name and header must agree on.
    snapshot: SnapshotIdentity,
    /// The list file's path.
    path: PathBuf,
}

/// The list files in `home`,
/// newest snapshot first.
fn candidate_lists(home: &Path) -> Result<Vec<Candidate>, String> {
    let listing = std::fs::read_dir(home).map_err(|error| {
        return format!(
            "the record folder {} cannot be listed ({error})",
            home.display()
        );
    })?;
    let mut candidates: Vec<Candidate> = Vec::new();
    for item in listing {
        let entry = item.map_err(|error| {
            return format!(
                "the record folder {} cannot be listed ({error})",
                home.display()
            );
        })?;
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        let Some((slot, snapshot)) = list_file_owner(name.as_str()) else {
            continue;
        };
        candidates.push(Candidate {
            slot,
            snapshot,
            path: entry.path(),
        });
    }
    candidates.sort_by(|left, right| {
        return right
            .snapshot
            .creation_txg
            .cmp(&left.snapshot.creation_txg)
            .then_with(|| return right.snapshot.guid.cmp(&left.snapshot.guid));
    });
    return Ok(candidates);
}

/// Follow the newest usable kept list in `home` to this add's own snapshot,
/// or answer the walk with the reason and cost.
pub(crate) fn follow_an_earlier_list(
    home: &Path,
    to: SnapshotIdentity,
    to_name: &str,
    tracked: &HashSet<Vec<u8>>,
    prune: Prune,
    tree: &mut dyn TreeOfTheSnapshot,
    pool: &mut dyn EarlierListPool,
    elapsed_ms: &mut dyn FnMut() -> u64,
    now_seconds: u64,
) -> Followed {
    let candidates: Vec<Candidate> = match candidate_lists(home) {
        Ok(found) => found,
        Err(reason) => {
            return Followed {
                answer: LeaveOutAnswer::Walk(reason),
                way: "walk",
                list_slot: None,
                list_age_ms: None,
                pool_work: DifferenceWork::default(),
                asking_ms: elapsed_ms(),
                note: None,
            };
        }
    };
    let add_digest: u64 = tracked_dirs_digest(tracked);
    let mut read: usize = 0;
    let mut tried: usize = 0;
    let mut last_reason: String =
        String::from("no kept leave-out list stands in the record folder");
    for candidate in candidates {
        if read >= LISTS_READ_AT_MOST {
            last_reason = format!(
                "the first {read} kept leave-out lists could not serve this add: {last_reason}"
            );
            break;
        }
        read += 1;
        let list: KeptList = match read_kept_list(candidate.path.as_path()) {
            Ok(found) => found,
            Err(reason) => {
                last_reason = format!(
                    "the kept list in {} cannot be read ({reason})",
                    candidate.path.display()
                );
                continue;
            }
        };
        if list.rules_version != LEAVE_OUT_RULES_VERSION {
            last_reason = format!(
                "the kept list in {} follows rules version {} where this wrapper applies {}",
                candidate.path.display(),
                list.rules_version,
                LEAVE_OUT_RULES_VERSION
            );
            continue;
        }
        if list.snapshot != candidate.snapshot {
            last_reason = format!(
                "the kept list in {} names snapshot {} at transaction group {} where its file name names another",
                candidate.path.display(),
                list.snapshot.guid,
                list.snapshot.creation_txg
            );
            continue;
        }
        if list.tracked_dirs_digest != add_digest {
            last_reason = format!(
                "the kept list in {} was made with a different set of tracked folders",
                candidate.path.display()
            );
            continue;
        }
        if tried >= LISTS_TRIED_AT_MOST {
            last_reason = format!(
                "the first {tried} kept leave-out lists could not serve this add: {last_reason}"
            );
            break;
        }
        tried += 1;
        let earlier_name: String = match pool
            .snapshot_that_stands(candidate.slot.as_str(), list.snapshot)
        {
            Ok(Some(name)) => name,
            Ok(None) => {
                last_reason = format!(
                    "the snapshot {} at transaction group {} of the kept list in {} no longer stands",
                    list.snapshot.guid,
                    list.snapshot.creation_txg,
                    candidate.path.display()
                );
                continue;
            }
            Err(reason) => {
                last_reason = format!(
                    "the snapshot of the kept list in {} cannot be checked ({reason})",
                    candidate.path.display()
                );
                continue;
            }
        };
        let age_ms: u64 = now_seconds
            .saturating_sub(list.walked_at_seconds)
            .saturating_mul(1_000);
        let allowed_ms: u64 = asking_budget_ms(list.walk_ms);
        if elapsed_ms() >= allowed_ms {
            return Followed {
                answer: LeaveOutAnswer::Walk(format!(
                    "the time spent asking the pool passed {allowed_ms} ms, the share of the walk's time the kept list in {} recorded",
                    candidate.path.display()
                )),
                way: "walk",
                list_slot: Some(candidate.slot),
                list_age_ms: Some(age_ms),
                pool_work: DifferenceWork::default(),
                asking_ms: elapsed_ms(),
                note: None,
            };
        }
        let (records, work): (Vec<DiffRecord>, DifferenceWork) = match pool
            .difference_records(earlier_name.as_str(), to_name)
        {
            Ok(found) => found,
            Err(DifferenceRefusal::PermissionDenied(said)) => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(format!(
                        "the account may not ask the pool for the difference between the snapshots ({said})"
                    )),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: DifferenceWork::default(),
                    asking_ms: elapsed_ms(),
                    note: Some(format!(
                        "the account may not ask the pool for the difference (Operation not permitted), so the walk ran; grant it with `zfs allow -l -u <account> diff <the checkout's dataset>`"
                    )),
                };
            }
            Err(DifferenceRefusal::Other(said)) => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(format!(
                        "the pool could not answer the difference for the kept list in {} ({said})",
                        candidate.path.display()
                    )),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: DifferenceWork::default(),
                    asking_ms: elapsed_ms(),
                    note: Some(format!(
                        "the pool could not answer the difference ({said}), so the walk ran"
                    )),
                };
            }
        };
        let pool_difference: PoolDifference = changes_from_pool_records_until(
            records.as_slice(),
            work,
            Some(allowed_ms),
            elapsed_ms,
            pool,
        );
        let asking_ms: u64 = elapsed_ms();
        match pool_difference {
            PoolDifference::Walk {
                work: walk_work,
                reason,
            } => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(reason),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: walk_work,
                    asking_ms,
                    note: None,
                };
            }
            PoolDifference::Changes {
                snapshot: difference,
            } => {
                let pool_work: DifferenceWork = difference.work;
                let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
                    &list,
                    list.snapshot,
                    to,
                    difference.changes.as_slice(),
                    false,
                    tracked,
                    prune,
                    tree,
                );
                let way: &'static str = match answer {
                    LeaveOutAnswer::FromList(_) => "list",
                    LeaveOutAnswer::Walk(_) => "walk",
                };
                return Followed {
                    answer,
                    way,
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work,
                    asking_ms,
                    note: None,
                };
            }
        }
    }
    return Followed {
        answer: LeaveOutAnswer::Walk(last_reason),
        way: "walk",
        list_slot: None,
        list_age_ms: None,
        pool_work: DifferenceWork::default(),
        asking_ms: elapsed_ms(),
        note: None,
    };
}

/// Controls stay out of the released executable.
#[cfg(test)]
#[path = "worktree_leave_outs_follow_a_list_tests.rs"]
mod tests;

//! What:
//!  The act's weighing of the holders one fresh scan named:
//!  every task of each holder namespace,
//!  which of them something shows to hold the clone,
//!  which of those the removal never ends,
//!  and the value the act ends the rest by.
//! Why:
//!  The scan names a holder by its mount namespace and keeps one thread as
//!  evidence that the namespace holds a copy
//!  (`clone_holder_scan::namespace_holder`),
//!  and that thread need not use the clone at all:
//!  a container helper,
//!  a sandbox supervisor or a background command may share a table whose copy
//!  nothing of it touches,
//!  so a signal to the lowest thread of a namespace ends a bystander
//!  (`the_tasks_a_holder_namespace_has.rs` is the read that decides instead).
//!  The design's own rows decide the rest:
//!  a task of the same account in a session of its own is ended,
//!  a task of another account takes the same mechanism,
//!  a locked namespace's tasks are what frees its copy,
//!  and a holder the never-end set names refuses the removal in both arms
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Holder classes against no force,
//!  one force and two").
//!  Every holder is read by number and start time and checked against the
//!  namespace the scan named,
//!  so a number the kernel gave another process after the scan is never taken
//!  for the holder.
//!  Nothing here signals,
//!  stops or ends anything:
//!  the answer is a list of the tasks the act may end,
//!  with what each read showed and which half of the set spared it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const weighed = theWeighingTheActMakes(request, readRecord, chain, set, namespaces);
//! // one entry per task something shows to hold the clone, or a refusal sentence
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheRemoval,
};

use crate::process::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::holder_endings::{
    HolderKind,
    ending_of,
    ends_blockers,
};
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_never_end_set::{
    TheNeverEndSet,
    the_holder_the_set_spares,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::the_path_the_line_prints;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    the_number_of_a_process_folder,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One holder the act weighed,
///  with every read that decides what happens to it.
/// Why:
///  The pair the request names a task by,
///  the read that showed it holds the clone,
///  the half of the never-end set that spared it,
///  and whether it is one of the processes the command may not end in place
///  are all facts of one read of one task,
///  so the two decisions cannot describe two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheActWeighed = { at; namespace; mounts; proved; command; session; how; protected; spared; sparedByGroup };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AHolderTheActWeighed {
    /// The scan's own line about the namespace.
    pub(super) at: String,
    /// The mount namespace's kernel identity.
    pub(super) namespace: String,
    /// The mounts of the clone the namespace holds,
    /// which the act's line names.
    pub(super) mounts: Vec<AHeldMount>,
    /// The pair and kind the request names the task by.
    pub(super) proved: AHolderProvedEndable,
    /// The kernel's name for the process,
    /// which the line a person reads names beside its number.
    pub(super) command: String,
    /// The session the process belongs to,
    /// which the journal line carries.
    pub(super) session: i32,
    /// The read that showed this process holds the clone.
    pub(super) how: HowItHolds,
    /// Whether the command's own session or an ancestor of it names this process,
    /// which is the state the detach exists for.
    pub(super) protected: bool,
    /// The half of the never-end set that spared it,
    /// which is a refusal in the command's read and a route in the child's.
    pub(super) spared: Option<SparedBy>,
    /// The unit or control group a refusal names for the half that spared it,
    /// which is the set's own answer and not a caller's guess.
    pub(super) spared_by_group: String,
}

/// What:
///  One process a read showed to hold the clone,
///  with every fact the removal's own reads decided about it,
///  before the never-end set is asked about it.
/// Why:
///  A holder's record,
///  its namespace,
///  the read that showed it holds the copy,
///  and its kind are facts the removal can prove before it unmounts anything,
///  while the set it spares is read from the command's own unit and record,
///  which the act reads after the plan,
///  so the two halves travel apart and a refusal of the first changes nothing.
///  The line a person reads names the process by number and namespace,
///  so the two values here are what its sentence needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheReadProved = { at; namespace; mounts; proved; command; session; how };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHolderTheReadProved {
    /// The scan's own line about the namespace.
    pub(crate) at: String,
    /// The mount namespace's kernel identity.
    pub(crate) namespace: String,
    /// The mounts of the clone the namespace holds,
    /// which the act's line names.
    pub(crate) mounts: Vec<AHeldMount>,
    /// The pair and kind the request names the task by.
    pub(crate) proved: AHolderProvedEndable,
    /// The kernel's name for the process,
    /// which the line a person reads names beside its number.
    pub(crate) command: String,
    /// The session the process belongs to,
    /// which the journal line carries.
    pub(crate) session: i32,
    /// The read that showed this process holds the clone.
    pub(crate) how: HowItHolds,
}

/// What:
///  One task of a holder namespace,
///  read whole,
///  with the two values only the never-end set and the detach need.
/// Why:
///  The set compares the record against the command's own unit and caller,
///  and the comparison's answer is a route in the child and a refusal here,
///  so the record and the control-group path it printed travel beside the read
///  instead of deciding anything before the removal is allowed to unmount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheTaskWeighed = { holder; record; whereItRuns };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHolderTheTaskWeighed {
    /// What one read of this task proved about it.
    pub(crate) holder: AHolderTheReadProved,
    /// The record that pair was read from,
    /// which the set is asked about.
    pub(crate) record: ProcessRecord,
    /// The control-group path the task's own line printed,
    /// which the set compares by path.
    pub(crate) where_it_runs: String,
}

/// What:
///  Everything the arm needs to make the act once for one removal.
/// Why:
///  The order hands the plan and the clone,
///  the scan hands the holders,
///  and the arm's own read decides whether it acts here or in a child,
///  so one value carries the whole question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActTheArmMakes = { slot; dataset; commonDir; datasetGuid; holders; reread; rest; recordsRoot; detached; blind; namespaces; claim; trace };
/// ```
pub(crate) struct TheActTheArmMakes<'a> {
    /// The slot the removal is about.
    pub(crate) slot: &'a str,
    /// The clone's dataset name.
    pub(crate) dataset: &'a str,
    /// The checkout whose plans folder holds the plan the child rereads.
    pub(crate) common_dir: &'a Path,
    /// The clone's GUID.
    pub(crate) dataset_guid: u64,
    /// One entry per holder namespace the scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
    /// The removal's own reader of the plan the child rereads.
    pub(crate) reread: &'a dyn Fn(&ThePlanToReread<'_>) -> Result<(), String>,
    /// The rest of this removal, which the detached child makes.
    pub(crate) rest: &'a dyn TheRestOfTheRemoval,
    /// The tree the kernel's process records are read under.
    pub(crate) records_root: &'a Path,
    /// Whether this call is the detached child's own,
    /// which sits in neither the command's session nor its ancestry.
    pub(crate) detached: bool,
    /// The reads a scan could not make that say it did not read every namespace
    /// it meant to,
    /// one sentence each,
    /// which refuse the act before any signal.
    pub(crate) blind: &'a [String],
    /// The reads of a holder namespace's tasks,
    /// which a release answers from `/proc` and a control states.
    pub(crate) namespaces: &'a dyn AHolderNamespacesTasks,
    /// The claim the command holds on the slot,
    /// which the detached child takes over before it acts.
    pub(crate) claim: TheClaimTheChildTakesOver,
    /// The two files the child files its answer and its own lines in,
    /// and the request its answer names.
    pub(crate) trace: TheForcedActsTrace<'a>,
}

/// What:
///  What a namespace no task of which is shown to hold the clone is,
///  in the read that meets it.
/// Why:
///  A copy that nothing of its namespace is shown to hold can be unmounted
///  only from inside that namespace,
///  and this build has no route that does,
///  so the removal stops on it once the clone has left its slot.
///  The same read made before the unmount names a namespace the removal can
///  still unmount as a whole,
///  so refusing there would refuse a removal that is going to work,
///  and the state is what decides which of the two the read is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnEmptyNamespace = 'is-no-refusal-yet' | 'refuses-the-removal';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AnEmptyNamespace {
    /// The clone stands at its slot, so the read refuses nothing for it.
    IsNoRefusalYet,
    /// The clone has left its slot, so a namespace whose copy nothing holds refuses the removal.
    RefusesTheRemoval,
}

/// What:
///  Everything a read of the holders proves,
///  without the removal's own unit or its caller.
/// Why:
///  These are the facts a two-force removal can settle before it asks for the
///  unmount,
///  because none of them needs the plan, the request's nonce or the command's own
///  record:
///  the namespace's tasks,
///  each task's record and namespace,
///  what it holds,
///  a locked holder that is a unit of the account's manager,
///  and the kind the table gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAReadWeighs = { slot; recordsRoot; holders };
/// ```
pub(crate) struct TheHoldersAReadWeighs<'a> {
    /// The slot the removal is about,
    /// which an empty namespace's sentence names.
    pub(crate) slot: &'a str,
    /// The tree the kernel's process records are read under,
    /// which names each task's kind.
    pub(crate) records_root: &'a Path,
    /// One entry per holder namespace the scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
}

/// What:
///  Every task of every holder namespace,
///  with what each read showed,
///  or the sentence that stops the removal.
/// Why:
///  A task this account may not read,
///  a locked holder that is a unit of the account's own manager,
///  and a kind the table does not end by ending its blockers each refuse
///  whole before any signal,
///  because the removal ends a process only where a read shows it holds the clone.
///  Nothing here reads the command's own unit, its caller or the never-end set,
///  so the same read runs twice:
///  before the unmount, where a refusal leaves the clone at its slot,
///  and after the plan, where the act's answer may end what it proved.
///
/// # Errors
/// A holder namespace whose tasks could not be listed,
/// a task whose record or namespace could not be read,
/// a namespace whose copy no task of it is shown to hold and the caller says
/// that refuses,
/// a locked holder that is a unit of the account's own manager,
/// or a kind the table does not end by ending its blockers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = theTasksTheActWeighs({ slot, recordsRoot, holders }, readRecord, namespaces, anEmptyNamespace);
/// ```
pub(crate) fn the_tasks_the_act_weighs<Read>(
    request: &TheHoldersAReadWeighs<'_>,
    read: &Read,
    namespaces: &dyn AHolderNamespacesTasks,
    an_empty_namespace: AnEmptyNamespace,
) -> Result<Vec<AHolderTheTaskWeighed>, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let mut weighed: Vec<AHolderTheTaskWeighed> = Vec::new();
    for holder in request.holders {
        let tasks: Vec<PathBuf> = namespaces
            .the_processes_of(holder.namespace.as_str())
            .map_err(|reason| return cannot_end(&holder.namespace, reason.as_str()))?;
        let locked: bool = namespaces.is_locked(holder.task.as_path());
        let mount_points: Vec<PathBuf> = holder
            .mounts
            .iter()
            .map(|mount| return mount.mount_point.clone())
            .collect();
        let before: usize = weighed.len();
        for task in tasks {
            // What: the number the process folder itself names.
            // Why:  the folder the read is made of is `/proc/<pid>`, so its own name is the number a record and a
            //  signal take, and a folder that names no number is one this act cannot name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = theNumberOfAProcessFolder(task); if (pid === undefined) continue;
            // ```
            let Some(pid) = the_number_of_a_process_folder(task.as_path()) else {
                continue;
            };
            if weighed[before..]
                .iter()
                .any(|already| return already.holder.proved.pid == pid)
            {
                continue;
            }
            let record: ProcessRecord = match read(pid) {
                ReadOutcome::Found(record) if !record.has_exited() => record,
                ReadOutcome::Found(_record) => continue,
                ReadOutcome::Gone => continue,
                ReadOutcome::Blind {
                    errno,
                    word,
                } => {
                    return Err(cannot_end(
                        holder.namespace.as_str(),
                        format!(
                            "the record of task {pid} could not be read ({}: errno {errno})",
                            word.word()
                        )
                        .as_str(),
                    ));
                }
            };
            // What: the namespace the task is in now, and nothing when the task ended before this read.
            // Why:  a number that no longer names a task of the holder's namespace is not the holder the scan named,
            //  and a link that has gone is a task that ended, so neither is a signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const now = namespaces.theNamespaceOf(task); if (now !== holder.namespace) continue;
            // ```
            let now: String = match namespaces.the_namespace_of(task.as_path()) {
                Ok(now) => now,
                Err(_ended) => continue,
            };
            if now != holder.namespace {
                continue;
            }
            let how: HowItHolds =
                match namespaces.why_this_task_holds(task.as_path(), mount_points.as_slice()) {
                    TaskHolds::Holds(how) => how,
                    TaskHolds::DoesNotHold if locked => HowItHolds::LockedNamespace,
                    TaskHolds::DoesNotHold => continue,
                    TaskHolds::Gone => continue,
                    TaskHolds::Unreadable(reason) => {
                        return Err(cannot_end(
                        holder.namespace.as_str(),
                        format!(
                            "what task {pid} of that namespace holds could not be read ({reason})"
                        )
                        .as_str(),
                    ));
                    }
                };
            // What: the control-group line the task printed, or nothing when the task ended before this read.
            // Why:  the sparing comparison must never be made against a line this act could not read: a task whose
            //  group is unknown could be one the removal never ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = namespaces.theControlGroupLineOf(task); if (line === undefined) continue;
            // ```
            let Ok(line) = namespaces.the_control_group_line_of(task.as_path()) else {
                continue;
            };
            if locked && names_the_accounts_own_unit(line.as_str()) {
                return Err(cannot_end(
                    holder.namespace.as_str(),
                    format!(
                        "task {pid} of that namespace is a service unit of this account's own user manager, which a forced removal stops through that manager before it ends anything, and no stop is made here"
                    )
                    .as_str(),
                ));
            }
            let kind: HolderKind = the_kind_of(request.records_root, task.as_path(), locked);
            let row = ending_of(kind).map_err(|missing| {
                return cannot_end(holder.namespace.as_str(), missing.to_string().as_str());
            })?;
            if !ends_blockers(row.ending) {
                return Err(cannot_end(
                    holder.namespace.as_str(),
                    format!(
                        "task {pid} is of kind {}, whose ending this build gives as {}, which is not the blockers' end",
                        row.kind.word(),
                        row.ending.word()
                    )
                    .as_str(),
                ));
            }
            // What: the control-group path this task's own line printed, which the sparing comparison reads.
            // Why:  a task of the requester's own unit or of a group above it is spared by the path alone, and a line
            //  that names no unit still prints a path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const whereItRuns = thePathTheLinePrints(line) ?? '';
            // ```
            let where_it_runs: String = the_path_the_line_prints(line.as_str()).unwrap_or_default();
            weighed.push(AHolderTheTaskWeighed {
                holder: AHolderTheReadProved {
                    at: holder.at.clone(),
                    namespace: holder.namespace.clone(),
                    mounts: holder.mounts.clone(),
                    proved: AHolderProvedEndable {
                        kind,
                        pid: record.pid,
                        started: record.started,
                    },
                    command: String::from(record.command.text()),
                    session: record.session,
                    how,
                },
                record,
                where_it_runs,
            });
        }
        if weighed.len() == before
            && !locked
            && an_empty_namespace == AnEmptyNamespace::RefusesTheRemoval
        {
            return Err(cannot_end(
                holder.namespace.as_str(),
                format!(
                    "the clone stands at {} and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace",
                    the_mount_points(holder)
                )
                .as_str(),
            ));
        }
    }
    return Ok(weighed);
}

/// What:
///  Every task of every holder namespace the act may end,
///  with the half of the never-end set that spares it,
///  or the sentence that stops the act.
/// Why:
///  The act compares each holder against the unit the command spares and the
///  caller it never ends,
///  and both are read from the command's own record,
///  which exists only after the plan wrote the request,
///  so this half runs where the plan is and the read half runs twice.
///  A namespace whose copy no task of it is shown to hold refuses here,
///  because the clone has left its slot by the time this runs.
///
/// # Errors
/// Everything `the_tasks_the_act_weighs` refuses,
/// including a namespace no task of which is shown to hold the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const weighed = theWeighingTheActMakes(request, readRecord, chain, set, namespaces);
/// ```
pub(super) fn the_weighing_the_act_makes<Read>(
    request: &TheActTheArmMakes<'_>,
    read: &Read,
    chain: &CallerChain,
    set: &TheNeverEndSet,
    namespaces: &dyn AHolderNamespacesTasks,
) -> Result<Vec<AHolderTheActWeighed>, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let proved: Vec<AHolderTheTaskWeighed> = the_tasks_the_act_weighs(
        &TheHoldersAReadWeighs {
            slot: request.slot,
            records_root: request.records_root,
            holders: request.holders,
        },
        read,
        namespaces,
        AnEmptyNamespace::RefusesTheRemoval,
    )?;
    let mut weighed: Vec<AHolderTheActWeighed> = Vec::with_capacity(proved.len());
    for task in proved {
        weighed.push(AHolderTheActWeighed {
            at: task.holder.at,
            namespace: task.holder.namespace,
            mounts: task.holder.mounts,
            proved: task.holder.proved,
            command: task.holder.command,
            session: task.holder.session,
            how: task.holder.how,
            protected: the_command_may_not_end(chain, &task.record),
            spared: the_holder_the_set_spares(set, &task.record, task.where_it_runs.as_str())
                .map(|(_pid, half)| return half),
            spared_by_group: String::from(set.the_group_a_sentence_names()),
        });
    }
    return Ok(weighed);
}

/// What:
///  Whether one holder's control-group line names a unit of this account's own
///  user manager.
/// Why:
///  A locked holder that is such a unit is stopped through that manager first,
///  and only a stop that failed or a unit that came back has its tasks ended
///  (`holder_endings.rs`,
///  `HolderKind::LockedUnitHolder`),
///  so a read that says it is one keeps the act from ending its tasks first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = theUnitOfTheAccountsManager(line, geteuid()).isOk();
/// ```
fn names_the_accounts_own_unit(line: &str) -> bool {
    // SAFETY: `geteuid` reads this process's credentials and cannot fail.
    let ours: u32 = unsafe { libc::geteuid() };
    return the_unit_of_the_accounts_manager(line, ours).is_ok();
}

/// What:
///  Which row of the act's table one task falls in.
/// Why:
///  A task of a locked namespace takes that namespace's row,
///  and every other task is told by the account it runs as,
///  which is the one fact a scan of this account may read about a task it did
///  not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = locked ? 'locked-holder' : sameAccount(task) ? 'session-task' : 'other-account-task';
/// ```
fn the_kind_of(
    records_root: &Path,
    task: &Path,
    locked: bool,
) -> HolderKind {
    if locked {
        return HolderKind::LockedHolder;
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
///  The account is what tells the table's same-account kind from another
///  account's,
///  and a read that fails answers the narrower kind so the act refuses a
///  signal it could not justify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = stat(recordsRoot + '/self').uid === stat(task).uid;
/// ```
fn same_account(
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
///  Whether the command's own protected set names one holder,
///  so no process beneath the command may end it.
/// Why:
///  The set is the fifth answer's:
///  the command itself,
///  the command's session leader,
///  and every ancestor of the command,
///  and a holder it names is ended only by the child the command detaches,
///  because a command cannot end the session it prints into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spared = record.pid === chain.caller.pid || record.pid === chain.caller.session || chain.ancestors.some(a => a.pid === record.pid);
/// ```
pub(super) fn the_command_may_not_end(
    chain: &CallerChain,
    record: &ProcessRecord,
) -> bool {
    if record.pid == chain.caller.pid && record.started == chain.caller.started {
        return true;
    }
    if record.pid == chain.caller.session {
        return true;
    }
    return chain
        .ancestors
        .iter()
        .any(|ancestor| return ancestor.pid == record.pid && ancestor.started == record.started);
}

/// What:
///  The mount points of one holder namespace,
///  as that namespace spells them,
///  for a sentence.
/// Why:
///  A person reads where the copy stands rather than a namespace's number
///  alone,
///  and a namespace with several mounts needs every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((m) => m.mountPoint).join(', ');
/// ```
fn the_mount_points(holder: &AHolderTheScanNamed) -> String {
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = cannotEnd(namespace, 'the reason');
/// ```
fn cannot_end(
    namespace: &str,
    reason: &str,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal could not name the processes that hold the clone in mount namespace {namespace}: {reason}. Nothing was ended and nothing else was changed"
        ),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_weighing_the_act_makes_tests.rs"]
mod tests;

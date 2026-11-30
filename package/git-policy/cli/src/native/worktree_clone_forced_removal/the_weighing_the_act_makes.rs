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
    AHolderItCannotEnd,
    AHolderTheScanNamed,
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
use crate::worktree_clone_forced_removal::the_never_end_set::{
    TheNeverEndSet,
    the_holder_the_set_spares,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::the_path_the_line_prints;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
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
///  Every task of every holder namespace the act may end,
///  with what each read showed,
///  or the sentence that stops the act.
/// Why:
///  A namespace whose copy nothing of it is shown to hold,
///  a task this account may not read,
///  a locked holder that is a unit of the account's own manager,
///  and a kind the table does not end by ending its blockers each refuse
///  the whole act before any signal,
///  because the act ends a process only where a read shows it holds the clone.
///
/// # Errors
/// A holder namespace whose tasks could not be listed,
/// a task whose record or namespace could not be read,
/// a namespace whose copy no task of it is shown to hold,
/// a locked holder that is a unit of the account's own manager,
/// or a kind the table does not end by ending its blockers.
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
    let mut weighed: Vec<AHolderTheActWeighed> = Vec::new();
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
                .any(|already| return already.proved.pid == pid)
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
            weighed.push(AHolderTheActWeighed {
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
                protected: the_command_may_not_end(chain, &record),
                spared: the_holder_the_set_spares(set, &record, where_it_runs.as_str())
                    .map(|(_pid, half)| return half),
                spared_by_group: String::from(set.the_group_a_sentence_names()),
            });
        }
        if weighed.len() == before && !locked {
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

//! What:
//!  Every refusal a read of the holders can prove,
//!  and every task it proves the act may end:
//!  each holder namespace's tasks,
//!  which of them something shows to hold the clone,
//!  and the kind the table gives each one.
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
//!  Every holder is read by number and start time and checked against the
//!  namespace the scan named,
//!  so a number the kernel gave another process after the scan is never taken
//!  for the holder.
//!  These are the reads alone:
//!  no never-end set,
//!  no requester and no plan,
//!  which is what lets a two-force removal make them before it asks for the
//!  unmount,
//!  and lets the act make them again after the plan for a holder that appeared
//!  in between
//!  (`the_weighing_the_act_makes.rs` adds the set's half).
//!  Nothing here signals,
//!  stops or ends anything:
//!  the answer is a list of the tasks the act may end,
//!  with what each read showed,
//!  or the sentence that stops the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proved = theTasksTheActWeighs({ recordsRoot, holders }, readRecord, namespaces, anEmptyNamespace);
//! // one entry per task something shows to hold the clone, or a refusal sentence
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
};

use crate::process::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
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
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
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
    /// The clone stands at its slot,
    /// so the read refuses nothing for it.
    IsNoRefusalYet,
    /// The clone has left its slot,
    /// so a namespace whose copy nothing holds refuses the removal.
    RefusesTheRemoval,
}

/// What:
///  Everything a read of the holders proves,
///  without the removal's own unit or its caller.
/// Why:
///  These are the facts a two-force removal can settle before it asks for the
///  unmount,
///  because none of them needs the plan,
///  the request's nonce or the command's own
///  record:
///  the namespace's tasks,
///  each task's record and namespace,
///  what it holds,
///  a locked holder that is a unit of the account's manager,
///  and the kind the table gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAReadWeighs = { recordsRoot; holders };
/// ```
pub(crate) struct TheHoldersAReadWeighs<'a> {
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
///  Nothing here reads the command's own unit,
///  its caller or the never-end set,
///  so the same read runs twice:
///  before the unmount,
///  where a refusal leaves the clone at its slot,
///  and after the plan,
///  where the act's answer may end what it proved.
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
            .map_err(|reason| {
                return cannot_end(
                    &holder.namespace,
                    reason.as_str(),
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
                );
            })?;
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
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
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
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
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
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
                ));
            }
            let kind: HolderKind = the_kind_of(request.records_root, task.as_path(), locked);
            let row = ending_of(kind).map_err(|missing| {
                return cannot_end(
                    holder.namespace.as_str(),
                    missing.to_string().as_str(),
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
                );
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
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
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
                WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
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
///  One refusal sentence about one holder namespace,
///  with the state the removal is in when the read makes it.
/// Why:
///  Every refusal here names the namespace and the read that stopped the act,
///  so a person knows which holder to look at and why nothing was ended;
///  the state clause says what the removal had already changed,
///  which is nothing at all before the unmount
///  and a clone already out of its slot with a plan standing after the plan,
///  and the way back from whichever of the two it is.
///  A sentence that said "nothing else was changed" of an unmounted clone sent a person
///  to a state nothing had told them about,
///  and named no command that reaches it
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = cannotEnd(namespace, 'the reason', WhatTheRemovalHasChanged.TheCloneLeftItsSlotAndAPlanStands);
/// ```
fn cannot_end(
    namespace: &str,
    reason: &str,
    changed: WhatTheRemovalHasChanged,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal could not name the processes that hold the clone in mount namespace {namespace}: {reason}. Nothing was ended.\n{changed}",
            changed = what_the_removal_has_changed(namespace, changed)
        ),
    };
}

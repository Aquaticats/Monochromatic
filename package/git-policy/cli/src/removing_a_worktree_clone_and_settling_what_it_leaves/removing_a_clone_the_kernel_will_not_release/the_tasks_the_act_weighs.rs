//! What:
//!  Every refusal a read of the holders can prove,
//!  and every task it proves the act may end:
//!  each holder namespace's tasks,
//!  which of them something shows to hold the clone,
//!  and the kind the table gives each one.
//! Why:
//!  The scan names a holder by its mount namespace and keeps one thread as evidence that the namespace holds a copy
//!  (`the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder`),
//!  and that thread need not use the clone at all:
//!  a container helper,
//!  a sandbox supervisor or a background command may share a table whose copy nothing of it touches,
//!  so a signal to the lowest thread of a namespace ends a bystander
//!  (`the_tasks_a_holder_namespace_has.rs` is the read that decides instead).
//!  Every holder is read by number and start time and checked against the namespace the scan named,
//!  so a number the kernel gave another process after the scan is never taken
//!  for the holder.
//!  These are the reads alone:
//!  no never-end set,
//!  no requester and no plan,
//!  which is what lets a two-force removal make them before it asks for the unmount,
//!  and lets the act make them again after the plan for a holder that appeared in between
//!  (`the_weighing_the_act_makes.rs` adds the set's half).
//!  Nothing here signals,
//!  stops or ends anything:
//!  the answer is the tasks the act may end,
//!  with what each read showed,
//!  the tasks a refused read kept it from weighing,
//!  or the sentence that stops the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proved = theTasksTheActWeighs({ recordsRoot, holders }, readRecord, namespaces, anEmptyNamespace);
//! // one entry per task something shows to hold the clone, or a refusal sentence
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
};

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::{
    Ending,
    HolderKind,
    ending_of,
    ends_blockers,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_podman_idle_pause::{
    the_only_podman_idle_pause,
    the_podman_pause_refusal_words,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::the_path_the_line_prints;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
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
///  A copy that nothing of its namespace is shown to hold can be unmounted only from inside that namespace,
///  and this build has no route that does,
///  so the removal stops on it once the clone has left its slot.
///  The same read made before the unmount names a namespace the removal can still unmount as a whole,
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
///  These are the facts a two-force removal can settle before it asks for the unmount,
///  because none of them needs the plan,
///  the request's nonce or the command's own record:
///  the namespace's tasks,
///  each task's record and namespace,
///  what it holds,
///  whether a locked holder's line names a unit of the account's own manager,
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
///  One task of a holder namespace the act did not weigh,
///  with the read that was refused and what the kernel answered.
/// Why:
///  The removal goes on without this task,
///  signals nothing to it,
///  and a person has to know it was passed over:
///  a task it could not weigh may be the one that still holds the clone,
///  whose last destroy then fails busy after the clone's history is gone
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "Four Low findings of the forced removal",
///  the option the session took for issue 6821).
///  So the number the task stands by,
///  the namespace it was listed in,
///  and the file and answer of the refused read are the whole of what its line needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ATaskTheActCouldNotWeigh = { pid; namespace; at; answer };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ATaskTheActCouldNotWeigh {
    /// The process number the task's own folder names.
    pub(crate) pid: i32,
    /// The mount namespace the scan named and the task was listed in.
    pub(crate) namespace: String,
    /// The file the refused read was made of,
    /// which the line names.
    pub(crate) at: String,
    /// What the file or the kernel answered,
    /// which the line names.
    pub(crate) answer: String,
}

impl ATaskTheActCouldNotWeigh {
    /// What:
    ///  The line the removal's report prints about this task.
    /// Why:
    ///  It names the process,
    ///  the namespace it was listed in,
    ///  the file the read was made of,
    ///  and what the kernel answered,
    ///  and then says the two things a person acts on:
    ///  that the removal did not end it,
    ///  and that it may still hold the clone.
    ///  The file and the answer are another program's text and enter the line
    ///  through the escape for the backticks it wraps them in
    ///  (`AGENTS.md` rule `SYB`),
    ///  and the namespace is the scan's own value,
    ///  shown as every other sentence of this act shows it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const line = `two forces were given, and task ${pid} of mount namespace ${namespace} could not be weighed: \`${at}\` answered \`${answer}\`, so this removal did not end it, and it may still hold the clone`;
    /// ```
    pub(crate) fn said(&self) -> String {
        return format!(
            "two forces were given, and task {} of mount namespace {} could not be weighed: `{}` answered `{}`, so this removal did not end it, and it may still hold the clone",
            self.pid,
            self.namespace,
            shown_so_it_cannot_rewrite_the_line(
                self.at.as_str(),
                TheWrappingAroundTheName::Backticks,
            ),
            shown_so_it_cannot_rewrite_the_line(
                self.answer.as_str(),
                TheWrappingAroundTheName::Backticks,
            ),
        );
    }
}

/// What:
///  What one read of every holder namespace's tasks answered:
///  the tasks the act may end,
///  and the tasks whose placement it could not read.
/// Why:
///  The two travel together because they are one read of the same list:
///  a task is either weighed or passed over,
///  and a caller that took only the first would be back to a skip with no word
///  (issue 6821).
///  A caller that wants refusals alone,
///  the read made before the unmount,
///  drops the second and prints nothing,
///  which is why the answer is a value and not a sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTasksTheActWeighed = { weighed; couldNotWeigh };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct TheTasksTheActWeighed {
    /// One entry per task something showed to hold the clone.
    pub(crate) weighed: Vec<AHolderTheTaskWeighed>,
    /// One entry per task a refused read kept the act from weighing.
    pub(crate) could_not_weigh: Vec<ATaskTheActCouldNotWeigh>,
}

/// What:
///  Every task of every holder namespace,
///  with what each read showed,
///  or the sentence that stops the removal.
/// Why:
///  A task this account may not read,
///  and a kind the table does not end by ending its blockers each refuse whole before any signal,
///  because the removal ends a process only where a read shows it holds the clone.
///  A locked holder that is a unit of this account's own manager is no refusal:
///  its row's ending is the stop of that unit,
///  which the act makes after every refusal this read can prove
///  (`the_stops_the_act_makes.rs`).
///  A task whose own namespace link or control-group line this account may not read is no refusal:
///  the removal goes on as it did,
///  signals nothing to that task,
///  and answers it as one it could not weigh,
///  whose line a person reads in the removal's report
///  (issue 6821 and the record that decided it),
///  while a read that answers that the task ended is churn and is skipped without a word.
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
/// a task whose record could not be read,
/// a namespace whose copy no task of it is shown to hold and the caller says
/// that refuses,
/// or a kind the table does not end by ending its blockers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = theTasksTheActWeighs({ recordsRoot, holders }, readRecord, namespaces, anEmptyNamespace);
/// ```
pub(crate) fn the_tasks_the_act_weighs<Read>(
    request: &TheHoldersAReadWeighs<'_>,
    read: &Read,
    namespaces: &dyn AHolderNamespacesTasks,
    an_empty_namespace: AnEmptyNamespace,
) -> Result<TheTasksTheActWeighed, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    // What: one holder namespace whose only process is Podman's idle pause process, which no removal signals.
    // Why:  the kernel locked the copy that process's namespace holds, so no unmount reaches it, and the same process
    //  is the one every running container of its account joined; a removal that refuses here and names Podman's command
    //  stops before any signal, and a namespace with a container or a second process keeps the treatment it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.holders.length === 1) {
    //   const pid = theOnlyPodmanIdlePause(holder.task, holder.namespace, recordsRoot);
    //   if (pid !== undefined) throw new PodmanPauseRefusal(holder, pid);
    // }
    // ```
    if let [holder] = request.holders
        && let Some(pid) = the_only_podman_idle_pause(
            holder.task.as_path(),
            holder.namespace.as_str(),
            request.records_root,
        )
    {
        let mounts: Vec<(u64, String)> = holder
            .mounts
            .iter()
            .map(|mount| {
                return (mount.mount_id, mount.mount_point.display().to_string());
            })
            .collect();
        return Err(AHolderItCannotEnd {
            said: the_podman_pause_refusal_words(holder.namespace.as_str(), mounts.as_slice(), pid),
        });
    }
    let mut weighed: Vec<AHolderTheTaskWeighed> = Vec::new();
    let mut could_not_weigh: Vec<ATaskTheActCouldNotWeigh> = Vec::new();
    for holder in request.holders {
        let tasks: Vec<PathBuf> = namespaces
            .the_processes_of(holder.namespace.as_str())
            .map_err(|reason| return cannot_end(&holder.namespace, reason.as_str()))?;
        // What: the answer "locked", asked only where the one process the scan kept as evidence is read to be in the
        //  holder's mount namespace now.
        //  `the_namespace_of(..) == Ok(..)` is true only when that read succeeded and named the holder's namespace,
        //  and `&&` stops at the first `false`, so the lock is never asked about a process that is not shown to be here.
        // Why:  whether the kernel locked a copy is a fact of the namespace that holds it, asked through one process,
        //  and a process that has left the namespace since the scan, or a number the kernel gave another process,
        //  would answer for a namespace that is not the holder's (issue 6900).
        //  A read that fails is `Err`, which is never equal to `Ok(..)`, so the namespace is read as not locked,
        //  the answer that ends only a task a read shows to hold the clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let here = false;
        // try { here = namespaces.theNamespaceOf(holder.task) === holder.namespace; } catch { /* not shown to be here */ }
        // const locked = here && namespaces.isLocked(holder.task);
        // ```
        let locked: bool = namespaces.the_namespace_of(holder.task.as_path())
            == Ok(holder.namespace.clone())
            && namespaces.is_locked(holder.task.as_path());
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
            // What: the namespace the task is in now,
            //  why a refused read of it was refused,
            //  and nothing when the task ended before this read.
            // Why:  a number that no longer names a task of the holder's namespace is not the holder the scan named,
            //  and a link that has gone is a task that ended, so neither is a signal.
            //  A link this account may not read is a task the removal did not weigh: it is skipped as it was,
            //  and its line says which process, which file and what the kernel answered (issue 6821).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const now = namespaces.theNamespaceOf(task); if (now !== holder.namespace) continue;
            // ```
            let now: String = match namespaces.the_namespace_of(task.as_path()) {
                Ok(now) => now,
                Err(WhyTheTaskWasNotRead::TheTaskEnded) => continue,
                Err(WhyTheTaskWasNotRead::Refused {
                    at,
                    answer,
                }) => {
                    could_not_weigh.push(ATaskTheActCouldNotWeigh {
                        pid,
                        namespace: holder.namespace.clone(),
                        at,
                        answer,
                    });
                    continue;
                }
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
            // What: the control-group line the task printed,
            //  or nothing when the task ended before this read,
            //  and a task the read was refused for still goes on unweighed and named.
            // Why:  the sparing comparison must never be made against a line this act could not read: a task whose
            //  group is unknown could be one the removal never ends.
            //  A read this account is refused is no reason to end the rest silently:
            //  the task keeps its number and the report names it (issue 6821).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = namespaces.theControlGroupLineOf(task); if (line === undefined) continue;
            // ```
            let line: String = match namespaces.the_control_group_line_of(task.as_path()) {
                Ok(line) => line,
                Err(WhyTheTaskWasNotRead::TheTaskEnded) => continue,
                Err(WhyTheTaskWasNotRead::Refused {
                    at,
                    answer,
                }) => {
                    could_not_weigh.push(ATaskTheActCouldNotWeigh {
                        pid,
                        namespace: holder.namespace.clone(),
                        at,
                        answer,
                    });
                    continue;
                }
            };
            // What: whether this locked holder's line names a service unit of this account's own user manager, which is
            //       the one locked holder this removal stops through that manager rather than refusing.
            // Why:  only a locked holder can be such a unit, and the read of the line is the one fact that tells the two
            //  locked routes apart, so it is asked once here and carried into the kind below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ofOurUnit = locked && namesTheAccountsOwnUnit(line);
            // const kind = theKindOf(recordsRoot, task, locked, ofOurUnit);
            // ```
            let of_our_unit: bool = locked && names_the_accounts_own_unit(line.as_str());
            let kind: HolderKind =
                the_kind_of(request.records_root, task.as_path(), locked, of_our_unit);
            let row = ending_of(kind).map_err(|missing| {
                return cannot_end(holder.namespace.as_str(), missing.to_string().as_str());
            })?;
            // What: whether the act has a route for the row's ending, which is either the signal stage or the stop of the
            //       account's own unit and the stage its own fallback runs.
            // Why:  a row whose ending this act cannot make refuses whole, and the stop is one of the two endings this
            //  act reaches for a task it weighed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!endsBlockers(ending) && ending !== 'stop-the-accounts-own-unit-and-go-on') throw refusal;
            // ```
            if !ends_blockers(row.ending) && row.ending != Ending::StopTheAccountsOwnUnitThenGoOn {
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
    return Ok(TheTasksTheActWeighed {
        weighed,
        could_not_weigh,
    });
}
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
fn names_the_accounts_own_unit(line: &str) -> bool {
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
fn the_kind_of(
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
///  A person reads where the copy stands rather than a namespace's number alone,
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
fn cannot_end(
    namespace: &str,
    reason: &str,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal could not name the processes that hold the clone in mount namespace {namespace}: {reason}. Nothing was ended."
        ),
    };
}

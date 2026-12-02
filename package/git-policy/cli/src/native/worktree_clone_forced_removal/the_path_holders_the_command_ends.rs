//! What:
//!  The path holders of the command's own mount namespace a two-force removal ends before it asks for the clone's unmount:
//!  each one weighed against the two halves of the never-end set,
//!  refused in the act's own sentence when the removal may not end it,
//!  and ended through the pin,
//!  `SIGTERM`,
//!  the wait,
//!  `SIGKILL` and the wait of the signal stage when it may,
//!  with the act's own two lines for each ending.
//! Why:
//!  A shell standing in a clone keeps that clone's unmount refused with `EBUSY`,
//!  and the owner's answer of 2026-11-30 puts the ending of such a holder before the plan:
//!  "the removal ends a process that holds the clone through its working directory,
//!  an open file,
//!  its executable or a mapped file,
//!  so that the unmount can succeed" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)").
//!  The read that finds those holders is round C1's (`the_path_holders_the_commands_namespace_has.rs`),
//!  and this is the ending that read's rows are weighed for.
//!  Nothing here chooses an ending:
//!  every signal travels through the stage's own pin,
//!  the set's two halves decide what may be ended,
//!  and a holder this removal may not end stops the act with the act's own sentence and the state the removal is still in,
//!  before anything is signalled:
//!  the worktree stands mounted at its slot,
//!  with no plan written and no process ended.
//!  One answer leaves a holder alone without a word:
//!  a process that has ended,
//!  which is churn and holds nothing.
//!  A holder whose own record or control-group line this account may not read is not that answer either:
//!  it is no proof that the removal may end it,
//!  so it is not signalled,
//!  the act goes on with the holders it could read,
//!  and the report gains the removal's own line for a task it could not weigh,
//!  which names the process,
//!  the file the kernel refused and the kernel's answer (issue 6821 and issue 6874).
//!  That is the choice the record takes for this state
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  the paragraph on issue 6821 that begins "The session takes the reader's option B instead"):
//!  the removal goes on as it does today,
//!  the process it could not weigh is not signalled,
//!  and the report names it.
//!  Stopping instead would add a refusal,
//!  which is the direction the owner had declined for the neighbouring state.
//!  No claim of this file rests on a stand-in:
//!  every read is the kernel's or a fixture's,
//!  and the controls that show it start children of this account and end them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = thePathHoldersTheCommandEnds({ slot, dataset, namespace, mountId, holders, requester, recordsRoot, window, read, namespaces, chain, set }, sleep);
//! made.lines; // [ 'two forces were given, so this removal ended process 4242 (...) …', "forced-removal blocker-ended …" ]
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    TheEndingsItMade,
};
use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::worktree_clone_forced_removal::blocker_end::{
    Blocker,
    EndResult,
    TheRequestThatEndsHolders,
    end_the_holders_the_request_names,
};
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::{
    the_refusal_of_a_holder_a_half_spares,
    the_refusal_of_a_holder_the_command_may_not_end,
};
use crate::worktree_clone_forced_removal::the_lines_of_the_endings_before_the_plan::{
    AnEndingBeforeThePlan,
    the_lines_of_the_endings_before_the_plan,
};
use crate::worktree_clone_forced_removal::the_never_end_set::{
    TheNeverEndSet,
    the_holder_the_set_spares,
};
use crate::worktree_clone_forced_removal::the_path_holders_the_commands_namespace_has::{
    APathHolderTheCommandsNamespaceHas,
    AReadThatShowsAPathHolder,
};
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    a_holder_that_would_not_end,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::the_path_the_line_prints;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    WhyTheTaskWasNotRead,
};
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    the_command_may_not_end,
};
use std::path::PathBuf;

/// What:
///  Everything one pre-plan ending of the command's own namespace asks about:
///  the slot and the clone its sentences name,
///  the holders round C1's read answered,
///  the process that asks,
///  and the reads and the set that decide what may be done with each of them.
/// Why:
///  The sentence names the slot and the clone,
///  the stage's authority is the requester's own pin,
///  the set is read from the command's own record and unit,
///  and the reads are the kernel's,
///  so one value carries the whole question and no caller can pair one clone's sentence with another clone's holders.
///  The namespace and the mount are the command's own:
///  it is the copy whose unmount those holders refuse,
///  so its identity and its mount number are stated by the caller rather than found again here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersTheCommandEndsBeforeThePlan = { slot; dataset; namespace; mountId; holders; requester; recordsRoot; window; read; namespaces; chain; set };
/// ```
pub struct TheHoldersTheCommandEndsBeforeThePlan<'a> {
    ///  The slot the removal is about,
    ///  which every sentence names.
    pub(super) slot: &'a str,
    ///  The clone's dataset name,
    ///  which the `blocker-ended` line repeats.
    pub(super) dataset: &'a str,
    ///  The command's own mount namespace's kernel identity,
    ///  such as `mnt:[4026532001]`,
    ///  which every line about an ending names.
    pub(super) namespace: &'a str,
    ///  The mount the command's own namespace keeps the clone at,
    ///  as the caller read it,
    ///  which the `blocker-ended` line carries.
    pub(super) mount_id: u64,
    ///  One row per holder round C1's read answered for this clone.
    pub(super) holders: &'a [APathHolderTheCommandsNamespaceHas],
    ///  The process that asks,
    ///  whose pin is the authority of every signal.
    pub(super) requester: &'a CallerIdentity,
    ///  The tree the kernel's process records are read under,
    ///  which a release names as `/proc` and a control states.
    pub(super) records_root: &'a std::path::Path,
    ///  The wait the stage keeps between a signal and its look.
    pub(super) window: TimeoutWindow,
    ///  One reader of the machine's process records,
    ///  which a control plants and a release answers from the kernel.
    pub(super) read: &'a dyn Fn(i32) -> ReadOutcome,
    ///  The reads of one task's own control-group line,
    ///  which is the only read that says whether the set spares a holder by the group it runs in.
    pub(super) namespaces: &'a dyn AHolderNamespacesTasks,
    ///  The walk from the command to the first process,
    ///  which proves whether a holder is one this command may not end in place.
    pub(super) chain: &'a CallerChain,
    ///  The two halves of the processes a removal spares,
    ///  read from the command's own record and unit.
    pub(super) set: &'a TheNeverEndSet,
}

/// What:
///  End the holders this command may end now,
///  or refuse with the act's own sentence and the state the removal is in,
///  and answer the removal's own lines:
///  one for each task it could not weigh,
///  and then the act's own two lines for each holder it ended.
/// Why:
///  The holder a person's own shell leaves in the clone refuses the clone's unmount,
///  so a removal with two forces ends it before it asks for that unmount and before its plan,
///  with every refusal this removal can make still ahead of it.
///  Every holder is weighed first and every signal comes after the last weight,
///  so a holder this removal may not end stops the act while nothing has been signalled:
///  the set's halves are the account's manager,
///  the machine's first process,
///  the group above the requester's unit and the requester's own unit,
///  and the command's own session and ancestors are the ones it may not end in place.
///  A holder that outlasts the kill,
///  or one the kernel stops answering for,
///  stops the act too,
///  and the sentence says what it ended before it stopped.
///  A task the act could not weigh stops nothing:
///  it is left unsignalled and named
///  (issue 6821,
///  and the record's option B for issue 6874).
///
/// # Throws The act's sentence for a holder the set spares or the command may not end,
///  and the sentence for an ending that did not finish,
///  each with the state the removal is still in,
///  which is a worktree mounted at its slot with no plan written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = thePathHoldersTheCommandEnds(request, sleep);   // throws AHolderItCannotEnd
/// ```
pub fn the_path_holders_the_command_ends(
    request: &TheHoldersTheCommandEndsBeforeThePlan<'_>,
    wait: &mut dyn FnMut(std::time::Duration),
) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
    let mut weighed: Vec<AHolderTheActWeighed> = Vec::with_capacity(request.holders.len());
    // What: the removal's own lines for the tasks this account may not read, which nothing is signalled to.
    // Why:  the recorded choice for that state is that the removal goes on,
    //  the process it could not weigh is not signalled,
    //  and the report names it (issue 6821, and the record's option B for issue 6874).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unweighed: string[] = [];
    // ```
    let mut unweighed: Vec<String> = Vec::new();
    for holder in request.holders {
        match the_one_holder_weighed(request, holder)? {
            TheWeighingOfOneHolder::EndsTheHolder(one) => weighed.push(one),
            TheWeighingOfOneHolder::CouldNotWeigh(task) => unweighed.push(task.said()),
            TheWeighingOfOneHolder::IsNoHolderNow => continue,
        }
    }
    if weighed.is_empty() {
        // What: no holder of this read is one the act may end, so nothing is signalled and the only lines are the
        //       ones about the tasks it could not weigh.
        // Why:  a removal that nothing holds pays this read and goes on to its unmount, and a line for an ending it
        //       never made would claim an ending that did not happen; a task it could not weigh is still owed its
        //       line, because nothing proves it holds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { lines: unweighed };
        // ```
        return Ok(TheEndingsItMade {
            lines: unweighed,
        });
    }
    let endable: Vec<AHolderProvedEndable> = weighed.iter().map(|one| return one.proved).collect();
    // What: every ending one request makes, through the stage's own pin, ask and kill.
    // Why:  one mechanism serves every kind the table ends by ending its blockers, and the request is refused whole
    //       rather than served in part, so no holder is left unmentioned by the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stage = endTheHoldersTheRequestNames({ requester: { pid, started }, holders: endable }, window, wait);
    // ```
    let stage = end_the_holders_the_request_names(
        &TheRequestThatEndsHolders {
            requester: Blocker {
                pid: request.requester.pid,
                started: request.requester.started,
            },
            holders: endable.as_slice(),
        },
        request.window,
        &mut *wait,
    )
    .map_err(|refusal| return the_refusal_before_the_plan(request.slot, refusal.said))?;
    let mut made: Vec<String> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    for (blocker, result) in &stage.endings {
        let Some(one) = weighed
            .iter()
            .find(|one| return one.proved.pid == blocker.pid)
        else {
            continue;
        };
        match result {
            // What: a holder this removal ended, by the ask, by the kill, or by having gone on its own.
            // Why:  a person reads which process went, what it was and where it stood, and the `blocker-ended` line
            //       keeps the same facts in the record's own fields; a holder that left on its own is no failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // made.push(...theLinesOfTheEndingsBeforeThePlan({ holder: one, result, dataset, nonce }));
            // ```
            EndResult::ExitedAfterTheAsk | EndResult::Killed | EndResult::Gone => {
                made.extend(the_lines_of_the_endings_before_the_plan(
                    &AnEndingBeforeThePlan {
                        holder: one,
                        result: *result,
                        dataset: request.dataset,
                        nonce: &request.requester.nonce,
                    },
                ));
            }
            // What: a holder the act asked, killed and still found there, or one whose pin could not be proved.
            // Why:  the act stops on it, and the sentence names it in the same shape the act after the plan uses for
            //       a holder it could not end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // left.push(`process ${pid} (${command}) in mount namespace ${ns} (${result.word()})`);
            // ```
            other => left.push(format!(
                "process {} ({}) in mount namespace {} ({})",
                one.proved.pid,
                shown_so_it_cannot_rewrite_the_line(
                    one.command.as_str(),
                    TheWrappingAroundTheName::Parentheses,
                ),
                one.namespace,
                other.word()
            )),
        }
    }
    if stage.caller_gone || !left.is_empty() {
        // What: the tasks the act could not weigh, and then the sentence that says where the act stopped.
        // Why:  a refused act answers one sentence instead of the lines it would have printed, and a task it could
        //  not weigh is no part of that refusal: without this its line would be lost with the endings a refusal
        //  drops, which is the loss the child's own act guards against (issue 6821).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = [...unweighed, refusalSentence]; return err(report.join('\n'));
        // ```
        let mut report: Vec<String> = unweighed;
        report.push(the_refusal_of_an_ending_that_did_not_finish(
            request.slot,
            left.as_slice(),
            made.as_slice(),
            stage.caller_gone,
        ));
        return Err(AHolderItCannotEnd {
            said: report.join("\n"),
        });
    }
    // What: the lines of the tasks the act could not weigh, and then the lines of the endings it made.
    // Why:  a task it could not weigh may be the one that still holds the clone,
    //  so a person reads what was passed over before what was done,
    //  which is the order the act after the plan prints the same two lists in (issue 6821).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [...unweighed, ...made];
    // ```
    let mut lines: Vec<String> = unweighed;
    lines.extend(made);
    return Ok(TheEndingsItMade {
        lines,
    });
}

/// What:
///  What one row of round C1's read answered when the act weighed it:
///  a holder the act may end,
///  the task it could not weigh,
///  or nothing at all.
/// Why:
///  A process that ended holds nothing and is left without a word,
///  while a process whose own record or control-group line this account may not read is neither a holder proved
///  endable nor a holder that ended:
///  the act signals nothing to it and answers the removal's line for a task it could not weigh,
///  so the three answers travel apart and no caller can take the third for the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWeighingOfOneHolder = { kind: 'ends-the-holder'; holder } | { kind: 'could-not-weigh'; task } | { kind: 'is-no-holder-now' };
/// ```
enum TheWeighingOfOneHolder {
    ///  A holder this act may end,
    ///  with every fact the ending and its two lines need.
    EndsTheHolder(AHolderTheActWeighed),
    ///  A task this account may not read,
    ///  which nothing is signalled to and whose line the report prints.
    CouldNotWeigh(ATaskTheActCouldNotWeigh),
    ///  A holder that had ended,
    ///  which is churn and leaves no line.
    IsNoHolderNow,
}

/// What:
///  One holder of the command's own namespace,
///  weighed against the set and against the command's protected set,
///  or the task this account may not read,
///  or nothing when this removal leaves it alone.
/// Why:
///  A process that ended holds nothing and is left without a word,
///  and a read this account may not make now is neither an ending nor a holder:
///  it is a task the act did not weigh,
///  so nothing is signalled to it and its line names it,
///  because the group this act could not read could be one the removal never ends (issues 6821 and 6874).
///  A holder the removal may not end is refused here,
///  before any signal,
///  with the act's own sentence and the state the removal is still in,
///  and the set's halves are asked before the command's protected set because they are the answer a person can act on by leaving the folder.
///
/// # Throws The act's sentence for a holder the set spares,
///  and the act's sentence for one the command may not end in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const one = theOneHolderWeighed(request, holder);   // throws AHolderItCannotEnd
/// ```
fn the_one_holder_weighed(
    request: &TheHoldersTheCommandEndsBeforeThePlan<'_>,
    holder: &APathHolderTheCommandsNamespaceHas,
) -> Result<TheWeighingOfOneHolder, AHolderItCannotEnd> {
    let record: ProcessRecord = match (request.read)(holder.proved.pid) {
        ReadOutcome::Found(record) if !record.has_exited() => record,
        ReadOutcome::Found(_ended) => return Ok(TheWeighingOfOneHolder::IsNoHolderNow),
        ReadOutcome::Gone => return Ok(TheWeighingOfOneHolder::IsNoHolderNow),
        // What: the record the kernel would not answer, named as the act's own line names such a task.
        // Why:  a record this account may not read is no proof that the removal may end the holder and no proof that
        //       it ended, so it is not signalled and the act goes on with the holders it could read,
        //       with the removal's own line for a task it could not weigh (issues 6821 and 6874).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'could-not-weigh', task: { pid, namespace, at: `${recordsRoot}/${pid}`, answer: `${word}: errno ${errno}` } };
        // ```
        ReadOutcome::Blind {
            errno,
            word,
        } => {
            return Ok(TheWeighingOfOneHolder::CouldNotWeigh(
                the_task_the_act_could_not_weigh(
                    request,
                    holder,
                    request.records_root.join(holder.proved.pid.to_string()),
                    format!("{}: errno {errno}", word.word()),
                ),
            ));
        }
    };
    // What: the folder `/proc` keeps this holder under, which the trait's reads take.
    // Why:  round C1's row names the holder by its number and its start time, and its own control-group line is read
    //       from the tree the request names at the folder that number spells.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const task = join(recordsRoot, String(holder.proved.pid));
    // ```
    let task: PathBuf = request.records_root.join(holder.proved.pid.to_string());
    // What: the unified control-group line this holder printed, whole.
    // Why:  the set's halves are decided by number and by the group a process runs in, and a line this account may not
    //       read is no proof that the removal may end it, so such a line stops the act and is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = namespaces.theControlGroupLineOf(task); if (refused) throw taskTheActCouldNotWeigh(...);
    // ```
    let line: String = match request.namespaces.the_control_group_line_of(task.as_path()) {
        Ok(line) => line,
        Err(WhyTheTaskWasNotRead::TheTaskEnded) => {
            return Ok(TheWeighingOfOneHolder::IsNoHolderNow);
        }
        Err(WhyTheTaskWasNotRead::Refused {
            at,
            answer,
        }) => {
            return Ok(TheWeighingOfOneHolder::CouldNotWeigh(
                the_task_the_act_could_not_weigh(request, holder, PathBuf::from(at), answer),
            ));
        }
    };
    let where_it_runs: String = the_path_the_line_prints(line.as_str()).unwrap_or_default();
    let one: AHolderTheActWeighed = AHolderTheActWeighed {
        at: format!(
            "this command's own mount namespace {} keeps the clone at {}",
            request.namespace,
            holder.mount_point.display()
        ),
        namespace: String::from(request.namespace),
        mounts: vec![AHeldMount {
            mount_id: request.mount_id,
            mount_point: holder.mount_point.clone(),
        }],
        proved: holder.proved,
        command: holder.command.clone(),
        session: holder.session,
        how: the_acts_word(holder.how),
        protected: the_command_may_not_end(request.chain, &record),
        spared: the_holder_the_set_spares(request.set, &record, where_it_runs.as_str())
            .map(|(_pid, half)| return half),
        spared_by_group: String::from(request.set.the_group_a_sentence_names()),
    };
    if let Some(half) = one.spared {
        return Err(AHolderItCannotEnd {
            said: the_refusal_of_a_holder_a_half_spares(
                request.slot,
                &one,
                half,
                WhatTheRemovalHasChanged::NothingYet,
            ),
        });
    }
    if one.protected {
        return Err(AHolderItCannotEnd {
            said: the_refusal_of_a_holder_the_command_may_not_end(
                request.slot,
                &one,
                WhatTheRemovalHasChanged::NothingYet,
            ),
        });
    }
    return Ok(TheWeighingOfOneHolder::EndsTheHolder(one));
}

/// What:
///  The act's answer for a row round C1's read wrote,
///  in the word this act's own sentence and line use for that read.
/// Why:
///  The read that finds a path holder of the command's own namespace spells seven reads in its own words,
///  and two of them have no word in this table until the round that prints a line for them adds one:
///  a running program and a bound socket.
///  Every arm is spelled out rather than answered by a catch-all,
///  so a read a later round adds to the other table stops this build compiling instead of being reported as a word that would be false of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const how: HowItHolds = { 'working-directory': 'working-directory', root: 'root', … }[read];
/// ```
fn the_acts_word(how: AReadThatShowsAPathHolder) -> HowItHolds {
    return match how {
        AReadThatShowsAPathHolder::WorkingDirectory => HowItHolds::WorkingDirectory,
        AReadThatShowsAPathHolder::Root => HowItHolds::Root,
        AReadThatShowsAPathHolder::OpenFile => HowItHolds::OpenFile,
        AReadThatShowsAPathHolder::RunningProgram => HowItHolds::RunningProgram,
        AReadThatShowsAPathHolder::Mapping => HowItHolds::Mapping,
        AReadThatShowsAPathHolder::Socket => HowItHolds::Socket,
    };
}

/// What:
///  The removal's own answer for one holder whose own files it could not read:
///  the process,
///  the namespace it was listed in,
///  the file the kernel refused and what the kernel answered.
/// Why:
///  A holder round C1's read showed to hold the clone,
///  whose record or control-group line this account may not read now,
///  is no holder the removal may end and no holder that ended either:
///  the act signals nothing to it and goes on,
///  and this value carries the facts its line needs,
///  in the shape the weighing of issue 6821 already answers for a task it could not weigh,
///  so one line serves both places instead of a second wording for one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { pid: holder.proved.pid, namespace: request.namespace, at: at.display().toString(), answer };
/// ```
fn the_task_the_act_could_not_weigh(
    request: &TheHoldersTheCommandEndsBeforeThePlan<'_>,
    holder: &APathHolderTheCommandsNamespaceHas,
    at: PathBuf,
    answer: String,
) -> ATaskTheActCouldNotWeigh {
    return ATaskTheActCouldNotWeigh {
        pid: holder.proved.pid,
        namespace: String::from(request.namespace),
        at: at.display().to_string(),
        answer,
    };
}

/// What:
///  The sentence a person reads when the act could not finish the endings it began,
///  with the state the removal is still in.
/// Why:
///  A holder that outlasted the kill,
///  one whose pin could not be proved,
///  and a requester that went mid-act are three causes a person meets with two different next acts,
///  and the lines of what the act already ended are the part no later command restores.
///  The reason line is the removal's own sentence for an ending it could not finish,
///  and the state is the pre-plan one:
///  the clone is still mounted at its slot and no plan was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${aHolderThatWouldNotEnd(slot, reason, whatWasLeft)}\n${whatTheRemovalHasChanged(slot, 'nothing-yet')}`
/// ```
fn the_refusal_of_an_ending_that_did_not_finish(
    slot: &str,
    left: &[String],
    made: &[String],
    the_requester_went: bool,
) -> String {
    // What: why no further signal was sent, in this act's own cause.
    // Why:  a requester that went and a holder that would not end send a person to two different next acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = theRequesterWent ? '…' : `…${left.join('\n')}`;
    // ```
    let reason: String = if the_requester_went {
        String::from(
            "the process that asked for this removal went before the act had ended every holder, so no further signal was sent, and this line cannot say which of the holders it had already asked did end",
        )
    } else {
        format!(
            "{}: the act stops at a holder it could not end, and no further signal is sent",
            left.join("\n")
        )
    };
    // What: what this act ended before it stopped, as the lines that would have gone into the report.
    // Why:  a person who reads that the act stopped has to know what it already did, because no later command
    //       restores a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itEnded = made.length === 0 ? 'It ended no holder.' : `It ended:\n${made.join('\n')}`;
    // ```
    let it_ended: String = if made.is_empty() {
        String::from("It ended no holder.")
    } else {
        format!("It ended:\n{}", made.join("\n"))
    };
    return format!(
        "{}\n{}",
        a_holder_that_would_not_end(slot, reason.as_str(), it_ended.as_str()),
        what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
    );
}

/// What:
///  One refusal the signal stage made,
///  with the state the removal is still in.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why,
///  and a person's next act depends on the clone still standing at its slot with no plan written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${refusal.said}\n${whatTheRemovalHasChanged(slot, 'nothing-yet')}`
/// ```
fn the_refusal_before_the_plan(
    slot: &str,
    said: String,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{}\n{}",
            said,
            what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
        ),
    };
}

///  Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_path_holders_the_command_ends_tests.rs"]
mod tests;

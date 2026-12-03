//! What:
//!  The child that takes the act out of the session of the command that asked:
//!  the fork,
//!  the session and the group it leads,
//!  the plan it rereads,
//!  the holders it ends,
//!  the rest of the removal it makes,
//!  and the receipt it files for a person who reads afterwards.
//! Why:
//!  The command cannot end its own session leader or one of its ancestors,
//!  and a process beneath either dies with it,
//!  so the child the project's fifth answer of 2026-11-28 describes
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The removal detaches itself before it ends its own session")
//!  is the only process that may end them and still reach the act's last step.
//!  The rest of the removal travels as `TheRestOfTheRemoval`,
//!  because the removal's own folder may not be named by this one,
//!  so the child makes the same order's remaining steps from a value the order handed it.
//!
//!  The design is that the line names the reason,
//!  and the act hands a removal to a child for two of them:
//!  a holder the command runs beneath,
//!  and a holder of the unit or control group the command itself runs in.
//!  So the reason is read from the weighing that made the decision (`TheReasonTheChildIsAsked`)
//!  and never written into the line,
//!  because a line naming the first reason for the second holder sent a person to look
//!  for an ancestor that was not there
//!  (the gate read of 2026-12-01,
//!  item 1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, reread, (held) => makeTheChildsAnswer(request, dataset, held));
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::TheRestOfTheAct;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    ThePlanToReread,
    WhereTheActWasMade,
};
/// What:
///  The escape a name written by another program goes through before it enters a line,
///  and the wrapping this file's sentences put such a name in.
/// Why:
///  The unit or control group this command runs in is a name systemd or a launcher chose,
///  so a byte of it that closes the backticks or starts a line would rewrite the sentence a person reads:
///  the escape is the last step before that name reaches them
///  (`AGENTS.md` rule `SYB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shownSoItCannotRewriteTheLine, TheWrappingAroundTheName } from '.../shown_so_it_cannot_rewrite_the_line';
/// ```
use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
/// What:
///  The status every removal that did not finish answers with,
///  which the removal's command path hands a stop that went to a child.
/// Why:
///  The line below names the status this command ends with,
///  and the command answers the one this constant holds,
///  so a line that wrote the number out would be a second statement of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSED_EXIT_CODE } from '.../subvolume_command';
/// ```
use crate::subvolume_command::REFUSED_EXIT_CODE;
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_receipt::TheActsAnswer;
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::process_session_record::ReadOutcome;
use crate::worktree_clone_forced_removal::removal_progress_file::ProgressFile;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::end_here;
use crate::worktree_clone_forced_removal::the_childs_report::ChildRefusal;
use crate::worktree_clone_forced_removal::the_detached_child::{
    THE_OUTSIDE_DIRECTORY,
    TheDetachRefused,
    TheHandedRequest,
    ThePlanToReread as TheChildsPlan,
    detach,
};
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::TheDetachedChild;
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use std::path::Path;

/// What:
///  Take the act out of this command's session and make it in a child of its own.
/// Why:
///  The command cannot end its own session leader or an ancestor,
///  and a process beneath either dies with it,
///  so the child the fifth answer describes is the only process that may end them
///  and still reach the act's last step.
///  The child rereads the plan the order wrote before it ends anything,
///  records itself as the requester,
///  and files the receipt a person reads once the terminal is gone.
///  The tasks the act's own weighing could not read travel with it,
///  because the lines file beside the receipt is the only place a person reads
///  what was passed over once this child has ended anything
///  (issue 6821).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = detach(handed, reread, (held) => makeTheChildsAct(held));
/// ```
pub(super) fn detach_the_act<'a, Read>(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    could_not_weigh: &[ATaskTheActCouldNotWeigh],
    reasons: &TheReasonTheChildIsAsked,
    read: &Read,
    chain: &CallerChain,
    requester: &CallerIdentity,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let ancestry: RecordedAncestry = RecordedAncestry::of_the_caller(chain, read).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "two forces were given, and {}, and the set the detached child may end could not be recorded, so nothing was ended: {refusal}\n{}",
                reasons.why(),
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    })?;
    let dataset: DatasetGuid = the_guid(request)?;
    let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
        return AHolderItCannotEnd {
            said: refusal.to_string(),
        };
    })?;
    let progress: ProgressFile =
        ProgressFile::live(dataset, requester.nonce.clone(), window.heartbeat());
    let handed: TheHandedRequest<'_> = TheHandedRequest {
        ancestry: &ancestry,
        plan: TheChildsPlan {
            common_dir: request.common_dir,
            dataset,
        },
        trace: request.trace,
        progress: &progress,
        command: requester,
        outside: Path::new(THE_OUTSIDE_DIRECTORY),
        claim: &request.claim,
    };
    // What: the child is beneath none of the holders it was handed, so none of the command's own set protects them.
    // Why:  the protected set is the command's, and the child is the process the fifth answer makes the act's caller,
    //  so the weighing's answer travels to it unchanged and only the read that made it decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const others = weighed;
    // ```
    let others: &[AHolderTheActWeighed] = weighed;
    // What: the tasks the act's own read could not weigh, which its lines name and which it signals nothing to.
    // Why:  the command's terminal may be gone by the time the child ends anything, and the lines file beside the
    //  receipt is where a person reads what was passed over (issue 6821).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unweighed = couldNotWeigh;
    // ```
    let unweighed: &[ATaskTheActCouldNotWeigh] = could_not_weigh;
    // What: what `detach` answered, sorted by whether any act can follow the refusal it may have made.
    // Why:  a refusal before any child exists, or a child's own word that a call stopped it before it acted, ended
    //  nothing and says so, and a refusal once a child exists does not prove that, so its sentence says the act may
    //  be running and the answer is the one the order leaves the slot's claim to the child for (issue 6899).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = detach(handed, reread, act);   // 'no-act-follows' throws the refusal, 'the-act-may-be-running' returns its own sentence
    // ```
    let child: TheDetachedChild = match detach(
        &handed,
        |place: &TheChildsPlan<'_>| {
            return (request.reread)(&ThePlanToReread {
                common_dir: place.common_dir,
                dataset_guid: place.dataset.value(),
            });
        },
        |held| return make_the_childs_answer(request, dataset, others, unweighed, held),
    ) {
        Ok(child) => child,
        Err(TheDetachRefused::NoActFollows(refusal)) => {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and {}, and the child that may end it could not be started ({}: {}), so nothing was ended.\n{}",
                    reasons.why(),
                    refusal.calling,
                    refusal.said,
                    what_the_removal_has_changed(
                        request.slot,
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                    )
                ),
            });
        }
        Err(TheDetachRefused::TheActMayBeRunning(refusal)) => {
            return Ok(WhereTheActWasMade::TheChildMayBeRunning {
                said: the_line_naming_a_child_that_may_be_running(request, reasons, &refusal),
            });
        }
    };
    return Ok(WhereTheActWasMade::InAChildOfItsOwnSession {
        number: child.number,
        session: child.session,
        group: child.group,
        receipt: request.trace.receipt.to_path_buf(),
        said: the_line_naming_a_child(request, reasons, &child),
    });
}

/// What:
///  The one line the command prints when the rest of its removal went on in a child of its own session:
///  the reason the act could not be made where it stood,
///  what that child is,
///  what this command had already done,
///  what the child does,
///  what a person can do about the holder,
///  where the two files the child leaves stand,
///  the status the command ends with,
///  and where a person reads what the act came to.
/// Why:
///  A stranger has to tell this stop from a removal that changed nothing:
///  by this call the clone is already unmounted from its slot and its destruction plan already stands,
///  and a line saying the command "changed nothing else" was false of the slot and sent nobody to the
///  receipt (the alpha.58 read's Findings 6 and 10).
///  The answer is a file and not the handler's receipts folder,
///  which is a folder root owns and where no answer of this act is ever filed,
///  and the lines of what the child ended and destroyed are a second file,
///  so the line names each by what it is
///  (the second-pass read of 0.6.1-alpha.60,
///  finding L3).
///  The status is named because this command ends while the removal is unfinished,
///  so the line carries the status every unfinished removal answers with,
///  read from `REFUSED_EXIT_CODE` rather than written out.
///  The reason is the weighing's own answer and not a sentence this file chose:
///  the act is handed on for a holder the command runs beneath and for a holder of the group
///  the command itself runs in,
///  and from the release that first printed it until this line the second holder was told the first
///  reason (the gate read of 2026-12-01,
///  item 1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theLineNamingAChild(request, reasons, child, receipt));
/// ```
fn the_line_naming_a_child(
    request: &TheActTheArmMakes<'_>,
    reasons: &TheReasonTheChildIsAsked,
    child: &TheDetachedChild,
) -> String {
    // What: the slot as one shell word, quoted where the text becomes a command and nowhere earlier, and the `--`
    //       that ends `git worktree remove`'s options before it.
    // Why:  a slot is a folder name a person typed and may hold a space, a quote, a `$`, a backtick or a line break,
    //       so printed bare it reaches Git as several operands or as shell syntax, and one that begins with a dash
    //       reaches it as an option: on Git 2.56.1 `git worktree remove -rf` read `-rf` as options and refused with
    //       its usage, while `git worktree remove -- -rf` removed that worktree.
    // Gotcha: this folder may not take `crate::shell_quote` itself,
    //       because `rust/folder-uses-links` closes it against the folder that holds the quoter and no allow-list
    //       line may be added, so the line asks the delegation the crate already keeps beside the quoter,
    //       `lock::stale_ref_lock_message::shell_quote`, which takes a path's own bytes to the one quoter and
    //       decides no spelling of its own.
    //       A slot is a name, so a bare name that begins with a dash cannot dodge the option reading;
    //       `--` is what makes such a name the operand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(request.slot));
    // ```
    let quoted_slot: String = crate::stale_ref_lock_message::shell_quote(Path::new(request.slot));
    return format!(
        "two forces were given, and {}, so the rest of the removal of the slot `{slot}` ({dataset}) went on in a child of its own session (process {number}, session {session}, group {group}).\n\
         This command had already unmounted the clone from its slot and written the destruction plan, and that plan stands. The child ends those holders, makes the rest of the removal, and files its answer in the receipt file {receipt} and the lines of what it ended and destroyed in the lines file {lines}.\n\
         {can_do}\n\
         This command ends here with status {status} and says nothing further. While the plan stands, each command this repository forwards prints one line of that answer, and `git worktree remove -- {quoted_slot}` adopts the plan and finishes the removal.\n",
        reasons.why(),
        slot = request.slot,
        dataset = request.dataset,
        number = child.number,
        session = child.session,
        group = child.group,
        receipt = request.trace.receipt.display(),
        lines = request.trace.lines.display(),
        can_do = reasons.what_a_person_can_do(),
        status = REFUSED_EXIT_CODE
    );
}

/// What:
///  The one line the command prints when the rest of its removal was handed to a child that did not say which
///  session it started:
///  the reason the act could not be made where it stood,
///  what the child did not say,
///  what this command had already done,
///  where the record of what the child ended is,
///  that the slot's claim is the child's,
///  what a person may not run until the child has ended,
///  and the status the command ends with.
/// Why:
///  The child says its session before it makes the act,
///  and a command that stopped waiting for that line does not know whether the child took the claim,
///  is making the act or has ended,
///  so the line says that the act may be running and sends a person to the receipt and the lines,
///  and it says nothing of what was or was not ended,
///  which was a sentence false of a child that goes on (issue 6899).
///  A cancel run beside a child that still destroys would put the clone back at its slot under it,
///  so the line holds the cancel back until the child has ended,
///  and the way to finish is the removal again,
///  which adopts the plan.
///  The slot's claim is the child's because the order leaves it there:
///  a command on the slot meets the child's process while it works,
///  and one that finds the claim's owner gone takes the slot under the claim's own rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theLineNamingAChildThatMayBeRunning(request, reasons, refusal));
/// ```
fn the_line_naming_a_child_that_may_be_running(
    request: &TheActTheArmMakes<'_>,
    reasons: &TheReasonTheChildIsAsked,
    refusal: &ChildRefusal,
) -> String {
    // What: the slot as one shell word, quoted where the text becomes a command, as the line beside this one does.
    // Why:  a slot is a folder name a person typed and may hold a space, a quote, a `$` or a backtick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(request.slot));
    // ```
    let quoted_slot: String = crate::stale_ref_lock_message::shell_quote(Path::new(request.slot));
    return format!(
        "two forces were given, and {}, so the rest of the removal of the slot `{slot}` ({dataset}) was handed to a child of its own session, and that child did not say which session it started ({refusal}), so the act may be running.\n\
         This command had already unmounted the clone from its slot and written the destruction plan, and that plan stands. The child's receipt at {receipt} and the lines it files at {lines} are the record of what it ended and destroyed: read them before anything else.\n\
         This command left the slot's claim to the child, so while the child works a command on this slot is refused with the child's process (a removal or a cancel says `a forced act is in flight`). Run no `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` until the child has ended, because the child goes on making the removal and a cancel would put the clone back at its slot while the child still destroys it. Once the child has ended, `git worktree remove -- {quoted_slot}` adopts the plan and finishes the removal.\n\
         This command ends here with status {status}.\n",
        reasons.why(),
        slot = request.slot,
        dataset = request.dataset,
        receipt = request.trace.receipt.display(),
        lines = request.trace.lines.display(),
        status = REFUSED_EXIT_CODE
    );
}

/// What:
///  Why the act went on in a child of the command's own session,
///  as the weighing found it:
///  a holder the command may not end where it stands,
///  a holder of the unit or control group the command itself runs in,
///  or both together.
/// Why:
///  The two are different next acts for a person,
///  so a line that named one for the other sends them to a process they cannot find.
///  The other reasons a holder is spared are no reason to hand the act on:
///  the machine's first process and anything above the command's own unit refuse the removal in both reads,
///  so no answer of this shape names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReasonTheChildIsAsked = 'a-process-this-command-may-not-end' | { kind: 'in-this-commands-group'; group } | { kind: 'both'; group };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum TheReasonTheChildIsAsked {
    /// A holder is a process this command may not end where it stands:
    /// the command itself,
    /// the leader of its own session,
    /// or a program it was started from.
    AProcessThisCommandMayNotEnd,
    /// A holder stands in the unit or control group the command itself runs in,
    /// which is the group's own name as the never-end set reads it.
    AProcessOfItsOwnGroup {
        /// The unit's name,
        /// or the group's path where the line names no unit.
        group: String,
    },
    /// Both of the above,
    /// each by its own reading.
    Both {
        /// The unit's name,
        /// or the group's path where the line names no unit.
        group: String,
    },
}

impl TheReasonTheChildIsAsked {
    /// What:
    ///  Why a child is asked for,
    ///  in one clause a person who has not read this code understands:
    ///  where such a process stands,
    ///  how that place is the command's own,
    ///  and why a process there cannot be ended from where the command stands.
    /// Why:
    ///  The clause is the same words in the line and in the two refusals beside it,
    ///  so a person reads one reason rather than three spellings of it,
    ///  and neither reason is stated in a word this package invented.
    ///  The group's clause is `why_it_runs_in_group`'s,
    ///  escaped there before it enters a line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.why();
    /// ```
    pub(super) fn why(&self) -> String {
        let beneath: &str = "a process that holds the clone is one this command may not end from where it stands: this command itself, the leader of its own session, or a program it was started from, and a process that ends one of those does not go on to finish the removal";
        return match self {
            TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd => String::from(beneath),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                group,
            } => format!(
                "a process that holds the clone {}",
                why_it_runs_in_group(group.as_str())
            ),
            TheReasonTheChildIsAsked::Both {
                group,
            } => format!(
                "{beneath}, and another process that holds the clone {}",
                why_it_runs_in_group(group.as_str())
            ),
        };
    }

    /// What:
    ///  The one thing a person can do about the holder,
    ///  in a sentence of its own.
    /// Why:
    ///  The child ends that holder either way,
    ///  so the person's act is to keep the next one from being ended:
    ///  a holder the command runs beneath cannot be kept at all,
    ///  and a holder of the command's own group is kept by ending that job first or by giving the removal
    ///  a unit or scope of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.whatAPersonCanDo();
    /// ```
    pub(super) fn what_a_person_can_do(&self) -> String {
        let beneath: &str = "Nothing keeps such a process: a program the child ends cannot be restored, and every command this removal was started from stops with it.";
        let about_the_group: &str = "The child ends every process of that group that holds the clone, so a command you had running in it stops with them: end that job yourself before the removal runs again, or run the removal from a unit or scope of its own (`systemd-run --user --scope`).";
        return match self {
            TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd => String::from(beneath),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                ..
            } => String::from(about_the_group),
            TheReasonTheChildIsAsked::Both {
                ..
            } => format!("{beneath} {about_the_group}"),
        };
    }
}

/// What:
///  Why a holder of the command's own unit or control group is one no removal ends from there,
///  said of whatever holds the clone there,
///  with the group named.
/// Why:
///  The two variants that name a group say the same thing about it,
///  so the words are written once here,
///  and the group's name is the set's own answer,
///  escaped for the backticks the clause wraps it in,
///  because a person who has not read `/proc/self/cgroup` does not know the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `runs in this command's own unit or control group (\`${shown}\`), the group a shell or a service gives every command it starts, and a command that ends a process of its own group ends the job that asked for this removal`;
/// ```
fn why_it_runs_in_group(group: &str) -> String {
    return format!(
        "runs in this command's own unit or control group (`{}`), the group a shell or a service gives every command it starts, and a command that ends a process of its own group ends the job that asked for this removal",
        shown_so_it_cannot_rewrite_the_line(group, TheWrappingAroundTheName::Backticks)
    );
}

/// What:
///  The reason the act went on in a child of this command's own session,
///  read from the weighing that decided it,
///  or nothing when no holder makes the act hand on.
/// Why:
///  The act's own decision is that a holder is one the command may not end where it stands or one the
///  never-end set spares as the requester's own unit or group
///  (`the_act_the_removal_asks_for.rs`),
///  so one reading answers both whether a child is asked for and which reason the line gives,
///  and the two can never describe two different weighings.
///  The group named is the set's own answer rather than a second reading of the holder's line,
///  and the first holder that gives it is enough because every holder of one weighing was spared by one set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = theReasonsTheWeighingGave(weighed);   // one value, or nothing
/// ```
pub(super) fn the_reasons_the_weighing_gave(
    weighed: &[AHolderTheActWeighed]
) -> Option<TheReasonTheChildIsAsked> {
    // What: whether each of the two reasons holds, and the group the second one's holder stands in.
    // Why:  one pass over the weighing answers both,
    //  and a group read only where a holder was spared by it keeps the two facts of one read together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let beneath = false; let group: string | undefined;
    // for (const holder of weighed) {
    //   beneath ||= holder.protected;
    //   if (group === undefined && holder.spared === 'requester-unit') group = holder.sparedByGroup;
    // }
    // ```
    let mut beneath: bool = false;
    let mut group: Option<&str> = None;
    for holder in weighed {
        beneath = beneath || holder.protected;
        if group.is_none() && holder.spared == Some(SparedBy::RequesterUnit) {
            group = Some(holder.spared_by_group.as_str());
        }
    }
    // What: the reason the weighing gives, which is one of three shapes and nothing where it gives none.
    // Why:  a state with no reason is a state the act never asks a child in,
    //  so it answers nothing rather than a sentence with a hole in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (group === undefined) return beneath ? 'a-process-this-command-may-not-end' : undefined;
    // return beneath ? { kind: 'both', group } : { kind: 'in-this-commands-group', group };
    // ```
    let Some(named) = group else {
        return beneath.then_some(TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd);
    };
    let the_group: String = String::from(named);
    return Some(if beneath {
        TheReasonTheChildIsAsked::Both {
            group: the_group,
        }
    } else {
        TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
            group: the_group,
        }
    });
}

/// What:
///  The child's own act,
///  the answer it files for the request it reread,
///  and the lines its own steps made.
/// Why:
///  The child is in neither the recorded session nor the recorded ancestry,
///  so the protected set no longer stops it,
///  and its own identity is the request's authority.
///  A step that refused files a failed answer rather than an empty one,
///  because the receipt's grammar refuses a failed answer that names no step,
///  and the sentence it refused with is one of the lines a person reads afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, lines] = makeTheChildsAnswer(request, dataset, others, couldNotWeigh, held);
/// ```
fn make_the_childs_answer(
    request: &TheActTheArmMakes<'_>,
    dataset: DatasetGuid,
    others: &[AHolderTheActWeighed],
    could_not_weigh: &[ATaskTheActCouldNotWeigh],
    held: &crate::worktree_clone_forced_removal::the_detached_child::TheChildsRequest<'_, ()>,
) -> (TheActsAnswer, Vec<String>) {
    let requester: CallerIdentity = held.requester.clone();
    // What: the answer the child's own reread of the plan made, which no line of this act reads.
    // Why:  the reread proves a plan stands at the file before anything is ended, and the reader the order hands the
    //  child answers that proof alone (`removal_act_the_order_asks_for.rs` answers `()`), so no plan field reaches
    //  this act: it works from the slot, the dataset and the plan's own path that the request carried.
    let _the_plan_the_child_reread: &() = &held.plan;
    // What: the ancestry the child recorded of the command's session and its ancestors, which this act does not read.
    // Why:  the protected set is the command's own read and the child sits beneath none of the holders it was handed,
    //  so the weighing's answer travels to this act unchanged (`others` below), and nothing here decides by the record.
    let _recorded: &RecordedAncestry = held.handed.ancestry;
    // What: one line per holder the act ended, and the sentence of a step that stopped it.
    // Why:  the receipt's fixed fields have no room for them,
    //  and a person who reads only the receipt would learn nothing of what was ended or where the
    //  rest stopped (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    let ended = match end_here(request, others, could_not_weigh, &requester, true) {
        Ok(WhereTheActWasMade::InThisCommand {
            lines: ended,
        }) => {
            lines.extend(ended);
            None
        }
        Ok(_other) => None,
        Err(refusal) => Some(refusal.said),
    };
    // What: a holder the child could not end files a failed answer and makes no rest of the removal.
    // Why:  the clone is not proved free of holders, so the steps after the act must not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refusal) return [{ outcome: 'failed', failedStep: 'holder-unendable' }, lines];
    // ```
    if let Some(said) = ended {
        // What: the lines of the tasks this act could not weigh, which a refused act owes a person too.
        // Why:  a refused act's answer replaces the lines `end_here` would have answered, and a task the act could not
        //  weigh is no part of that refusal: without this its line would be lost with the endings a refusal drops
        //  (issue 6821).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...couldNotWeigh.map((task) => task.said()));
        // ```
        lines.extend(could_not_weigh.iter().map(|task| return task.said()));
        lines.push(said);
        return (
            TheActsAnswer {
                dataset,
                nonce: requester.nonce.clone(),
                outcome: ReceiptOutcome::Failed,
                failed_step: Some(RefusalWord::HolderUnendable),
                errno: None,
            },
            lines,
        );
    }
    // What: the rest of the removal, which the child makes after the act ended its holders.
    // Why:  the plan, its folder and the entry were read before the fork,
    //  so the child makes the same order's remaining steps from the same values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = request.rest.makeTheRest();
    // ```
    let rest: TheRestOfTheAct = request.rest.make_the_rest();
    return match rest {
        // What: an act and a rest that finished, which the receipt files as `done`.
        // Why:  a done answer is no news for the next command, and the lines say what it ended and destroyed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...rest.report); return [{ outcome: 'done' }, lines];
        // ```
        TheRestOfTheAct::Done => {
            // What: the report the finished rest left, in the lines a removal prints for what it destroyed.
            // Why:  the command's terminal is gone once the act went to a child,
            //  and the report is the only trace of a destruction that outlives the removal beyond its
            //  records, so the child files it beside the lines of its own endings
            //  (finding M1 of the second-pass read of 0.6.1-alpha.59).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.push(...request.rest.theReportOfTheRest());
            // ```
            let report: Vec<String> = request.rest.the_report_of_the_rest();
            lines.extend(report);
            (
                TheActsAnswer {
                    dataset,
                    nonce: requester.nonce.clone(),
                    outcome: ReceiptOutcome::Done,
                    failed_step: None,
                    errno: None,
                },
                lines,
            )
        }
        // What: a step of the rest that refused files a failed answer under the word the design gives
        //       an ending this build did not make, and its own sentence goes among the lines.
        // Why:  the receipt's grammar refuses a failed answer that names no step,
        //  and the step's sentence is the only thing that says which step it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(rest.said);
        // return [{ outcome: 'failed', failedStep: 'holder-unendable' }, lines];
        // ```
        TheRestOfTheAct::Stopped {
            said,
        } => {
            lines.push(said);
            (
                TheActsAnswer {
                    dataset,
                    nonce: requester.nonce.clone(),
                    outcome: ReceiptOutcome::Failed,
                    failed_step: Some(RefusalWord::HolderUnendable),
                    errno: None,
                },
                lines,
            )
        }
    };
}

/// What:
///  One clone's canonical GUID,
///  or the answer that names the value the removal handed in.
/// Why:
///  The GUID is a number the plan proved,
///  and a value that is not one is a state no removal reaches,
///  so the refusal says which value was handed in rather than guessing one,
///  and it says what the removal had already changed,
///  which is the clone's own unmount and the plan that stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGuid(request: TheActTheArmMakes): DatasetGuid
/// ```
fn the_guid(request: &TheActTheArmMakes<'_>) -> Result<DatasetGuid, AHolderItCannotEnd> {
    return DatasetGuid::parse(request.dataset_guid.to_string().as_str()).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the clone's GUID could not be named for the act, so nothing was ended: {}\n{}",
                refusal.message(),
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_childs_act_tests.rs"]
mod tests;

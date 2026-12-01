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
use crate::worktree_clone_forced_removal::the_detached_child::{
    THE_OUTSIDE_DIRECTORY,
    TheHandedRequest,
    ThePlanToReread as TheChildsPlan,
    detach,
};
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::TheDetachedChild;
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use std::path::{
    Path,
    PathBuf,
};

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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = detach(handed, reread, (held) => makeTheChildsAct(held));
/// ```
pub(super) fn detach_the_act<'a, Read>(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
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
                "two forces were given, and {}, and the set the detached child may end could not be recorded, so nothing was ended: {refusal}",
                reasons.why()
            ),
        };
    })?;
    let dataset: DatasetGuid = the_guid(request.dataset_guid)?;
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
    let child: TheDetachedChild = detach(
        &handed,
        |place: &TheChildsPlan<'_>| {
            return (request.reread)(&ThePlanToReread {
                common_dir: place.common_dir,
                dataset_guid: place.dataset.value(),
            });
        },
        |held| return make_the_childs_answer(request, dataset, others, held),
    )
    .map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "two forces were given, and {}, and the child that may end it could not be started ({}: {}), so nothing was ended",
                reasons.why(),
                refusal.calling,
                refusal.said
            ),
        };
    })?;
    let receipt: PathBuf = request.trace.receipt.to_path_buf();
    return Ok(WhereTheActWasMade::InAChildOfItsOwnSession {
        number: child.number,
        session: child.session,
        group: child.group,
        receipt: receipt.clone(),
        said: the_line_naming_a_child(request, reasons, &child, receipt.as_path()),
    });
}

/// What:
///  The one line the command prints when the rest of its removal went on in a child of its own session:
///  the reason the act could not be made where it stood,
///  what that child is,
///  what this command had already done,
///  what the child does,
///  what a person can do about the holder,
///  the status the command ends with,
///  and where a person reads what the act came to.
/// Why:
///  A stranger has to tell this stop from a removal that changed nothing:
///  by this call the clone is already unmounted from its slot and its destruction plan already stands,
///  and a line saying the command "changed nothing else" was false of the slot and sent nobody to the
///  receipt (the alpha.58 read's Findings 6 and 10).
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
    receipt: &Path,
) -> String {
    return format!(
        "two forces were given, and {}, so the rest of the removal of the slot `{slot}` ({dataset}) went on in a child of its own session (process {number}, session {session}, group {group}).\n\
         This command had already unmounted the clone from its slot and written the destruction plan, and that plan stands. The child ends those holders, makes the rest of the removal, and files its own answer in the receipts folder at {receipt}.\n\
         {can_do}\n\
         This command ends here with status {status} and says nothing further. While the plan stands, each command this repository forwards prints one line of that answer, and `git worktree remove {slot}` adopts the plan and finishes the removal.\n",
        reasons.why(),
        slot = request.slot,
        dataset = request.dataset,
        number = child.number,
        session = child.session,
        group = child.group,
        receipt = receipt.display(),
        can_do = reasons.what_a_person_can_do(),
        status = REFUSED_EXIT_CODE
    );
}

/// What:
///  Why the act went on in a child of the command's own session,
///  as the weighing found it:
///  holders of two kinds,
///  either alone or both together.
/// Why:
///  The two are different next acts for a person,
///  so a line that named one for the other sends them to a process they cannot find.
///  The other reasons a holder is spared are no reason to hand the act on:
///  the machine's first process and anything above the command's own unit refuse the removal in both reads,
///  so no answer of this shape names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReasonTheChildIsAsked = 'runs-beneath-this-command' | { kind: 'in-this-commands-group'; group } | { kind: 'both'; group };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum TheReasonTheChildIsAsked {
    /// A holder is a process this command runs beneath:
    /// the leader of its own session,
    /// a program it was started from,
    /// or the command itself.
    ARunsBeneathThisCommand,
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
    ///  The group's name is another program's text,
    ///  so it goes through the escape that keeps it from closing the backticks around it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.why();
    /// ```
    pub(super) fn why(&self) -> String {
        return match self {
            TheReasonTheChildIsAsked::ARunsBeneathThisCommand => String::from(
                "a process that holds the clone is one this command runs beneath (the leader of its own session, or a program it was started from), and a program that ends one of those ends itself",
            ),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                group,
            } => self.why_the_group(group.as_str()),
            TheReasonTheChildIsAsked::Both {
                group,
            } => format!(
                "one process that holds the clone is one this command runs beneath (the leader of its own session, or a program it was started from), and another is {}, and a program that ends either of those from here ends itself",
                self.the_group_clause(group.as_str())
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
        return match self {
            TheReasonTheChildIsAsked::ARunsBeneathThisCommand => String::from(
                "Nothing keeps that process: a program the child ends cannot be restored, and every command this removal was started from stops with it.",
            ),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                ..
            } => self.what_a_person_can_do_about_the_group(),
            TheReasonTheChildIsAsked::Both {
                ..
            } => format!(
                "Nothing keeps a process this command runs beneath, and a program the child ends cannot be restored. {}",
                self.what_a_person_can_do_about_the_group()
            ),
        };
    }

    /// What:
    ///  Why a holder of the command's own group is one a removal never ends from there,
    ///  with the group named.
    /// Why:
    ///  The two variants that name a group say the same thing about it,
    ///  so the words are written once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `a process that holds the clone is ${theGroupClause(group)}, and a command cannot end a process of the group it runs in without ending itself`;
    /// ```
    fn why_the_group(
        &self,
        group: &str,
    ) -> String {
        return format!(
            "a process that holds the clone is {}, and a command cannot end a process of the group it runs in without ending itself",
            self.the_group_clause(group)
        );
    }

    /// What:
    ///  One holder's place,
    ///  named as the command's own group.
    /// Why:
    ///  The name is the set's own answer,
    ///  escaped for the backticks the clause wraps it in,
    ///  and the clause says what such a group is,
    ///  because a person who has not read `/proc/self/cgroup` does not know the word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `in this command's own unit or control group (\`${shown}\`), the group a shell or a service gives every command it starts`;
    /// ```
    fn the_group_clause(
        &self,
        group: &str,
    ) -> String {
        return format!(
            "in this command's own unit or control group (`{}`), the group a shell or a service gives every command it starts",
            shown_so_it_cannot_rewrite_the_line(group, TheWrappingAroundTheName::Backticks)
        );
    }

    /// What:
    ///  What a person can do about a holder of the command's own group.
    /// Why:
    ///  The child ends the holder,
    ///  so the two things that keep the next one are ending the job first and giving the removal a unit of its own;
    ///  the second is the command the release's own sentence about a line that names no unit already names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'The child ends every process of that group that holds the clone, so a command you had running in it stops with them: end that job yourself before the removal runs again, or run the removal from a unit or scope of its own (`systemd-run --user --scope`).';
    /// ```
    fn what_a_person_can_do_about_the_group(&self) -> String {
        return String::from(
            "The child ends every process of that group that holds the clone, so a command you had running in it stops with them: end that job yourself before the removal runs again, or run the removal from a unit or scope of its own (`systemd-run --user --scope`).",
        );
    }
}

/// What:
///  The reason the act went on in a child of this command's own session,
///  read from the weighing that decided it,
///  or nothing when no holder makes the act hand on.
/// Why:
///  The act's own decision is that a holder is one the command runs beneath or one the never-end set spares
///  as the requester's own unit or group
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
    // if (beneath && group !== undefined) return { kind: 'both', group };
    // if (beneath) return 'runs-beneath-this-command';
    // if (group !== undefined) return { kind: 'in-this-commands-group', group: group };
    // return undefined;
    // ```
    return match (beneath, group) {
        (true, Some(named)) => Some(TheReasonTheChildIsAsked::Both {
            group: String::from(named),
        }),
        (true, None) => Some(TheReasonTheChildIsAsked::ARunsBeneathThisCommand),
        (false, Some(named)) => Some(TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
            group: String::from(named),
        }),
        (false, None) => None,
    };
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
/// const [answer, lines] = makeTheChildsAnswer(request, dataset, others, held);
/// ```
fn make_the_childs_answer(
    request: &TheActTheArmMakes<'_>,
    dataset: DatasetGuid,
    others: &[AHolderTheActWeighed],
    held: &crate::worktree_clone_forced_removal::the_detached_child::TheChildsRequest<'_, ()>,
) -> (TheActsAnswer, Vec<String>) {
    let requester: CallerIdentity = held.requester.clone();
    // What: the plan the child reread from its file, which the act it makes is for.
    // Why:  the parent's copy of the plan is a memory the fork copied, and the file is what stands
    //  after the parent is gone, so the act names the plan it read rather than the one it inherited.
    let _the_plan_the_child_reread: &() = &held.plan;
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
    let ended = match end_here(request, others, &requester, true) {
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
        // Why:  a done answer is no news for the next command, and the lines say what it ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ outcome: 'done' }, lines];
        // ```
        TheRestOfTheAct::Done => (
            TheActsAnswer {
                dataset,
                nonce: requester.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                failed_step: None,
                errno: None,
            },
            lines,
        ),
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
///  so the refusal says which value was handed in rather than guessing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGuid(value: number): DatasetGuid
/// ```
fn the_guid(value: u64) -> Result<DatasetGuid, AHolderItCannotEnd> {
    return DatasetGuid::parse(value.to_string().as_str()).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the clone's GUID could not be named for the act, so nothing was ended: {}",
                refusal.message()
            ),
        };
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_childs_act_tests.rs"]
mod tests;

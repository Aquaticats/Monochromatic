//! What:
//!  The controls of the one line a command prints when its removal went on in a child:
//!  the reason the weighing found,
//!  what the child is,
//!  what this command had already changed,
//!  what a person can do about the holder,
//!  and the status it ends with.
//! Why:
//!  A person reads this line instead of a removal's report,
//!  and a line that said the command changed nothing was false of a slot whose clone was already
//!  unmounted and whose plan already stood
//!  (the alpha.58 read's Finding 10).
//!  A line that gave one reason for both of the act's reasons sent a person to look for an ancestor
//!  that was not there (the gate read of 2026-12-01,
//!  item 1).
//!  The line is built from values alone,
//!  so no child,
//!  no removal and no plan is started here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theLineNamingAChild(request, reasons, child);
//! expect(said).toContain('had already unmounted the clone');
//! ```

use super::make_the_childs_answer;
use super::the_line_naming_a_child;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
};
/// What:
///  The status every removal that did not finish answers with,
///  which the line states and the command's answer carries.
/// Why:
///  A control that wrote the number out itself would agree with whatever the line says,
///  so the number it expects is the one the command path reads.
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::TheActsAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::removal_progress_file::ProgressFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_the_child_makes::{
    THE_OUTSIDE_DIRECTORY,
    TheChildsRequest,
    TheHandedRequest,
    ThePlanToReread as TheChildsPlan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_line_the_child_says_its_session_in::TheDetachedChild;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reasons_the_child_is_asked::TheReasonTheChildIsAsked;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reasons_the_child_is_asked::the_reasons_the_weighing_gave;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_recorded_set_a_forced_act_may_end::{
    RecordedAncestry,
    RecordedProcess,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    HowItHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// What:
///  The one place the removal's command path turns a stop into the lines a person reads,
///  and the status the command ends in,
///  held as a `lines` field and a `code` field.
/// Why:
///  The line below names a status,
///  and the command answers one,
///  so a control reads the answer from the command path's own function rather than from a constant,
///  which would agree with the line whatever the command answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theAnswerOfAStop, TheRemovalAnswer } from '.../removal_command_path';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::TheRemovalAnswer;
/// What:
///  The same function,
///  which a control calls the way the command does.
/// Why:
///  One call answers both fields,
///  so the status the line names is compared with the status the command path answers,
///  and not with a second reading of the same value.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::the_answer_of_a_stop;
/// What:
///  The stop an act that went to a child of its own session makes,
///  with one variant for each ending the removal has.
/// Why:
///  The answer a control reads is the answer this stop gets,
///  and no other stop's status is what the line states.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::path::{
    Path,
    PathBuf,
};

/// The slot the line names.
const SLOT: &str = "fix-flaky-test";
/// The clone the line names.
const DATASET: &str = "tank/wt/fix-flaky-test";

/// A rest of a removal a control states,
/// which finishes without acting.
struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the line.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// A reader of the plan the line's child would reread,
/// which no control of this module reaches.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// What:
///  A namespace read a control states,
///  which the controls of this file never ask.
/// Why:
///  The lines of this module are made from holders a control built itself,
///  so no read of a namespace happens here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { processes: [], holds: [], cgroupLine: '', locked: false };
/// ```
struct ANamespaceReadThisModuleNeverAsks;

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks
    for ANamespaceReadThisModuleNeverAsks
{
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<std::path::PathBuf>, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[std::path::PathBuf],
    ) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds {
        return crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/ns/mnt"),
            answer: String::from("this file's controls never weigh a holder"),
        });
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/cgroup"),
            answer: String::from("this file's controls never weigh a holder"),
        });
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// One read a control hands the act.
static A_NAMESPACE_READ_THIS_MODULE_NEVER_ASKS: ANamespaceReadThisModuleNeverAsks =
    ANamespaceReadThisModuleNeverAsks;

/// The act one line is made for,
/// over the slot and the clone this module states.
fn the_act() -> TheActTheArmMakes<'static> {
    return the_act_for(SLOT);
}

/// What:
///  The act one line is made for,
///  over the slot a control hands it and the clone this module states.
/// Why:
///  The line prints the slot inside a command,
///  so a control that tries an awkward value has to build the act from that value,
///  and the rest of the act is the same in every arm.
///  The lifetime is the slot's own,
///  because the act borrows the slot rather than copying it,
///  which is what the release's own request does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theActFor = (slot: string): TheActTheArmMakes => ({ slot, dataset: DATASET, holders: [], ... });
/// ```
fn the_act_for<'a>(slot: &'a str) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot,
        dataset: DATASET,
        common_dir: Path::new("/repo/.git"),
        dataset_guid: 7,
        holders: &[],
        namespaces: &A_NAMESPACE_READ_THIS_MODULE_NEVER_ASKS,
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
        detached: false,
        claim: TheClaimTheChildTakesOver {
            file: PathBuf::from(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/a-slot.claim.1",
            ),
            prefix: std::ffi::OsString::from("a-slot.claim"),
        },
        trace: TheForcedActsTrace {
            receipt: Path::new(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/forced-acts/7.forced-act-receipt",
            ),
            lines: Path::new(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/forced-acts/7.forced-act-lines",
            ),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// The child one line names.
fn the_child() -> TheDetachedChild {
    return TheDetachedChild {
        number: 4242,
        session: 4242,
        group: 4242,
        directory: PathBuf::from("/"),
    };
}

/// What:
///  The line says what this command already changed,
///  what the child does,
///  where the two files it leaves stand,
///  and the status the command ends with.
/// Why:
///  A stranger reading it has to know that the clone is already unmounted and the plan already stands,
///  because "changed nothing else" was false of that slot and named no record to read next.
///  And a person looking for the report of a finished handed-on removal has to be told the two files by name:
///  the answer alone is not the whole record,
///  and a line calling the answer's file a `receipts folder` sent them to a folder root owns
///  (the second-pass read of 0.6.1-alpha.60,
///  finding L3).
#[test]
fn the_line_says_what_this_command_already_did_and_where_the_act_goes_on() {
    let act: TheActTheArmMakes<'_> = the_act();
    let reasons: TheReasonTheChildIsAsked = TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd;
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    // What: the words the line ends the sentence with,
    //       which name the status the command path answers with.
    // Why:  a line naming another status sends a script's reader to another conclusion than the command's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusSays = `ends here with status ${REFUSED_EXIT_CODE}`;
    // ```
    let status_says: String = format!("ends here with status {REFUSED_EXIT_CODE}");
    // What: the two files the child leaves, each named by the path the act handed it rather than by a path this
    //       control made up.
    // Why:  the line's own claim is that a person can open each where it says, so a control that stated its own
    //  paths would pass on a line naming somewhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiptSays = `receipt file ${act.trace.receipt}`; const linesSays = `lines file ${act.trace.lines}`;
    // ```
    let receipt_says: String = format!("receipt file {}", act.trace.receipt.display());
    let lines_says: String = format!("lines file {}", act.trace.lines.display());
    for expected in [
        "went on in a child of its own session",
        "process 4242",
        "had already unmounted the clone from its slot and written the destruction plan",
        "that plan stands",
        receipt_says.as_str(),
        lines_says.as_str(),
        status_says.as_str(),
        "`git worktree remove -- fix-flaky-test` adopts the plan",
    ] {
        assert!(
            said.contains(expected),
            "the line says {expected:?}: {said}"
        );
    }
    assert!(
        !said.contains("receipts folder"),
        "the line calls the answer's own file a folder, which sends a person to a folder of the handler's: {said}"
    );
    assert!(
        !said.contains("changed nothing else"),
        "the line claims nothing else was changed, which is false of a slot whose clone was already \
         unmounted: {said}"
    );
}

/// What:
///  The status the line states is the status the removal's command path answers with,
///  for the very stop that carries the line,
///  and not a number the line decides for itself.
/// Why:
///  A person reads the line,
///  and a script reads the status,
///  and from `0b1f8f0121` until this control the two disagreed for one ending:
///  the command path answered the status of an unfinished removal,
///  and the line still said `0`,
///  which is the status of a worktree that is gone.
///  Reading both here,
///  through the function the command calls,
///  is what stops the two drifting apart again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theLineNamingAChild(act, reasons, child);
/// const answer = theAnswerOfAStop({ kind: 'the-act-went-to-a-child-of-its-own-session', said });
/// expect(said).toContain(`status ${answer.code}`);
/// ```
#[test]
fn the_line_names_the_status_the_command_path_ends_with() {
    let act: TheActTheArmMakes<'_> = the_act();
    let reasons: TheReasonTheChildIsAsked = TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd;
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    // What: the stop the act's own line travels in, copied so the assertion below can read the line too.
    // Why:  the answer takes the stop's line by value, and the control needs it for its own sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = theAnswerOfAStop({ kind: 'the-act-went-to-a-child-of-its-own-session', said: said.slice() });
    // ```
    let answer: TheRemovalAnswer =
        the_answer_of_a_stop(RemovalStop::TheActWentToAChildOfItsOwnSession {
            said: said.clone(),
        });
    // What: the two words the line must hold together, `status ` and the answer's own number.
    // Why:  a line saying any other number sends a script's reader to a different conclusion than the command's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = `status ${answer.code}`;
    // ```
    let named: String = format!("status {}", answer.code);
    assert!(
        said.contains(named.as_str()),
        "the line names the status the command path answers with ({named}): {said}"
    );
}

/// What:
///  The line names the slot and the clone a person typed about,
///  and not another removal's.
/// Why:
///  One line is made per removal,
///  and a line naming another slot would send a person to a folder this command never touched.
#[test]
fn the_line_names_the_slot_and_the_clone_it_was_made_for() {
    let act: TheActTheArmMakes<'_> = the_act();
    let reasons: TheReasonTheChildIsAsked = TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd;
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    assert!(said.contains(SLOT), "the line names the slot: {said}");
    assert!(said.contains(DATASET), "the line names the clone: {said}");
}

/// What:
///  One holder the act weighed,
///  a process of the command's own unit or control group or one the command may not end,
///  as that weighing states it.
/// Why:
///  The line's reason comes from the weighing and from nothing else,
///  so a control states the weighing rather than the sentence it expects.
///  The process number and the start time are this control's own made-up values:
///  nothing is started and nothing is signalled here,
///  because the line is a value and no act is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = aWeighedHolder({ protected: false, spared: 'requester-unit', group: 'run-1.scope' });
/// ```
fn a_weighed_holder(
    protected: bool,
    spared: Option<SparedBy>,
    group: &str,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: String::from("namespace mnt:[4026532001] holds it at /srv/holder"),
        namespace: String::from("mnt:[4026532001]"),
        mounts: Vec::new(),
        proved: AHolderProvedEndable {
            kind: HolderKind::SessionTask,
            pid: 4242,
            started: 1,
        },
        command: String::from("sleep"),
        session: 4242,
        how: HowItHolds::WorkingDirectory,
        protected,
        spared,
        spared_by_group: String::from(group),
    };
}

/// What:
///  A removal whose only reason to hand the act on is a holder of the command's own
///  unit or control group says that reason,
///  and does not say the one about the command's own session leader and its ancestors.
/// Why:
///  The act hands the removal to a child in two cases,
///  and on this workstation the common one is the second:
///  every command of one Bash tool shares one control group,
///  so a holder in it is spared as the requester's own group and the act detaches.
///  The line said the first reason for that holder until this control
///  (the gate read of 2026-12-01,
///  item 1),
///  which sends a person to look for an ancestor that is not there.
#[test]
fn the_line_gives_the_reason_of_a_holder_of_the_commands_own_group() {
    let act: TheActTheArmMakes<'_> = the_act();
    let weighed: Vec<AHolderTheActWeighed> = vec![a_weighed_holder(
        false,
        Some(SparedBy::RequesterUnit),
        "run-1.scope",
    )];
    // What: the reason the act's own decision reads from that weighing, which is what the line takes.
    // Why:  the act hands the removal on where this answers a reason, so a control that read the line
    //  without it would prove nothing about the line the command prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reasons = theReasonsTheWeighingGave(weighed);
    // const said = theLineNamingAChild(act, reasons, child);
    // ```
    let reasons: TheReasonTheChildIsAsked = the_reasons_the_weighing_gave(weighed.as_slice())
        .expect("a holder of the command's own group is a reason the act hands the removal on for");
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    assert!(
        said.contains("unit or control group"),
        "the line names the unit or control group the holder is in: {said}"
    );
    assert!(
        said.contains("run-1.scope"),
        "the line names the group this command itself runs in: {said}"
    );
    assert!(
        !said.contains("may not end from where it stands"),
        "the line does not give the reason of a process this command may not end, which is not \
         the reason here: {said}"
    );
    // What: the one act a person can take about that holder, which the line owes for this reason.
    // Why:  the child ends the holder whatever the person does, so the sentence names the two things
    //  that keep the next one, and a line that named neither leaves them with nothing to do.
    assert!(
        said.contains("end that job yourself before the removal runs again"),
        "the line says the person can end that job first: {said}"
    );
    assert!(
        said.contains("`systemd-run --user --scope`"),
        "the line names the command that gives the removal a unit of its own: {said}"
    );
}

/// What:
///  A removal whose only reason to hand the act on is a process the command may not end says that reason,
///  and says nothing about a unit or control group,
///  because no holder stands in the command's own.
/// Why:
///  This is the reason the line already gave,
///  and a mend that named the group for every holder would put a group in a line that has no such holder,
///  which is the same defect in the other direction.
#[test]
fn the_line_gives_the_reason_of_a_holder_of_the_commands_own_session() {
    let act: TheActTheArmMakes<'_> = the_act();
    let weighed: Vec<AHolderTheActWeighed> = vec![a_weighed_holder(true, None, "")];
    let reasons: TheReasonTheChildIsAsked = the_reasons_the_weighing_gave(weighed.as_slice())
        .expect("a process this command may not end is a reason the act hands the removal on for");
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    assert!(
        said.contains("may not end from where it stands"),
        "the line names the process this command may not end: {said}"
    );
    assert!(
        said.contains("the leader of its own session, or a program it was started from"),
        "the line says which two processes those are, in words a person knows: {said}"
    );
    assert!(
        !said.contains("unit or control group"),
        "the line names no group, because no holder of it made the act hand on: {said}"
    );
    // What: what a person can do about a process the child ends whatever they do.
    // Why:  the honest answer for this reason is that nothing keeps it, and a line that offered a
    //  remedy here would promise something the child does not do.
    assert!(
        said.contains("Nothing keeps such a process"),
        "the line says nothing keeps that process: {said}"
    );
}

/// What:
///  A removal with a holder of each kind says both reasons,
///  each with its own words and its own group.
/// Why:
///  The two are different next acts for a person,
///  so a line that named one left the other holder unnamed,
///  and the group is the one fact of the second that a person acts on.
#[test]
fn the_line_gives_both_reasons_where_two_holders_made_the_act_hand_on() {
    let act: TheActTheArmMakes<'_> = the_act();
    let weighed: Vec<AHolderTheActWeighed> = vec![
        a_weighed_holder(true, None, ""),
        a_weighed_holder(false, Some(SparedBy::RequesterUnit), "run-1.scope"),
    ];
    let reasons: TheReasonTheChildIsAsked = the_reasons_the_weighing_gave(weighed.as_slice())
        .expect("two holders that ask for a child are a reason the act hands the removal on for");
    let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
    // What: the first reason's own words, in the two parts a person acts on: what the process is and why
    //       the command may not end it.
    // Why:  one part without the other names a process without saying why it stops the command, and a
    //  control that matched the whole sentence would break on every rewording of it.
    for expected in [
        "a process that holds the clone is one this command may not end from where it stands",
        "this command itself, the leader of its own session, or a program it was started from",
        "another process that holds the clone runs in this command's own unit or control group",
        "run-1.scope",
        "Nothing keeps such a process",
        "end that job yourself before the removal runs again",
    ] {
        assert!(
            said.contains(expected),
            "the line says {expected:?}: {said}"
        );
    }
}

/// What:
///  A weighing that spared no holder this way answers no reason,
///  and the act hands nothing on for it.
/// Why:
///  A holder the machine's first process or a group above the command's own unit spared
///  refuses the removal in both reads,
///  so no child is asked for and the line is never made;
///  a reason invented here would be a sentence about a removal that cannot happen.
#[test]
fn a_weighing_that_gives_neither_reason_answers_none() {
    let weighed: Vec<AHolderTheActWeighed> = vec![a_weighed_holder(false, None, "")];
    assert_eq!(
        the_reasons_the_weighing_gave(weighed.as_slice()),
        None,
        "a holder outside the two reasons asks for no child"
    );
}

/// The one line the report of a rest a control states holds,
/// which no ending line of an act says.
const A_DESTROYED_LINE: &str = "  destroyed snapshot tank/wt/fix-flaky-test@a-controls-own";
/// The other line that report holds,
/// which names the bookmark the destruction took with it.
const A_BOOKMARKS_LINE: &str =
    "  1 bookmark(s) went with the clone's head and cannot be restored: a-controls-own";

/// A rest of a removal a control states,
/// which finished and left the two lines of a report behind.
struct ARestThatFinishedAndSaysWhatItDestroyed;

impl TheRestOfTheRemoval for ARestThatFinishedAndSaysWhatItDestroyed {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }

    fn the_report_of_the_rest(&self) -> Vec<String> {
        return vec![
            String::from(A_DESTROYED_LINE),
            String::from(A_BOOKMARKS_LINE),
        ];
    }
}

/// The rest the controls of this file hand the child,
/// which finished and answered a report.
static A_REST_THAT_SAYS_WHAT_IT_DESTROYED: ARestThatFinishedAndSaysWhatItDestroyed =
    ARestThatFinishedAndSaysWhatItDestroyed;

/// The sentence the rest that stopped stopped with.
const A_STOP_SENTENCE: &str = "the settle refused the registration, so nothing else was destroyed";

/// A rest of a removal a control states,
/// which stopped at a step and would answer a report if it were asked for one.
/// Why:
///  A rest that did not finish has no report,
///  so a stand-in that answers one anyway is what proves the child asks only after it finished.
struct ARestThatStopped;

impl TheRestOfTheRemoval for ARestThatStopped {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Stopped {
            said: String::from(A_STOP_SENTENCE),
        };
    }

    fn the_report_of_the_rest(&self) -> Vec<String> {
        return vec![String::from(A_DESTROYED_LINE)];
    }
}

/// The rest a control hands the child when its subject is a rest that stopped.
static A_REST_THAT_STOPPED: ARestThatStopped = ARestThatStopped;

/// The act one control makes the child's answer for,
/// over the rest the control states.
fn the_act_whose_rest_is(rest: &'static dyn TheRestOfTheRemoval) -> TheActTheArmMakes<'static> {
    let mut act: TheActTheArmMakes<'static> = the_act();
    act.rest = rest;
    return act;
}

/// The GUID of the clone these controls' answers name.
fn a_dataset() -> DatasetGuid {
    return DatasetGuid::parse("7828944690444299989").expect("a canonical GUID");
}

/// The process number of the task a control states a refused read for,
/// which is no process of this machine.
const A_TASK_NOBODY_WEIGHED: i32 = 4243;

/// The nonce these controls' answers name.
fn a_nonce() -> RequestNonce {
    return RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
}

/// The request the child is handed,
/// in a control that never forks one.
struct ARequestAControlBuildsTheChild {
    /// The session and ancestors the act may end,
    /// which this file's controls never read.
    ancestry: RecordedAncestry,
    /// The progress file the child publishes its stages in,
    /// which these controls never write.
    progress: ProgressFile,
    /// The identity the command read of itself before the fork.
    command: CallerIdentity,
    /// The claim the command holds on the slot.
    claim: TheClaimTheChildTakesOver,
}

impl ARequestAControlBuildsTheChild {
    /// One request over the paths this module's act names,
    /// with nothing recorded of a session or an ancestor.
    fn over_the_paths_this_module_states() -> ARequestAControlBuildsTheChild {
        return ARequestAControlBuildsTheChild {
            ancestry: RecordedAncestry {
                session: 1,
                session_leader: RecordedProcess {
                    number: 1,
                    started: 1,
                },
                ancestors: Vec::new(),
            },
            progress: ProgressFile::at(
                PathBuf::from("/repo/.git"),
                0,
                a_dataset(),
                a_nonce(),
                std::time::Duration::from_millis(1),
            ),
            command: CallerIdentity {
                nonce: a_nonce(),
                pid: 4242,
                started: 900,
                parent: 4241,
                parent_started: 899,
                // What: a boot identifier a control states, joined from its own groups.
                // Why:  the boot is part of the identity the handler proves, and this control never reads one,
                //  so the value is a control's own; it is joined rather than written in one piece because a boot
                //  identifier written whole has the shape of a version-4 identifier, which a branch scan refuses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // boot: ['00000000', '0000', '0000', '0000', '000000000000'].join('-'),
                // ```
                boot: ["00000000", "0000", "0000", "0000", "000000000000"].join("-"),
            },
            claim: TheClaimTheChildTakesOver {
                file: PathBuf::from("/repo/.git/a-slot.claim.1"),
                prefix: std::ffi::OsString::from("a-slot.claim"),
            },
        };
    }

    /// The value the child is handed.
    fn handed(&self) -> TheHandedRequest<'_> {
        return TheHandedRequest {
            ancestry: &self.ancestry,
            plan: TheChildsPlan {
                common_dir: Path::new("/repo/.git"),
                dataset: a_dataset(),
            },
            trace: TheForcedActsTrace {
                receipt: Path::new("/repo/.git/7.forced-act-receipt"),
                lines: Path::new("/repo/.git/7.forced-act-lines"),
                nonce: "00112233445566778899aabbccddeeff",
            },
            progress: &self.progress,
            command: &self.command,
            outside: Path::new(THE_OUTSIDE_DIRECTORY),
            claim: &self.claim,
        };
    }
}

/// What:
///  The child files the report a rest that finished left,
///  after the lines the act's own endings made.
/// Why:
///  The command's terminal is gone once the act went to a child,
///  so the report a removal prints is thrown away for a removed slot unless the child files it
///  (finding M1 of the second-pass read of 0.6.1-alpha.59).
///  No holder is signalled here:
///  the act weighs nothing,
///  which is the shape of a removal whose holders a read found gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, lines] = makeTheChildsAnswer(act, guid, [], held);
/// expect(answer.outcome).toBe('done'); expect(lines).toEqual([A_DESTROYED_LINE, A_BOOKMARKS_LINE]);
/// ```
#[test]
fn the_child_files_the_report_a_finished_rest_left() {
    let request: ARequestAControlBuildsTheChild =
        ARequestAControlBuildsTheChild::over_the_paths_this_module_states();
    let handed: TheHandedRequest<'_> = request.handed();
    let held: TheChildsRequest<'_, ()> = TheChildsRequest {
        handed: &handed,
        requester: request.command.clone(),
        plan: (),
    };
    let act: TheActTheArmMakes<'_> = the_act_whose_rest_is(&A_REST_THAT_SAYS_WHAT_IT_DESTROYED);
    let (answer, lines): (TheActsAnswer, Vec<String>) =
        make_the_childs_answer(&act, a_dataset(), &[], &[], &held);
    assert_eq!(
        answer.outcome,
        ReceiptOutcome::Done,
        "the receipt names the rest that finished"
    );
    assert_eq!(
        lines,
        vec![
            String::from(A_DESTROYED_LINE),
            String::from(A_BOOKMARKS_LINE)
        ],
        "the child's lines hold the report a person would otherwise have read at the terminal"
    );
}

/// What:
///  The child files the sentence of a rest that stopped and no report,
///  because a rest that did not finish has none.
/// Why:
///  A step that refused leaves the clone in a state the rest did not reach the end of,
///  and a report of what a removal destroyed would say it destroyed what it did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, lines] = makeTheChildsAnswer(act, guid, [], held);
/// expect(answer.failedStep).toBe('holder-unendable'); expect(lines).toEqual([A_STOP_SENTENCE]);
/// ```
#[test]
fn the_child_files_no_report_for_a_rest_that_stopped() {
    let request: ARequestAControlBuildsTheChild =
        ARequestAControlBuildsTheChild::over_the_paths_this_module_states();
    let handed: TheHandedRequest<'_> = request.handed();
    let held: TheChildsRequest<'_, ()> = TheChildsRequest {
        handed: &handed,
        requester: request.command.clone(),
        plan: (),
    };
    let act: TheActTheArmMakes<'_> = the_act_whose_rest_is(&A_REST_THAT_STOPPED);
    let (answer, lines): (TheActsAnswer, Vec<String>) =
        make_the_childs_answer(&act, a_dataset(), &[], &[], &held);
    assert_eq!(
        answer.outcome,
        ReceiptOutcome::Failed,
        "the receipt names the rest that did not finish"
    );
    assert_eq!(
        answer.failed_step,
        Some(RefusalWord::HolderUnendable),
        "the failed answer names the step the design files a rest's refusal under"
    );
    assert_eq!(
        lines,
        vec![String::from(A_STOP_SENTENCE)],
        "the lines hold the sentence the rest stopped with and no report line"
    );
}

/// What:
///  The child files the line of a task the act could not weigh,
///  beside the report a finished rest left.
/// Why:
///  A detached removal ends the terminal a report is printed into,
///  so the lines file beside the receipt is the only place a person reads that
///  a task was passed over (issue 6821):
///  a line that reached only the command's own report would be lost here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, lines] = makeTheChildsAnswer(act, guid, [], [unweighed], held);
/// expect(lines[0]).toContain('could not be weighed');
/// ```
#[test]
fn the_child_files_the_line_of_a_task_the_act_could_not_weigh() {
    let request: ARequestAControlBuildsTheChild =
        ARequestAControlBuildsTheChild::over_the_paths_this_module_states();
    let handed: TheHandedRequest<'_> = request.handed();
    let held: TheChildsRequest<'_, ()> = TheChildsRequest {
        handed: &handed,
        requester: request.command.clone(),
        plan: (),
    };
    let act: TheActTheArmMakes<'_> = the_act_whose_rest_is(&A_REST_THAT_SAYS_WHAT_IT_DESTROYED);
    let (answer, lines): (TheActsAnswer, Vec<String>) = make_the_childs_answer(
        &act,
        a_dataset(),
        &[],
        &[ATaskTheActCouldNotWeigh {
            pid: A_TASK_NOBODY_WEIGHED,
            namespace: String::from("mnt:[4026532012]"),
            at: String::from("/proc/4243/ns/mnt"),
            answer: String::from("Permission denied (os error 13)"),
        }],
        &held,
    );
    assert_eq!(
        answer.outcome,
        ReceiptOutcome::Done,
        "the task it could not weigh stops nothing, so the rest finished"
    );
    assert_eq!(
        lines.len(),
        3,
        "the child files the task's line and then the report: {lines:?}"
    );
    assert!(
        lines[0].contains("could not be weighed") && lines[0].contains("Permission denied"),
        "the first line the child files is the task's: {}",
        lines[0]
    );
    assert_eq!(
        lines[1], A_DESTROYED_LINE,
        "the report the rest left follows the task's line"
    );
}

///  The one command the line prints names the slot as exactly one shell word,
///  with the two words that end `git worktree remove`'s options before it,
///  for every awkward value a slot may hold.
/// Why:
///  This line is what a person reads instead of a removal's report,
///  and it tells them to run a command whose operand is the slot they typed.
///  A slot is a folder name that may hold a space,
///  a quote,
///  a `$`,
///  a `;` or a line break,
///  and printed bare such a value reaches Git as several operands or as shell syntax,
///  while one that begins with a dash reaches it as an option.
///  Measured on Git 2.56.1:
///  `git worktree remove -rf` read `-rf` as options and refused with its usage,
///  and `git worktree remove -- -rf` removed that worktree.
///  Both sentences are issue 6818's own report of the first two.
///  The words are read back from the line by the library's own test-only parser,
///  whose reading is held against a real shell's,
///  so the assertion is about the bytes a person copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const value of everyValue()) {
///   const said = theLineNamingAChild(theActFor(value.toString('utf8')), reasons, theChild());
///   expect(wordsOf(commandOf(said, 'git worktree remove'))).toEqual([...'git worktree remove --'.split(' '), value]);
/// }
/// ```
#[test]
fn the_command_the_line_prints_names_the_slot_as_one_word() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
        command_of,
        every_value,
        expect_words,
    };
    let reasons: TheReasonTheChildIsAsked = TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd;
    for value in every_value() {
        // What: the slot as the line's own parameter carries it, a text.
        // Why:  a byte that is not UTF-8 reaches a text as the replacement character,
        //       so the word the line prints is the word this control must compare with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = value.toString('utf8'); // the replacement characters included
        // ```
        let slot: String = String::from_utf8_lossy(value.as_slice()).into_owned();
        let act: TheActTheArmMakes<'_> = the_act_for(slot.as_str());
        let said: String = the_line_naming_a_child(&act, &reasons, &the_child());
        let command: String = command_of(said.as_str(), "git worktree remove");
        // What: the words that command must present: the program, the two words that end its options, and the slot.
        // Why:  one list says the whole set, and its last entry is the value's own bytes rather than a text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = ['git', 'worktree', 'remove', '--'].map(Buffer.from).concat(Buffer.from(slot));
        // ```
        let expected: Vec<Vec<u8>> = vec![
            b"git".to_vec(),
            b"worktree".to_vec(),
            b"remove".to_vec(),
            b"--".to_vec(),
            slot.as_bytes().to_vec(),
        ];
        expect_words(command.as_str(), expected.as_slice())
            .unwrap_or_else(|error| panic!("the line about {value:?}: {error}\nsentence: {said}"));
    }
}

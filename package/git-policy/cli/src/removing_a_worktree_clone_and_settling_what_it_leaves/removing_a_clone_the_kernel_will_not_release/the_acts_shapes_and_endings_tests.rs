//! What:
//!  The controls of the signal stage the act ends its weighed holders through:
//!  a requester that has gone ends nothing,
//!  a kind the table does not end is refused whole,
//!  a holder the never-end set spared refuses the act,
//!  a holder that went on its own does not stop the removal,
//!  the two lines each ending leaves name the process and its command,
//!  a task the act could not weigh is named before them (issue 6821),
//!  the refusal of a half no force count ends says the reason before the state of the slot,
//!  and an ending files exactly one journal entry whose fields are the `blocker-ended` line's.
//! Why:
//!  These are the answers a person's command prints,
//!  so each is held here over children this control started
//!  (`spawn_owned`),
//!  and no control signals a process it did not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = endHere(request, weighed, couldNotWeigh, requester, false);
//! expect(made.lines[0]).toContain('ended process 4242 (sleep)');
//! ```

use super::end_here;
use super::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::a_journal_socket_of_a_control::{
    THE_PROTOCOLS_OWN_FIELDS,
    a_socket_name,
    nothing_more_arrived,
    the_one_entry,
    the_pairs_of_a_blocker_line,
    the_socket_of_the_entry,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
/// What:
///  The sentence this folder's controls read the second half of,
///  which the folder's own file defines and hands its `tests` module as a child sees a parent's item.
/// Why:
///  The control that tries an awkward slot needs the function itself,
///  not a copy of its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theActThatCouldNotEndEveryHolder } from './the_acts_shapes_and_endings.js';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusals_the_endings_make::the_act_that_could_not_end_every_holder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::collections::BTreeMap;
use std::os::unix::net::UnixDatagram;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::{
    Duration,
    Instant,
};

/// The slot every control's sentence names.
const SLOT: &str = "fix-flaky-test";

/// The dataset every control's sentence names.
const DATASET: &str = "tank/wt/fix-flaky-test";

/// The namespace every control's holder stands in.
const A_HOLDER_NAMESPACE: &str = "mnt:[4026532011]";

/// The mount point every control's holder keeps the clone at.
const A_MOUNT_POINT: &str = "/srv/holder";

/// The process number of the task a control states a refused read for,
/// which is no process of this machine.
const A_TASK_NOBODY_WEIGHED: i32 = 4243;

/// The longest a control waits for its own child.
const THE_CONTROLS_DEADLINE_SECONDS: u64 = 30;

/// A rest of a removal a control states,
/// which finishes without acting.
pub struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the act.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// What:
///  A namespace read a control states,
///  which this module's subject never asks.
/// Why:
///  `end_here` ends what the weighing named,
///  so the read it was given must exist and is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { tasks: [], holds: [], cgroupLine: '', locked: false };
/// ```
struct AReadThisModuleNeverAsks;

impl AHolderNamespacesTasks for AReadThisModuleNeverAsks {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Err(String::from(
            "this module's subject ends what the weighing named",
        ));
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/ns/mnt"),
            answer: String::from("this module's subject ends what the weighing named"),
        });
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/cgroup"),
            answer: String::from("this module's subject ends what the weighing named"),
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
static A_READ: AReadThisModuleNeverAsks = AReadThisModuleNeverAsks;

/// The act a control asks,
/// over a fixture folder.
fn the_act(common: &Path) -> TheActTheArmMakes<'_> {
    return the_act_for(common, SLOT);
}

/// What:
///  The act a control asks,
///  over a fixture folder and the slot a control hands it.
/// Why:
///  One sentence of this folder prints the slot inside two commands,
///  so a control that tries an awkward value has to build the act from that value,
///  and the rest of the act is the same in every arm.
///  The lifetime is the slot's own,
///  because the act borrows the slot rather than copying it,
///  which is what the release's own request does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theActFor = (common: string, slot: string): TheActTheArmMakes => ({ slot, dataset: DATASET, commonDir: common, ... });
/// ```
fn the_act_for<'a>(
    common: &'a Path,
    slot: &'a str,
) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: 7,
        holders: &[],
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
        namespaces: &A_READ,
        detached: false,
        claim: TheClaimTheChildTakesOver {
            file: common.join("a-slot.claim.1"),
            prefix: std::ffi::OsString::from("a-slot.claim"),
        },
        trace: TheForcedActsTrace {
            receipt: Box::leak(common.join("a-receipt").into_boxed_path()),
            lines: Box::leak(common.join("a-lines").into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// What:
///  The act a control asks as the child the command detached asks it.
/// Why:
///  `end_here` is told whether its caller is that child,
///  and the child is the only caller that may end the half of the never-end set the command itself may not,
///  so the detached arm is a value a control states rather than a second `the_act`
///  a reader has to compare field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const act = { ...theAct(common), detached: true };
/// ```
fn the_detached_act(common: &Path) -> TheActTheArmMakes<'_> {
    // What: the act the command asks, with the child's own answer to "am I the child".
    // Why:  the struct update keeps every other field the one value `the_act` states,
    //  so a control cannot drift from the command's act in a field nobody reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...theAct(common), detached: true };
    // ```
    return TheActTheArmMakes {
        detached: true,
        ..the_act(common)
    };
}

/// One holder this control started and owns.
fn a_holder_of_this_control() -> (Child, AHolderProvedEndable) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let pid: i32 = child.id() as i32;
    let started: u64 = match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the control's own child has a record"),
    };
    return (
        child,
        AHolderProvedEndable {
            kind: HolderKind::SessionTask,
            pid,
            started,
        },
    );
}

/// One weighed holder of this control's own child.
fn weighed(
    proved: AHolderProvedEndable,
    command: &str,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: format!("namespace {A_HOLDER_NAMESPACE} holds it at {A_MOUNT_POINT}"),
        namespace: String::from(A_HOLDER_NAMESPACE),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: PathBuf::from(A_MOUNT_POINT),
        }],
        proved,
        command: String::from(command),
        session: proved.pid,
        how: HowItHolds::WorkingDirectory,
        protected: false,
        spared: None,
        spared_by_group: String::from("run-1.scope"),
    };
}

/// An identity whose process number names the local `init`,
/// which the kernel answers for and which is no child of this control:
/// a requester the pin proves alive,
/// for a control whose subject is the table.
fn a_requester() -> CallerIdentity {
    let started: u64 = match read_process_record(Path::new("/proc"), 1) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the first process of this machine has a record"),
    };
    return CallerIdentity {
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce"),
        pid: 1,
        started,
        parent: 1,
        parent_started: started,
        boot: String::from("3f0a1b2c-4d5e-6f70-8192-a3b4c5d6e7f8"),
    };
}

/// Wait for a child the control started,
/// bounded by the control's own deadline,
/// so a control that asserts on a gone child does not race this host.
fn ended_within(child: &mut Child) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS);
    while Instant::now() < deadline {
        if child.try_wait().expect("the child answers").is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return false;
}

/// What:
///  A requester the kernel no longer answers for stops the act before the next signal.
/// Why:
///  The authority lasts only while the process that asked lives,
///  and a request whose requester is gone ends nothing.
#[test]
fn a_requester_that_has_gone_stops_the_act_before_the_next_signal() {
    let common: PathBuf = fixture("the-act-requester-gone");
    let (mut holder, proved) = a_holder_of_this_control();
    let gone: CallerIdentity = CallerIdentity {
        nonce: a_requester().nonce,
        pid: 2147483646,
        started: 1,
        parent: 1,
        parent_started: 1,
        boot: a_requester().boot,
    };
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[weighed(proved, "sleep")],
        &[],
        &gone,
        false,
    )
    .expect_err("a requester that has gone stops the act");
    assert!(
        refused
            .said
            .contains("went before the act had ended every holder"),
        "the sentence says the requester went: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A request naming a kind the table refuses is refused whole.
/// Why:
///  A taskless namespace has no task to signal,
///  and the table gives it an ending that is not the blockers' end,
///  so no signal is sent to any holder of the request.
#[test]
fn a_request_naming_a_kind_the_table_refuses_ends_nothing() {
    let common: PathBuf = fixture("the-act-kind-refused");
    let (mut holder, proved) = a_holder_of_this_control();
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[weighed(
            AHolderProvedEndable {
                kind: HolderKind::TasklessNamespace,
                ..proved
            },
            "sleep",
        )],
        &[],
        &a_requester(),
        false,
    )
    .expect_err("a kind the table does not end by ending blockers refuses the whole request");
    assert!(
        refused.said.contains("taskless-namespace"),
        "the sentence names the kind: {}",
        refused.said
    );
    assert!(
        refused
            .said
            .contains("nothing was sent to any holder of the request"),
        "the sentence says the request was refused whole: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A holder the never-end set spared refuses the whole act,
///  and the sentence names the process and the half.
/// Why:
///  The design says a holder in the set refuses the removal in both arms,
///  and a person has to know which process to release and why it was spared.
#[test]
fn a_holder_the_never_end_set_spared_refuses_the_whole_act() {
    let common: PathBuf = fixture("the-act-spared-holder");
    let (mut holder, proved) = a_holder_of_this_control();
    let mut spared: AHolderTheActWeighed = weighed(proved, "bash");
    spared.spared = Some(SparedBy::RequesterUnit);
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[spared],
        &[],
        &a_requester(),
        false,
    )
    .expect_err("a holder the removal never ends refuses the act");
    for part in [
        "(bash)",
        "holds the clone at /srv/holder through its working directory",
        "a task of the unit",
        "nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  The child ends a holder that is a task of the unit that asked.
/// Why:
///  The child sits in neither the session the command was started in nor its ancestry,
///  so the task of the unit that asked is the one half of the never-end set it may end,
///  which is what the detach exists for.
///  Every control of this module handed `end_here` `detached: false` before this one,
///  so the guard `!(detached && half == SparedBy::RequesterUnit)` could be loosened to
///  `!detached` with every control still green
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M5).
#[test]
fn the_child_ends_a_holder_of_the_unit_that_asked() {
    let common: PathBuf = fixture("the-act-child-ends-the-requesters-unit");
    let (mut holder, proved) = a_holder_of_this_control();
    let pid: i32 = proved.pid;
    let mut spared: AHolderTheActWeighed = weighed(proved, "bash");
    spared.spared = Some(SparedBy::RequesterUnit);
    let made: WhereTheActWasMade = end_here(
        &the_detached_act(common.as_path()),
        &[spared],
        &[],
        &a_requester(),
        true,
    )
    .expect("the child may end a task of the unit that asked");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the child's act is made in the child, not {made:?}");
    };
    assert!(
        lines[0].contains(format!("ended process {pid}").as_str()),
        "the line names the holder the child ended: {}",
        lines[0]
    );
    assert!(
        ended_within(&mut holder),
        "the child ended the holder the command's own unit spared"
    );
}

/// What:
///  The child refuses every half of the never-end set that no force count ends,
///  and ends nothing of any of them.
/// Why:
///  The child ends the one half that is a route and nothing else:
///  the command itself,
///  the account's manager and a process above the requester's unit,
///  and the machine's first process are refused by the child exactly as the command refuses them,
///  and a guard loosened to `!detached` would hand the child the manager itself.
///  The three are one control because one line of `end_here` decides them all.
#[test]
fn the_child_refuses_the_halves_no_force_count_ends() {
    // What: the halves that are never a route, each with the words its own refusal carries.
    // Why:  the refusal is one sentence built from the half,
    //  so each half's own words are what says the child weighed the right one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [half, reason] of [[SparedBy.Caller, 'runs the removal'], ...]) { ... }
    // ```
    for (half, reason) in [
        (
            SparedBy::Caller,
            "this command may not end the job that asked it",
        ),
        (
            SparedBy::AboveTheRequesterUnit,
            "this account's own user manager, or a process of a control group above",
        ),
        (
            SparedBy::TheFirstProcess,
            "the first process of the machine",
        ),
    ] {
        let common: PathBuf = fixture("the-act-child-refuses-a-spared-half");
        let (mut holder, proved) = a_holder_of_this_control();
        let mut spared: AHolderTheActWeighed = weighed(proved, "systemd");
        spared.spared = Some(half);
        let refused: AHolderItCannotEnd = end_here(
            &the_detached_act(common.as_path()),
            &[spared],
            &[],
            &a_requester(),
            true,
        )
        .expect_err("the child ends none of the halves no force count ends");
        for part in [
            "(systemd)",
            reason,
            "nothing was ended",
            "the clone has left its slot",
        ] {
            assert!(
                refused.said.contains(part),
                "the sentence for {half:?} says {part}: {}",
                refused.said
            );
        }
        assert!(
            holder.try_wait().expect("the holder answers").is_none(),
            "nothing signalled the holder the child refused to end: {half:?}"
        );
    }
}

/// What:
///  The command refuses a holder its own session or an ancestor names,
///  and ends nothing.
/// Why:
///  A command cannot end the session it prints into,
///  and this is the refusal that sends the removal to the child.
///  `end_here`'s second guard is `holder.protected && !detached`,
///  and no control ran it before this one.
#[test]
fn the_command_refuses_a_holder_of_its_own_session() {
    let common: PathBuf = fixture("the-act-command-refuses-the-protected-holder");
    let (mut holder, proved) = a_holder_of_this_control();
    let mut protected: AHolderTheActWeighed = weighed(proved, "bash");
    protected.protected = true;
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[protected],
        &[],
        &a_requester(),
        false,
    )
    .expect_err("a command ends no holder of the session it prints into");
    for part in [
        "(bash)",
        "is this command's own session leader or one of its ancestors",
        "this command may not end it: nothing was ended",
        "the clone has left its slot",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  The child ends a holder the command may not end because the command's own
///  session or an ancestor of it names the holder.
/// Why:
///  A command cannot end the session it prints into,
///  and the child is started beneath neither that session nor that ancestry,
///  so this half is ended there.
///  `end_here`'s second guard is `holder.protected && !detached`,
///  and no control ran it with the child before this one.
#[test]
fn the_child_ends_a_holder_of_the_session_it_was_detached_from() {
    let common: PathBuf = fixture("the-act-child-ends-the-protected-holder");
    let (mut holder, proved) = a_holder_of_this_control();
    let pid: i32 = proved.pid;
    let mut protected: AHolderTheActWeighed = weighed(proved, "bash");
    protected.protected = true;
    let made: WhereTheActWasMade = end_here(
        &the_detached_act(common.as_path()),
        &[protected],
        &[],
        &a_requester(),
        true,
    )
    .expect("the child may end the session the command could not");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the child's act is made in the child, not {made:?}");
    };
    assert!(
        lines[0].contains(format!("ended process {pid}").as_str()),
        "the line names the holder the child ended: {}",
        lines[0]
    );
    assert!(
        ended_within(&mut holder),
        "the child ended the holder the command's own session named"
    );
}

/// What:
///  A holder the kernel reported gone does not stop the removal.
/// Why:
///  The act ended nothing of a process that went on its own,
///  and a removal that stopped for it would stop for nothing.
#[test]
fn a_holder_that_went_before_its_signal_does_not_stop_the_removal() {
    let common: PathBuf = fixture("the-act-holder-gone");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let mut child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let pid: i32 = child.id() as i32;
    let started: u64 = match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the control's own child has a record"),
    };
    let _ended = child.kill();
    // What: the child this control killed is reaped under the control's own bound.
    // Why:  a bare `wait` names no bound, and the guard that holds every wait in a control to one reads the deck's
    //  own helper as the repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, THE_CONTROLS_DEADLINE_SECONDS);
    // ```
    let _reaped = wait_within(child, Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS))
        .expect("the child this control killed is reaped within the control's bound");
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[weighed(
            AHolderProvedEndable {
                kind: HolderKind::SessionTask,
                pid,
                started,
            },
            "sleep",
        )],
        &[],
        &a_requester(),
        false,
    )
    .expect("a holder that went on its own leaves the removal to go on");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("a holder that went on its own leaves the removal to go on, not {made:?}");
    };
    assert!(
        lines[0].contains("(gone)"),
        "the line says the holder was gone: {}",
        lines[0]
    );
}

/// What:
///  The line a person reads names the process by number and command word,
///  the namespace,
///  the mount point and the read that showed it held the clone,
///  and the journal line holds the same facts.
/// Why:
///  The design makes the journal the record of who a forced removal ended,
///  and the line is what the person at the terminal reads.
#[test]
fn the_line_names_the_process_and_the_journal_holds_the_same() {
    let common: PathBuf = fixture("the-act-line-names-the-process");
    let (mut holder, proved) = a_holder_of_this_control();
    let pid: i32 = proved.pid;
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[weighed(proved, "sleep")],
        &[],
        &a_requester(),
        false,
    )
    .expect("a holder in a session of its own is ended");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the holder is ended here, not {made:?}");
    };
    assert_eq!(
        lines.len(),
        2,
        "one line a person reads and one journal line"
    );
    for part in [
        format!("ended process {pid} (sleep)"),
        String::from("mount namespace mnt:[4026532011]"),
        String::from("which held the clone at /srv/holder through its working directory"),
        String::from("exited-after-the-ask"),
    ] {
        assert!(
            lines[0].contains(part.as_str()),
            "the line says {part}: {}",
            lines[0]
        );
    }
    for part in [
        String::from("forced-removal blocker-ended"),
        format!("pid={pid}"),
        String::from("started="),
        String::from("session="),
        String::from("found-by='working-directory'"),
        String::from("signals='TERM'"),
        String::from("result=exited-after-the-ask"),
    ] {
        assert!(
            lines[1].contains(part.as_str()),
            "the journal line says {part}: {}",
            lines[1]
        );
    }
    assert!(
        ended_within(&mut holder),
        "the holder the control started ended after the ask"
    );
}

/// What:
///  A task the act could not weigh is named in the lines the removal's report
///  prints,
///  before the line of the holder the act did end,
///  and that holder is ended as it always was.
/// Why:
///  The project took the option that goes on and prints the task
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "Four Low findings of the forced removal",
///  under issue 6821),
///  so the report is where a person learns of a task the removal passed over,
///  and a line that came after the endings would read as an afterthought of what
///  the act did.
///  The lines are the act's own answer,
///  which the command's report prints and
///  the detached child files beside its receipt.
#[test]
fn a_task_the_act_could_not_weigh_is_named_before_the_endings() {
    let common: PathBuf = fixture("the-act-names-a-task-it-could-not-weigh");
    let (mut holder, proved) = a_holder_of_this_control();
    let pid: i32 = proved.pid;
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[weighed(proved, "sleep")],
        &[ATaskTheActCouldNotWeigh {
            pid: A_TASK_NOBODY_WEIGHED,
            namespace: String::from("mnt:[4026532012]"),
            at: String::from("/proc/4243/ns/mnt"),
            answer: String::from("Permission denied (os error 13)"),
        }],
        &a_requester(),
        false,
    )
    .expect("a task the act could not weigh does not stop the act");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the holder is ended here, not {made:?}");
    };
    assert_eq!(
        lines.len(),
        3,
        "one line for the task it could not weigh, one a person reads and one journal line: {lines:?}"
    );
    for part in [
        format!("task {A_TASK_NOBODY_WEIGHED} of mount namespace mnt:[4026532012]"),
        String::from("could not be weighed"),
        String::from("/proc/4243/ns/mnt"),
        String::from("Permission denied (os error 13)"),
        String::from("so this removal did not end it, and it may still hold the clone"),
    ] {
        assert!(
            lines[0].contains(part.as_str()),
            "the first line says {part}: {}",
            lines[0]
        );
    }
    assert!(
        lines[1].contains(format!("ended process {pid} (").as_str()),
        "the second line is the ending the act made: {}",
        lines[1]
    );
    assert!(
        ended_within(&mut holder),
        "the holder the act weighed was ended, and the task it could not weigh was not signalled"
    );
}

/// What:
///  A removal whose act ends nothing but could not weigh one task still prints
///  that task's line.
/// Why:
///  A namespace the kernel locked has every task counted as one its copy is freed
///  by,
///  and a namespace whose tasks the act could not weigh is the state where
///  nothing is endable:
///  the report is the only place a person learns of the task,
///  so it may not be dropped with the empty list of endings.
#[test]
fn a_task_the_act_could_not_weigh_is_named_when_no_holder_is_ended() {
    let common: PathBuf = fixture("the-act-names-a-task-and-ends-nothing");
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[],
        &[ATaskTheActCouldNotWeigh {
            pid: A_TASK_NOBODY_WEIGHED,
            namespace: String::from("mnt:[4026532012]"),
            at: String::from("/proc/4243/cgroup"),
            answer: String::from("it printed no unified control-group line"),
        }],
        &a_requester(),
        false,
    )
    .expect("ending nothing is no refusal");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("no child is made for a list that ends nothing, not {made:?}");
    };
    assert_eq!(
        lines.len(),
        1,
        "the report prints the one task's line: {lines:?}"
    );
    assert!(
        lines[0].contains("it printed no unified control-group line"),
        "the line says what the file answered: {}",
        lines[0]
    );
}

///  The two commands this sentence prints name the slot as exactly one shell word,
///  with the two words that end each command's own options before it,
///  for every awkward value a slot may hold.
/// Why:
///  The sentence tells a person to release a holder and then run one of these two commands,
///  and each command's operand is the slot they typed.
///  A slot is a folder name that may hold a space,
///  a quote,
///  a `$`,
///  a `;` or a line break,
///  and printed bare such a value reaches Git and this wrapper as several operands or as shell syntax,
///  while one that begins with a dash reaches them as an option.
///  Measured on Git 2.56.1:
///  `git worktree remove -rf` read `-rf` as options and refused with its usage,
///  and `git worktree remove -- -rf` removed that worktree.
///  Both sentences are issue 6818's own report of the first two.
///  The words are read back from the sentence by the library's own test-only parser,
///  whose reading is held against a real shell's,
///  so the assertion is about the bytes a person copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const value of everyValue()) {
///   const said = theActThatCouldNotEndEveryHolder(theActFor(fixture('x'), value.toString('utf8')), [], [], false);
///   expect(wordsOf(commandOf(said, 'git worktree remove'))).toEqual([...'git worktree remove --'.split(' '), value]);
///   expect(wordsOf(commandOf(said, 'git monochromatic-git-policy-cli cancel-worktree-removal'))).toEqual([...'git monochromatic-git-policy-cli cancel-worktree-removal --'.split(' '), value]);
/// }
/// ```
#[test]
fn the_two_commands_the_sentence_prints_name_the_slot_as_one_word() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
        command_of,
        every_value,
        expect_words,
    };
    let common: PathBuf = fixture("the-act-sentence-commands-name-the-slot");
    let ended: Vec<String> = vec![String::from(
        "the holder namespace mnt:[1] holds it at /srv/first",
    )];
    let left: Vec<String> = vec![String::from(
        "the holder namespace mnt:[2] holds it at /srv/second",
    )];
    for value in every_value() {
        // What: the slot as the sentence's own parameter carries it, a text.
        // Why:  a byte that is not UTF-8 reaches a text as the replacement character,
        //       so the word the sentence prints is the word this control must compare with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = value.toString('utf8'); // the replacement characters included
        // ```
        let slot: String = String::from_utf8_lossy(value.as_slice()).into_owned();
        let said: String = the_act_that_could_not_end_every_holder(
            &the_act_for(common.as_path(), slot.as_str()),
            ended.as_slice(),
            left.as_slice(),
            false,
        );
        let commands: [String; 2] = [
            command_of(said.as_str(), "git worktree remove"),
            command_of(
                said.as_str(),
                "git monochromatic-git-policy-cli cancel-worktree-removal",
            ),
        ];
        // What: the words each command must present, in the order the sentence prints them.
        // Why:  one list per command says the whole set, and its last entry is the value's own bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = [
        //   [...'git worktree remove --'.split(' '), slot],
        //   [...'git monochromatic-git-policy-cli cancel-worktree-removal --'.split(' '), slot],
        // ].map((words) => words.map((word) => Buffer.from(word)));
        // ```
        let expected: [Vec<Vec<u8>>; 2] = [
            vec![
                b"git".to_vec(),
                b"worktree".to_vec(),
                b"remove".to_vec(),
                b"--".to_vec(),
                slot.as_bytes().to_vec(),
            ],
            vec![
                b"git".to_vec(),
                b"monochromatic-git-policy-cli".to_vec(),
                b"cancel-worktree-removal".to_vec(),
                b"--".to_vec(),
                slot.as_bytes().to_vec(),
            ],
        ];
        for (command, words) in commands.iter().zip(expected.iter()) {
            expect_words(command.as_str(), words).unwrap_or_else(|error| {
                panic!("the sentence about {value:?}: {error}\nsentence: {said}")
            });
        }
    }
}

/// What:
///  The child's refusal of a half no force count ends says the reason where the reason belongs,
///  and the state of the slot where the state belongs.
/// Why:
///  The sentence's format string ended `and {}: nothing was ended, and nothing else was changed.`
///  with the state's clause as its sixth argument and the reason as its seventh,
///  so a person read the state in the reason's place
///  and the reason on a line of its own
///  and then a state that was false of a clone already unmounted
///  (the gate read's item on this file,
///  and the second-pass read's finding M2).
///  Each clause is asserted by the words that clause alone has,
///  in the order the sentence prints them:
///  the reason before `nothing was ended`,
///  and the state after it.
#[test]
fn the_refusal_of_a_half_no_count_ends_says_the_reason_then_the_state() {
    let common: PathBuf = fixture("the-act-half-no-count-ends-sentence");
    let (mut holder, proved) = a_holder_of_this_control();
    let mut spared: AHolderTheActWeighed = weighed(proved, "bash");
    spared.spared = Some(SparedBy::Caller);
    let refused: AHolderItCannotEnd = end_here(
        &the_detached_act(common.as_path()),
        &[spared],
        &[],
        &a_requester(),
        true,
    )
    .expect_err("the child ends none of the halves no force count ends");
    // What: where each clause of the sentence stands, in bytes from its first one.
    // Why:  the two clauses are each true in this state and were swapped, so only their places tell the defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reasonAt = said.indexOf('that process is a task of the unit');
    // const endedAt = said.indexOf('nothing was ended');
    // const stateAt = said.indexOf('the clone has left its slot');
    // ```
    let reason_at: usize = refused
        .said
        .find("that process is a task of the unit")
        .expect("the sentence gives the reason the half's own words");
    let ended_at: usize = refused
        .said
        .find("nothing was ended")
        .expect("the sentence says what was ended");
    let state_at: usize = refused
        .said
        .find("the clone has left its slot")
        .expect("the sentence names the state of the slot");
    assert!(
        reason_at < ended_at,
        "the reason stands in the sentence's reason place, before what was ended: {}",
        refused.said
    );
    assert!(
        ended_at < state_at,
        "the state of the slot stands after what was ended, and not in the reason's place: {}",
        refused.said
    );
    for part in [
        "Nothing was destroyed",
        "had already unmounted it from 'fix-flaky-test' and written its destruction plan, and that plan stands",
        "cancel-worktree-removal -- fix-flaky-test",
    ] {
        assert!(
            refused.said.contains(part),
            "the state's clause says {part}: {}",
            refused.said
        );
    }
    assert!(
        !refused.said.contains("nothing else was changed"),
        "the sentence claims nothing else changed, which is false of a slot already unmounted: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder the child refused to end"
    );
}

/// What:
///  The field the journal entry carries each fact of the `blocker-ended` line under,
///  one line of this list per fact.
/// Why:
///  The project's answer is that the account's journal is the record of who a forced removal ended,
///  so the entry and the line a person reads have to say the same thing about the same ending;
///  one list names both of every fact,
///  and the control below compares the two by it,
///  so a fact the line prints and the entry does not carry fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIELDS_THE_LINE_HAS: [string, string][] = [['dataset', 'CLI_GIT_FORCED_DATASET'], /* … */];
/// ```
const THE_FIELDS_THE_LINE_HAS: &[(&str, &str)] = &[
    ("dataset", "CLI_GIT_FORCED_DATASET"),
    ("nonce", "CLI_GIT_FORCED_NONCE"),
    ("namespace", "CLI_GIT_FORCED_NAMESPACE"),
    ("mount", "CLI_GIT_FORCED_MOUNT"),
    ("pid", "CLI_GIT_FORCED_PID"),
    ("started", "CLI_GIT_FORCED_STARTED"),
    ("session", "CLI_GIT_FORCED_SESSION"),
    ("found-by", "CLI_GIT_FORCED_FOUND_BY"),
    ("signals", "CLI_GIT_FORCED_SIGNALS"),
    ("result", "CLI_GIT_FORCED_RESULT"),
];

/// What:
///  An ending of a holder files exactly one journal entry,
///  of the warning priority,
///  under the wrapper's own identifier,
///  its message is the `blocker-ended` line the report prints,
///  and every fact that line has is a field of the entry with that line's value.
/// Why:
///  The project chose that the journal is the record of who a forced removal ended
///  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:108-110`),
///  and a second place that spelled the same facts its own way could name another process,
///  another read or another end;
///  one ending therefore owes one entry built from the values the line was built from.
///  The body runs in a child of this test binary because the socket's name reaches a shipped call through
///  this process's environment,
///  which no control of a threaded run may set in the run's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyWithAnEnvironmentOfItsOwn(module, 'an_ending_files_one_entry_whose_fields_are_the_lines', [[SOCKET_SWITCH, '@name']], [], () => {
///   const socket = bind(name);
///   const made = endHere(act, [holder], [], requester, false);
///   const entry = read(socket);
///   expect(entry.get('MESSAGE')).toBe(made.lines[1]);
/// });
/// ```
#[test]
fn an_ending_files_one_entry_whose_fields_are_the_lines() {
    let named: String = a_socket_name("one-ending");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "an_ending_files_one_entry_whose_fields_are_the_lines",
        &[(TEST_SOCKET_VARIABLE, std::ffi::OsStr::new(named.as_str()))],
        &[],
        || {
            let socket: UnixDatagram = the_socket_of_the_entry();
            let common: PathBuf = fixture("the-act-files-the-entry-of-one-ending");
            let (mut holder, proved) = a_holder_of_this_control();
            let pid: i32 = proved.pid;
            let made: WhereTheActWasMade = end_here(
                &the_act(common.as_path()),
                &[weighed(proved, "sleep")],
                &[],
                &a_requester(),
                false,
            )
            .expect("a holder in a session of its own is ended");
            let WhereTheActWasMade::InThisCommand {
                lines,
            } = made
            else {
                panic!("the holder is ended here, not {made:?}");
            };
            let entry: BTreeMap<String, String> = the_one_entry(&socket);
            assert!(
                nothing_more_arrived(&socket),
                "one ending files one entry and no second one: {entry:?}"
            );
            assert_eq!(
                entry.get("SYSLOG_IDENTIFIER").map(String::as_str),
                Some(CLIENT_IDENTIFIER),
                "the entry is the wrapper's own, and a person finds it under that identifier: {entry:?}"
            );
            // What: the priority the entry carries, as the protocol writes it: the number of the word.
            // Why:  an ending is something a person was told about once, so the entry is a warning and not
            //       an error, which would say the removal failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const priority = String(Priority.Warning);
            // ```
            let priority: String = Priority::Warning.number().to_string();
            assert_eq!(
                entry.get("PRIORITY").map(String::as_str),
                Some(priority.as_str()),
                "the entry says the priority a warning has: {entry:?}"
            );
            assert_eq!(
                entry.get("MESSAGE").map(String::as_str),
                Some(lines[1].as_str()),
                "the entry's message is the line the report prints: {entry:?} against {}",
                lines[1]
            );
            let printed: BTreeMap<String, String> = the_pairs_of_a_blocker_line(lines[1].as_str());
            assert_eq!(
                printed.len(),
                THE_FIELDS_THE_LINE_HAS.len(),
                "the line prints one fact per entry of the list: {printed:?}"
            );
            assert_eq!(
                entry.len(),
                THE_FIELDS_THE_LINE_HAS.len() + THE_PROTOCOLS_OWN_FIELDS,
                "the entry carries one field per fact of the line and the protocol's own three: {entry:?}"
            );
            for (key, field) in THE_FIELDS_THE_LINE_HAS {
                assert_eq!(
                    entry.get(*field),
                    printed.get(*key),
                    "the entry's {field} is the line's own {key}, and the line reads {}",
                    lines[1]
                );
            }
            assert!(
                printed
                    .get("pid")
                    .and_then(|value| return value.parse::<i32>().ok())
                    == Some(pid),
                "the entry names the process this act ended: {printed:?}"
            );
            assert!(
                ended_within(&mut holder),
                "the holder the control started ended after the ask"
            );
        },
    );
}

/// What:
///  A removal whose act ended no holder files no journal entry at all.
/// Why:
///  An entry is the record of an ending,
///  so an act that ended nothing and wrote one would tell a reader
///  that this removal ended a process nobody heard of;
///  the act still owes the report its line for a task it could not weigh,
///  which is no ending and no entry.
///  The body runs in a child of this test binary for the reason the control above gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyWithAnEnvironmentOfItsOwn(module, 'a_removal_that_ended_nothing_files_no_entry', [[SOCKET_SWITCH, '@name']], [], () => {
///   const socket = bind(name);
///   const made = endHere(act, [], [], requester, false);
///   expect(made.lines).toEqual([]);
///   expect(nothingArrived(socket)).toBe(true);
/// });
/// ```
#[test]
fn a_removal_that_ended_nothing_files_no_entry() {
    let named: String = a_socket_name("no-ending");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_removal_that_ended_nothing_files_no_entry",
        &[(TEST_SOCKET_VARIABLE, std::ffi::OsStr::new(named.as_str()))],
        &[],
        || {
            let socket: UnixDatagram = the_socket_of_the_entry();
            let common: PathBuf = fixture("the-act-files-nothing-when-it-ends-nothing");
            let made: WhereTheActWasMade = end_here(
                &the_act(common.as_path()),
                &[],
                &[ATaskTheActCouldNotWeigh {
                    pid: A_TASK_NOBODY_WEIGHED,
                    namespace: String::from("mnt:[4026532012]"),
                    at: String::from("/proc/4243/ns/mnt"),
                    answer: String::from("Permission denied (os error 13)"),
                }],
                &a_requester(),
                false,
            )
            .expect("ending nothing is no refusal");
            let WhereTheActWasMade::InThisCommand {
                lines,
            } = made
            else {
                panic!("an act that ends nothing is made in this command, not {made:?}");
            };
            assert_eq!(
                lines.len(),
                1,
                "the report prints the one line of the task it could not weigh: {lines:?}"
            );
            assert!(
                nothing_more_arrived(&socket),
                "a removal that ended nothing files no journal entry"
            );
        },
    );
}

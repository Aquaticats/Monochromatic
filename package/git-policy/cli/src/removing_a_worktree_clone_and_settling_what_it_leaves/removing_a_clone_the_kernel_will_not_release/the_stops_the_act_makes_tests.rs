//! What:
//!  Controls for the stop a two-force removal makes of a locked holder that is a
//!  service unit of this account's own user manager:
//!  the manager's stop and the lines it leaves,
//!  a stop that is refused,
//!  a unit the manager brought back,
//!  an act with no such holder,
//!  a locked holder that is no such unit,
//!  a line that no longer names one of this account's own units,
//!  and the order the act keeps:
//!  every refusal a read can make comes before the stop.
//! Why:
//!  The owner's answer of 2026-12-02 built this stop,
//!  and the design's own order puts it after the last refusal a read can make,
//!  so a control that showed only the stop would not show that a removal which refuses stops nothing.
//!  Every manager here is a stand-in and every task is a child this control started and ends itself,
//!  so no control asks this machine's manager for anything
//!  (`AGENTS.md`,
//!  "Own every child,
//!  end it on every path");
//!  the one real stop is the guest arm's.
//!  Never part of the release executable.

use super::StopsTheLockedUnits;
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
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    StoppedUnit,
    TheUnitsStop,
    UnitNotStopped,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::{
    TheUnitsStateAfterTheLastSignal,
    the_state_a_read_answered,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::a_journal_socket_of_a_control::{
    a_socket_name,
    nothing_more_arrived,
    the_one_entry,
    the_socket_of_the_entry,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::own_group;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::Blocker;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    a_state_letter_has_exited,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_journal_lines::TheActsJournal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_shapes_and_endings::end_here_with_stops;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::the_line_to_run_again;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_seams_of_a_stop::TheSeamsOfAStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_stop_of_one_locked_unit::{
    TheStopsTheActMakes,
    stop_the_units,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_tasks_ended_where_the_stop_did_not::TheFallbackThisCannotRun;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::os::unix::net::UnixDatagram;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::Duration;

/// The slot every sentence here names.
const SLOT: &str = "watchers-clone";

/// The dataset every line here repeats.
const DATASET: &str = "tank/wt/watchers-clone";

/// The namespace a locked holder's copy stands in.
const A_HOLDER_NAMESPACE: &str = "mnt:[4026532044]";

/// The mount point the copy stands at.
const A_MOUNT_POINT: &str = "/srv/clone";

/// The unit these controls' answers are about,
/// as the account's own manager spells it.
const THE_UNIT: &str = "watcher.service";

/// The unit's control-group path,
/// as the task's line prints it,
/// for this account's own number rather than one machine's.
fn the_cgroup() -> String {
    // SAFETY: `geteuid` reads this process's own credentials and cannot fail.
    let ours: u32 = unsafe { libc::geteuid() };
    return format!("/user.slice/user-{ours}.slice/user@{ours}.service/app.slice/watcher.service");
}

/// The control-group line a task in that unit prints.
fn the_line() -> String {
    return format!("0::{}\n", the_cgroup());
}

/// The longest a control waits for its own child.
const THE_CONTROLS_DEADLINE_SECONDS: u64 = 30;

/// The number the kernel gives this machine's first process,
/// which a control reads as the machine's own row rather than as one it owns.
const A_MACHINES_FIRST_PROCESS: i32 = 1;

/// The request every line here repeats,
/// which is one canonical nonce for all of them.
fn the_nonce() -> RequestNonce {
    return RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
}

/// An identity whose process number names the first process of the machine,
/// which the kernel answers for and which is no child of this control.
fn a_requester() -> CallerIdentity {
    let started: u64 = match read_process_record(Path::new("/proc"), 1) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the first process of this machine has a record"),
    };
    return CallerIdentity {
        nonce: the_nonce(),
        pid: 1,
        started,
        parent: 1,
        parent_started: started,
        boot: String::from("3f0a1b2c-4d5e-6f70-8192-a3b4c5d6e7f8"),
    };
}

/// The journal fields one line of this act repeats.
fn the_journal(nonce: &RequestNonce) -> TheActsJournal<'_> {
    return TheActsJournal {
        dataset: DATASET,
        nonce,
    };
}

/// One weighed holder of the kind these controls stop,
/// with the task's number and start time a control states.
fn a_locked_unit_holder(
    pid: i32,
    started: u64,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: format!("namespace {A_HOLDER_NAMESPACE} holds it at {A_MOUNT_POINT}"),
        namespace: String::from(A_HOLDER_NAMESPACE),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: PathBuf::from(A_MOUNT_POINT),
        }],
        proved: AHolderProvedEndable {
            kind: HolderKind::LockedUnitHolder,
            pid,
            started,
        },
        command: String::from("watcher"),
        session: pid,
        how: HowItHolds::LockedNamespace,
        protected: false,
        spared: None,
        spared_by_group: String::from("watcher.service"),
    };
}

/// One weighed holder of a locked namespace that is no unit of this account's own manager.
fn a_locked_holder_that_is_no_unit(
    pid: i32,
    started: u64,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        proved: AHolderProvedEndable {
            kind: HolderKind::LockedHolder,
            ..a_locked_unit_holder(pid, started).proved
        },
        spared_by_group: String::from("run-1.scope"),
        ..a_locked_unit_holder(pid, started)
    };
}

/// The stop answered as a unit the manager ended,
/// with the three values its line names.
fn a_stopped_unit() -> StoppedUnit {
    return StoppedUnit {
        unit: String::from(THE_UNIT),
        cgroup: the_cgroup(),
        namespace: String::from(A_HOLDER_NAMESPACE),
    };
}

/// The stop answered as one the manager refused.
fn a_refused_stop() -> UnitNotStopped {
    return UnitNotStopped::TheStopRefused {
        unit: String::from(THE_UNIT),
        said: String::from("the manager answered org.freedesktop.systemd1.NoSuchUnit"),
    };
}

/// What:
///  The six answers a control states in place of the release's own.
/// Why:
///  No control may ask this machine's manager,
///  read this machine's control groups or wait the shipped wait,
///  so each of the six is a value and a control records whether it was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seams = { stop: () => stopped, lineOf: () => line, tasksOf: () => tasks, wait: () => {}, callerAlive: () => true, stateAfter: () => answer };
/// ```
struct AStatedStop<'a> {
    /// The manager's answer,
    /// and the unit it was asked for.
    stop: &'a dyn Fn(&TheUnitsStop<'_>) -> Result<StoppedUnit, UnitNotStopped>,
    /// The control-group line the task's own file answers.
    line: &'a dyn Fn() -> Result<String, String>,
    /// The tasks the unit's own group lists.
    tasks: &'a dyn Fn() -> Result<Vec<Blocker>, TheFallbackThisCannotRun>,
    /// The manager's one answer after the last signal.
    after: &'a dyn Fn() -> TheUnitsStateAfterTheLastSignal,
}

impl AStatedStop<'_> {
    /// The six seams this value states,
    /// with a wait that does nothing and a caller that lives.
    fn the_seams(&self) -> TheSeamsOfAStop<'_> {
        return TheSeamsOfAStop {
            stop: Box::new(|the: &TheUnitsStop<'_>| return (self.stop)(the)),
            line_of: Box::new(|_file| return (self.line)()),
            tasks_of: Box::new(|_cgroup| return (self.tasks)()),
            wait: Box::new(|_pause| {
                return;
            }),
            caller_alive: Box::new(|| return true),
            state_after: Box::new(
                |_the: &TheUnitsStop<'_>, _stage: &super::super::blocker_end::SignalStage| {
                    return (self.after)();
                },
            ),
        };
    }
}

/// What:
///  One child this control started,
///  with the pin the stage is handed and the value to end it by.
/// Why:
///  The stage signals a task by the pair a pin is taken with,
///  and the child is the control's own to end,
///  so a failing assertion cannot leave a `sleep` behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [blocker, child] = startAChild();
/// ```
fn start_a_child() -> (Blocker, Child) {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg("exec sleep 120");
    let child: Child = spawn_owned_quiet(&mut command).expect("a child starts");
    own_group(&child);
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    let blocker: Blocker = Blocker::read(pid).expect("the new child has a record");
    return (blocker, child);
}

/// What:
///  One task this control started and has already ended,
///  named by the pair a pin is taken with.
/// Why:
///  The stage answers a task the kernel shows gone as `gone`,
///  which is an ending,
///  so a control can show the act's line for an ending without racing a signal
///  against the machine this control shares with every other run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blocker = aTaskThatHasGone();   // { pid, started }
/// ```
fn a_task_that_has_gone() -> Blocker {
    let (blocker, child) = start_a_child();
    let _ended = wait_within(child, Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS));
    return blocker;
}

/// What:
///  The act one control's stop is asked about,
///  over the holders it names and the nonce that control keeps alive.
/// Why:
///  The journal's fields borrow the request,
///  so the nonce lives in the control that asks and the work only lends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const work = { slot: SLOT, weighed, journal: { dataset: DATASET, nonce }, requester };
/// ```
fn the_work<'a>(
    weighed: &'a [AHolderTheActWeighed],
    nonce: &'a RequestNonce,
) -> TheStopsTheActMakes<'a> {
    return TheStopsTheActMakes {
        slot: SLOT,
        weighed,
        journal: the_journal(nonce),
        requester: Blocker {
            pid: 1,
            started: 0,
        },
    };
}

/// What:
///  A locked holder that is this account's own service unit has that unit stopped through the manager,
///  and the two lines name the unit,
///  the copy that went with it and the command
///  that starts it again.
/// Why:
///  This is the owner's answer built:
///  the removal goes on,
///  the report names the unit it stopped,
///  and the journal keeps the same words as its one entry.
#[test]
fn a_locked_unit_of_the_accounts_own_manager_is_stopped_and_the_removal_goes_on() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        assert_eq!(
            the.unit, THE_UNIT,
            "the stop asks for the unit the line names"
        );
        assert_eq!(
            the.cgroup,
            the_cgroup().as_str(),
            "the stop names the unit's own group"
        );
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(the_line()),
        tasks: &|| return Ok(Vec::new()),
        after: &|| return the_state_a_read_answered(Some("inactive")),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let lines: Vec<String> =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect("the manager ended the unit");
    assert_eq!(asked.get(), 1, "the manager was asked once");
    assert_eq!(
        lines.len(),
        2,
        "one sentence and one journal line: {lines:?}"
    );
    for part in [
        THE_UNIT,
        A_MOUNT_POINT,
        A_HOLDER_NAMESPACE,
        "systemctl --user start",
    ] {
        assert!(
            lines[0].contains(part),
            "the sentence says {part}: {}",
            lines[0]
        );
    }
    assert!(
        lines[0].contains("stopped the service unit"),
        "the sentence says the unit was stopped: {}",
        lines[0]
    );
    for part in [
        "forced-removal unit-stopped",
        "unit='watcher.service'",
        "again=run-the-removal-and-start-the-unit",
    ] {
        assert!(
            lines[1].contains(part),
            "the journal line says {part}: {}",
            lines[1]
        );
    }
}

/// What:
///  A stop the manager refused has the unit's tasks ended through the signal stage,
///  and the sentence says which of the three states it met and what became of the task.
/// Why:
///  The owner's answer ends a unit's processes only where the stop fails or the service comes back,
///  so a person has to read which one happened before starting the unit again.
#[test]
fn a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened() {
    let blocker: Blocker = a_task_that_has_gone();
    let stop = |_the: &TheUnitsStop<'_>| return Err(a_refused_stop());
    let tasks = || return Ok(vec![blocker]);
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(the_line()),
        tasks: &tasks,
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> =
        vec![a_locked_unit_holder(blocker.pid, blocker.started)];
    let nonce: RequestNonce = the_nonce();
    let lines: Vec<String> =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect("the tasks of a unit the manager refused are ended");
    assert_eq!(
        lines.len(),
        2,
        "one sentence and one journal line: {lines:?}"
    );
    for part in [
        "he manager did not end it",
        "the-stop-was-refused",
        &format!("{}:gone", blocker.pid),
        "the-manager-holds-no-unit",
        "systemctl --user start",
    ] {
        assert!(
            lines[0].contains(part),
            "the sentence says {part}: {}",
            lines[0]
        );
    }
    for part in [
        "forced-removal units-tasks-ended",
        "why='the-stop-was-refused'",
        "after='the-manager-holds-no-unit'",
        &format!("ended='{}:gone'", blocker.pid),
        "again=start-the-unit",
    ] {
        assert!(
            lines[1].contains(part),
            "the journal line says {part}: {}",
            lines[1]
        );
    }
}

/// What:
///  A unit the manager brought back has its tasks ended as well,
///  and the sentence names the state the stop met as that one.
/// Why:
///  A unit with `Restart=` holds the clone again after a stop it survived,
///  and the design's third state names that cause rather than a stop that simply failed.
#[test]
fn a_unit_the_manager_brought_back_has_its_tasks_ended_and_says_so() {
    let blocker: Blocker = a_task_that_has_gone();
    let stop = |_the: &TheUnitsStop<'_>| {
        return Err(UnitNotStopped::TheUnitCameBack {
            unit: String::from(THE_UNIT),
            said: String::from("the manager reports the unit active again"),
        });
    };
    let tasks = || return Ok(vec![blocker]);
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(the_line()),
        tasks: &tasks,
        after: &|| return the_state_a_read_answered(Some("active")),
    };
    let weighed: Vec<AHolderTheActWeighed> =
        vec![a_locked_unit_holder(blocker.pid, blocker.started)];
    let nonce: RequestNonce = the_nonce();
    let lines: Vec<String> =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect("the tasks of a unit that came back are ended");
    assert!(
        lines[0].contains("the-unit-came-back"),
        "the sentence names the state: {}",
        lines[0]
    );
    assert!(
        lines[1].contains("why='the-unit-came-back'"),
        "the journal line names the state: {}",
        lines[1]
    );
    assert!(
        lines[1].contains("after='the-unit-is-active-again'"),
        "the journal line carries the read after the last signal: {}",
        lines[1]
    );
}

/// What:
///  An act whose holders include no locked unit of this account's own manager stops nothing,
///  asks no manager and reads no line.
/// Why:
///  An ordinary two-force removal is the act it was,
///  and a stop that ran for a holder of another kind would ask a manager for a unit nothing read.
#[test]
fn an_act_with_no_locked_unit_stops_nothing_and_asks_no_manager() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let line = || {
        asked.set(asked.get() + 1);
        return Ok(the_line());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &line,
        tasks: &|| return Ok(Vec::new()),
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_holder_that_is_no_unit(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let lines: Vec<String> =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect("a holder of another kind is no stop of this act");
    assert!(lines.is_empty(), "no line is printed: {lines:?}");
    assert_eq!(asked.get(), 0, "no manager was asked and no line was read");
}

/// What:
///  A locked holder that is no service unit of this account's own manager is treated exactly as before:
///  this act stops nothing for it and it is left to the signal stage.
/// Why:
///  Such a holder has no manager to stop it through,
///  so the design's own refusal for it stands and this round changes nothing about it.
#[test]
fn a_locked_holder_that_is_no_unit_of_the_accounts_manager_is_left_to_the_signal_stage() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(the_line()),
        tasks: &|| return Ok(Vec::new()),
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_holder_that_is_no_unit(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let lines: Vec<String> =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect("a locked holder of no unit is no stop of this act");
    assert!(lines.is_empty(), "no line is printed: {lines:?}");
    assert_eq!(asked.get(), 0, "the manager was asked for nothing");
}

/// What:
///  A task whose own line names no unit of this account's manager stops nothing,
///  and the refusal names what the read answered.
/// Why:
///  The stop asks a manager for a unit of this account alone,
///  so a task that has left one is a state the removal refuses rather than guesses at.
#[test]
fn a_line_that_names_no_unit_of_this_account_refuses_before_any_stop() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| {
            return Ok(String::from(
                "0::/user.slice/user-0.slice/session-3.scope\n",
            ));
        },
        tasks: &|| return Ok(Vec::new()),
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let refused: AHolderItCannotEnd =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect_err("a line that names no unit of this account stops nothing");
    assert_eq!(asked.get(), 0, "no manager was asked");
    for part in [
        "not-the-accounts-manager",
        "nothing was stopped and nothing was ended",
        "Nothing further was stopped",
    ] {
        assert!(
            refused.said.contains(part),
            "the refusal says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  A line this account may not read stops the removal before anything is stopped,
///  and the refusal names the file and what the read answered.
/// Why:
///  The unit's name comes from that line,
///  so a removal that guessed at it could ask a manager for a unit nobody read.
#[test]
fn a_line_that_cannot_be_read_refuses_before_any_stop() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Err(String::from("the kernel answered Permission denied")),
        tasks: &|| return Ok(Vec::new()),
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let refused: AHolderItCannotEnd =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect_err("a line this account may not read stops nothing");
    assert_eq!(asked.get(), 0, "no manager was asked");
    for part in [
        "/proc/4242/cgroup",
        "Permission denied",
        "nothing was stopped and nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the refusal says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  The processes this control started,
///  and the two processes outside them whose end a signal it never made would show,
///  as the kernel's own table answered them at one moment.
/// Why:
///  A control that hands the stage a task has to say afterwards what the stage did to the rest of the machine,
///  and the table is that record:
///  this process and the children the control states are the fixture's own,
///  and this machine's first process and the runner that started this process are
///  the two a signal to a number the control never started reaches.
///  A process below this one that the control does not state is a test beside this one's own,
///  and a reader that walked the whole tree reported that neighbour's end as a change no signal of this control made.
///  The gate of 2026-12-04 met the second of those two shapes rather than that neighbour:
///  the control then named this machine's first process,
///  the suite's container gave it a first process that owns the runner,
///  and the runner took the `SIGTERM`
///  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTableThisControlReads = { ours: Map<number, number>; first: [number, string] | undefined; runner: [number, number, string] | undefined };
/// ```
struct TheTableThisControlReads {
    /// The number and start time of this process and of the children it states as its own.
    ours: BTreeMap<i32, u64>,
    /// This machine's first process,
    /// as its number,
    /// its start time and its state letter.
    first: Option<(i32, u64, char)>,
    /// The runner that started this process,
    /// as its number,
    /// its start time and its state letter.
    runner: Option<(i32, u64, char)>,
}

/// What:
///  One process's start time and state letter,
///  read from the kernel,
///  or nothing where the kernel shows no such process.
/// Why:
///  A number and a start time are what say a process is still the one
///  that was read before,
///  and the state letter is what says it is not a zombie.
///  The letter is kept whole and is compared through `a_state_letter_has_exited`:
///  a letter also says what the scheduler is doing with a live process,
///  so two letters compared whole reported this machine's first process going `R` to `S`
///  (`package/git-policy/cli/doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readOne = (pid) => { const r = readProcessRecord('/proc', pid); return r.kind === 'found' ? [r.record.pid, r.record.started, r.record.state] : undefined; };
/// ```
fn the_one_process(pid: i32) -> Option<(i32, u64, char)> {
    return match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => Some((record.pid, record.started, record.state)),
        ReadOutcome::Gone
        | ReadOutcome::Blind {
            ..
        } => None,
    };
}

/// What:
///  The table this control reads now:
///  this process and the children it states as its own,
///  this machine's first process and the runner above it.
/// Why:
///  The stop is about to be asked,
///  and what the machine answered before it is the half a claim about afterwards needs.
///  The children are the ones the control states rather than every process below this one,
///  because a module's tests are threads of one process when a round runs them
///  the way this package's guide prescribes:
///  a neighbour's child stands below this process too,
///  and it is that test's to end
///  (`package/git-policy/cli/doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = theTableThisControlReads([endedChildPid, sparedChildPid]);
/// ```
fn the_table_this_control_reads(
    the_children_this_control_started: &[i32]
) -> TheTableThisControlReads {
    // What: this process's own number, which the table below is read from.
    // Why:  a signal to this number ends the run, so its row is the one a control cannot lose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const me = process.pid;
    // ```
    let me: i32 = i32::try_from(std::process::id()).expect("this process's number fits");
    // What: this process and the children it states, by number and start time.
    // Why:  a control that ends one of its own children must tell that end from a neighbour's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ours = new Map([[me, startedOf(me)], ...children.map((pid) => [pid, startedOf(pid)])]);
    // ```
    let mut ours: BTreeMap<i32, u64> = BTreeMap::new();
    if let Some((_, started, _letter)) = the_one_process(me) {
        ours.insert(me, started);
    }
    for child in the_children_this_control_started {
        if let Some((pid, started, _letter)) = the_one_process(*child) {
            ours.insert(pid, started);
        }
    }
    // What: the runner that started this process, whose own number the kernel answers.
    // Why:  it is the process a signal to this container's first process reached in the gate,
    //       so the control names it and reads it either side of the stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = getppid();
    // ```
    // SAFETY: `getppid` reads this process's own parent number and touches no memory.
    let parent: i32 = unsafe { libc::getppid() };
    return TheTableThisControlReads {
        ours,
        first: the_one_process(A_MACHINES_FIRST_PROCESS),
        runner: the_one_process(parent),
    };
}

/// What:
///  Every process that changed between two tables,
///  each as one line a reader understands,
///  and no line for a process this control ended itself.
/// Why:
///  A control that claims nothing else of the machine was touched has to read the table either side of the act,
///  and a list of what changed says which process and how rather than a bare false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = whatChangedBetween(before, after, [theChildTheControlEnded]);
/// ```
fn what_changed_between(
    before: &TheTableThisControlReads,
    after: &TheTableThisControlReads,
    ended_by_this_control: &[i32],
) -> Vec<String> {
    // What: the changes found so far.
    // Why:  every change is reported, not only the first one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed: string[] = [];
    // ```
    let mut changed: Vec<String> = Vec::new();
    for (pid, started) in &before.ours {
        if ended_by_this_control.contains(pid) {
            let ended: bool = !after.ours.contains_key(pid);
            if !ended {
                changed.push(format!(
                    "the control ended process {pid} and the table still lists it"
                ));
            }
            continue;
        }
        match after.ours.get(pid) {
            Some(now) if now == started => {}
            Some(now) => changed.push(format!(
                "process {pid} of this control was replaced: it started at {started} and now at {now}"
            )),
            None => changed.push(format!("process {pid} of this control is gone")),
        }
    }
    if as_a_signal_reads_it(before.first) != as_a_signal_reads_it(after.first) {
        changed.push(format!(
            "this machine's first process changed: {:?} became {:?}",
            before.first, after.first
        ));
    }
    if as_a_signal_reads_it(before.runner) != as_a_signal_reads_it(after.runner) {
        changed.push(format!(
            "the runner that started this process changed: {:?} became {:?}",
            before.runner, after.runner
        ));
    }
    return changed;
}

/// What:
///  One of the two rows the table keeps that no control owns,
///  as the facts a signal to a number this control never started would show:
///  the number,
///  the start time that says the number still names that process,
///  and whether the kernel holds it as exited.
/// Why:
///  The state letter is kept whole in the table and is no answer to this question:
///  `R` and `S` are what the scheduler does with a live process,
///  so a reader that compared two letters whole reported a live process the
///  scheduler moved between the control's two reads as a signal it never sent
///  (`package/git-policy/cli/doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asASignalReadsIt = (row?: [pid, started, letter]) => row && [row[0], row[1], hasExited(row[2])];
/// ```
fn as_a_signal_reads_it(row: Option<(i32, u64, char)>) -> Option<(i32, u64, bool)> {
    return row.map(|(pid, started, letter)| {
        return (pid, started, a_state_letter_has_exited(letter));
    });
}

/// What:
///  A stop that makes no progress inside its own wait stops the removal with the stage's own sentence,
///  and the task it could not pin,
///  and every other process of the machine,
///  received no signal.
/// Why:
///  A task the stage could not pin is no ending,
///  and a person has to read what stands rather than a claim that the tasks went.
///  The task here is a child this control started,
///  in a process group of its own,
///  and not this machine's first process:
///  the control this file merged with named the first process
///  as a task no unprivileged run may pin,
///  which is not so:
///  such a run may pin it,
///  and what the kernel refuses is its signal.
///  In the gate's container the first process belongs to the suite's own account,
///  so the stage pinned that process and its signal was delivered.
///  The gate's own container gives its first process an init program of the same account as the tests,
///  and that program forwards the `SIGTERM` it takes to the command it started,
///  which is the suite itself:
///  that is what ended four tests of the gate of 2026-12-04 and left 3,720 unrun
///  (`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
///  The refusal is stated here through the control this crate already has for that
///  state (`refuse_the_next_descriptors`),
///  which is the kernel's own answer for a member no descriptor may be made for,
///  so the control asks no privilege of the machine it runs on.
///  Nothing is signalled,
///  and the process table either side of the stop says so:
///  this process and the children it states are read with their start times,
///  and this machine's first process and the runner that started this process are read with theirs,
///  so a signal that left the fixture is a list of changes rather than a silent pass.
#[test]
fn a_task_the_stage_could_not_pin_stops_the_removal() {
    // What: one child of this control's own, in a process group of its own,
    //       and the pair a pin is taken with for it.
    // Why:  the task the stage is handed has to be a process this control owns and can end,
    //       so a wrong signal cannot reach the runner and a failing assertion leaves nothing running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [pinned, child] = startAChild();
    // ```
    let (the_task, mut child): (Blocker, Child) = start_a_child();
    // What: the process table before the stop.
    // Why:  a claim that nothing outside the fixture was touched is a comparison of two reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = theTableThisControlReads([theTask.pid]);
    // ```
    let before: TheTableThisControlReads = the_table_this_control_reads(&[the_task.pid]);
    // What: the kernel is made to refuse the descriptor the stage's pin would be made with.
    // Why:  this is the state the control is about, `unproven`, and it cannot be produced on demand
    //       by a limit that would refuse the reads of `/proc` too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseTheNextDescriptors(1);   // the next pidfd_open answers nothing
    // ```
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1);
    let stop = |_the: &TheUnitsStop<'_>| return Err(a_refused_stop());
    let tasks = || return Ok(vec![the_task]);
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(the_line()),
        tasks: &tasks,
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> =
        vec![a_locked_unit_holder(the_task.pid, the_task.started)];
    let nonce: RequestNonce = the_nonce();
    let refused: AHolderItCannotEnd =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect_err("a task the stage could not end stops the removal");
    // What: the process table after the stop.
    // Why:  the stage's own answer and the table's are two records of the same act,
    //       and a control reads both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = theTableThisControlReads([theTask.pid]);
    // ```
    let after: TheTableThisControlReads = the_table_this_control_reads(&[the_task.pid]);
    // What: the task's own line, as the refusal spells it.
    // Why:  the refusal names the number and the state, and the state has to be the one a refused pin gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itsLine = `${the_task.pid}:unproven`;
    // ```
    let its_line: String = format!("{}:unproven", the_task.pid);
    for part in [
        "two forces were given",
        its_line.as_str(),
        "Nothing further was stopped",
    ] {
        assert!(
            refused.said.contains(part),
            "the refusal says {part}: {}",
            refused.said
        );
    }
    // What: the task the stage could not pin is still the process this control started.
    // Why:  `unproven` is the stage's own word for "nothing was sent",
    //       and the kernel's record is what that word has to agree with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(Blocker.read(the_task.pid)?.started === the_task.started);
    // ```
    assert_eq!(
        Blocker::read(the_task.pid),
        Some(the_task),
        "the task the stage could not pin is still the process this control started"
    );
    // What: every other process this control stated before the stop, and the two outside it,
    //       as the table answers them after it.
    // Why:  the control reaching this line at all is half the statement:
    //       a signal to this container's first process ends the runner,
    //       so a run that read the table twice sent none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = whatChangedBetween(before, after, []);
    // ```
    let changed: Vec<String> = what_changed_between(&before, &after, &[]);
    assert!(
        changed.is_empty(),
        "no process outside this control's own changed: {changed:?}"
    );
    // What: the child this control started is ended here, so no `sleep` outlives the test.
    // Why:  the process group the child leads dies with the thread, and a control that failed before
    //       its own end would leave it to that guard alone; the wait carries the control's own bound,
    //       because no wait of a control is unbounded here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill(); waitWithin(child, THE_CONTROLS_DEADLINE_SECONDS);
    // ```
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> =
        wait_within(child, Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS));
}

/// What:
///  The table a control reads names a child it ended and no other process,
///  which is what makes the empty list of the control above mean something.
/// Why:
///  A reader that answered "nothing changed" whatever happened would pass the control above without watching anything,
///  so this control shows the same reader finding one end it made itself
///  and no end beside it.
#[test]
fn the_table_a_control_reads_names_a_child_it_ended_and_no_other() {
    // What: two children of this control's own, each in a process group of its own.
    // Why:  one is ended here and one is not, and the two are what the reader has to tell apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [ended, endedChild] = startAChild(); const [spared, sparedChild] = startAChild();
    // ```
    let (the_ended, mut ended_child): (Blocker, Child) = start_a_child();
    let (the_spared, mut spared_child): (Blocker, Child) = start_a_child();
    let before: TheTableThisControlReads =
        the_table_this_control_reads(&[the_ended.pid, the_spared.pid]);
    // What: the first child ends, and the control waits for the kernel to reap it.
    // Why:  a task the control has not reaped is a zombie the table still lists,
    //       and the change this control is about is the end of a live process;
    //       the wait carries the control's own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // endedChild.kill(); waitWithin(endedChild, THE_CONTROLS_DEADLINE_SECONDS);
    // ```
    let _killed: std::io::Result<()> = ended_child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(
        ended_child,
        Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS),
    );
    let after: TheTableThisControlReads =
        the_table_this_control_reads(&[the_ended.pid, the_spared.pid]);
    let changed: Vec<String> = what_changed_between(&before, &after, &[the_ended.pid]);
    assert!(
        changed.is_empty(),
        "the one process that changed is the child this control ended: {changed:?}"
    );
    // What: the reader does name that child when the control does not claim it.
    // Why:  a reader that never reported an end would pass the line above, and this line is what
    //       shows it reports one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(whatChangedBetween(before, after, []).some((line) => line.includes(String(the_ended.pid))));
    // ```
    let reported: Vec<String> = what_changed_between(&before, &after, &[]);
    assert!(
        reported
            .iter()
            .any(|line| return line.contains(format!("process {}", the_ended.pid).as_str())),
        "the reader names the child that ended: {reported:?}"
    );
    // What: the child this control spared still runs, and it is ended here.
    // Why:  a reader that reported every child would be as useless as one that reported none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(Blocker.read(the_spared.pid)?.started === the_spared.started);
    // ```
    assert_eq!(
        Blocker::read(the_spared.pid),
        Some(the_spared),
        "the child this control spared still runs"
    );
    let _spared_killed: std::io::Result<()> = spared_child.kill();
    let _spared_reaped: std::io::Result<std::process::ExitStatus> = wait_within(
        spared_child,
        Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS),
    );
}

/// What:
///  A child a test beside this one started and ended is no change to the table,
///  which is what makes the empty list of the control above mean this control's own work.
/// Why:
///  A module's tests are threads of one process when a round runs them the way this package's guide prescribes,
///  so every child a test beside this one starts stands below this process,
///  and a reader that walked that tree reported the neighbour's end as a change no signal of this control made.
///  The neighbour here is a thread of this process that starts a child and ends it when it is told to,
///  so the state is the same on every run rather than the one a suite of threads happens to put there.
#[test]
fn a_child_a_test_beside_this_one_started_is_no_change_when_it_ends() {
    // What: the channel the neighbour tells this control its child's number over, and the one it is told to end it over.
    // Why:  the table has to be read while the neighbour's child stands and again once it has ended, and the two channels order those three acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [tellPid, thePid] = channel(); const [tellEnd, theEnd] = channel();
    // ```
    let (tell_pid, the_pid): (std::sync::mpsc::Sender<i32>, std::sync::mpsc::Receiver<i32>) =
        std::sync::mpsc::channel::<i32>();
    let (tell_end, the_end): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
        std::sync::mpsc::channel::<()>();
    // What: the test beside this one: a thread of this process that starts a child, says its number, and ends it when told.
    // Why:  a child of this process that this control did not start is what a threaded run puts below every test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beside = spawnThread(() => { const [blocker, child] = startAChild(); tellPid(blocker.pid); theEnd.receive(); child.kill(); waitWithin(child, THE_CONTROLS_DEADLINE_SECONDS); });
    // ```
    let beside: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let (_blocker, mut child): (Blocker, Child) = start_a_child();
        let _told: Result<(), std::sync::mpsc::SendError<i32>> = tell_pid.send(_blocker.pid);
        let _heard: Result<(), std::sync::mpsc::RecvTimeoutError> =
            the_end.recv_timeout(Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS));
        let _killed: std::io::Result<()> = child.kill();
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(child, Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS));
    });
    // What: the number the neighbour's child has, which is a process below this one before this control reads anything.
    // Why:  the first table must be read while that child stands, so the handshake comes before the read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const besideChild = thePid.receive(THE_CONTROLS_DEADLINE_SECONDS);
    // ```
    let the_neighbours_child: i32 = the_pid
        .recv_timeout(Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS))
        .expect("the test beside this one started its child");
    // What: the table before the neighbour's child ends.
    // Why:  the end is the change under test, so the read has to stand on the far side of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = theTableThisControlReads([]);
    // ```
    let before: TheTableThisControlReads = the_table_this_control_reads(&[]);
    // What: the neighbour is told to end its child, and this control waits for it to have ended.
    // Why:  a join is what proves the end happened before the second read rather than after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tellEnd(); beside.join();
    // ```
    let _told: Result<(), std::sync::mpsc::SendError<()>> = tell_end.send(());
    beside.join().expect("the test beside this one ended");
    // What: the child the neighbour started has gone, so the second table cannot list it.
    // Why:  a control that compared two tables without that end would pass whatever the reader did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(Blocker.read(besideChild) === undefined);
    // ```
    assert_eq!(
        Blocker::read(the_neighbours_child),
        None,
        "the child the test beside this one started has ended"
    );
    // What: the table after the neighbour's child ended.
    // Why:  this is the second half of the claim, and the two reads straddle an end this control did not make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = theTableThisControlReads([]);
    // ```
    let after: TheTableThisControlReads = the_table_this_control_reads(&[]);
    // What: what the reader says changed between the two tables.
    // Why:  a child another test started is that test's to end, and this control claims no change for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(whatChangedBetween(before, after, []).length === 0);
    // ```
    let changed: Vec<String> = what_changed_between(&before, &after, &[]);
    assert!(
        changed.is_empty(),
        "a child a test beside this one ended is no change: {changed:?}"
    );
}

/// The start time a stated read gives this machine's first process.
const A_STATED_FIRST_STARTED: u64 = 7_700;

/// The number a stated read gives the runner that started this process.
const A_STATED_RUNNER: i32 = 4_242;

/// The start time a stated read gives that runner.
const A_STATED_RUNNER_STARTED: u64 = 7_701;

/// What:
///  The two processes a table keeps that no control owns,
///  as a control states them.
/// Why:
///  A control that states a table has to say what this machine's first process
///  and the runner above this control were,
///  and one value keeps the two answers together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTwoProcessesOutside = { first?: [pid, started, letter]; runner?: [pid, started, letter] };
/// ```
struct TheTwoProcessesOutside {
    /// This machine's first process,
    /// as its number,
    /// its start time and the kernel's state letter for it.
    first: Option<(i32, u64, char)>,
    /// The runner that started this process,
    /// as its number,
    /// its start time and the kernel's state letter for it.
    runner: Option<(i32, u64, char)>,
}

/// What:
///  A table a control states,
///  with no process below the control and the two processes outside it as stated.
/// Why:
///  The comparison is what the control below is about,
///  so every row of its table is a value the control says rather than one the machine happened to hold at that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = (seen: TheTwoProcessesOutside) => ({ ours: new Map(), first: seen.first, runner: seen.runner });
/// ```
fn a_stated_table(seen: TheTwoProcessesOutside) -> TheTableThisControlReads {
    return TheTableThisControlReads {
        ours: BTreeMap::new(),
        first: seen.first,
        runner: seen.runner,
    };
}

/// What:
///  A live process's state letter is no change between the table's two reads,
///  and a process the kernel holds as exited is one.
/// Why:
///  The table keeps the letter of the two processes no control owns,
///  and a letter says what the scheduler is doing with a live process as well as
///  whether it has ended:
///  this machine's first process stood at `R` in the read before the red run's
///  child ended and at `S` in the read after it,
///  so a reader that compared the letters reported a change no signal made
///  (`package/git-policy/cli/doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`).
///  A reader that stopped reading the letter would pass over a runner a signal ended,
///  so this states both halves.
#[test]
fn a_live_state_letter_is_no_change_and_an_ended_process_is() {
    // What: the two processes outside this control, as one read shows them while both live.
    // Why:  each table below differs from this one in one thing only, so each assertion names one change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const still = table({ first: [A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S'], runner: [A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'S'] });
    // ```
    let the_two_that_live: TheTableThisControlReads = a_stated_table(TheTwoProcessesOutside {
        first: Some((A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S')),
        runner: Some((A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'S')),
    });
    // What: the same two processes, with the letter the scheduler moved and nothing else changed.
    // Why:  another test running beside this one is what moves that letter, and no signal of it reaches a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = table({ first: [A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'R'], runner: [A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'R'] });
    // ```
    let the_letter_moved: TheTableThisControlReads = a_stated_table(TheTwoProcessesOutside {
        first: Some((A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'R')),
        runner: Some((A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'R')),
    });
    // What: what a reader of the two tables says changed.
    // Why:  this is the answer the control above reads, and a change here is one a person would be told of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = whatChangedBetween(still, theLetterMoved, []);
    // ```
    let moved: Vec<String> = what_changed_between(&the_two_that_live, &the_letter_moved, &[]);
    assert!(
        moved.is_empty(),
        "a live process's state letter is no change: {moved:?}"
    );
    // What: the runner as the kernel holds a process it has exited and not reaped.
    // Why:  an ended runner is the one thing the letter was read for, and a reader that dropped it would pass over it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedRunner = table({ first: [A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S'], runner: [A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'Z'] });
    // ```
    let the_runner_ended: TheTableThisControlReads = a_stated_table(TheTwoProcessesOutside {
        first: Some((A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S')),
        runner: Some((A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'Z')),
    });
    // What: what the reader says changed when the runner it was started by has ended.
    // Why:  the runner that carried the tests is the process whose end says four tests of a run ended with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = whatChangedBetween(still, endedRunner, []);
    // ```
    let ended: Vec<String> = what_changed_between(&the_two_that_live, &the_runner_ended, &[]);
    assert!(
        ended
            .iter()
            .any(|line| return line.contains("the runner that started this process changed")),
        "the reader names the runner that ended: {ended:?}"
    );
    assert!(
        !ended
            .iter()
            .any(|line| return line.contains("this machine's first process")),
        "the first process of this machine stayed: {ended:?}"
    );
    // What: this machine's first process as the kernel holds one it has exited.
    // Why:  the two processes the table keeps outside the control are judged alike, and this is the other one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedFirst = table({ first: [A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'Z'], runner: [A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'S'] });
    // ```
    let the_first_ended: TheTableThisControlReads = a_stated_table(TheTwoProcessesOutside {
        first: Some((A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'Z')),
        runner: Some((A_STATED_RUNNER, A_STATED_RUNNER_STARTED, 'S')),
    });
    // What: what the reader says changed when this machine's first process has ended.
    // Why:  a first process that went is the other end a control that names it has to be told of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedFirst = whatChangedBetween(still, theFirstEnded, []);
    // ```
    let first_ended: Vec<String> = what_changed_between(&the_two_that_live, &the_first_ended, &[]);
    assert!(
        first_ended
            .iter()
            .any(|line| return line.contains("this machine's first process changed")),
        "the reader names the first process that ended: {first_ended:?}"
    );
    // What: the same two reads, with the runner gone from the kernel's table.
    // Why:  a runner that went rather than stayed a zombie is the other shape its end takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runnerGone = table({ first: [A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S'], runner: undefined });
    // ```
    let the_runner_gone: TheTableThisControlReads = a_stated_table(TheTwoProcessesOutside {
        first: Some((A_MACHINES_FIRST_PROCESS, A_STATED_FIRST_STARTED, 'S')),
        runner: None,
    });
    // What: what the reader says changed when the kernel lists no runner at all.
    // Why:  the reader must not read a number the kernel has dropped as a process it still sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = whatChangedBetween(still, runnerGone, []);
    // ```
    let gone: Vec<String> = what_changed_between(&the_two_that_live, &the_runner_gone, &[]);
    assert!(
        gone.iter()
            .any(|line| return line.contains("the runner that started this process changed")),
        "the reader names the runner that went: {gone:?}"
    );
}

/// What:
///  A stand-in for the act's whole stop,
///  which records whether it was asked and answers one line.
/// Why:
///  A control that shows the order needs to know whether the stop was reached at all,
///  and it may ask no manager itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStopThatRecords implements StopsTheLockedUnits { asked = 0; theStopTheLockedUnits() { this.asked++; return ['a line']; } }
/// ```
struct AStopThatRecords {
    /// How many times the act asked this stop.
    asked: Cell<usize>,
}

impl StopsTheLockedUnits for AStopThatRecords {
    fn the_stop_the_locked_units(
        &self,
        _work: &TheStopsTheActMakes<'_>,
    ) -> Result<Vec<String>, AHolderItCannotEnd> {
        self.asked.set(self.asked.get() + 1);
        return Ok(vec![String::from("a line of a stop this control stated")]);
    }
}

/// A rest of a removal a control states,
/// which finishes without acting.
struct ARestThatFinishes;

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
///  which the act's own stop never asks.
/// Why:
///  The act reads the holders' namespaces in its weighing
///  and this control hands it holders already weighed,
///  so the read must exist and is never used.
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
        return Err(String::from("this control states its own holders"));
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
        return Err(WhyTheTaskWasNotRead::TheTaskEnded);
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::TheTaskEnded);
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return true;
    }
}

/// One read a control hands the act.
static A_READ: AReadThisModuleNeverAsks = AReadThisModuleNeverAsks;

/// The act a control asks,
/// over a fixture folder.
fn the_act<'a>(common: &'a Path) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot: SLOT,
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

/// The folder one control's act is asked over,
/// which the act names and never writes.
fn a_fixture_folder(name: &str) -> PathBuf {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    return root;
}

/// What:
///  A removal whose later read refuses stops nothing:
///  one holder the never-end set spares returns the act's own sentence,
///  and the stop is never asked.
/// Why:
///  This is the position the owner's order gives the stop:
///  after every refusal a read can make,
///  so a removal that refuses leaves the machine as it was.
#[test]
fn a_holder_the_never_end_set_spares_stops_nothing() {
    let common: PathBuf = a_fixture_folder("a-holder-the-set-spares");
    let stops: AStopThatRecords = AStopThatRecords {
        asked: Cell::new(0),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![
        a_locked_unit_holder(4242, 9),
        AHolderTheActWeighed {
            spared: Some(SparedBy::Caller),
            spared_by_group: String::from("run-1.scope"),
            ..a_locked_unit_holder(4243, 10)
        },
    ];
    let refused: AHolderItCannotEnd = end_here_with_stops(
        &the_act(common.as_path()),
        weighed.as_slice(),
        &[],
        &a_requester(),
        false,
        &stops,
    )
    .expect_err("a holder the set spares refuses the act");
    assert_eq!(
        stops.asked.get(),
        0,
        "the stop is asked after the last refusal and never before it"
    );
    assert!(
        refused.said.contains("which runs the removal"),
        "the sentence names the half that spared the holder: {}",
        refused.said
    );
}

/// What:
///  A locked holder that is a task of the unit the command itself runs in is refused by name,
///  and nothing is stopped.
/// Why:
///  The command may not stop the unit it prints into,
///  and the owner's answer of 2026-12-02 refuses that holder by name instead.
#[test]
fn a_locked_unit_of_the_commands_own_unit_is_refused_by_name_and_nothing_is_stopped() {
    let common: PathBuf = a_fixture_folder("a-locked-unit-of-the-commands-own-unit");
    let stops: AStopThatRecords = AStopThatRecords {
        asked: Cell::new(0),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![AHolderTheActWeighed {
        spared: Some(SparedBy::RequesterUnit),
        ..a_locked_unit_holder(4242, 9)
    }];
    let refused: AHolderItCannotEnd = end_here_with_stops(
        &the_act(common.as_path()),
        weighed.as_slice(),
        &[],
        &a_requester(),
        false,
        &stops,
    )
    .expect_err("a holder of the requester's own unit refuses the act");
    assert_eq!(stops.asked.get(), 0, "nothing was stopped");
    for part in [
        "is a task of the unit",
        "this command may not end the job that asked it",
        "nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the refusal says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  The refusal for a locked holder of the unit the command itself runs in,
///  which names the holder and the line a person runs again,
///  and stops nothing and ends nothing.
/// Why:
///  The owner's answer of 2026-12-02 has this refusal name the holder and the line,
///  and the line is the one the refusal for the command's own shell prints,
///  built by the same function from the slot this removal was asked for,
///  so the two refusals say it one way
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the section "A two-force removal stops and names its own shell").
///  The command path answers this refusal with the status every unfinished removal ends on
///  (`removal_command_path.rs`,
///  `the_answer_of_a_stop`),
///  so a command that meets the holder ends 1 with this sentence,
///  and the stop is never asked for that unit.
///  The refusal is made after the entry unmounted the clone and wrote the plan,
///  so the sentence names the state the removal is in and no ending.
///  The expected line is the act's own slot through the refusal's own code,
///  and never a second spelling of the command in this test.
#[test]
fn a_locked_unit_of_the_commands_own_unit_names_the_line_to_run_again_and_stops_nothing() {
    // What: the number and the start time this control makes up for the holder.
    // Why:  the sentence names the holder by that pair, so the control reads its own value rather than a shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holderPid = 4242; const holderStarted = 9;
    // ```
    let the_holders_number: i32 = 4242;
    let the_holders_start: u64 = 9;
    let common: PathBuf = a_fixture_folder("a-locked-unit-of-the-commands-own-unit-line");
    let stops: AStopThatRecords = AStopThatRecords {
        asked: Cell::new(0),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![AHolderTheActWeighed {
        spared: Some(SparedBy::RequesterUnit),
        ..a_locked_unit_holder(the_holders_number, the_holders_start)
    }];
    let refused: AHolderItCannotEnd = end_here_with_stops(
        &the_act(common.as_path()),
        weighed.as_slice(),
        &[],
        &a_requester(),
        false,
        &stops,
    )
    .expect_err("a holder of the unit the command runs in refuses the act");
    println!(
        "the refusal of a locked holder of the command's own unit:\n{}",
        refused.said
    );
    // What: the line this refusal owes a person, from the act's own slot through the function the refusal uses.
    // Why:  a line typed a second time in the test would agree with a second spelling and not with what the refusal prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theLine = theLineToRunAgain(theAct.slot);
    // ```
    let the_line_a_person_runs: String = the_line_to_run_again(SLOT);
    // What: every fact the sentence owes a person: the holder, its namespace, the copy, the half that spared it and the line.
    // Why:  one loop reads the whole sentence, so a refusal that lost one of them fails at the part it lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of [...]) assert(refused.said.includes(part));
    // ```
    for part in [
        format!("process {the_holders_number} (watcher)").as_str(),
        format!("mount namespace {A_HOLDER_NAMESPACE}").as_str(),
        A_MOUNT_POINT,
        "is a task of the unit",
        "this command may not end the job that asked it",
        "nothing was ended",
        format!("and then run `{the_line_a_person_runs}` again.").as_str(),
    ] {
        assert!(
            refused.said.contains(part),
            "the refusal says {part}: {}",
            refused.said
        );
    }
    assert_eq!(
        refused
            .said
            .matches(the_line_a_person_runs.as_str())
            .count(),
        1,
        "the sentence holds the line once: {}",
        refused.said
    );
    assert_eq!(stops.asked.get(), 0, "nothing was stopped");
    assert!(
        !refused.said.contains("this removal ended process"),
        "no ending is named: {}",
        refused.said
    );
}

/// What:
///  A locked unit the act may stop has its stop asked once the act's own refusals have passed,
///  and the stop's line stands in front of the lines of what was ended.
/// Why:
///  The position and the order are the owner's answer itself,
///  and a line out of that order would read as an ending made before a refusal
///  that never happened.
#[test]
fn a_locked_unit_the_act_may_stop_has_its_line_after_every_refusal_passed() {
    let common: PathBuf = a_fixture_folder("a-locked-unit-the-act-may-stop");
    let stops: AStopThatRecords = AStopThatRecords {
        asked: Cell::new(0),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
    let made = end_here_with_stops(
        &the_act(common.as_path()),
        weighed.as_slice(),
        &[],
        &a_requester(),
        false,
        &stops,
    )
    .expect("a locked unit the act may stop does not refuse the removal");
    assert_eq!(stops.asked.get(), 1, "the stop was asked once");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the act that stops a unit stays in this command");
    };
    assert_eq!(lines.len(), 1, "one line of the stated stop: {lines:?}");
    assert_eq!(lines[0], "a line of a stop this control stated");
}

/// What:
///  A stopped unit files exactly one journal entry whose fields are the `unit-stopped` line's own facts.
/// Why:
///  The project made the journal the record of who a forced removal ended,
///  and a unit this removal stopped is such an ending,
///  so a control has to read the entry back and compare it with the line.
///  The body runs in a child of this test binary because the socket it names is a
///  switch of this process's environment,
///  and nothing a test changes may be process-wide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyWithAnEnvironmentOfItsOwn(module, 'a_stopped_unit_files_one_entry', [[SOCKET_SWITCH, '@name']], [], () => {
///   const socket = bind(name);
///   const lines = stopTheUnits(work, seams);
///   const entry = theOneEntry(socket);
///   expect(entry.CLI_GIT_FORCED_UNIT).toBe(unitOfTheLine(lines[1]));
/// });
/// ```
#[test]
fn a_stopped_unit_files_one_entry_whose_fields_are_the_lines() {
    let named: String = a_socket_name("stopped-unit");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_stopped_unit_files_one_entry_whose_fields_are_the_lines",
        &[(TEST_SOCKET_VARIABLE, std::ffi::OsStr::new(named.as_str()))],
        &[],
        || {
            let socket: UnixDatagram = the_socket_of_the_entry();
            let stop = |_the: &TheUnitsStop<'_>| return Ok(a_stopped_unit());
            let stated: AStatedStop<'_> = AStatedStop {
                stop: &stop,
                line: &|| return Ok(the_line()),
                tasks: &|| return Ok(Vec::new()),
                after: &|| return the_state_a_read_answered(None),
            };
            let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
            let nonce: RequestNonce = the_nonce();
            let lines: Vec<String> =
                stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
                    .expect("the manager ended the unit");
            let entry: BTreeMap<String, String> = the_one_entry(&socket);
            assert!(
                nothing_more_arrived(&socket),
                "one stopped unit files one entry and no second one: {entry:?}"
            );
            assert_eq!(
                entry.get("CLI_GIT_FORCED_UNIT").map(String::as_str),
                Some(THE_UNIT),
                "the entry names the unit the line names: {entry:?}"
            );
            assert_eq!(
                entry.get("CLI_GIT_FORCED_CGROUP").map(String::as_str),
                Some(the_cgroup().as_str()),
                "the entry names the unit's own control group: {entry:?}"
            );
            assert_eq!(
                entry.get("CLI_GIT_FORCED_DATASET").map(String::as_str),
                Some(DATASET),
                "the entry names the clone the line repeats: {entry:?}"
            );
            assert_eq!(
                entry.get("MESSAGE").map(String::as_str),
                Some(lines[1].as_str()),
                "the entry's message is the line the report prints: {entry:?}"
            );
        },
    );
}

/// What:
///  A unit whose tasks this removal ended where its stop did not files one entry
///  whose fields are that line's own facts.
/// Why:
///  Each task ended after a stop that failed is an ending the record has to carry,
///  and the state the stop met,
///  the tasks and the read afterwards are what a person asks of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyWithAnEnvironmentOfItsOwn(module, 'a_units_ended_tasks_file_one_entry', [[SOCKET_SWITCH, '@name']], [], () => {
///   const socket = bind(name);
///   const lines = stopTheUnits(work, seams);
///   const entry = theOneEntry(socket);
///   expect(entry.CLI_GIT_FORCED_STOP).toBe('the-stop-was-refused');
/// });
/// ```
#[test]
fn a_units_ended_tasks_file_one_entry_whose_fields_are_the_lines() {
    let named: String = a_socket_name("units-tasks-ended");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_units_ended_tasks_file_one_entry_whose_fields_are_the_lines",
        &[(TEST_SOCKET_VARIABLE, std::ffi::OsStr::new(named.as_str()))],
        &[],
        || {
            let socket: UnixDatagram = the_socket_of_the_entry();
            let blocker: Blocker = a_task_that_has_gone();
            let stop = |_the: &TheUnitsStop<'_>| return Err(a_refused_stop());
            let tasks = || return Ok(vec![blocker]);
            let stated: AStatedStop<'_> = AStatedStop {
                stop: &stop,
                line: &|| return Ok(the_line()),
                tasks: &tasks,
                after: &|| return the_state_a_read_answered(None),
            };
            let weighed: Vec<AHolderTheActWeighed> =
                vec![a_locked_unit_holder(blocker.pid, blocker.started)];
            let nonce: RequestNonce = the_nonce();
            let lines: Vec<String> =
                stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
                    .expect("the tasks of a unit the manager refused are ended");
            let entry: BTreeMap<String, String> = the_one_entry(&socket);
            assert!(
                nothing_more_arrived(&socket),
                "one unit's ended tasks file one entry and no second one: {entry:?}"
            );
            assert_eq!(
                entry.get("CLI_GIT_FORCED_STOP").map(String::as_str),
                Some("the-stop-was-refused"),
                "the entry names the state the stop met: {entry:?}"
            );
            assert_eq!(
                entry.get("CLI_GIT_FORCED_ENDED").map(String::as_str),
                Some(format!("{}:gone", blocker.pid).as_str()),
                "the entry names each task and what became of it: {entry:?}"
            );
            assert_eq!(
                entry.get("MESSAGE").map(String::as_str),
                Some(lines[1].as_str()),
                "the entry's message is the line the report prints: {entry:?}"
            );
        },
    );
}

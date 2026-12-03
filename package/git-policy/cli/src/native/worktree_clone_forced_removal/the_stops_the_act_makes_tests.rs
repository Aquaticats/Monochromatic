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
//!  so a control that showed only the stop would not show that a removal which
//!  refuses stops nothing.
//!  Every manager here is a stand-in and every task is a child this control
//!  started and ends itself,
//!  so no control asks this machine's manager for anything
//!  (`AGENTS.md`,
//!  "Own every child,
//!  end it on every path");
//!  the one real stop is the guest arm's.
//!  Never part of the release executable.

use super::StopsTheLockedUnits;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::journald_native::TEST_SOCKET_VARIABLE;
use crate::process::a_service_unit_stopped_through_the_accounts_manager::{
    StoppedUnit,
    TheUnitsStateAfterTheLastSignal,
    TheUnitsStop,
    UnitNotStopped,
    the_state_a_read_answered,
};
use crate::process::child_waited_for_within_a_ceiling::wait_within;
use crate::test_process_owner::own_group;
use crate::test_support::spawn_owned_quiet;
use crate::testing::a_journal_socket_of_a_control::{
    a_socket_name,
    nothing_more_arrived,
    the_one_entry,
    the_socket_of_the_entry,
};
use crate::testing::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use crate::worktree_clone_forced_removal::blocker_end::Blocker;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_acts_journal_lines::TheActsJournal;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::end_here_with_stops;
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_refusal_sentences::the_line_to_run_again;
use crate::worktree_clone_forced_removal::the_seams_of_a_stop::TheSeamsOfAStop;
use crate::worktree_clone_forced_removal::the_stop_of_one_locked_unit::{
    TheStopsTheActMakes,
    stop_the_units,
};
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::worktree_clone_forced_removal::the_units_tasks_ended_where_the_stop_did_not::TheFallbackThisCannotRun;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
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
/// as the task's line prints it.
const THE_CGROUP: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/watcher.service";

/// The control-group line a task in that unit prints.
const THE_LINE: &str =
    "0::/user.slice/user-1000.slice/user@1000.service/app.slice/watcher.service\n";

/// The longest a control waits for its own child.
const THE_CONTROLS_DEADLINE_SECONDS: u64 = 30;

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
        cgroup: String::from(THE_CGROUP),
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
            stop: Box::new(|the| return (self.stop)(the)),
            line_of: Box::new(|_file| return (self.line)()),
            tasks_of: Box::new(|_cgroup| return (self.tasks)()),
            wait: Box::new(|_pause| {
                return;
            }),
            caller_alive: Box::new(|| return true),
            state_after: Box::new(|_the, _stage| return (self.after)()),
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
///  The stage answers a task the kernel shows gone as `gone`, which is an ending,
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
///  A locked holder that is this account's own service unit has that unit stopped
///  through the manager,
///  and the two lines name the unit, the copy that went with it and the command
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
            the.cgroup, THE_CGROUP,
            "the stop names the unit's own group"
        );
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(String::from(THE_LINE)),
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
///  A stop the manager refused has the unit's tasks ended through the signal
///  stage,
///  and the sentence says which of the three states it met and what became of the
///  task.
/// Why:
///  The owner's answer ends a unit's processes only where the stop fails or the
///  service comes back,
///  so a person has to read which one happened before starting the unit again.
#[test]
fn a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened() {
    let blocker: Blocker = a_task_that_has_gone();
    let stop = |_the: &TheUnitsStop<'_>| return Err(a_refused_stop());
    let tasks = || return Ok(vec![blocker]);
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(String::from(THE_LINE)),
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
///  and the design's third state names that cause rather than a stop that
///  simply failed.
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
        line: &|| return Ok(String::from(THE_LINE)),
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
///  An act whose holders include no locked unit of this account's own manager
///  stops nothing,
///  asks no manager and reads no line.
/// Why:
///  An ordinary two-force removal is the act it was,
///  and a stop that ran for a holder of another kind would ask a manager for a
///  unit nothing read.
#[test]
fn an_act_with_no_locked_unit_stops_nothing_and_asks_no_manager() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let line = || {
        asked.set(asked.get() + 1);
        return Ok(String::from(THE_LINE));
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
///  A locked holder that is no service unit of this account's own manager is
///  treated exactly as before:
///  this act stops nothing for it and it is left to the signal stage.
/// Why:
///  Such a holder has no manager to stop it through,
///  so the design's own refusal for it stands and this round changes nothing
///  about it.
#[test]
fn a_locked_holder_that_is_no_unit_of_the_accounts_manager_is_left_to_the_signal_stage() {
    let asked: Cell<usize> = Cell::new(0);
    let stop = |_the: &TheUnitsStop<'_>| {
        asked.set(asked.get() + 1);
        return Ok(a_stopped_unit());
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(String::from(THE_LINE)),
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
///  so a task that has left one is a state the removal refuses rather than
///  guesses at.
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
///  A stop that makes no progress inside its own wait stops the removal with the
///  stage's own sentence and says the clone's copy stands where the act left it.
/// Why:
///  A task the stage could not pin is no ending,
///  and a person has to read what stands rather than a claim that the tasks went.
#[test]
fn a_task_the_stage_could_not_pin_stops_the_removal() {
    // What: the first process of the machine, which this account may not pin from an unprivileged run.
    // Why:  the stage answers a member it cannot pin as `unproven`, which is the one state of its own that is no
    //       ending, and a control that started its own child would have nothing left to signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks = () => [{ pid: 1, started: theFirstProcessStart }];
    // ```
    let first: u64 = match read_process_record(Path::new("/proc"), 1) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the first process of this machine has a record"),
    };
    let stop = |_the: &TheUnitsStop<'_>| return Err(a_refused_stop());
    let tasks = || {
        return Ok(vec![Blocker {
            pid: 1,
            started: first,
        }]);
    };
    let stated: AStatedStop<'_> = AStatedStop {
        stop: &stop,
        line: &|| return Ok(String::from(THE_LINE)),
        tasks: &tasks,
        after: &|| return the_state_a_read_answered(None),
    };
    let weighed: Vec<AHolderTheActWeighed> = vec![a_locked_unit_holder(4242, 9)];
    let nonce: RequestNonce = the_nonce();
    let refused: AHolderItCannotEnd =
        stop_the_units(&the_work(weighed.as_slice(), &nonce), &stated.the_seams())
            .expect_err("a task the stage could not end stops the removal");
    for part in [
        "two forces were given",
        "1:unproven",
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
///  A stand-in for the act's whole stop,
///  which records whether it was asked and answers one line.
/// Why:
///  A control that shows the order needs to know whether the stop was reached at
///  all,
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
    let root: PathBuf = crate::test_support::fixture(name);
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
///  A locked holder that is a task of the unit the command itself runs in is
///  refused by name,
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
///  A locked holder that is a task of the unit the command itself runs in is
///  refused with the holder named and the line a person runs again,
///  and nothing is stopped,
///  nothing is ended and no signal reaches the holder.
/// Why:
///  The owner's answer of 2026-12-02 has this refusal name the holder and the
///  line to run again,
///  and the line is the one the refusal for the command's own shell prints,
///  built by the same function from the slot this removal was asked for,
///  so the two refusals say it one way
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The command path answers this refusal with the status every unfinished
///  removal ends on (`removal_command_path.rs`,
///  `the_answer_of_a_stop`),
///  so a command that meets the holder ends 1 with this sentence,
///  and the stop is never asked for that unit.
///  The refusal is made after the entry unmounted the clone and wrote the plan,
///  so the sentence names the state the removal is in and no ending.
///  The expected line is the act's own slot through the refusal's own code,
///  never a second spelling of the command in this test.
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
///  A locked unit the act may stop has its stop asked once the act's own refusals
///  have passed,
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
///  A stopped unit files exactly one journal entry whose fields are the
///  `unit-stopped` line's own facts.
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
                line: &|| return Ok(String::from(THE_LINE)),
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
                Some(THE_CGROUP),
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
///  and the state the stop met, the tasks and the read afterwards are what a person
///  asks of it.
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
                line: &|| return Ok(String::from(THE_LINE)),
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

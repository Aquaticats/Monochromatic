//! Controls for the stop's own verdict and its own answer:
//!  a unit whose tasks and namespace are gone is stopped,
//!  a unit that is active again is refused as that,
//!  a task still in the control group refuses,
//!  a namespace that is still there refuses,
//!  every answer is the locked holder's word and carries what the manager or the
//!  wait said,
//!  and one read of the unit after the act's last signal answers one of four
//!  states.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::*;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::TheUnitsStateAfterTheLastSignal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::the_state_a_failed_read_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::the_state_a_read_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::the_units_state_after_the_last_signal;

/// The unit these controls stop,
/// as the manager spells it.
const UNIT: &str = "forced-act-holder.service";

/// What:
///  One task's whole control-group file,
///  for a task in this unit.
/// Why:
///  The wait's read is the kernel's own text,
///  so a control hands the text a live task would print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = '0::/user.slice/user-0.slice/user@0.service/app.slice/forced-act-holder.service\n';
/// ```
fn a_task_in_the_unit() -> &'static str {
    return "0::/user.slice/user-0.slice/user@0.service/app.slice/forced-act-holder.service\n";
}

/// A unit whose tasks and namespace are gone is stopped,
/// whatever the manager's state for a unit it no longer runs.
#[test]
fn a_unit_whose_tasks_and_namespace_are_gone_is_stopped() {
    let gone: LeftBehind<'_> = LeftBehind {
        state: None,
        tasks_cgroup: None,
        namespace: false,
    };
    assert_eq!(the_stops_verdict(UNIT, &gone), Ok(()));
    let inactive: LeftBehind<'_> = LeftBehind {
        state: Some("inactive"),
        tasks_cgroup: None,
        namespace: false,
    };
    assert_eq!(the_stops_verdict(UNIT, &inactive), Ok(()));
    // A task of another unit in the same file is no task of this one.
    let elsewhere: LeftBehind<'_> = LeftBehind {
        state: Some("inactive"),
        tasks_cgroup: Some("0::/user.slice/user-0.slice/user@0.service/app.slice/other.service\n"),
        namespace: false,
    };
    assert_eq!(the_stops_verdict(UNIT, &elsewhere), Ok(()));
}

/// A unit the manager reports active again is refused as that,
/// which is the shape a unit with `Restart=` leaves.
#[test]
fn a_unit_active_again_is_refused_as_that() {
    for state in ["active", "activating", "reloading"] {
        let back: LeftBehind<'_> = LeftBehind {
            state: Some(state),
            tasks_cgroup: Some(a_task_in_the_unit()),
            namespace: true,
        };
        let refused: UnitNotStopped =
            the_stops_verdict(UNIT, &back).expect_err("a unit that came back is no stop");
        assert_eq!(
            refused,
            UnitNotStopped::TheUnitCameBack {
                unit: String::from(UNIT),
                said: format!("the manager reports the unit {state} again"),
            }
        );
    }
}

/// A task still in the unit's control group refuses,
/// which is the shape a unit with `KillMode=none` leaves.
#[test]
fn a_task_still_in_the_control_group_refuses() {
    let stayed: LeftBehind<'_> = LeftBehind {
        state: Some("inactive"),
        tasks_cgroup: Some(a_task_in_the_unit()),
        namespace: false,
    };
    let refused: UnitNotStopped =
        the_stops_verdict(UNIT, &stayed).expect_err("a task that stayed is no stop");
    assert_eq!(
        refused,
        UnitNotStopped::TheUnitStayed {
            unit: String::from(UNIT),
            said: String::from("a task is still in the unit's control group when the wait ends"),
        }
    );
}

/// A namespace that is still there refuses,
/// because the copy is what a stop has to take with it.
#[test]
fn a_namespace_still_there_refuses() {
    let here: LeftBehind<'_> = LeftBehind {
        state: Some("inactive"),
        tasks_cgroup: None,
        namespace: true,
    };
    let refused: UnitNotStopped =
        the_stops_verdict(UNIT, &here).expect_err("a namespace that stayed is no stop");
    assert_eq!(
        refused,
        UnitNotStopped::TheUnitStayed {
            unit: String::from(UNIT),
            said: String::from("the holder's mount namespace is still there when the wait ends"),
        }
    );
}

/// Every answer is the locked holder's word,
/// and each carries what the manager or the wait said.
#[test]
fn every_answer_is_the_word_and_carries_what_was_said() {
    let answers: Vec<UnitNotStopped> = vec![
        UnitNotStopped::TheBusRefused {
            said: String::from("the session bus could not be reached: Connection refused"),
        },
        UnitNotStopped::TheStopRefused {
            unit: String::from(UNIT),
            said: String::from("the manager answered org.freedesktop.systemd1.NoSuchUnit: gone"),
        },
        UnitNotStopped::TheUnitStayed {
            unit: String::from(UNIT),
            said: String::from("a task is still in the unit's control group when the wait ends"),
        },
        UnitNotStopped::TheUnitCameBack {
            unit: String::from(UNIT),
            said: String::from("the manager reports the unit active again"),
        },
    ];
    for answer in &answers {
        assert_eq!(answer.word(), HOLDER_LOCKED_WORD);
        assert!(!answer.said().is_empty(), "{answer:?}");
    }
}

/// One read of a unit answers one of four states,
/// and the three a running unit can be in are the one a `Restart=` policy gives.
#[test]
fn one_read_of_a_unit_answers_four_states() {
    for running in ["active", "activating", "reloading"] {
        let after: TheUnitsStateAfterTheLastSignal = the_state_a_read_answered(Some(running));
        assert_eq!(
            after,
            TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
                state: String::from(running),
            }
        );
        assert_eq!(after.word(), "the-unit-is-active-again");
        assert_eq!(after.said(), running);
    }
    for stopped in ["inactive", "failed", "deactivating"] {
        let after: TheUnitsStateAfterTheLastSignal = the_state_a_read_answered(Some(stopped));
        assert_eq!(
            after,
            TheUnitsStateAfterTheLastSignal::TheUnitIsNotActiveAgain {
                state: String::from(stopped),
            }
        );
        assert_eq!(after.word(), "the-unit-is-not-active-again");
        assert_eq!(after.said(), stopped);
    }
    // A manager that unloaded the unit answered for no unit of that name, which is not a state.
    let gone: TheUnitsStateAfterTheLastSignal = the_state_a_read_answered(None);
    assert_eq!(gone, TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit);
    assert_eq!(gone.word(), "the-manager-holds-no-unit");
    assert!(!gone.said().is_empty(), "{gone:?}");
    let unread: TheUnitsStateAfterTheLastSignal =
        the_state_a_failed_read_answered("the bus did not answer in the time it was given");
    assert_eq!(
        unread,
        TheUnitsStateAfterTheLastSignal::TheManagerDidNotAnswer {
            said: String::from("the bus did not answer in the time it was given"),
        }
    );
    assert_eq!(unread.word(), "the-manager-did-not-answer");
    assert_eq!(
        unread.said(),
        "the bus did not answer in the time it was given"
    );
}

/// A bus socket nothing listens on answers the manager did not answer,
/// and the words say what the bus said,
/// which is the one read's own failure and not a unit's state.
#[test]
fn a_bus_nothing_listens_on_answers_the_manager_did_not_answer() {
    let folder: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("a_service_unit_stopped_no_bus");
    let socket: std::path::PathBuf = folder.join("bus");
    let after: TheUnitsStateAfterTheLastSignal = the_units_state_after_the_last_signal(
        socket.as_path(),
        UNIT,
        std::time::Duration::from_millis(500),
    );
    assert!(
        matches!(
            after,
            TheUnitsStateAfterTheLastSignal::TheManagerDidNotAnswer { .. }
        ),
        "a socket no manager listens on is no answer: {after:?}"
    );
    assert_eq!(after.word(), "the-manager-did-not-answer");
    assert!(!after.said().is_empty(), "{after:?}");
}

//! Controls for the unit a two-force removal spares and the guard the record keeps.

use crate::worktree_clone_forced_removal::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::worktree_clone_forced_removal::the_requesters_unit::NoUnitNamesThisCommand;
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::{
    the_manager_started_this_command,
    the_units_a_two_force_removal_keeps,
};

/// The slot every sentence a control reads spells.
const SLOT: &str = "fix-flaky-test";

/// The line a container's own command reads,
/// which names no unit at all.
/// What it rests on:
///  the gate's image read by this round,
///  `podman run ... cat /proc/self/cgroup` in
///  `localhost/git-policy-native-test:gpc-gate-wrapper-next-alpha-on-cdda34f89f-20261129T184259-0500`,
///  which printed `0::/` alone.
const A_CONTAINERS_OWN_LINE: &str = "0::/\n";

/// What:
///  A command no service manager started keeps its removal and spares no unit,
///  where its own line names none.
/// Why:
///  The gate's own container reads `0::/`,
///  and the answers record refuses that state only for a command the service manager started,
///  so a control that refuses it everywhere would refuse every forced removal the gate runs.
#[test]
fn a_command_no_manager_started_keeps_its_removal_where_its_line_names_no_unit() {
    let line: String = String::from(A_CONTAINERS_OWN_LINE);
    let read: Result<
        crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit,
        NoUnitNamesThisCommand,
    > = crate::worktree_clone_forced_removal::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit {
                unit: named.unit,
                cgroup: named.cgroup,
                tasks: Vec::new(),
            },
        );
    });
    let unit = the_units_a_two_force_removal_keeps(
        SLOT,
        read,
        false,
        WhatTheRemovalHasChanged::NothingYet,
    )
    .expect("a command no manager started is not refused for a line that names no unit");
    assert!(
        unit.is_none(),
        "no unit is named, so the removal spares none and its ancestor set stands"
    );
}

/// What:
///  A command the service manager started,
///  whose own line names no unit,
///  is refused with the sentence round 3 wrote.
/// Why:
///  That is one of the three guards the owner kept under two forces,
///  and the sentence must name what the read found and the command that gives a removal a unit.
#[test]
fn a_command_the_manager_started_is_refused_where_its_line_names_no_unit() {
    let line: String = String::from(A_CONTAINERS_OWN_LINE);
    let read = crate::worktree_clone_forced_removal::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit {
                unit: named.unit,
                cgroup: named.cgroup,
                tasks: Vec::new(),
            },
        );
    });
    let refused =
        the_units_a_two_force_removal_keeps(SLOT, read, true, WhatTheRemovalHasChanged::NothingYet)
            .expect_err("a manager's own child is refused where its line names no unit");
    for part in [
        "the removal of 'fix-flaky-test' was asked to end the holders",
        "names no unit to take the processes it never ends from",
        "names no component at all",
        "Nothing was changed and nothing was ended",
        "`systemd-run --user --scope`",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  A command whose line names a unit keeps that unit and its tasks.
/// Why:
///  The unit is what the removal spares and what a report names,
///  so a read that answered it must travel whole.
#[test]
fn a_line_that_names_a_unit_keeps_the_unit_and_its_tasks() {
    let read = Ok(
        crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit {
            unit: String::from("run-p1-i2.scope"),
            cgroup: String::from("/user.slice/run-p1-i2.scope"),
            tasks: vec![7, 8],
        },
    );
    let kept =
        the_units_a_two_force_removal_keeps(SLOT, read, true, WhatTheRemovalHasChanged::NothingYet)
            .expect("a line that names a unit is not a refusal");
    let unit = kept.expect("the unit travels");
    assert_eq!(unit.unit, "run-p1-i2.scope");
    assert_eq!(unit.tasks, vec![7, 8]);
}

/// What:
///  The same refusal made by the act after the plan says the clone has already left its slot,
///  that a plan stands,
///  and names the cancellation command.
/// Why:
///  The act weighs the holders again after the unmount and the plan,
///  because a holder can appear in between,
///  so the same read makes the same refusal in a state where "nothing was changed" is false.
#[test]
fn the_same_refusal_after_the_plan_says_the_clone_left_its_slot() {
    let line: String = String::from(A_CONTAINERS_OWN_LINE);
    let read = crate::worktree_clone_forced_removal::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit {
                unit: named.unit,
                cgroup: named.cgroup,
                tasks: Vec::new(),
            },
        );
    });
    let refused = the_units_a_two_force_removal_keeps(
        SLOT,
        read,
        true,
        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
    )
    .expect_err("a manager's own child is refused where its line names no unit");
    for part in [
        "the clone has left its slot",
        "had already unmounted it from 'fix-flaky-test'",
        "that plan stands",
        "cancel-worktree-removal 'fix-flaky-test'",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        !refused.said.contains("Nothing was changed"),
        "the sentence does not claim nothing changed of an unmounted clone: {}",
        refused.said
    );
}

/// A process table a control writes:
/// the process,
/// its parent and the parent's control-group line.
fn a_table(
    name: &str,
    parents_command: &str,
    parents_line: &str,
) -> std::path::PathBuf {
    let root: std::path::PathBuf = crate::test_support::fixture(name).join("proc");
    for (pid, parent, started, command) in [(4100, 4101, 90, "git"), (4101, 1, 80, parents_command)]
    {
        let entry: std::path::PathBuf = root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(
            entry.join("stat"),
            format!(
                "{pid} ({command}) S {parent} {pid} {pid} 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 {started} 1 2 3 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0\n"
            ),
        )
        .expect("the process's own record");
    }
    std::fs::write(root.join("4101").join("cgroup"), parents_line)
        .expect("the parent's control-group line");
    return root;
}

/// What:
///  A command a unit's own shell started is read as one the manager started.
/// Why:
///  The released guard keyed on the parent's command word alone,
///  so a service's own `ExecStart` shell was not caught;
///  the parent's control group is what names the unit there.
#[test]
fn a_command_a_units_own_shell_started_is_read_as_a_managers() {
    let root: std::path::PathBuf = a_table(
        "the-units-own-shell",
        "sh",
        "0::/user.slice/user-1000.slice/user@1000.service/a-service.service\n",
    );
    assert!(
        the_manager_started_this_command(root.as_path(), 4100),
        "a parent that sits directly in a unit's own group is a manager's own task"
    );
}

/// What:
///  A command this machine's own harness started is not read as a manager's.
/// Why:
///  The harness's group is `.../app.slice/claude-code-bash`,
///  which names no unit,
///  and reading it as one would refuse every forced removal that harness runs.
#[test]
fn a_command_a_harness_started_is_not_read_as_a_managers() {
    let root: std::path::PathBuf = a_table(
        "the-harness-s-own-group",
        "claude",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash\n",
    );
    assert!(
        !the_manager_started_this_command(root.as_path(), 4100),
        "a parent in a group that names no unit is no manager's task"
    );
}

/// What:
///  A command whose parent is the manager itself is read as one the manager
///  started,
///  whatever its own control-group line says.
/// Why:
///  A unit's main process is the manager's child,
///  and that is the shape the released guard already caught.
#[test]
fn a_command_whose_parent_is_the_manager_is_read_as_a_managers() {
    let root: std::path::PathBuf = a_table(
        "the-managers-own-child",
        "systemd",
        "0::/user.slice/user-1000.slice/user@1000.service/a-service.service\n",
    );
    assert!(
        the_manager_started_this_command(root.as_path(), 4100),
        "the manager's own child is a manager's task"
    );
}

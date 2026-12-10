//! Controls for the unit a two-force removal spares,
//!  the guard the record keeps,
//!  and the control group the same line prints,
//!  which is the set's other two halves.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    NoGroupNamesThisCommand,
    NoUnitNamesThisCommand,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::{
    the_commands_own_group_a_two_force_removal_keeps,
    the_manager_started_this_command,
    the_units_a_two_force_removal_keeps,
};

/// The slot every sentence a control reads spells.
const SLOT: &str = "fix-flaky-test";

/// What:
///  The control group the gate's own container prints of every task.
/// Why:
///  A command inside such a container reads `0::/`,
///  which names no unit and is the root of the container's own hierarchy,
///  and the record's narrowing keeps its removal working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ROOT_OF_A_HIERARCHY = '/';
/// ```
const THE_ROOT_OF_A_HIERARCHY: &str = "/";

/// What:
///  The control group this machine's own harness gives every command of one Bash tool.
/// Why:
///  Its last component is a bare directory and not a unit,
///  so it is the group the answer under "Four Low findings" keeps working:
///  a command no service manager started spares this group.
///  Copied from `the_never_end_set_tests.rs`,
///  which read it on this machine on 2026-11-29.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HARNESSS_GROUP_OF_THIS_MACHINE = '/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash';
/// ```
const THE_HARNESSS_GROUP_OF_THIS_MACHINE: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash";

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
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit,
        NoUnitNamesThisCommand,
    > = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit {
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
    let read = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit {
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
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit {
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
    let read = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::the_unit_the_line_names(
        line.as_str(),
    )
    .and_then(|named| {
        return Ok(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit {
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
        "cancel-worktree-removal -- fix-flaky-test",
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
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(name).join("proc");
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

//region the control group the command's own line prints (issue 6816)

/// What:
///  The kernel's own answer for a control-group file larger than the bound this command reads.
/// What it rests on:
///  the text `read_plain_file_with` builds,
///  when the bytes it read pass the caller's limit,
///  `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs`,
///  the line that says `it is larger than this command reads`.
const A_FILE_PAST_THE_BOUND: &str = "it is larger than this command reads";

/// What:
///  A read that failed and a read that found no unified line are the two states the command's own file can be in,
///  and an oversized file is the first of them.
/// Why:
///  Each answer is the shape the reader builds for its own failure,
///  and a control that read the real file could not see either:
///  the kernel answers this account's own file one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = new Error(); // { kind: 'the-line-could-not-be-read', said: 'Permission denied (os error 13)' }
/// ```
fn no_group_this_command_names(errno: i32) -> NoGroupNamesThisCommand {
    return NoGroupNamesThisCommand::TheLineCouldNotBeRead {
        said: std::io::Error::from_raw_os_error(errno).to_string(),
    };
}

/// What:
///  A command no service manager started,
///  whose own control-group line could not be read,
///  is refused with the state its caller states,
///  and the sentence names the file and what the kernel answered.
/// Why:
///  That is the mend's own sentence,
///  and both clauses are asked,
///  because the same instruction is made at both placements of the removal:
///  before the unmount,
///  where nothing has changed,
///  and after the plan,
///  where the clone has left its slot.
#[test]
fn a_command_no_manager_started_is_refused_where_its_own_group_was_not_read() {
    for (changed, part) in [
        (
            WhatTheRemovalHasChanged::NothingYet,
            "this removal has unmounted nothing at 'fix-flaky-test'",
        ),
        (
            WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
            "had already unmounted it from 'fix-flaky-test'",
        ),
    ] {
        let refused = the_commands_own_group_a_two_force_removal_keeps(
            SLOT,
            Err(no_group_this_command_names(libc::EACCES)),
            true,
            changed,
        )
        .expect_err("a command whose own group could not be read is refused");
        for expected in [
            "this command's own control-group line could not be read",
            "`/proc/self/cgroup` could not be read (Permission denied (os error 13))",
            "cannot tell which of the holders it must never end",
            part,
        ] {
            assert!(
                refused.said.contains(expected),
                "the sentence says {expected}: {}",
                refused.said
            );
        }
    }
}

/// What:
///  An oversized line is refused as the read that failed,
///  and a file with no unified line is refused in its own words.
/// Why:
///  The two are different next acts for a person:
///  one file could not be read and may be read again,
///  and the other holds text no kernel wrote.
#[test]
fn a_line_past_the_bound_and_a_file_with_no_unified_line_are_both_refused() {
    let oversized = the_commands_own_group_a_two_force_removal_keeps(
        SLOT,
        Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead {
            said: String::from(A_FILE_PAST_THE_BOUND),
        }),
        true,
        WhatTheRemovalHasChanged::NothingYet,
    )
    .expect_err("a file past the bound is a read that failed");
    assert!(
        oversized.said.contains(A_FILE_PAST_THE_BOUND),
        "the sentence carries what the reader answered: {}",
        oversized.said
    );
    let unified = the_commands_own_group_a_two_force_removal_keeps(
        SLOT,
        Err(NoGroupNamesThisCommand::NoUnifiedLine),
        true,
        WhatTheRemovalHasChanged::NothingYet,
    )
    .expect_err("a file with no unified line names no group");
    assert!(
        unified
            .said
            .contains("held no line of the form `0::<path>`"),
        "the sentence names the line the read looked for: {}",
        unified.said
    );
}

/// What:
///  The two shapes the record's narrowing keeps working are not refused:
///  the container's own `0::/`,
///  and this machine's harness group,
///  which names no unit and was started by no service manager.
/// Why:
///  A rule that refused them would refuse every forced removal the gate's controls run,
///  and every one a harness starts,
///  and the answer under "Four Low findings of the forced removal" refuses only a group that could not be read.
#[test]
fn the_containers_root_and_the_harnesss_bare_group_build_a_set_and_do_not_refuse() {
    for (path, what) in [
        (THE_ROOT_OF_A_HIERARCHY, "a container's own root"),
        (
            THE_HARNESSS_GROUP_OF_THIS_MACHINE,
            "the group a harness gives its own commands",
        ),
    ] {
        let kept = the_commands_own_group_a_two_force_removal_keeps(
            SLOT,
            Ok(String::from(path)),
            true,
            WhatTheRemovalHasChanged::NothingYet,
        )
        .expect("a group the line printed is no refusal");
        assert_eq!(
            kept.as_deref(),
            Some(path),
            "{what} is the group the set spares and measures from"
        );
    }
}

/// What:
///  A failed read beside a unit that was named stops nothing.
/// Why:
///  The unit's own group is the half above the command is measured from,
///  and every group below the unit is spared by that half,
///  so the removal loses nothing it had and keeps its removal.
#[test]
fn a_failed_own_group_beside_a_unit_that_was_named_stops_nothing() {
    let kept = the_commands_own_group_a_two_force_removal_keeps(
        SLOT,
        Err(no_group_this_command_names(libc::EACCES)),
        false,
        WhatTheRemovalHasChanged::NothingYet,
    )
    .expect("a unit that was read is the set's own reference");
    assert_eq!(kept, None, "no group was read, so the set has none");
}

//endregion

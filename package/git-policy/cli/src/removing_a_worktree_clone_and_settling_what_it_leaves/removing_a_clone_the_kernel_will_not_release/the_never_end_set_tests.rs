//! Controls for the processes a forced removal never ends:
//!  a scope's own tasks are spared and the shell that launched the scope is not,
//!  a unit's own tasks are spared,
//!  the manager,
//!  the first process and everything above the requester's own unit are spared
//!  while another unit's tasks are not,
//!  a number the kernel gave another process is not the caller,
//!  and the four shapes a control-group text comes in spare what each one holds:
//!  a text that names a unit,
//!  a text that names none and is not the root,
//!  a text that is the root of its own namespace,
//!  which spares every path that begins at a slash and no other,
//!  and a text that is empty,
//!  which is no path and spares no holder.
//!
//! A text that does not begin at a slash is no root either,
//! and the comparison of components reads it as the path it spells.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    CommandWord,
    ProcessRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::*;
// What: the root test itself, named beside the glob above because no release file calls it and a reader looks for it
//  in this file's controls alone.
// Why:  the root of a hierarchy is one of the two functions these controls pin, and its answer is read directly here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTheRootOfItsHierarchy } from './the_never_end_set.js';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::is_the_root_of_its_hierarchy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    NoUnitNamesThisCommand,
    TheRequestersUnit,
    the_path_the_line_prints,
    the_unit_the_line_names,
};

/// What:
///  The unified control-group line this run's own commands carry.
/// Why:
///  It is the shape a removal's requester reads on this machine,
///  and it is the one line the controls below put a unit of their own in place of.
///  Copied on 2026-11-29 from `/proc/self/cgroup` in this run,
///  with the `0::` prefix the kernel prints taken off,
///  whose path ends `.../app.slice/pi-zfs-forced-act-the-never-end-set-is-the-requesters-own-units-tasks-in-place-of-the-ancestor-chain.service`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RUNS_OWN_PATH = '/user.slice/user-1000.slice/user@1000.service/app.slice/pi-zfs-forced-act-the-never-end-set-is-the-requesters-own-units-tasks-in-place-of-the-ancestor-chain.service';
/// ```
const THE_RUNS_OWN_PATH: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/pi-zfs-forced-act-the-never-end-set-is-the-requesters-own-units-tasks-in-place-of-the-ancestor-chain.service";

/// What:
///  The unified control-group line a person's own `systemd-run --user --scope` prints.
/// Why:
///  It is the one line the design reads as "a scope's own tasks",
///  whose unit holds only the command and its children,
///  and the control below needs it verbatim to make that unit the requester's.
///  Copied from the design's paragraph of its third round,
///  `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  which read it on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PERSONS_OWN_SCOPE_PATH = '/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope';
/// ```
const A_PERSONS_OWN_SCOPE_PATH: &str = "/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope";

/// What:
///  The unified control-group line a command of a coding harness's own shell tool prints.
/// Why:
///  Its last component is a bare directory and not a unit,
///  so it is the line the sixth decision refuses,
///  and a control of that refusal needs it as the machine printed it.
///  Copied from the design's third round paragraph,
///  which read it on this machine
///  (the gate read's probe of 2026-11-28),
///  with the `0::` prefix taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HARNESSS_OWN_PATH = '/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash';
/// ```
const THE_HARNESSS_OWN_PATH: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash";

/// What:
///  The control group a login session's own scope holds,
///  and the one the account's user manager runs in.
/// Why:
///  A shell that launches a scoped removal sits in the first,
///  and the manager sits in the second,
///  so they are the two paths that part a holder the removal may end from one it never ends.
///  The first is the name this machine's own `user-1000.slice` held on
///  2026-11-29 (`ls /sys/fs/cgroup/user.slice/user-1000.slice/`),
///  and the second is the control group whose `cgroup.procs` this run read on the same day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOGIN_SESSION_SCOPE = '/user.slice/user-1000.slice/session-2.scope';
/// const THE_USER_MANAGERS_OWN_UNIT = '/user.slice/user-1000.slice/user@1000.service';
/// const THE_USER_MANAGERS_OWN_SCOPE = '/user.slice/user-1000.slice/user@1000.service/init.scope';
/// ```
const A_LOGIN_SESSION_SCOPE: &str = "/user.slice/user-1000.slice/session-2.scope";
const THE_USER_MANAGERS_OWN_UNIT: &str = "/user.slice/user-1000.slice/user@1000.service";
const THE_USER_MANAGERS_OWN_SCOPE: &str =
    "/user.slice/user-1000.slice/user@1000.service/init.scope";

/// What:
///  The control group the machine's first process runs in,
///  and the control group of a unit beside the requester's own.
/// Why:
///  The first is what `/proc/1/cgroup` printed on 2026-11-29,
///  which is a path no other unit holds and no prefix of the run's own;
///  the second is a stand-in name for a unit of the same account and the same manager,
///  built the way this machine's own `watcher.service` would be spelled,
///  because the control below only needs a unit that is neither above the requester nor the requester's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIRST_PROCESSS_CGROUP = '/init.scope';
/// const A_UNIT_BESIDE_THE_REQUESTER = '/user.slice/user-1000.slice/user@1000.service/app.slice/watcher.service';
/// ```
const THE_FIRST_PROCESSS_CGROUP: &str = "/init.scope";
const A_UNIT_BESIDE_THE_REQUESTER: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/watcher.service";

/// One process record a control's fixture answers.
fn record(
    pid: i32,
    session: i32,
    started: u64,
) -> ProcessRecord {
    return ProcessRecord {
        pid,
        command: CommandWord::of("sh"),
        state: 'S',
        parent: 1,
        group: pid,
        session,
        started,
    };
}

/// The unit one line names,
/// with the tasks a control states,
/// which is what `read_the_requesters_unit` answers for it.
fn unit_of(
    path: &str,
    tasks: &[i32],
) -> TheRequestersUnit {
    let line: String = format!("0::{path}");
    let named = the_unit_the_line_names(line.as_str()).expect("the line names a unit");
    return TheRequestersUnit {
        unit: named.unit,
        cgroup: named.cgroup,
        tasks: tasks.to_vec(),
    };
}

/// What:
///  The set a command in a scope reads:
///  its own unit and the tasks the kernel listed in it.
/// Why:
///  A removal started under `systemd-run --user --scope` is the state the sixth decision's correction is about,
///  so every control below that is not about the manager starts from this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const set = TheNeverEndSet.of(caller, unitOf(A_PERSONS_OWN_SCOPE_PATH, [A_CALLER, A_CHILD]));
/// ```
fn a_set_in_a_persons_own_scope() -> TheNeverEndSet {
    return TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        Some(unit_of(A_PERSONS_OWN_SCOPE_PATH, &[A_CALLER, A_CHILD])),
        None,
    );
}

/// The command's own number and the number of the job it started in its scope.
const A_CALLER: i32 = 900;
const A_CHILD: i32 = 901;

/// What:
///  A shell that launched the scope,
///  and a job of another unit of the same manager,
///  each with the number the kernel gave it and the start time its record would carry.
/// Why:
///  The shell shares the command's session,
///  which is the fact the sixth decision's correction is about:
///  the scope's jobs share the caller's session and not its control group
///  (the design's "A scope,
///  and the shell that launched it",
///  `arm-scopes.log`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHELL_THAT_LAUNCHED = 700; const A_JOB_OF_ANOTHER_UNIT = 701;
/// ```
const THE_SHELL_THAT_LAUNCHED: i32 = 700;
const A_JOB_OF_ANOTHER_UNIT: i32 = 701;

#[test]
fn the_scopes_own_tasks_are_spared_and_the_shell_that_launched_it_is_not() {
    let set: TheNeverEndSet = a_set_in_a_persons_own_scope();
    assert_eq!(
        set.why_spared(&record(A_CALLER, 900, 900), A_LOGIN_SESSION_SCOPE),
        Some(SparedBy::Caller),
        "the command that asked is the first half of the set"
    );
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), A_PERSONS_OWN_SCOPE_PATH),
        Some(SparedBy::RequesterUnit),
        "a task the kernel listed in the scope's own control group is spared"
    );
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), A_LOGIN_SESSION_SCOPE),
        Some(SparedBy::RequesterUnit),
        "and the kernel's list is the answer even where the path read for it was another"
    );
    assert_eq!(
        set.why_spared(
            &record(THE_SHELL_THAT_LAUNCHED, 900, 400),
            A_LOGIN_SESSION_SCOPE
        ),
        None,
        "the shell that launched the scope shares the command's session and not its control group, and the session is no half of the set"
    );
    assert_eq!(
        set.why_spared(
            &record(A_JOB_OF_ANOTHER_UNIT, 902, 410),
            A_UNIT_BESIDE_THE_REQUESTER
        ),
        None,
        "another unit's job under the same manager is outside the set and is ended by decisions 1 to 4, though it shares the manager's own group with the requester's"
    );
}

#[test]
fn a_units_own_tasks_are_spared() {
    let set: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        Some(unit_of(THE_RUNS_OWN_PATH, &[A_CALLER, A_CHILD])),
        None,
    );
    assert_eq!(
        set.why_spared(&record(A_CHILD, 1200, 950), THE_RUNS_OWN_PATH),
        Some(SparedBy::RequesterUnit)
    );
    let below: String = String::from(THE_RUNS_OWN_PATH) + "/a_group_of_its_own";
    assert_eq!(
        set.why_spared(&record(A_CHILD, 1200, 950), below.as_str()),
        Some(SparedBy::RequesterUnit),
        "a process in a control group below the unit's is still one the unit holds"
    );
}

#[test]
fn a_session_leader_in_the_unit_is_spared_and_one_outside_it_is_not() {
    let set: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        Some(unit_of(THE_RUNS_OWN_PATH, &[A_CALLER])),
        None,
    );
    let leader_in_the_unit: ProcessRecord = record(A_CALLER, A_CALLER, 900);
    assert_eq!(
        set.why_spared(&leader_in_the_unit, THE_RUNS_OWN_PATH),
        Some(SparedBy::Caller),
        "a session leader that is the command itself is spared as the command"
    );
    let another_leader_in_the_unit: ProcessRecord = record(A_CHILD, A_CHILD, 880);
    assert_eq!(
        set.why_spared(&another_leader_in_the_unit, THE_RUNS_OWN_PATH),
        Some(SparedBy::RequesterUnit),
        "a session leader the kernel lists in the unit is spared as one of its tasks"
    );
    let leader_outside: ProcessRecord = record(THE_SHELL_THAT_LAUNCHED, 902, 400);
    assert_eq!(
        set.why_spared(&leader_outside, A_LOGIN_SESSION_SCOPE),
        None,
        "a session leader of another session and another unit is one the act may end"
    );
}

#[test]
fn the_manager_and_the_first_process_are_never_among_what_the_act_may_end() {
    let set: TheNeverEndSet = a_set_in_a_persons_own_scope();
    let a_task_of_the_manager: ProcessRecord = record(A_JOB_OF_ANOTHER_UNIT, 950, 300);
    assert_eq!(
        set.why_spared(&a_task_of_the_manager, THE_USER_MANAGERS_OWN_SCOPE),
        Some(SparedBy::AboveTheRequesterUnit),
        "a task of the account's own user manager is never ended by any count"
    );
    assert_eq!(
        set.why_spared(&a_task_of_the_manager, THE_USER_MANAGERS_OWN_UNIT),
        Some(SparedBy::AboveTheRequesterUnit),
        "and so is one standing in the unit's own group"
    );
    let the_first_process: ProcessRecord = record(FIRST_PROCESS_NUMBER, FIRST_PROCESS_NUMBER, 1);
    assert_eq!(
        set.why_spared(&the_first_process, THE_FIRST_PROCESSS_CGROUP),
        Some(SparedBy::TheFirstProcess),
        "the machine's first process is never ended by any count"
    );
    let in_an_enclosing_slice: ProcessRecord = record(710, 950, 310);
    assert_eq!(
        set.why_spared(
            &in_an_enclosing_slice,
            "/user.slice/user-1000.slice/user@1000.service/agent.slice"
        ),
        Some(SparedBy::AboveTheRequesterUnit),
        "a process left directly in a slice above the requester's unit sits above it"
    );
    assert_eq!(
        set.why_spared(&a_task_of_the_manager, A_UNIT_BESIDE_THE_REQUESTER),
        None,
        "and the same number in a unit beside the requester's is not spared, so the rule does not swallow the act"
    );
    let a_shells_session: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        Some(unit_of(A_LOGIN_SESSION_SCOPE, &[A_CALLER])),
        None,
    );
    assert_eq!(
        a_shells_session.why_spared(&a_task_of_the_manager, THE_USER_MANAGERS_OWN_SCOPE),
        Some(SparedBy::AboveTheRequesterUnit),
        "the manager is spared where the requester's own unit is a session scope beside it"
    );
    assert_eq!(
        a_shells_session.why_spared(
            &record(A_JOB_OF_ANOTHER_UNIT, 950, 300),
            A_UNIT_BESIDE_THE_REQUESTER
        ),
        None,
        "and a unit beside that session scope is still the act's to end"
    );
}

#[test]
fn a_number_the_kernel_gave_another_process_is_not_the_caller() {
    // What: a set whose unit list holds the caller's number, and one whose list does not.
    // Why:  the kernel's list is the set's answer for a unit's tasks, and the pair is its answer for the command
    //       itself, so the two halves are shown apart: a number the list lost is judged by its start time alone.
    let listed: TheNeverEndSet = a_set_in_a_persons_own_scope();
    assert_eq!(
        listed.why_spared(&record(A_CALLER, 1200, 1200), A_UNIT_BESIDE_THE_REQUESTER),
        Some(SparedBy::RequesterUnit),
        "a number the kernel listed in the unit is spared even with another start time, which is a refusal and never an ending"
    );
    let unlisted: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        Some(unit_of(A_PERSONS_OWN_SCOPE_PATH, &[A_CHILD])),
        None,
    );
    assert_eq!(
        unlisted.why_spared(&record(A_CALLER, 1200, 1200), A_UNIT_BESIDE_THE_REQUESTER),
        None,
        "a process that took the command's number in another start time is not the command"
    );
    assert_eq!(
        unlisted.why_spared(&record(A_CALLER, 900, 900), A_UNIT_BESIDE_THE_REQUESTER),
        Some(SparedBy::Caller),
        "and the command's own number with its own start time is the command wherever it runs"
    );
    assert!(
        !runs_in_the_units_cgroup(A_PERSONS_OWN_SCOPE_PATH, A_LOGIN_SESSION_SCOPE),
        "the scope's path is not inside the session scope's"
    );
    assert!(
        !runs_above_the_unit(A_LOGIN_SESSION_SCOPE, A_PERSONS_OWN_SCOPE_PATH),
        "the session scope is a sibling of the manager, not a unit above the scope"
    );
    assert!(
        runs_above_the_unit(THE_USER_MANAGERS_OWN_SCOPE, A_PERSONS_OWN_SCOPE_PATH),
        "the manager's own group is above the scope even though the two part at the manager's name"
    );
}

#[test]
fn a_line_that_names_no_unit_leaves_no_set_to_spare_from() {
    assert_eq!(
        the_unit_the_line_names(format!("0::{}", THE_HARNESSS_OWN_PATH).as_str()),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("claude-code-bash")
        }),
        "the harness's own directory names no unit, so there is no set to spare"
    );
    assert_eq!(
        the_unit_the_line_names("0::/user.slice/user-1000.slice"),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("user-1000.slice")
        }),
        "and neither does a line that ends at a slice"
    );
    assert_eq!(
        the_unit_the_line_names(format!("0::{}", A_PERSONS_OWN_SCOPE_PATH).as_str())
            .expect("the scope's line names a unit")
            .unit,
        "run-p498459-i546234.scope"
    );
}

/// The line the gate's container prints of every command it runs.
/// Why:
///  A container its own cgroup namespace gives every task the root of that namespace as its group,
///  which names no component and no unit,
///  and it is the line a control of that shape has to hand in.
///  Measured on 2026-11-30 in a container started as the gate starts its own
///  (`podman run --rm --init --network=none --tmpfs ...`):
///  the command,
///  its child and the container's first process each answered `0::/`,
///  and the container's own `/sys/fs/cgroup/cgroup.procs` listed six tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CONTAINERS_OWN_LINE = '0::/';
/// ```
const THE_CONTAINERS_OWN_LINE: &str = "0::/";

/// What:
///  A control-group path that is the root of its hierarchy,
///  and the same root written with two slashes beside each other.
/// Why:
///  The first is the text the gate's container printed of every task,
///  and the second is one that begins at a slash and names no component either,
///  which the root test calls the root;
///  the doubling is made up here rather than copied,
///  because the kernel prints one slash and a file another program wrote is what would hold two.
///  A person meets the doubled one by writing a control-group file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ROOT_OF_A_HIERARCHY = '/';
/// const THE_ROOT_WRITTEN_TWICE = `${THE_ROOT_OF_A_HIERARCHY}${THE_ROOT_OF_A_HIERARCHY}`;
/// ```
const THE_ROOT_OF_A_HIERARCHY: &str = "/";
const THE_ROOT_WRITTEN_TWICE: &str = "//";

/// What:
///  A control-group line that names a unit spares the group it prints,
///  and every group below it,
///  and nothing beside it.
/// Why:
///  The line is the fact the design reads,
///  so this control hands the line in and asks the set what it makes of it,
///  and never what `/proc/self/cgroup` says of the place the control runs in:
///  the line,
///  its unit and the tasks a kernel would list are all its own.
///  The holder carries no number the unit's tasks list holds,
///  so the half that spares it is the path and not the list.
#[test]
fn a_line_that_names_a_unit_spares_its_group_and_every_group_below_it() {
    let line: String = format!("0::{A_PERSONS_OWN_SCOPE_PATH}");
    let printed: String =
        the_path_the_line_prints(line.as_str()).expect("the unified line prints a path");
    let set: TheNeverEndSet =
        TheNeverEndSet::of(record(A_CALLER, 900, 900), None, Some(printed.clone()));
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), printed.as_str()),
        Some(SparedBy::RequesterUnit),
        "a task of the group the line printed is one the removal never ends"
    );
    let below: String = format!("{printed}/a_group_of_its_own");
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), below.as_str()),
        Some(SparedBy::RequesterUnit),
        "and a task in a group below it is still one the unit holds"
    );
    assert_eq!(
        set.why_spared(
            &record(A_JOB_OF_ANOTHER_UNIT, 902, 410),
            A_UNIT_BESIDE_THE_REQUESTER
        ),
        None,
        "a unit beside the requester's own is outside the set and is ended by decisions 1 to 4"
    );
}

/// What:
///  A control-group line that names no unit and is not the root still spares the group it prints.
/// Why:
///  That group is the shape this machine's own harness gives every command,
///  and decision 6's refusal is narrowed to a command the service manager started,
///  so a harness's line keeps its removal.
///  Its own group is what that removal must spare:
///  a removal that ended a task of it would end the job that asked.
///  The line,
///  the printed group and the holder's group are all handed in here,
///  so the control holds wherever it runs.
#[test]
fn a_line_that_names_no_unit_still_spares_the_group_it_prints() {
    let line: String = format!("0::{THE_HARNESSS_OWN_PATH}");
    assert_eq!(
        the_unit_the_line_names(line.as_str()),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("claude-code-bash")
        }),
        "the harness's own directory is no unit, whatever its tasks are"
    );
    let printed: String =
        the_path_the_line_prints(line.as_str()).expect("the unified line prints a path");
    let set: TheNeverEndSet =
        TheNeverEndSet::of(record(A_CALLER, 900, 900), None, Some(printed.clone()));
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), printed.as_str()),
        Some(SparedBy::RequesterUnit),
        "a task of the group the line printed is spared, though that group names no unit"
    );
    let below: String = format!("{printed}/a_job_of_its_own");
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), below.as_str()),
        Some(SparedBy::RequesterUnit),
        "and a task in a group below it is spared too"
    );
    assert_eq!(
        set.why_spared(
            &record(A_JOB_OF_ANOTHER_UNIT, 902, 410),
            A_UNIT_BESIDE_THE_REQUESTER
        ),
        None,
        "a group beside it under the manager is outside it, so it is the act's to end"
    );
}

/// What:
///  A control-group line that is the root of its own namespace spares every task of that namespace.
/// Why:
///  The root is the shape a container gives every command:
///  a container with a cgroup namespace of its own prints `0::/` of every task,
///  and the set's own-group half must spare the group that line names.
///  The design hands such a holder to the child the command detaches,
///  and a rule that answered no group there ended a holder that stood where the removal itself stood,
///  which the gate's container showed on 2026-11-30.
///  Every group of that container sits below the root,
///  so the control states a group below it as the container has one,
///  which is the reading the unit half already takes of a group below a unit.
///  The line is the input,
///  so the control holds in a container and on a machine alike.
#[test]
fn a_line_that_is_the_root_of_its_namespace_spares_every_task_of_it() {
    assert_eq!(
        the_unit_the_line_names(THE_CONTAINERS_OWN_LINE),
        Err(NoUnitNamesThisCommand::NoComponent {
            line: String::from(THE_CONTAINERS_OWN_LINE)
        }),
        "the root names no component at all, so the line names no unit"
    );
    let printed: String =
        the_path_the_line_prints(THE_CONTAINERS_OWN_LINE).expect("the unified line prints a path");
    assert_eq!(
        printed, "/",
        "the root of the hierarchy is the path it prints"
    );
    let set: TheNeverEndSet =
        TheNeverEndSet::of(record(A_CALLER, 900, 900), None, Some(printed.clone()));
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), printed.as_str()),
        Some(SparedBy::RequesterUnit),
        "a holder standing where the removal itself stands takes the detach, not the command's own signal"
    );
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), THE_HARNESSS_OWN_PATH),
        Some(SparedBy::RequesterUnit),
        "and a group below the root is one the root holds, as the unit half already spares a group below the unit"
    );
}

/// What:
///  The root of a hierarchy as the gate's container printed it,
///  taken through the reader the release reads a command's own line with.
/// Why:
///  The controls below state what the set makes of the root and of the empty text beside it,
///  and they read the root from that measurement,
///  so an assertion holds the constant these controls spell it by to that measurement,
///  rather than trusting the constant on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRootOfAHierarchy = (): string => thePathTheLinePrints(THE_CONTAINERS_OWN_LINE)!;
/// ```
fn the_root_of_a_hierarchy() -> String {
    // What: the path the container's own line printed, which is `/`, as one read the controls below share.
    // Why:  the name carries the answer to its three assertions, and `expect` says what a line without a path is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = thePathTheLinePrints(THE_CONTAINERS_OWN_LINE)!;
    // ```
    let root: String = the_path_the_line_prints(THE_CONTAINERS_OWN_LINE)
        .expect("the container's line prints a path");
    return root;
}

/// What:
///  The path a unified line of `0::` and nothing after it prints,
///  which is the empty text.
/// Why:
///  The control below states what the set makes of an own-group path that is empty,
///  and it takes the text from the reader the release reads a command's own line with,
///  so the control does not spell the empty text itself.
///  A manager-started command that meets such a line is refused before a set is built
///  (`the_unit_the_line_names` answers `NoUnitNamesThisCommand::NoComponent`,
///  held by `an_empty_path_names_no_component` in `the_requesters_unit_tests.rs`),
///  which is why the text reaches this set only from a read of another shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEmptyPath = (): string => thePathTheLinePrints(THE_CONTAINERS_OWN_LINE.slice(0, -1))!;
/// ```
fn the_empty_path() -> String {
    // What: the container's own unified line with the root taken off it, which leaves the prefix and no path after it.
    // Why:  the line a person would have to write to meet this case is that measurement minus its path, so the
    //  fixture is derived from the measurement rather than spelled a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = THE_CONTAINERS_OWN_LINE.slice(0, -THE_ROOT_OF_A_HIERARCHY.length);
    // ```
    let line: &str = THE_CONTAINERS_OWN_LINE
        .strip_suffix(THE_ROOT_OF_A_HIERARCHY)
        .expect("the container's own line ends at the root it printed");
    // What: what the reader answers for a line whose path is empty text, as one read the controls below share.
    // Why:  the text is taken from the reader and never spelled, so the control holds only while the reader answers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return thePathTheLinePrints(line)!; // ''
    // ```
    let empty: String = the_path_the_line_prints(line)
        .expect("the unified line still holds a path, empty as it is");
    return empty;
}

/// What:
///  The root of a hierarchy is the path that begins at a slash and names no component,
///  and a path that names a component is no root.
/// Why:
///  A root spares every task of its hierarchy,
///  so a text that is read as the root without being one would spare every task of a machine.
///  Both conjuncts are stated here:
///  the leading slash,
///  with `/` and a doubled `//` as the two texts that pass it,
///  and the absence of a component,
///  with a unit's own path as the text that fails it.
///  The first of the two texts is what the gate's container printed of every task;
///  the doubled one is a text no kernel line was shown to print,
///  so a person meets it by writing a control-group file of their own.
#[test]
fn the_root_of_a_hierarchy_begins_at_a_slash_and_names_no_component() {
    let root: String = the_root_of_a_hierarchy();
    assert_eq!(
        root, THE_ROOT_OF_A_HIERARCHY,
        "the container's own line prints the root, which is the constant these controls spell it by"
    );
    assert!(
        is_the_root_of_its_hierarchy(root.as_str()),
        "the path of no component that begins at a slash is the root of its hierarchy"
    );
    assert!(
        is_the_root_of_its_hierarchy(THE_ROOT_WRITTEN_TWICE),
        "and so is the same root with a second slash beside the first, which names no component either"
    );
    assert!(
        !is_the_root_of_its_hierarchy(THE_RUNS_OWN_PATH),
        "a unit's own path begins at a slash and names components, so it is no root"
    );
}

/// What:
///  An own-group path that is empty text spares no holder,
///  not even one standing in the root of the hierarchy.
/// Why:
///  An empty text is no path and is not the root,
///  so the set has nothing to compare a holder's path with and spares nothing by the path;
///  the same two holders are spared once the own-group path is the root,
///  which is what shows the empty text is not read as one.
///  A person meets it by writing `0::` and nothing after it into a control-group file,
///  because the kernel prints the path of the group a process stands in and its own
///  documentation shows that path beginning at a slash;
///  a manager-started command that met it is refused before this set is built.
#[test]
fn an_empty_own_group_path_spares_no_holder() {
    let empty: String = the_empty_path();
    assert!(
        empty.is_empty(),
        "the reader answers a line of the prefix alone as the empty path"
    );
    assert!(
        !is_the_root_of_its_hierarchy(empty.as_str()),
        "an empty text is no path, so it is not the root of any hierarchy"
    );
    assert!(
        !runs_in_the_units_cgroup(THE_RUNS_OWN_PATH, empty.as_str()),
        "a unit's own path is no path the empty own-group path holds"
    );
    assert!(
        !runs_in_the_units_cgroup(empty.as_str(), empty.as_str()),
        "and two empty texts are still no control group, so the comparison answers nothing"
    );
    let set: TheNeverEndSet =
        TheNeverEndSet::of(record(A_CALLER, 900, 900), None, Some(empty.clone()));
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), THE_RUNS_OWN_PATH),
        None,
        "a holder in a unit's own group is one the act may end, so nothing spared it by a path"
    );
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), THE_ROOT_OF_A_HIERARCHY),
        None,
        "and a holder standing in the root is spared by nothing either, because the empty path is no root"
    );
    let beside_a_root: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        None,
        Some(the_root_of_a_hierarchy()),
    );
    assert_eq!(
        beside_a_root.why_spared(&record(A_CHILD, 900, 950), THE_RUNS_OWN_PATH),
        Some(SparedBy::RequesterUnit),
        "the same holder is spared once the own-group path is the root, which is the answer the empty text is not given"
    );
    assert_eq!(
        beside_a_root.why_spared(&record(A_CHILD, 900, 950), THE_ROOT_OF_A_HIERARCHY),
        Some(SparedBy::RequesterUnit),
        "and the holder in the root itself is spared there"
    );
}

/// What:
///  A text that does not begin at a slash is no root of a hierarchy,
///  and the comparison of components reads it as the path it spells all the same.
/// Why:
///  The two functions read a path's first byte differently,
///  and both halves are stated here:
///  the root test asks for a leading slash,
///  so a text without one is no root even where it names no component;
///  the comparison splits on slashes and drops the empty part a leading one leaves,
///  so the same components answer true with and without the slash in front.
///  The kernel's documented format writes that slash,
///  so the text without it is one another program wrote,
///  and a person meets it by writing a control-group file of their own.
#[test]
fn a_text_without_its_leading_slash_is_no_root_and_is_compared_by_its_components() {
    // What: the harness's own path with the one slash it begins with taken off, and so the same components.
    // Why:  the pair is what shows which of the two functions asks for that slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutItsSlash = THE_HARNESSS_OWN_PATH.slice(1);
    // ```
    let without_its_slash: &str = THE_HARNESSS_OWN_PATH
        .strip_prefix(THE_ROOT_OF_A_HIERARCHY)
        .expect("the harness's own path begins at a slash");
    assert!(
        !without_its_slash.starts_with(THE_ROOT_OF_A_HIERARCHY),
        "the pair differs in its first byte alone"
    );
    assert!(
        !is_the_root_of_its_hierarchy(without_its_slash),
        "a text that does not begin at a slash is no path of a hierarchy, so it is no root"
    );
    assert!(
        !runs_in_the_units_cgroup(without_its_slash, THE_ROOT_OF_A_HIERARCHY),
        "and the root of a hierarchy spares no text that does not begin at a slash"
    );
    assert!(
        runs_in_the_units_cgroup(without_its_slash, THE_HARNESSS_OWN_PATH),
        "while the comparison of components reads it as the path it spells, so the group it names holds it"
    );
    assert!(
        runs_in_the_units_cgroup(THE_HARNESSS_OWN_PATH, without_its_slash),
        "and the same five components answer the same whichever of the two texts is the requester's own"
    );
}

/// What:
///  The paths the kernel prints of two groups outside the root of the reader's own namespace,
///  and of one group beside that root.
/// Why:
///  A control-group namespace prints each group of the hierarchy it was made from relative to its own root,
///  and a group outside that root climbs out with one `..` part per ancestor level:
///  `cgroup_namespaces(7)` says the path shows `../` entries,
///  one for each ancestor level in the cgroup hierarchy.
///  The first is copied from that manual's own shell session,
///  where `cat /proc/1/cgroup` answered `7:freezer:/..` of a process in the initial namespace,
///  with the version 1 prefix taken off and the unified form's `0::` prefix put in front;
///  the second is built by the sentence above,
///  with one `..` for the second ancestor level;
///  the third is that session's answer for a process of a sibling group,
///  which was `7:freezer:/../sub2`,
///  with the same prefix taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CLIMB_OUT_OF_THE_ROOT = '/..';
/// const A_CLIMB_OUT_OF_THE_ROOT_TWICE = '/../..';
/// const A_GROUP_BESIDE_THE_ROOT = '/../sub2';
/// ```
const A_CLIMB_OUT_OF_THE_ROOT: &str = "/..";
const A_CLIMB_OUT_OF_THE_ROOT_TWICE: &str = "/../..";
const A_GROUP_BESIDE_THE_ROOT: &str = "/../sub2";

/// What:
///  The line the guest's first process printed to a reader standing in a private control-group namespace.
/// Why:
///  This is the shape the mend's cost names:
///  a reader whose namespace is rooted below a group has no `user-<number>.slice` component,
///  so no account's manager can be worked out from its path,
///  and a process outside the root reaches the reader as a climb that then names the group it stands in.
///  Copied on 2026-12-01 from a rented Ubuntu machine's own `/proc/1/cgroup`,
///  read inside `unshare --user --map-root-user --cgroup --fork`:
///  that reader's own line was `0::/`,
///  the guest's first process was `0::/../../../init.scope`,
///  and the same process outside the namespace was `0::/init.scope`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_GROUP_NAMED_AFTER_A_CLIMB = '/../../../init.scope';
/// ```
const A_GROUP_NAMED_AFTER_A_CLIMB: &str = "/../../../init.scope";

/// What:
///  A group that descends from the root of its namespace,
///  and one that descends two levels from it.
/// Why:
///  They are the holders the root's own-group half must keep sparing,
///  so every control of the mend states them beside the paths that climb,
///  and the names are made up because a group's own name is no fact these controls need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_GROUP_OF_THE_ROOT = '/a';
/// const A_GROUP_BELOW_THAT = '/a/b';
/// ```
const A_GROUP_OF_THE_ROOT: &str = "/a";
const A_GROUP_BELOW_THAT: &str = "/a/b";

/// What:
///  The group comparison reads a path that climbs out of the root as no group inside it,
///  for a requester at the root and for one at a unit's own path,
///  and keeps reading a group that descends from the root as one inside it.
/// Why:
///  The kernel prints a climb and a descent the same way to a reader that looks only at the first byte,
///  and the removal's own reach rests on the difference:
///  a climbed path names a group outside the namespace,
///  which no force count ends,
///  where a descended path names the removal's own group,
///  which the detached child ends.
///  Both requests are handed in,
///  so the control holds wherever it runs.
#[test]
fn a_path_that_climbs_out_of_the_root_is_no_group_inside_it() {
    for (where_it_runs, the_requesters_group) in [
        (A_CLIMB_OUT_OF_THE_ROOT, THE_ROOT_OF_A_HIERARCHY),
        (A_CLIMB_OUT_OF_THE_ROOT_TWICE, THE_ROOT_OF_A_HIERARCHY),
        (A_GROUP_BESIDE_THE_ROOT, THE_ROOT_OF_A_HIERARCHY),
        (A_GROUP_NAMED_AFTER_A_CLIMB, THE_ROOT_OF_A_HIERARCHY),
        (A_CLIMB_OUT_OF_THE_ROOT, A_PERSONS_OWN_SCOPE_PATH),
        (A_GROUP_NAMED_AFTER_A_CLIMB, A_PERSONS_OWN_SCOPE_PATH),
    ] {
        assert!(
            !runs_in_the_units_cgroup(where_it_runs, the_requesters_group),
            "{where_it_runs} climbs out of the namespace rooted at {the_requesters_group}, so it is no group inside it"
        );
    }
    assert!(
        runs_in_the_units_cgroup(THE_ROOT_OF_A_HIERARCHY, THE_ROOT_OF_A_HIERARCHY),
        "the root holds itself, which is the group a container gives every task"
    );
    for a_group_inside in [A_GROUP_OF_THE_ROOT, A_GROUP_BELOW_THAT] {
        assert!(
            runs_in_the_units_cgroup(a_group_inside, THE_ROOT_OF_A_HIERARCHY),
            "{a_group_inside} descends from the root, so the root holds it"
        );
    }
    assert!(
        !runs_above_the_unit(A_GROUP_OF_THE_ROOT, THE_ROOT_OF_A_HIERARCHY),
        "a group that descends from the root is inside it and never above it"
    );
    assert!(
        runs_above_the_unit(A_CLIMB_OUT_OF_THE_ROOT, THE_ROOT_OF_A_HIERARCHY),
        "a path that climbs out of the root names a group outside it, which is above the reader"
    );
}

/// What:
///  A requester whose own group is the root of its namespace refuses a holder that climbs out of it,
///  by the half no force count ends,
///  and spares a holder that descends from it by its own half.
/// Why:
///  This is the finding's own state:
///  a private control-group namespace with a shared process namespace,
///  where a host process outside the root printed `0::/../..`,
///  and a rule that read the climb as a descent spared that host process and handed it to the child that ends it.
///  The line,
///  the group and the holders are handed in,
///  so the control needs no such namespace pair to run.
#[test]
fn a_root_of_a_hierarchy_refuses_a_holder_that_climbs_out_of_it() {
    let set: TheNeverEndSet = TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        None,
        Some(String::from(THE_ROOT_OF_A_HIERARCHY)),
    );
    for where_it_runs in [
        A_CLIMB_OUT_OF_THE_ROOT,
        A_CLIMB_OUT_OF_THE_ROOT_TWICE,
        A_GROUP_BESIDE_THE_ROOT,
        A_GROUP_NAMED_AFTER_A_CLIMB,
    ] {
        assert_eq!(
            set.why_spared(&record(A_JOB_OF_ANOTHER_UNIT, 902, 410), where_it_runs),
            Some(SparedBy::AboveTheRequesterUnit),
            "{where_it_runs} names a group outside the namespace this removal reads, so no force count ends it"
        );
    }
    assert_eq!(
        set.why_spared(&record(A_CHILD, 900, 950), THE_ROOT_OF_A_HIERARCHY),
        Some(SparedBy::RequesterUnit),
        "a holder standing in the root itself is still the removal's own group"
    );
    for a_group_inside in [A_GROUP_OF_THE_ROOT, A_GROUP_BELOW_THAT] {
        assert_eq!(
            set.why_spared(&record(A_CHILD, 900, 950), a_group_inside),
            Some(SparedBy::RequesterUnit),
            "{a_group_inside} stands inside the root, so it is spared by the half the child ends"
        );
    }
}

/// What:
///  A requester in a unit refuses a holder that climbs out of its namespace too,
///  by the half no force count ends.
/// Why:
///  The climb is printed against whatever root the reading process has,
///  so a requester in a unit meets the same path,
///  and its components share no part of the unit's path:
///  without the climb the holder falls in no half at all and the act ends it,
///  which is the wider state the gate read found.
#[test]
fn a_requester_in_a_unit_refuses_a_holder_that_climbs_out_of_its_namespace() {
    let set: TheNeverEndSet = a_set_in_a_persons_own_scope();
    for where_it_runs in [A_CLIMB_OUT_OF_THE_ROOT, A_GROUP_NAMED_AFTER_A_CLIMB] {
        assert_eq!(
            set.why_spared(&record(A_JOB_OF_ANOTHER_UNIT, 902, 410), where_it_runs),
            Some(SparedBy::AboveTheRequesterUnit),
            "{where_it_runs} names a group outside the namespace, so no force count ends it"
        );
    }
    assert_eq!(
        set.why_spared(
            &record(A_JOB_OF_ANOTHER_UNIT, 902, 410),
            A_UNIT_BESIDE_THE_REQUESTER
        ),
        None,
        "a unit beside the requester's own is still the act's to end, so the rule does not swallow the act"
    );
}

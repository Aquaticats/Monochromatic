//! Controls for the processes a forced removal never ends:
//!  a scope's own tasks are spared and the shell that launched the scope is not,
//!  a unit's own tasks are spared,
//!  the manager,
//!  the first process and everything above the requester's own unit are spared
//!  while another unit's tasks are not,
//!  a number the kernel gave another process is not the caller,
//!  and a line that names no unit leaves no set to spare from.

use crate::worktree_clone_forced_removal::process_session_record::{
    CommandWord,
    ProcessRecord,
};
use crate::worktree_clone_forced_removal::the_never_end_set::*;
use crate::worktree_clone_forced_removal::the_requesters_unit::{
    NoUnitNamesThisCommand,
    TheRequestersUnit,
    the_unit_the_line_names,
};

/// What:
///  The unified control-group line this run's own commands carry.
/// Why:
///  It is the shape a removal's requester reads on this machine,
///  and it is the one line the controls below put a unit of their own in place
///  of.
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
///  The unified control-group line a person's own `systemd-run --user --scope`
///  prints.
/// Why:
///  It is the one line the design reads as "a scope's own tasks",
///  whose unit holds only the command and its children,
///  and the control below needs it verbatim to make that unit the requester's.
///  Copied from the design's third round paragraph
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  "Round 3: the requester is named by its own control group"),
///  which read it on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PERSONS_OWN_SCOPE_PATH = '/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope';
/// ```
const A_PERSONS_OWN_SCOPE_PATH: &str = "/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope";

/// What:
///  The unified control-group line a command of a coding harness's own shell
///  tool prints.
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
///  so they are the two paths that part a holder the removal may end from one
///  it never ends.
///  The first is the name this machine's own `user-1000.slice` held on
///  2026-11-29 (`ls /sys/fs/cgroup/user.slice/user-1000.slice/`),
///  and the second is the control group whose `cgroup.procs` this run read on
///  the same day.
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
///  the second is a stand-in name for a unit of the same account and the same
///  manager,
///  built the way this machine's own `watcher.service` would be spelled,
///  because the control below only needs a unit that is neither above the
///  requester nor the requester's own.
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

/// The unit one line names, with the tasks a control states,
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
///  A removal started under `systemd-run --user --scope` is the state the sixth
///  decision's correction is about,
///  so every control below that is not about the manager starts from this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const set = TheNeverEndSet.of(caller, unitOf(A_PERSONS_OWN_SCOPE_PATH, [A_CALLER, A_CHILD]));
/// ```
fn a_set_in_a_persons_own_scope() -> TheNeverEndSet {
    return TheNeverEndSet::of(
        record(A_CALLER, 900, 900),
        unit_of(A_PERSONS_OWN_SCOPE_PATH, &[A_CALLER, A_CHILD]),
    );
}

/// The command's own number and the number of the job it started in its scope.
const A_CALLER: i32 = 900;
const A_CHILD: i32 = 901;

/// What:
///  A shell that launched the scope,
///  and a job of another unit of the same manager,
///  each with the number the kernel gave it and the start time its record
///  would carry.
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
        unit_of(THE_RUNS_OWN_PATH, &[A_CALLER, A_CHILD]),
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
        unit_of(THE_RUNS_OWN_PATH, &[A_CALLER]),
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
        unit_of(A_LOGIN_SESSION_SCOPE, &[A_CALLER]),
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
        unit_of(A_PERSONS_OWN_SCOPE_PATH, &[A_CHILD]),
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
    assert_eq!(
        runs_in_the_units_cgroup(A_PERSONS_OWN_SCOPE_PATH, A_LOGIN_SESSION_SCOPE),
        false,
        "the scope's path is not inside the session scope's"
    );
    assert_eq!(
        runs_above_the_unit(A_LOGIN_SESSION_SCOPE, A_PERSONS_OWN_SCOPE_PATH),
        false,
        "and the session scope is a sibling of the manager, not a unit above the scope"
    );
    assert_eq!(
        runs_above_the_unit(THE_USER_MANAGERS_OWN_SCOPE, A_PERSONS_OWN_SCOPE_PATH),
        true,
        "while the manager's own group is above the scope even though the two part at the manager's name"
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

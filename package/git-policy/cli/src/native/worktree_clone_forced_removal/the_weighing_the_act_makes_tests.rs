//! What:
//!  The controls of the act's weighing:
//!  the namespace whose lowest thread uses nothing of the clone,
//!  the process shown to hold it,
//!  the never-end set's two halves,
//!  a number the kernel gave another task after the scan,
//!  and the shape the scan really names a holder by.
//! Why:
//!  The weighing is where the act decides whom it ends,
//!  so each answer it must never give is stated here over a fixture process
//!  table and a stated namespace read:
//!  no control mounts anything,
//!  reads another account's process or signals a process it did not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const weighed = theWeighingTheActMakes(request, read, chain, set, namespaces);
//! expect(weighed.map((h) => h.proved.pid)).toEqual([4242]);
//! ```

use super::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
    the_weighing_the_act_makes,
};
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
};
use crate::test_support::fixture;
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_never_end_set::{
    SparedBy,
    TheNeverEndSet,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
};
use std::path::{
    Path,
    PathBuf,
};

/// The namespace every control's holder stands in.
const A_HOLDER_NAMESPACE: &str = "mnt:[4026532001]";

/// The namespace a control says a number has moved to.
const ANOTHER_NAMESPACE: &str = "mnt:[4026532002]";

/// The mount point every control's holder keeps the clone at.
const A_MOUNT_POINT: &str = "/srv/slot";

/// The process number every control's holder has.
const A_HOLDER_PID: i32 = 4242;

/// The start time every control's holder record carries.
const A_START: u64 = 900;

/// The requester's own control group on this machine,
/// which names no unit at all.
const THE_HARNESS_GROUP: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash";

/// The unit a removal of this project's agents is started from.
const A_RUNS_UNIT: &str = "run-1.scope";

/// A rest of a removal a control states, which finishes without acting.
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
///  One process record in the kernel's own field order,
///  which the act's reader parses.
/// Why:
///  The act reads `/proc/<pid>/stat`,
///  so a fixture table writes that file and the release reader reads it,
///  which keeps the control on the production path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = `${pid} (${comm}) S ${parent} ${group} ${session} 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 ${started} ...`;
/// ```
fn a_record(
    pid: i32,
    parent: i32,
    group: i32,
    session: i32,
    started: u64,
    comm: &str,
) -> String {
    return format!(
        "{pid} ({comm}) S {parent} {group} {session} 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 {started} 123456 789 18446744073709551615 0 0 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0\n"
    );
}

/// What:
///  One fixture process table a control writes and reads back.
/// Why:
///  The act's record read and the caller walk both read this tree,
///  so one control can state a chain without a live process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aProcessTable('name'); table.holding(4242, 1, 4242, 4242, 900, 'sleep');
/// ```
struct AProcessTable {
    /// The tree the reader is pointed at.
    root: PathBuf,
}

impl AProcessTable {
    /// A table under one fixture folder.
    fn under(name: &str) -> AProcessTable {
        let root: PathBuf = fixture(name).join("proc");
        std::fs::create_dir_all(root.as_path()).expect("the fixture's process table");
        return AProcessTable {
            root,
        };
    }

    /// One process's record.
    fn holding(
        &self,
        pid: i32,
        parent: i32,
        group: i32,
        session: i32,
        started: u64,
        comm: &str,
    ) {
        let folder: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(folder.as_path()).expect("one process folder");
        std::fs::write(
            folder.join("stat").as_path(),
            a_record(pid, parent, group, session, started, comm),
        )
        .expect("one process record");
    }

    /// One process's folder,
    /// which the scan names a holder by.
    fn task_of(
        &self,
        pid: i32,
    ) -> PathBuf {
        let process: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(process.as_path()).expect("one process folder");
        return process;
    }
}

/// What:
///  A namespace read a control states.
/// Why:
///  A control may not mount a copy of the clone,
///  make a user namespace or read another account's tasks,
///  so every read the weighing makes is a value here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { tasks: [task], holds: [[task, { kind: 'holds', how: 'open-file' }]], cgroupLine, locked: false };
/// ```
struct AStatedNamespaces {
    /// The tasks the namespace holds.
    tasks: Vec<PathBuf>,
    /// What each task's own links say.
    holds: Vec<(PathBuf, TaskHolds)>,
    /// The control-group line each task printed.
    cgroup_line: String,
    /// Whether the kernel locked the namespace's copy.
    locked: bool,
    /// The namespace a task is in now,
    /// where the control states one that is not the holder's.
    moved: Vec<(PathBuf, String)>,
    /// Why the namespace's tasks could not be listed.
    tasks_error: Option<String>,
}

impl AHolderNamespacesTasks for AStatedNamespaces {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        if let Some(reason) = &self.tasks_error {
            return Err(reason.clone());
        }
        return Ok(self.tasks.clone());
    }

    fn why_this_task_holds(
        &self,
        task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        for (at, holds) in &self.holds {
            if at == task {
                return holds.clone();
            }
        }
        return TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        task: &Path,
    ) -> Result<String, String> {
        for (at, namespace) in &self.moved {
            if at == task {
                return Ok(namespace.clone());
            }
        }
        return Ok(String::from(A_HOLDER_NAMESPACE));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Ok(self.cgroup_line.clone());
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return self.locked;
    }
}

/// The holder the scan names,
/// with the mount the control states.
fn the_holder(task: &Path) -> AHolderTheScanNamed {
    return AHolderTheScanNamed {
        at: format!("namespace {A_HOLDER_NAMESPACE} holds it at {A_MOUNT_POINT}"),
        namespace: String::from(A_HOLDER_NAMESPACE),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: PathBuf::from(A_MOUNT_POINT),
        }],
        task: task.to_path_buf(),
    };
}

/// The act a control asks,
/// over one process table and one stated namespace read.
fn the_act<'a>(
    table: &'a AProcessTable,
    namespaces: &'a AStatedNamespaces,
    holders: &'a [AHolderTheScanNamed],
) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot: "fix-flaky-test",
        dataset: "tank/wt/fix-flaky-test",
        common_dir: table.root.as_path(),
        dataset_guid: 7,
        holders,
        blind: &[],
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: table.root.as_path(),
        namespaces,
        detached: false,
        claim: TheClaimTheChildTakesOver {
            file: table.root.join("a-slot.claim.1"),
            prefix: std::ffi::OsString::from("a-slot.claim"),
        },
        trace: TheForcedActsTrace {
            receipt: Box::leak(table.root.join("a-receipt").into_boxed_path()),
            lines: Box::leak(table.root.join("a-lines").into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// The record of one process of a fixture table.
fn the_record(
    table: &AProcessTable,
    pid: i32,
) -> ProcessRecord {
    return match read_process_record(table.root.as_path(), pid) {
        ReadOutcome::Found(record) => record,
        other => panic!("the fixture's record of {pid} is {other:?}"),
    };
}

/// A chain whose caller is one process of the table and whose ancestors are none.
fn a_chain(table: &AProcessTable) -> CallerChain {
    return CallerChain {
        caller: the_record(table, 1),
        ancestors: Vec::new(),
    };
}

/// What:
///  A namespace whose lowest thread uses nothing of the clone is ended nowhere.
/// Why:
///  This is the finding the act exists to answer:
///  the scan names a namespace by its lowest thread,
///  a copied mount table alone does not make that thread a holder,
///  and a signal to it would end a bystander.
#[test]
fn a_namespace_whose_lowest_thread_uses_nothing_of_the_clone_ends_nothing() {
    let table: AProcessTable = AProcessTable::under("the-weighing-copied-table");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "nobody",
    );
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: vec![(task.clone(), TaskHolds::DoesNotHold)],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-1.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let refused: AHolderItCannotEnd = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect_err("a namespace no task of which holds the clone is a refusal");
    assert!(
        refused
            .said
            .contains("no task of that namespace is shown to hold it"),
        "the sentence says nothing of that namespace holds the clone: {}",
        refused.said
    );
}

/// What:
///  A process with an open file under the clone is weighed,
///  and the read that showed it travels to the line.
/// Why:
///  An open file is the design's own proof that a task holds the clone,
///  and the act's line names which read showed it.
#[test]
fn a_process_with_an_open_file_under_the_clone_is_weighed() {
    let table: AProcessTable = AProcessTable::under("the-weighing-open-file");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "sleep",
    );
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::OpenFile))],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-2.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let weighed: Vec<AHolderTheActWeighed> = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a task shown to hold the clone is weighed");
    assert_eq!(weighed.len(), 1, "one task holds the clone");
    assert_eq!(weighed[0].proved.pid, A_HOLDER_PID, "the holder's process");
    assert_eq!(
        weighed[0].how,
        HowItHolds::OpenFile,
        "an open file showed it"
    );
    assert_eq!(weighed[0].command, "sleep", "the command word travels");
    assert_eq!(weighed[0].spared, None, "no half of the set spares it");
}

/// What:
///  The requester's own control group is spared even when its line names no
///  unit.
/// Why:
///  This machine's own harness prints `.../app.slice/claude-code-bash` for every
///  command of one Bash tool,
///  which names no unit,
///  and a removal that ended a task of that group would end the job that asked
///  it.
#[test]
fn the_requester_s_own_control_group_is_spared_when_its_line_names_no_unit() {
    let table: AProcessTable = AProcessTable::under("the-weighing-own-group");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(A_HOLDER_PID, 1, A_HOLDER_PID, A_HOLDER_PID, A_START, "bash");
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory))],
        cgroup_line: format!("0::{THE_HARNESS_GROUP}\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let weighed: Vec<AHolderTheActWeighed> = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("the act weighs a holder its own group spares");
    assert_eq!(
        weighed[0].spared,
        Some(SparedBy::RequesterUnit),
        "the command's own control group spares a task of it, though its line names no unit"
    );
}

/// What:
///  An enclosing unit is spared,
///  and the refusal names that half.
/// Why:
///  The manager and every slice above the requester's unit are never ended by
///  any count,
///  and a sentence that named the wrong half would send a person to a process
///  the removal may end.
#[test]
fn an_enclosing_unit_is_spared() {
    let table: AProcessTable = AProcessTable::under("the-weighing-enclosing-unit");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "systemd",
    );
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: vec![(task.clone(), TaskHolds::DoesNotHold)],
        cgroup_line: String::from("0::/user.slice/user-1000.slice\n"),
        locked: true,
        moved: Vec::new(),
        tasks_error: None,
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let unit: TheRequestersUnit = TheRequestersUnit {
        unit: String::from(A_RUNS_UNIT),
        cgroup: format!("/user.slice/user-1000.slice/{A_RUNS_UNIT}"),
        tasks: Vec::new(),
    };
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        Some(unit),
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let weighed: Vec<AHolderTheActWeighed> = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a locked namespace's tasks are weighed even where they hold nothing");
    assert_eq!(
        weighed[0].spared,
        Some(SparedBy::AboveTheRequesterUnit),
        "a process of a control group above the requester's own unit is spared"
    );
    assert_eq!(
        weighed[0].proved.kind,
        HolderKind::LockedHolder,
        "a task of a locked namespace takes that namespace's row"
    );
}

/// What:
///  A number the kernel gave another task after the scan is not the holder,
///  and no signal reaches it.
/// Why:
///  The scan names a holder by a thread's number,
///  and the number alone proves nothing:
///  the task that holds it now stands in another namespace,
///  so the weighing drops it and the act refuses rather than ending it.
#[test]
fn a_number_reused_between_the_scan_and_the_signal_is_not_weighed() {
    let table: AProcessTable = AProcessTable::under("the-weighing-number-reused");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "another",
    );
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory))],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-3.scope\n"),
        locked: false,
        moved: vec![(task.clone(), String::from(ANOTHER_NAMESPACE))],
        tasks_error: None,
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let refused: AHolderItCannotEnd = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect_err("a number that left the namespace is no holder of it");
    assert!(
        refused.said.contains(A_HOLDER_NAMESPACE),
        "the sentence names the namespace whose holder could not be named: {}",
        refused.said
    );
    assert!(
        refused.said.contains("Nothing was ended"),
        "the sentence says nothing was ended: {}",
        refused.said
    );
}

/// What:
///  A namespace whose tasks could not be listed refuses the act.
/// Why:
///  A holder the act cannot read is one it cannot judge,
///  and force has nothing to pass there.
#[test]
fn a_namespace_whose_tasks_could_not_be_listed_refuses_the_act() {
    let table: AProcessTable = AProcessTable::under("the-weighing-tasks-unreadable");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: Vec::new(),
        holds: Vec::new(),
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-5.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: Some(String::from("the process table could not be listed")),
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let refused: AHolderItCannotEnd = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect_err("a namespace whose tasks could not be read refuses the act");
    assert!(
        refused.said.contains("could not be listed"),
        "the sentence names the read that failed: {}",
        refused.said
    );
}

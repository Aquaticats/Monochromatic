//! What:
//!  The controls of the act's weighing:
//!  the namespace whose lowest thread uses nothing of the clone,
//!  the process shown to hold it,
//!  the never-end set's two halves,
//!  a number the kernel gave another task after the scan,
//!  the shape the scan really names a holder by,
//!  and the two reads of one task that this account is refused,
//!  which the act answers as tasks it could not weigh (issue 6821),
//!  and the state a refusal made after the plan names.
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
    TheWeighingTheActMade,
    the_weighing_the_act_makes,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::CallerChain;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::{
    SparedBy,
    TheNeverEndSet,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use rustix::process::geteuid;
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

/// The file a control's refusal of a task's mount-namespace link names,
/// built as `/proc` keeps it,
/// and made up because no task of a fixture table has one.
const A_NAMESPACE_LINK: &str = "/proc/4243/ns/mnt";

/// The file a control's refusal of a task's control-group line names,
/// built as `/proc` keeps it,
/// and made up for the same reason.
const A_CONTROL_GROUP_FILE: &str = "/proc/4243/cgroup";

/// What the kernel's refusal of one read prints,
/// which is `std::io::Error`'s own text for `EACCES`
/// (`Permission denied`,
/// then the error's number),
/// stated here because the release builds it from the error rather than from
/// a constant,
/// and no read of a fixture table is refused by the kernel.
const EACCES_PRINTS: &str = "Permission denied (os error 13)";

/// The process number every control's holder has.
const A_HOLDER_PID: i32 = 4242;

/// The process number of the task a control states a refused read for,
/// which is no process of this machine.
const A_REFUSED_TASK_PID: i32 = 4243;

/// The process number of a task of the holder's namespace that holds nothing of the clone,
/// which is no process of this machine.
const A_BYSTANDER_PID: i32 = 4244;

/// The start time every control's holder record carries.
const A_START: u64 = 900;

/// The requester's own control group on this machine,
/// which names no unit at all.
const THE_HARNESS_GROUP: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash";

/// The unit a removal of this project's agents is started from.
const A_RUNS_UNIT: &str = "run-1.scope";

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
    /// The tasks whose mount-namespace link the kernel refuses,
    /// with the answer it gives for each.
    refused_namespace: Vec<(PathBuf, String)>,
    /// The tasks whose control-group file the kernel refuses.
    refused_control_group: Vec<PathBuf>,
    /// The tasks whose own reads answer that they ended.
    ended: Vec<PathBuf>,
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
    ) -> Result<String, WhyTheTaskWasNotRead> {
        if self.ended.contains(&task.to_path_buf()) {
            return Err(WhyTheTaskWasNotRead::TheTaskEnded);
        }
        for (at, namespace) in &self.refused_namespace {
            if at == task {
                return Err(WhyTheTaskWasNotRead::Refused {
                    at: String::from(A_NAMESPACE_LINK),
                    answer: namespace.clone(),
                });
            }
        }
        for (at, namespace) in &self.moved {
            if at == task {
                return Ok(namespace.clone());
            }
        }
        return Ok(String::from(A_HOLDER_NAMESPACE));
    }

    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        if self.ended.contains(&task.to_path_buf()) {
            return Err(WhyTheTaskWasNotRead::TheTaskEnded);
        }
        for at in &self.refused_control_group {
            if at == task {
                return Err(WhyTheTaskWasNotRead::Refused {
                    at: String::from(A_CONTROL_GROUP_FILE),
                    answer: String::from(EACCES_PRINTS),
                });
            }
        }
        return Ok(self.cgroup_line.clone());
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return self.locked;
    }
}

/// What:
///  A namespace read in which the kernel calls `ANOTHER_NAMESPACE` locked and no other namespace.
/// Why:
///  The stated read answers one lock for every task it is asked about,
///  so a control whose evidence task stands in a locked namespace,
///  with the holder's own namespace not locked,
///  would have the stated read call the holder's own tasks locked too,
///  which no kernel does:
///  the owner of a mount namespace is a fact of that namespace and of no task.
///  Every answer but the lock's is the stated read's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { ...stated, isLocked: (task) => stated.theNamespaceOf(task) === ANOTHER_NAMESPACE };
/// ```
struct AKernelThatLocksOnlyAnotherNamespace<'a> {
    /// The stated read every answer but the lock's comes from.
    stated: &'a AStatedNamespaces,
}

impl AHolderNamespacesTasks for AKernelThatLocksOnlyAnotherNamespace<'_> {
    fn the_processes_of(
        &self,
        namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return self.stated.the_processes_of(namespace);
    }

    fn why_this_task_holds(
        &self,
        task: &Path,
        mount_points: &[PathBuf],
    ) -> TaskHolds {
        return self.stated.why_this_task_holds(task, mount_points);
    }

    fn the_namespace_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return self.stated.the_namespace_of(task);
    }

    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return self.stated.the_control_group_line_of(task);
    }

    fn is_locked(
        &self,
        task: &Path,
    ) -> bool {
        // What: whether the namespace the task stands in is the one this stand-in calls locked.
        // Why:  the kernel's answer follows the namespace a task is in, so a task that moved answers for where it is now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stated.theNamespaceOf(task) === ANOTHER_NAMESPACE;
        // ```
        return self.stated.the_namespace_of(task) == Ok(String::from(ANOTHER_NAMESPACE));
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
    namespaces: &'a dyn AHolderNamespacesTasks,
    holders: &'a [AHolderTheScanNamed],
) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot: "fix-flaky-test",
        dataset: "tank/wt/fix-flaky-test",
        common_dir: table.root.as_path(),
        dataset_guid: 7,
        holders,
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
    .expect("a task shown to hold the clone is weighed")
    .weighed;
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
    .expect("the act weighs a holder its own group spares")
    .weighed;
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
    .expect("a locked namespace's tasks are weighed even where they hold nothing")
    .weighed;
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
///  A holder namespace is not called locked because the process the scan kept as evidence
///  now stands in a namespace the kernel locked,
///  and no task of the holder's namespace is counted as a locked holder.
/// Why:
///  Whether a copy is locked is a fact of the namespace that holds it,
///  and the act asks the kernel about one process,
///  which says nothing of the holder's namespace once that process has left it
///  or its number names another process
///  (issue 6900).
///  A task of the holder's namespace that holds nothing of the clone is then no holder,
///  so the act refuses with the sentence for a namespace nothing holds
///  and ends nothing,
///  where it used to count that task a locked holder
///  and end it with no read that shows it holds the clone.
///  The stated kernel calls the evidence task's new namespace locked
///  and the holder's own namespace not,
///  and the control states both answers before it asks the act,
///  so a control that passes by the stated read calling every task locked is not this one.
#[test]
fn a_holder_namespace_is_not_called_locked_by_an_evidence_task_that_now_stands_in_a_locked_one() {
    let table: AProcessTable =
        AProcessTable::under("the-weighing-evidence-task-in-a-locked-namespace");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "sandbox-launcher",
    );
    table.holding(
        A_BYSTANDER_PID,
        1,
        A_BYSTANDER_PID,
        A_BYSTANDER_PID,
        A_START,
        "bystander",
    );
    let evidence: PathBuf = table.task_of(A_HOLDER_PID);
    let bystander: PathBuf = table.task_of(A_BYSTANDER_PID);
    let stated = AStatedNamespaces {
        tasks: vec![bystander.clone()],
        holds: vec![(bystander.clone(), TaskHolds::DoesNotHold)],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-4.scope\n"),
        locked: false,
        moved: vec![(evidence.clone(), String::from(ANOTHER_NAMESPACE))],
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
    };
    let kernel: AKernelThatLocksOnlyAnotherNamespace<'_> = AKernelThatLocksOnlyAnotherNamespace {
        stated: &stated,
    };
    assert!(
        kernel.is_locked(evidence.as_path()),
        "the stated kernel calls the namespace the evidence task now stands in locked"
    );
    assert!(
        !kernel.is_locked(bystander.as_path()),
        "the stated kernel does not call the holder's own namespace locked"
    );
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(evidence.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    // What: the act's answer, which must be a refusal and no list of tasks to end.
    // Why:  a list that names the bystander is the list the act ends,
    //  and the failing run prints it, so the kind and the read that counted the task are read from the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = expectErr(theWeighingTheActMakes(act, read, chain, set, kernel));
    // ```
    let refused: AHolderItCannotEnd = the_weighing_the_act_makes(
        &the_act(&table, &kernel, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &kernel,
    )
    .expect_err("a namespace that is not locked and whose tasks hold nothing of the clone ends none of them");
    for part in [
        "no task of that namespace is shown to hold it",
        "Nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  A locked holder that is a service unit of this account's own user manager
///  is weighed as that kind,
///  and the act refuses nothing for it.
/// Why:
///  The owner's answer of 2026-12-02 built the stop of that unit through the
///  account's own manager,
///  so the read that names the unit now decides which of the two locked rows the
///  holder takes rather than refusing the whole removal
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the section of that time).
///  The stop itself is `the_stops_the_act_makes_tests.rs`'s subject.
///
///  This control held the refusal the row gave before that answer,
///  and the sentence it printed
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M5).
#[test]
fn a_locked_holder_of_the_accounts_own_unit_is_weighed_as_that_kind() {
    let table: AProcessTable = AProcessTable::under("the-weighing-locked-own-unit");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "watcher",
    );
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    // What: the account's own number, which is the segment of the line that names its manager.
    // Why:  the read compares the line's segments with `user@<this account>.service`,
    //  so a number written here would be a fixture only on the machine it was written on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = geteuid();
    // ```
    let uid: u32 = geteuid().as_raw();
    let namespaces = AStatedNamespaces {
        tasks: vec![task.clone()],
        holds: Vec::new(),
        cgroup_line: format!(
            "0::/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/watcher.service\n"
        ),
        locked: true,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let weighed: TheWeighingTheActMade = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a locked holder of the account's own unit is a holder the act weighs");
    assert_eq!(weighed.weighed.len(), 1, "the one holder was weighed");
    assert_eq!(
        weighed.weighed[0].proved.kind,
        HolderKind::LockedUnitHolder,
        "the read that names the unit gives the row its own kind"
    );
}

/// What:
///  A task whose hold read was refused refuses the act before any signal.
/// Why:
///  A read the kernel refuses is not a task that holds nothing:
///  the act cannot say whether that task keeps the clone from unmounting,
///  so it ends nothing rather than ending a bystander or leaving a holder behind.
///  No control held this refusal before this one
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M5).
#[test]
fn a_task_whose_hold_could_not_be_read_refuses_the_act() {
    let table: AProcessTable = AProcessTable::under("the-weighing-hold-unreadable");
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
        holds: vec![(
            task.clone(),
            TaskHolds::Unreadable(String::from("its open files could not be read: EACCES")),
        )],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-6.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
    .expect_err("a hold the kernel refused to show refuses the act");
    for part in [
        format!("what task {A_HOLDER_PID} of that namespace holds could not be read"),
        String::from("its open files could not be read: EACCES"),
        String::from("Nothing was ended"),
    ] {
        assert!(
            refused.said.contains(part.as_str()),
            "the sentence says {part}: {}",
            refused.said
        );
    }
}

/// What:
///  A task whose record the kernel refused to give refuses the act before any signal.
/// Why:
///  The record is the pair of number and start time every signal is pinned by,
///  so a task the act cannot record is one it may not weigh and may not signal;
///  the act refuses whole rather than skipping it and ending the rest.
///
///  The refusal is held here through the act's own post-plan call,
///  which no control reached before this one
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M5).
#[test]
fn a_record_that_could_not_be_read_refuses_the_act() {
    let table: AProcessTable = AProcessTable::under("the-weighing-record-blind");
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
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory))],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-7.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    // What: a reader that refuses the holder's record and answers the rest of the table.
    // Why:  the kernel refuses no record of this account at rest,
    //  so the blind answer is the reader's here and the release's own parser still
    //  reads every other record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid) => pid === A_HOLDER_PID ? { blind: 'EACCES' } : readProcessRecord(table.root, pid);
    // ```
    let blind = |pid: i32| {
        if pid == A_HOLDER_PID {
            return ReadOutcome::Blind {
                errno: libc::EACCES,
                word: RefusalWord::HolderBlind,
            };
        }
        return read_process_record(table.root.as_path(), pid);
    };
    let refused: AHolderItCannotEnd = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &blind,
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect_err("a record the kernel refused refuses the act");
    for part in [
        format!("the record of task {A_HOLDER_PID} could not be read"),
        String::from("holder-blind: errno"),
        String::from("Nothing was ended"),
    ] {
        assert!(
            refused.said.contains(part.as_str()),
            "the sentence says {part}: {}",
            refused.said
        );
    }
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
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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

/// What:
///  A task whose mount-namespace link the kernel refuses is not weighed and is
///  named,
///  and the act goes on with the tasks of its namespace that it could
///  weigh.
/// Why:
///  This is the state issue 6821 names:
///  the scan listed the task in a namespace it named,
///  the act's own read of that task's link was refused,
///  and before this control the task was skipped with no sentence anywhere.
///  The project took the option that goes on and prints the task
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "Four Low findings of the forced removal",
///  under issue 6821),
///  so the act answers both lists:
///  the task it could not weigh,
///  with the file and the kernel's answer,
///  and the task it may end.
///  Nothing is signalled here,
///  and the task's number is one no process of this machine has.
#[test]
fn a_task_whose_namespace_link_the_kernel_refuses_is_named_and_the_act_goes_on() {
    let table: AProcessTable = AProcessTable::under("the-weighing-link-refused");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "sleep",
    );
    table.holding(
        A_REFUSED_TASK_PID,
        1,
        A_REFUSED_TASK_PID,
        A_REFUSED_TASK_PID,
        A_START,
        "nobody",
    );
    let refused: PathBuf = table.task_of(A_REFUSED_TASK_PID);
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![refused.clone(), task.clone()],
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory))],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-8.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: vec![(refused.clone(), String::from(EACCES_PRINTS))],
        refused_control_group: Vec::new(),
        ended: Vec::new(),
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let made: TheWeighingTheActMade = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a link the kernel refuses is no refusal of the act");
    assert_eq!(
        made.weighed.len(),
        1,
        "the task the act could weigh is the one it may end"
    );
    assert_eq!(made.weighed[0].proved.pid, A_HOLDER_PID, "the weighed task");
    assert_eq!(
        made.could_not_weigh.len(),
        1,
        "the task it could not weigh is answered beside it"
    );
    let unweighed: &ATaskTheActCouldNotWeigh = &made.could_not_weigh[0];
    assert_eq!(
        unweighed.pid, A_REFUSED_TASK_PID,
        "the task it did not weigh"
    );
    assert_eq!(
        unweighed.namespace, A_HOLDER_NAMESPACE,
        "it names the namespace the task was listed in"
    );
    assert_eq!(unweighed.at, A_NAMESPACE_LINK, "it names the file refused");
    assert!(
        unweighed.answer.contains("Permission denied"),
        "it names the kernel's answer: {}",
        unweighed.answer
    );
    for part in [
        format!("task {A_REFUSED_TASK_PID} of mount namespace {A_HOLDER_NAMESPACE}"),
        String::from("could not be weighed"),
        String::from(A_NAMESPACE_LINK),
        String::from(EACCES_PRINTS),
        String::from("this removal did not end it, and it may still hold the clone"),
    ] {
        assert!(
            unweighed.said().contains(part.as_str()),
            "the line says {part}: {}",
            unweighed.said()
        );
    }
}

/// What:
///  A task whose control-group file the kernel refuses is named the same way.
/// Why:
///  The two reads are the two ways a task of a named namespace can stay
///  unweighed,
///  and the task's group decides whether the removal spares it,
///  so a line that named only the link's refusal would leave this half of the
///  finding where it was.
#[test]
fn a_task_whose_control_group_line_the_kernel_refuses_is_named_and_the_act_goes_on() {
    let table: AProcessTable = AProcessTable::under("the-weighing-group-refused");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "sleep",
    );
    table.holding(
        A_REFUSED_TASK_PID,
        1,
        A_REFUSED_TASK_PID,
        A_REFUSED_TASK_PID,
        A_START,
        "nobody",
    );
    let refused: PathBuf = table.task_of(A_REFUSED_TASK_PID);
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![refused.clone(), task.clone()],
        holds: vec![
            (task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory)),
            (
                refused.clone(),
                TaskHolds::Holds(HowItHolds::WorkingDirectory),
            ),
        ],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-9.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: vec![refused.clone()],
        ended: Vec::new(),
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let made: TheWeighingTheActMade = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a control-group file the kernel refuses is no refusal of the act");
    assert_eq!(made.weighed.len(), 1, "the other task is weighed");
    assert_eq!(made.could_not_weigh.len(), 1, "the refused one is named");
    let unweighed: &ATaskTheActCouldNotWeigh = &made.could_not_weigh[0];
    assert_eq!(
        unweighed.pid, A_REFUSED_TASK_PID,
        "the task it did not weigh"
    );
    assert_eq!(
        unweighed.at, A_CONTROL_GROUP_FILE,
        "it names the file the kernel refused"
    );
    assert!(
        unweighed.said().contains("could not be weighed"),
        "the line says the task was not weighed: {}",
        unweighed.said()
    );
}

/// What:
///  A task whose own reads answer that it ended is skipped with no line at all,
///  as it was before this round.
/// Why:
///  The project's answer keeps the ended case out of the line:
///  a task that ended is churn,
///  not a task the removal passed over,
///  and a line about one would teach a person to read every ending holder as a
///  hidden holder.
#[test]
fn a_task_that_ended_is_skipped_with_no_line() {
    let table: AProcessTable = AProcessTable::under("the-weighing-task-ended");
    table.holding(1, 0, 1, 1, 1, "a fixture");
    table.holding(
        A_HOLDER_PID,
        1,
        A_HOLDER_PID,
        A_HOLDER_PID,
        A_START,
        "sleep",
    );
    table.holding(
        A_REFUSED_TASK_PID,
        1,
        A_REFUSED_TASK_PID,
        A_REFUSED_TASK_PID,
        A_START,
        "nobody",
    );
    let ended: PathBuf = table.task_of(A_REFUSED_TASK_PID);
    let task: PathBuf = table.task_of(A_HOLDER_PID);
    let namespaces = AStatedNamespaces {
        tasks: vec![ended.clone(), task.clone()],
        holds: vec![(task.clone(), TaskHolds::Holds(HowItHolds::WorkingDirectory))],
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-10.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: vec![ended],
    };
    let holders: Vec<AHolderTheScanNamed> = vec![the_holder(task.as_path())];
    let set: TheNeverEndSet = TheNeverEndSet::of(
        the_record(&table, 1),
        None,
        Some(String::from(THE_HARNESS_GROUP)),
    );
    let made: TheWeighingTheActMade = the_weighing_the_act_makes(
        &the_act(&table, &namespaces, holders.as_slice()),
        &|pid| return read_process_record(table.root.as_path(), pid),
        &a_chain(&table),
        &set,
        &namespaces,
    )
    .expect("a task that ended is no refusal");
    assert_eq!(made.weighed.len(), 1, "the other task is weighed");
    assert!(
        made.could_not_weigh.is_empty(),
        "a task that ended is named nowhere: {:?}",
        made.could_not_weigh
    );
}

/// What:
///  The refusal of a namespace nothing shows to hold the clone,
///  names the slot the clone left,
///  the plan that stands,
///  and the command that puts the clone back.
/// Why:
///  This half of the act runs after the entry unmounted the clone and wrote its destruction plan,
///  so a sentence that said nothing else was changed sent a person to a state nothing had told them about,
///  and named no act of theirs that reaches it
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M2).
///  The plan is the thread of the three sentences this round rewrites:
///  the clone has left its slot,
///  the plan stands,
///  what was ended,
///  and `cancel-worktree-removal`.
#[test]
fn a_namespace_nothing_holds_refuses_with_the_slot_the_standing_plan_and_the_way_back() {
    let table: AProcessTable = AProcessTable::under("the-weighing-empty-namespace-sentence");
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
        cgroup_line: String::from("0::/user.slice/user-1000.slice/run-8.scope\n"),
        locked: false,
        moved: Vec::new(),
        tasks_error: None,
        refused_namespace: Vec::new(),
        refused_control_group: Vec::new(),
        ended: Vec::new(),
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
    for part in [
        "no task of that namespace is shown to hold it",
        "Nothing was ended",
        "Nothing was destroyed, and the clone has left its slot",
        "had already unmounted it from 'fix-flaky-test' and written its destruction plan, and that plan stands",
        "cancel-worktree-removal -- fix-flaky-test",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        !refused.said.contains("nothing else was changed"),
        "the sentence claims nothing else changed, which is false of a slot already unmounted: {}",
        refused.said
    );
}

/// What:
///  This module's own words say why this half runs where the plan is,
///  and never again that the command's own record waits for the plan.
/// Why:
///  The set's halves are the kernel's answers about this command,
///  and the read before the unmount reads two of them and refuses from all three,
///  so a reader told the record waits for the plan would take those refusals for later than they are
///  (the second-pass read of `0.6.1-alpha.60` of 2026-12-02,
///  finding L7).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(thisModuleSource()).toContain('the plan\'s nonce is that act\'s authority to signal a process');
/// expect(thisModuleSource()).not.toContain('exists only after the plan wrote the request');
/// ```
#[test]
fn the_module_says_why_this_half_runs_where_the_plan_is() {
    // What: the text of the module this control is a part of, which is its own doc's only home.
    // Why:  the sentence the finding names is a doc comment, so a control can read it and nothing else can.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = readFileSync(new URL('./the_weighing_the_act_makes.rs', import.meta.url), 'utf8');
    // ```
    let source: &str = include_str!("the_weighing_the_act_makes.rs");
    assert!(
        source.contains("the plan's nonce is that act's authority to signal a process"),
        "the module says why this half runs where the plan is"
    );
    assert!(
        !source.contains("exists only after the plan wrote the request"),
        "the module no longer says the command's own record waits for the plan"
    );
}

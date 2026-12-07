//! What:
//!  The controls of the one door a two-force removal reaches this folder by:
//!  a holder in a session of its own is ended here,
//!  a holder in the command's own session takes the detach,
//!  and each line a person reads names the holder and what became of it.
//! Why:
//!  The act now ends the holders the table ends,
//!  so each control starts the holder it is about as its own child
//!  (`spawn_owned`),
//!  and no control reads a process it did not start or signals one.
//!  The session and the ancestry are a fixture's own process table,
//!  because this machine's session leader is no process a control may end.
//!  The group the never-end set spares is the one this machine printed for the command the act runs in,
//!  because the act reads that group for itself,
//!  and a fixture's own word for it would leave the verdict to where the runner stands (issue 6823).
//!  Measured on 2026-12-01 on a rented machine:
//!  with the runner's group a unit's the control passes,
//!  with a group that names no unit it failed before this fixture stated the group and passes now,
//!  and with the root of the hierarchy it passes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = TheForcedArmThisBuildHas.beforeTheRemovalActs({ slot, dataset, commonDir, datasetGuid, holders, reread, rest });
//! expect(made.kind).toBe('in-this-command');
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderTheScanNamed,
    TheActToMake,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    TheHoldersAForceEnds,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::lock::single_owner_claim::plant_claim_for_tests;
use crate::testing::test_support::{
    fixture,
    spawn_owned,
};
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use crate::worktree_clone_forced_removal::the_requesters_unit::{
    OWN_CONTROL_GROUP_LINE,
    THE_LINE_LIMIT,
    the_path_the_line_prints,
};
use std::ffi::OsStr;
use std::os::unix::process::CommandExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::{
    Duration,
    Instant,
};

/// The slot and dataset every control's sentence names.
const SLOT: &str = "fix-flaky-test";
const DATASET: &str = "tank/wt/fix-flaky-test";

///  A GUID a control states,
///  which names no machine's clone.
const A_GUID: u64 = 18446744073709551615;

/// What:
///  The clone's GUID as the value a file's name is built from.
/// Why:
///  A path's name is the canonical GUID,
///  and the act's own value is the number,
///  so one place turns the number a control states into the value the name takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = DatasetGuid.parse(String(A_GUID));
/// ```
fn a_dataset_guid() -> crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid {
    return crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid::parse(
        A_GUID.to_string().as_str(),
    )
    .expect("a canonical GUID");
}

/// How long a control waits for its own child.
const THE_CONTROLS_DEADLINE_SECONDS: u64 = 30;

///  The rest of a removal a control states,
///  which finishes without acting.
pub struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the act.
pub static A_REST_THAT_FINISHES: ARestThatFinishes = ARestThatFinishes;

/// One holder's task a control started,
/// which leads a session of its own when the act must not end it in place.
fn a_holder_of_this_control(leads_its_own_session: bool) -> (Child, PathBuf) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    if leads_its_own_session {
        // SAFETY: `setsid` is async-signal-safe and touches no memory of this process.
        unsafe {
            command.pre_exec(|| {
                let _made: libc::pid_t = libc::setsid();
                return Ok(());
            });
        }
    }
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let task: PathBuf = PathBuf::from("/proc").join(child.id().to_string());
    return (child, task);
}

/// The prefix the claim a control plants is named under,
/// which is the value the child reads the generations with.
const A_CLAIMS_PREFIX: &str = "a-slot.claim";

/// What:
///  The claim file a control's command holds when it forks,
///  planted in the control's own folder.
/// Why:
///  The child takes the claim over before it acts,
///  and the record it plants is the one `take_claim` writes rather than a text written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = plantAClaimIn(folder);   // folder/a-slot.claim.1
/// ```
fn a_claim_planted_in(folder: &Path) -> PathBuf {
    plant_claim_for_tests(
        folder,
        OsStr::new(A_CLAIMS_PREFIX),
        1,
        i64::from(std::process::id()),
        "linux:42",
    );
    return folder.join(format!("{A_CLAIMS_PREFIX}.1"));
}

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

///  The act a control asks,
///  over a fixture folder,
///  a process table and one holder.
fn the_act_to_make<'a>(
    records_root: &'a Path,
    common: &'a Path,
    holders: &'a [AHolderTheScanNamed],
) -> TheActToMake<'a> {
    // What: the claim file the command holds when it forks, planted in the control's own folder.
    // Why:  the child takes the claim over before it acts, so a control whose subject is the detach
    //  needs a claim for the child to write its own record over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claim = plantAClaimIn(common);
    // ```
    let claim: PathBuf = a_claim_planted_in(common);
    return TheActToMake {
        slot: SLOT,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: A_GUID,
        plan_path: common.join("a-plan"),
        holders,
        reread: &a_plan_that_stands,
        rest: &A_REST_THAT_FINISHES,
        records_root,
        claim: TheClaimTheChildTakesOver {
            file: claim,
            prefix: OsStr::new(A_CLAIMS_PREFIX).to_os_string(),
        },
        // What: the two files named as the release names them, by the clone's own GUID and a suffix of each.
        // Why:  a control that named them otherwise would prove nothing about the path a person is told to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const receipt = join(common, `${A_GUID}.forced-act-receipt`);
        // ```
        trace: TheForcedActsTrace {
            receipt: Box::leak(
                crate::worktree_clone_removal_proof_and_plan::forced_act_traces::ForcedActTraces::home(
                    common,
                )
                .receipt_path(a_dataset_guid())
                .into_boxed_path(),
            ),
            lines: Box::leak(
                crate::worktree_clone_removal_proof_and_plan::forced_act_traces::ForcedActTraces::home(
                    common,
                )
                .lines_path(a_dataset_guid())
                .into_boxed_path(),
            ),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

///  Wait for one child of this process to end,
///  bounded by the control's own deadline.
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
///  A holder that is a task of the removal's own control group takes the detach,
///  and the child ends it.
/// Why:
///  This is the route the sixth decision gives and the released command did not
///  reach:
///  a child of the removal's own control group holds the clone,
///  so the command may not end it without ending the job that asked,
///  and the child of its own session,
///  which is beneath neither that session
///  nor that ancestor,
///  is what ends it.
///  A control cannot start a process outside its own control group,
///  so this is the shape every child of a control has.
///  The fixture states the group this machine printed for the command
///  (`the_group_the_never_end_set_spares`),
///  so the verdict is the detach whether the runner's own unit lists its child or names none.
#[test]
fn a_holder_in_the_removal_s_own_group_takes_the_detach() {
    let (mut holder, _task) = a_holder_of_this_control(true);
    let common: PathBuf = fixture("forced-arm-act-in-place");
    let table: AProcessTable = AProcessTable::under(common.as_path());
    copy_the_chain_into(&table);
    let pid: i32 = holder.id() as i32;
    let held: ProcessRecord = the_record_of(Path::new("/proc"), pid);
    table.holding(pid, 1, pid, pid, held.started, "sleep");
    let mount: PathBuf = common.join("the-clone");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    let own_group: String = the_group_the_never_end_set_spares();
    let task: PathBuf = a_task_of_the_table(
        table.root.as_path(),
        pid,
        mount.as_path(),
        "mnt:[4026532011]",
        own_group.as_str(),
    );
    let holders: Vec<AHolderTheScanNamed> = vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532011] holds it at the control's own folder"),
        namespace: String::from("mnt:[4026532011]"),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: mount.clone(),
        }],
        task,
    }];
    let made: WhereTheActWasMade = TheForcedArmThisBuildHas.before_the_removal_acts(
        &the_act_to_make(table.root.as_path(), common.as_path(), holders.as_slice()),
    );
    let WhereTheActWasMade::InAChildOfItsOwnSession {
        number,
        said,
        ..
    } = made
    else {
        panic!("a holder of the removal's own group takes the detach, not {made:?}");
    };
    assert!(
        said.contains("child of its own session"),
        "the line names the child: {said}"
    );
    // What: the reason the line gives, which is the unit or group the holder stands in and not the session
    //       the command was started in.
    // Why:  the act hands a removal on for two reasons, and this holder is the second: until the round of
    //  2026-12-01 the line gave the first for it, which sent a person to look for an ancestor that is not
    //  there (the gate read's item 1). This is the whole act, so the line is the one a person reads.
    assert!(
        said.contains("unit or control group"),
        "the line names the reason this holder gave the act: {said}"
    );
    assert!(
        !said.contains("session leader"),
        "the line does not name the session leader's reason, which is no reason of this holder: {said}"
    );
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(number);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    assert!(
        ended_within(&mut holder),
        "the child ended the holder the command's own group spared"
    );
}

/// What:
///  A holder in the command's own session takes the detach,
///  and the child of its own session ends it.
#[test]
fn a_holder_in_the_commands_own_session_takes_the_detach() {
    let (mut holder, _task) = a_holder_of_this_control(false);
    let common: PathBuf = fixture("forced-arm-act-protected");
    let table: AProcessTable = AProcessTable::under(common.as_path());
    let holder_pid: i32 = holder.id() as i32;
    let holder_record: ProcessRecord = the_record_of(Path::new("/proc"), holder_pid);
    let mine: ProcessRecord = the_record_of(Path::new("/proc"), std::process::id() as i32);
    // What: the holder is this command's own session leader, and no ancestor of the command.
    // Why:  the act's own set names the session leader, so the command may not end it in place,
    //  and the holder is this process's child rather than a process above it, so the child the command detaches
    //  is not beneath the holder either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.holding(process.pid, 1, process.group, holderPid, process.started, 'a fixture');
    // ```
    table.holding(
        mine.pid,
        1,
        mine.group,
        holder_pid,
        mine.started,
        "a fixture",
    );
    table.holding(
        holder_pid,
        mine.pid,
        holder_pid,
        holder_pid,
        holder_record.started,
        "sleep",
    );
    table.holding(1, 0, 1, 1, 1, "a fixture");
    let mount: PathBuf = common.join("the-clone");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    let own_group: String = the_group_the_never_end_set_spares();
    let task: PathBuf = a_task_of_the_table(
        table.root.as_path(),
        holder_pid,
        mount.as_path(),
        "mnt:[4026532011]",
        own_group.as_str(),
    );
    let holders: Vec<AHolderTheScanNamed> = vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532011] holds it at the control's own folder"),
        namespace: String::from("mnt:[4026532011]"),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: mount.clone(),
        }],
        task,
    }];
    let made: WhereTheActWasMade = TheForcedArmThisBuildHas.before_the_removal_acts(
        &the_act_to_make(table.root.as_path(), common.as_path(), holders.as_slice()),
    );
    let WhereTheActWasMade::InAChildOfItsOwnSession {
        number,
        session,
        group,
        receipt,
        said,
    } = made
    else {
        panic!("a holder in the command's session takes the detach, not {made:?}");
    };
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(number);
    assert_eq!(session, number, "the child leads the session it named");
    assert_eq!(group, number, "the child leads the group it named");
    assert!(
        said.contains("child of its own session"),
        "the line names the child: {said}"
    );
    // What: the reason the line gives, which is the process this command may not end.
    // Why:  the line gave only this reason until the round of 2026-12-01, and a mend that lost it would
    //  send a person to the wrong reading (the gate read's item 1).
    //  The group's reason is not asserted absent here:
    //  this holder is a child of the control,
    //  so a machine whose unit read lists that child spares it as the requester's own unit too,
    //  and both reasons are then true of the one weighing.
    //  The controls that state the weighing itself pin each single reason's words.
    assert!(
        said.contains("may not end from where it stands"),
        "the line names the process this command may not end: {said}"
    );
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    assert!(
        ended_within(&mut holder),
        "the child ended the holder the command could not end"
    );
    // What: the file the answer is filed in, which the parent's line names for a person.
    // Why:  the answer's name is the clone's GUID and the suffix the release files it under,
    //  and a person who reads the line must be sent to a file that stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(receipt).toBe(traces.receiptPath(guid));
    // ```
    assert!(
        receipt.ends_with(format!("{A_GUID}.forced-act-receipt").as_str()),
        "the receipt is named by the clone's own GUID and its own suffix: {}",
        receipt.display()
    );
}

/// One process table a control writes:
///  a folder per process number,
///  each holding the record the control states.
struct AProcessTable {
    /// The folder the reader is pointed at.
    root: PathBuf,
}

impl AProcessTable {
    /// A table under one fixture folder.
    fn under(name: &Path) -> AProcessTable {
        let root: PathBuf = name.join("proc");
        std::fs::create_dir_all(root.as_path()).expect("the fixture's process table");
        return AProcessTable {
            root,
        };
    }

    /// Write one process's record.
    fn holding(
        &self,
        pid: i32,
        parent: i32,
        group: i32,
        session: i32,
        started: u64,
        command: &str,
    ) {
        let entry: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(
            entry.join("stat"),
            a_stat_line(pid, command, parent, group, session, started),
        )
        .expect("the process's own record");
    }
}

/// One `/proc/<pid>/stat` line for a fixture process table,
/// in the kernel's own field order.
fn a_stat_line(
    pid: i32,
    command: &str,
    parent: i32,
    group: i32,
    session: i32,
    started: u64,
) -> String {
    let mut fields: Vec<String> = vec![
        String::from("S"),
        parent.to_string(),
        group.to_string(),
        session.to_string(),
    ];
    for _unused in 4..19 {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    return format!("{pid} ({command}) {}\n", fields.join(" "));
}

/// What:
///  The group the never-end set spares,
///  as this machine printed it for the command the act runs in.
/// Why:
///  The act builds that half of the set from the command's own control-group line
///  (`the_act_the_removal_asks_for.rs`,
///  `make_the_act_of_one_requester`),
///  so a fixture that stated a group of its own word left the verdict to where the runner stood:
///  a runner in a unit whose tasks list the holder spared it,
///  and a runner in a group that names no unit spared nothing by that half,
///  so the act ended the holder in place and the control failed on correct code
///  (issue 6823).
///  The control states the group in the one shape every such runner prints,
///  which is the group the act reads,
///  so the verdict is the detach where the runner's group is a unit's,
///  a group that names no unit,
///  and the root of its hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = readPlainTextAt(OWN_CONTROL_GROUP_LINE, THE_LINE_LIMIT);   // the group the set spares
/// ```
fn the_group_the_never_end_set_spares() -> String {
    let text: String = crate::foundation::plain_file::read_plain_text_at(
        Path::new(OWN_CONTROL_GROUP_LINE),
        THE_LINE_LIMIT,
    )
    .expect("this machine prints its own control-group lines");
    assert!(
        the_path_the_line_prints(text.as_str()).is_some(),
        "this machine's own control-group file holds a unified line: {text:?}"
    );
    return text;
}

/// What:
///  One holder's task folder in a fixture process table,
///  with every read the act makes of it:
///  the thread group the kernel prints,
///  the namespace link,
///  the control-group line the control states,
///  and a working directory under the clone.
/// Why:
///  The act weighs the tasks of the namespace the scan named,
///  so a control states them rather than mounting a copy of the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const task = aTaskOfTheTable(table.root, 4242, '/srv/holder', 'mnt:[4026532011]', '0::/a-group');
/// ```
fn a_task_of_the_table(
    root: &Path,
    pid: i32,
    mount_point: &Path,
    namespace: &str,
    control_group: &str,
) -> PathBuf {
    let process: PathBuf = root.join(pid.to_string());
    let thread: PathBuf = process.join("task").join(pid.to_string());
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the thread's namespace folder");
    std::os::unix::fs::symlink(namespace, thread.join("ns").join("mnt"))
        .expect("the thread's namespace");
    std::fs::create_dir_all(process.join("ns").as_path()).expect("the process's namespace folder");
    std::os::unix::fs::symlink(namespace, process.join("ns").join("mnt"))
        .expect("the process's namespace");
    std::fs::create_dir_all(process.join("fd").as_path()).expect("the process's descriptors");
    std::fs::write(process.join("cgroup").as_path(), control_group)
        .expect("the process's control-group line");
    std::os::unix::fs::symlink(mount_point, process.join("cwd"))
        .expect("the process's working directory");
    std::os::unix::fs::symlink(Path::new("/"), process.join("root")).expect("the process's root");
    std::fs::write(process.join("maps").as_path(), "").expect("the process's mappings");
    return process;
}

/// What:
///  Every ancestor of this process written into a fixture table.
/// Why:
///  The act records the requester and walks its chain to the first process,
///  so a table the act reads must answer for this process and everything above
///  it;
///  the records are copied from this machine and the control reads no other
///  process's world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let pid = process.pid; while (true) { table.holding(record(pid)); if (pid === 1) break; pid = parent(pid); }
/// ```
fn copy_the_chain_into(table: &AProcessTable) {
    let mut number: i32 = std::process::id() as i32;
    let mut steps: usize = 0;
    while steps < 64 {
        let record: ProcessRecord = the_record_of(Path::new("/proc"), number);
        table.holding(
            record.pid,
            record.parent,
            record.group,
            record.session,
            record.started,
            record.command.text(),
        );
        if record.parent == number || number == 1 {
            return;
        }
        number = record.parent;
        steps += 1;
    }
    panic!("this process's chain of parents is longer than any real one");
}

/// One process record this machine answers.
fn the_record_of(
    proc_root: &Path,
    number: i32,
) -> ProcessRecord {
    return match read_process_record(proc_root, number) {
        ReadOutcome::Found(record) => record,
        _other => panic!("the record of {number} is one this machine answers"),
    };
}

///  The one child a control's `fork` answered,
///  held until it is reaped,
/// and ended on every path including a failed assertion.
struct OwnedDetachedChild {
    ///  The child's number,
    ///  which its group is named by too.
    number: libc::pid_t,
    /// Whether this guard already ended and reaped it.
    finished: std::cell::Cell<bool>,
}

impl OwnedDetachedChild {
    /// Own the child one detach answered.
    fn of(number: i32) -> OwnedDetachedChild {
        return OwnedDetachedChild {
            number,
            finished: std::cell::Cell::new(false),
        };
    }

    ///  Wait for the child,
    ///  bounded,
    ///  and answer its status.
    fn done(&self) -> i32 {
        assert!(
            !self.finished.replace(true),
            "the child {} was already ended and reaped by this control",
            self.number
        );
        let mut status: libc::c_int = 0;
        if wait_within(self.number, &mut status) == self.number {
            return libc::WEXITSTATUS(status);
        }
        // SAFETY: the number is this control's own fork's answer and names the group that child leads.
        let _sent: libc::c_int = unsafe { libc::killpg(self.number, libc::SIGKILL) };
        let mut after: libc::c_int = 0;
        let _reaped: libc::pid_t = wait_within(self.number, &mut after);
        panic!(
            "the control's own child {} outlasted {} seconds and was ended by this guard",
            self.number, THE_CONTROLS_DEADLINE_SECONDS
        );
    }
}

impl Drop for OwnedDetachedChild {
    fn drop(&mut self) {
        if self.finished.replace(true) {
            return;
        }
        // SAFETY: the number is this control's own fork's answer and its group is that child's.
        let _sent: libc::c_int = unsafe { libc::killpg(self.number, libc::SIGKILL) };
        let mut status: libc::c_int = 0;
        let _reaped: libc::pid_t = wait_within(self.number, &mut status);
    }
}

///  Wait for one child of this process to end,
///  bounded by the control's own deadline.
fn wait_within(
    child: libc::pid_t,
    status: &mut libc::c_int,
) -> libc::pid_t {
    let deadline: Instant = Instant::now() + Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS);
    loop {
        // SAFETY: the status word is this call's own and the number is one this control's own fork answered.
        let waited: libc::pid_t = unsafe { libc::waitpid(child, status, libc::WNOHANG) };
        if waited != 0 {
            return waited;
        }
        if Instant::now() >= deadline {
            return 0;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

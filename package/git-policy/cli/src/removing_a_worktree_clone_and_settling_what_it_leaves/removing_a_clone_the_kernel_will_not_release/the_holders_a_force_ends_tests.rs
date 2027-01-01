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

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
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
use crate::converting_the_main_checkout::single_owner_claim::plant_claim_for_tests;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::{
    parse_caller_property,
    parse_force_property,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    CALLER_PROPERTY,
    FORCE_PROPERTY,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::{
    TheForcedArmThisBuildHas,
    the_callers_property_read_under,
    the_force_property,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    OWN_CONTROL_GROUP_LINE,
    THE_LINE_LIMIT,
    the_path_the_line_prints,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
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
fn a_dataset_guid() -> crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid{
    return crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid::parse(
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
                crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces::home(
                    common,
                )
                .receipt_path(a_dataset_guid())
                .into_boxed_path(),
            ),
            lines: Box::leak(
                crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces::home(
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
///  This is the route the sixth decision gives and the released command did not reach:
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
    let text: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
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
///  so a table the act reads must answer for this process and everything above it;
///  the records are copied from this machine and the control reads no other process's world.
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

//region the two values one removal's intent travels with

/// The nonce every control's request carries,
/// which is 32 lowercase hexadecimal digits and nothing else.
const A_NONCE: &str = "0123456789abcdef0123456789abcdef";

/// The boot identifier the fixture's boot file holds,
/// built from its parts because no control reads this machine's boot identifier
/// and a made-up one is assembled here rather than written as one run of digits a scan reads as a machine's own.
const A_FIXTURES_BOOT: &[&str] = &["6f0f1a2b", "3c4d", "4e5f", "8a9b", "0c1d2e3f4a5b"];

/// The same identifier as the text the kernel prints,
/// which is the five parts joined by dashes.
fn the_fixtures_boot() -> String {
    return A_FIXTURES_BOOT.join("-");
}

/// The process number the fixture table holds as this request's recorded parent.
const THE_PARENT: i32 = 4241;
/// The caller's start time in the fixture table,
/// which stands for the reading of this test process's own record.
const THE_CALLERS_STARTED: u64 = 900;
/// The parent's start time in the fixture table.
const THE_PARENTS_STARTED: u64 = 899;

/// What:
///  The places one request's values are read from,
///  as a fixture's own:
///  a folder of process records,
///  and a file holding one boot identifier.
/// Why:
///  The identity read is the only thing here that touches a machine,
///  so a control states both places and no control reads this host's `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AFixtureWhere { root: string; table: string; boot: string; }
/// ```
struct AFixtureWhere {
    /// The fixture's own folder,
    /// which the control removes when it goes.
    root: PathBuf,
    /// The process table the identity read is pointed at.
    table: PathBuf,
    /// The file the boot identifier is read from.
    boot: PathBuf,
}

impl AFixtureWhere {
    /// What:
    ///  A fixture under one name,
    ///  holding this test process's own record and the one its record names as a parent.
    /// Why:
    ///  The value a release writes names the process that writes the intent,
    ///  so the fixture answers for this process's own number and for the parent the kernel recorded for it,
    ///  and a control asserts both against the value it read back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function under(name: string): AFixtureWhere { hold(table, process.pid, THE_PARENT, THE_CALLERS_STARTED); }
    /// ```
    fn under(name: &str) -> AFixtureWhere {
        let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
        let table: PathBuf = root.join("proc");
        std::fs::create_dir_all(table.as_path()).expect("the fixture's process table");
        hold(
            table.as_path(),
            this_process(),
            THE_PARENT,
            THE_CALLERS_STARTED,
        );
        hold(table.as_path(), THE_PARENT, 1, THE_PARENTS_STARTED);
        let boot: PathBuf = root.join("boot_id");
        std::fs::write(boot.as_path(), format!("{}\n", the_fixtures_boot()))
            .expect("the fixture's boot file");
        return AFixtureWhere {
            root,
            table,
            boot,
        };
    }

    /// A fixture whose table holds the parent alone,
    /// so the record of the process that would write the value has gone.
    fn without_the_caller(name: &str) -> AFixtureWhere {
        let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
        let table: PathBuf = root.join("proc");
        std::fs::create_dir_all(table.as_path()).expect("the fixture's process table");
        hold(table.as_path(), THE_PARENT, 1, THE_PARENTS_STARTED);
        let boot: PathBuf = root.join("boot_id");
        std::fs::write(boot.as_path(), format!("{}\n", the_fixtures_boot()))
            .expect("the fixture's boot file");
        return AFixtureWhere {
            root,
            table,
            boot,
        };
    }

    /// The caller's value this fixture answers under the control's nonce.
    fn the_callers_value(&self) -> Result<NvList, String> {
        return the_callers_property_read_under(A_NONCE, self.table.as_path(), self.boot.as_path());
    }
}

/// This test process's own number,
/// which is the number a caller's value names.
fn this_process() -> i32 {
    return i32::try_from(std::process::id()).expect("a process number fits an i32");
}

/// Write one process's record into a fixture table,
/// in the kernel's own `stat` shape of the four fields this reader looks at and the start time.
fn hold(
    table: &Path,
    pid: i32,
    parent: i32,
    started: u64,
) {
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("one process entry");
    let mut fields: Vec<String> = Vec::from([
        String::from("S"),
        parent.to_string(),
        pid.to_string(),
        pid.to_string(),
    ]);
    for _unused in 4..19 {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    std::fs::write(
        entry.join("stat"),
        format!("{pid} (a fixture) {}\n", fields.join(" ")),
    )
    .expect("the process's own record");
}

/// What:
///  The caller's value names this process and the parent the kernel recorded for it,
///  and carries the intent's own nonce and the boot the writing ran in.
/// Why:
///  The handler proves the number,
///  the start time and the recorded parent before it walks any chain,
///  so a value naming another process would have it prove the wrong one alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = parseCallerProperty(theCallersValue.get(CALLER_PROPERTY));
/// expect(identity.pid).toBe(process.pid); expect(identity.nonce).toBe(A_NONCE);
/// ```
#[test]
fn the_callers_value_names_this_process_and_the_parent_the_kernel_recorded() {
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-caller-property");
    let values: NvList = fixture
        .the_callers_value()
        .expect("the fixture's own records answer");
    assert_eq!(
        values.iter().count(),
        1,
        "the caller's value is one property"
    );
    let caller: String = String::from(values.get_str(CALLER_PROPERTY).expect("the caller's value"));
    let identity = parse_caller_property(caller.as_str()).expect("the caller's value reads back");
    let nonce: RequestNonce = RequestNonce::parse(A_NONCE).expect("the control's nonce");
    assert_eq!(
        identity.nonce, nonce,
        "the caller's value carries the intent's own nonce"
    );
    assert_eq!(identity.pid, this_process(), "it names this process");
    assert_eq!(
        identity.started, THE_CALLERS_STARTED,
        "it names that process's start time"
    );
    assert_eq!(
        identity.parent, THE_PARENT,
        "it names the parent the kernel recorded for it"
    );
    assert_eq!(
        identity.parent_started, THE_PARENTS_STARTED,
        "it names that parent's start time"
    );
    assert_eq!(
        identity.boot,
        the_fixtures_boot(),
        "it names the boot the writing ran in"
    );
    assert_eq!(
        values.get_str(FORCE_PROPERTY),
        None,
        "the caller's value carries no force word"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  The force property is the version word and the nonce alone,
///  under the name a handler reads it at.
/// Why:
///  The word says a force was given and carries nothing else,
///  so a handler that finds the three values agreeing knows they are one request's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theForceProperty(A_NONCE).get(FORCE_PROPERTY)).toBe(`v1:${A_NONCE}`);
/// ```
#[test]
fn the_force_value_is_the_version_word_and_the_nonce_alone() {
    let values: NvList = the_force_property(A_NONCE).expect("the control's nonce is the grammar's");
    assert_eq!(values.iter().count(), 1, "the force word is one property");
    let word: String = String::from(values.get_str(FORCE_PROPERTY).expect("the force word"));
    assert_eq!(
        word,
        format!("v1:{A_NONCE}"),
        "the force word is the version word and the nonce"
    );
    assert_eq!(
        parse_force_property(word.as_str()),
        Ok(RequestNonce::parse(A_NONCE).expect("the control's nonce")),
        "the force word reads back as the nonce it carries"
    );
    assert_eq!(
        values.get_str(CALLER_PROPERTY),
        None,
        "the force word carries no caller"
    );
}

/// What:
///  A caller whose own record has gone is a refusal,
///  and its sentence names the process and what the read found.
/// Why:
///  A value naming a process that has gone is worse than none:
///  the handler declines the force word and files `caller-gone`,
///  so a request whose identity cannot be read is a request to refuse rather than to send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => fixtureWithoutTheCaller.theCallersValue()).toThrow(/has gone/);
/// ```
#[test]
fn a_caller_whose_record_has_gone_is_refused_and_the_sentence_names_it() {
    let fixture: AFixtureWhere = AFixtureWhere::without_the_caller("values-the-intent-caller-gone");
    let said: String = fixture
        .the_callers_value()
        .expect_err("a caller no record answers for writes nothing");
    assert!(
        said.contains("has gone"),
        "the refusal names what the read found: {said}"
    );
    assert!(
        said.contains(&this_process().to_string()),
        "the refusal names the process it could not read: {said}"
    );
    assert!(
        said.contains("could not be written"),
        "the refusal says what the value could not do: {said}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  The boot identifier a caller's value carries is read from the file the caller names,
///  so a boot file that cannot be read refuses and the sentence names the file.
/// Why:
///  A handler on another boot declines a request whose numbers mean other processes there,
///  so a value written without the boot it ran in proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => theCallersPropertyReadUnder(A_NONCE, table, '/no/such/boot')).toThrow(/no-such-boot-file/);
/// ```
#[test]
fn a_boot_identifier_that_cannot_be_read_is_refused_and_the_sentence_names_the_file() {
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-no-boot");
    let missing: PathBuf = fixture.root.join("no-such-boot-file");
    let said: String =
        the_callers_property_read_under(A_NONCE, fixture.table.as_path(), missing.as_path())
            .expect_err("a boot identifier that cannot be read writes nothing");
    assert!(
        said.contains("boot identifier"),
        "the refusal names what could not be read: {said}"
    );
    assert!(
        said.contains("no-such-boot-file"),
        "the refusal names the file it read: {said}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  A nonce no intent could carry is refused by both values,
///  so no value is ever written under another request's nonce.
/// Why:
///  The handler compares the three nonces,
///  and a value it cannot read authorizes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => theForceProperty('not-a-nonce')).toThrow(/nonce/);
/// ```
#[test]
fn a_nonce_no_intent_could_carry_is_refused_by_both_values() {
    let said: String =
        the_force_property("not-a-nonce").expect_err("a nonce no intent could carry is refused");
    assert!(
        said.contains("nonce"),
        "the refusal names the nonce: {said}"
    );
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-bad-nonce");
    let refused: String = the_callers_property_read_under(
        "not-a-nonce",
        fixture.table.as_path(),
        fixture.boot.as_path(),
    )
    .expect_err("a nonce no intent could carry is refused");
    assert!(
        refused.contains("nonce"),
        "the refusal names the nonce: {refused}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

//! What:
//!  The controls of the act's own caller:
//!  a requester that has gone ends nothing,
//!  a request that names a kind the table refuses ends nothing,
//!  a holder no arm of this removal ends is refused before any child is made,
//!  and a caller record the kernel stops answering is refused in a sentence that names the state of the slot.
//! Why:
//!  The request's authority is the requester's own pin,
//!  so a command that went before the next signal stops the act,
//!  and a kind the table does not end by ending its blockers is refused whole rather than served in part.
//!  The halves of the never-end set that no arm ends are the one class of holder the child refuses
//!  before any signal,
//!  so the command makes that refusal itself and never forks for it
//!  (the release read's finding M4).
//!  Every holder is a child this control started
//!  (`spawn_owned`),
//!  or a record the control wrote in a fixture process table,
//!  so no control reads or signals a process it did not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = endHere(request, heroes, requesterWhoWent, false);
//! expect(holderAlive()).toBe(true);
//! ```

use super::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
    end_here,
    make_the_act_of_one_requester,
    refuse_the_holders_no_arm_ends,
};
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
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimRecord,
    decode,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::{
    FIRST_PROCESS_NUMBER,
    SparedBy,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusals_the_endings_make::the_act_that_could_not_end_every_holder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    NoGroupNamesThisCommand,
    NoUnitNamesThisCommand,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::{
    TheCommandOwnLine,
    the_command_own_line,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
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

/// The slot every control's sentence names.
const SLOT: &str = "fix-flaky-test";
/// The dataset every control's sentence names.
const DATASET: &str = "tank/wt/fix-flaky-test";

/// One holder's task a control started and owns.
fn a_holder_of_this_control() -> (Child, AHolderProvedEndable) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let pid: i32 = child.id() as i32;
    let started: u64 = match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the control's own child has a record"),
    };
    return (
        child,
        AHolderProvedEndable {
            kind: HolderKind::SessionTask,
            pid,
            started,
        },
    );
}

/// A rest of a removal a control states,
/// which finishes without acting.
pub struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the act.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// The act a control asks,
/// over a fixture folder.
fn the_act(common: &Path) -> TheActTheArmMakes<'_> {
    return TheActTheArmMakes {
        slot: SLOT,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: 7,
        holders: &[],
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
        detached: false,
        namespaces: &A_READ_THIS_MODULE_NEVER_ASKS,
        claim: TheClaimTheChildTakesOver {
            file: common.join("a-slot.claim.1"),
            prefix: OsStr::new("a-slot.claim").to_os_string(),
        },
        trace: TheForcedActsTrace {
            receipt: Box::leak(common.join("a-clone.forced-act-receipt").into_boxed_path()),
            lines: Box::leak(common.join("a-clone.forced-act-lines").into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// What:
///  A namespace read a control states,
///  which the controls of this file never ask.
/// Why:
///  The other controls of this file call `end_here` with holders they built themselves,
///  and the one test that drives the act through its own builder refuses before any namespace is read,
///  so this read must exist and is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { processes: [], holds: [], cgroupLine: '', locked: false };
/// ```
pub(crate) struct AReadThisModuleNeverAsks;

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks
    for AReadThisModuleNeverAsks
{
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds {
        return crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/ns/mnt"),
            answer: String::from("this file's controls never weigh a holder"),
        });
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Err(WhyTheTaskWasNotRead::Refused {
            at: String::from("/proc/4242/cgroup"),
            answer: String::from("this file's controls never weigh a holder"),
        });
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// One read a control hands the act.
pub(crate) static A_READ_THIS_MODULE_NEVER_ASKS: AReadThisModuleNeverAsks =
    AReadThisModuleNeverAsks;

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// An identity whose process number names the local `init`,
/// which the kernel answers for and which is no child of this control:
/// a requester the pin proves alive,
/// for a control whose subject is the table.
fn a_requester() -> CallerIdentity {
    let started: u64 = match read_process_record(Path::new("/proc"), 1) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the first process of this machine has a record"),
    };
    return CallerIdentity {
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce"),
        pid: 1,
        started,
        parent: 1,
        parent_started: started,
        boot: String::from("3f0a1b2c-4d5e-6f70-8192-a3b4c5d6e7f8"),
    };
}

/// What:
///  A requester the kernel no longer answers for stops the act before the next signal.
/// Why:
///  The authority lasts only while the process that asked lives,
///  and a request whose requester is gone ends nothing.
///  The holder is the control's own child,
///  so a signal that was sent would end it.
#[test]
fn a_requester_that_has_gone_stops_the_act_before_the_next_signal() {
    let common: PathBuf = fixture("the-act-requester-gone");
    let (mut holder, proved) = a_holder_of_this_control();
    let gone: CallerIdentity = CallerIdentity {
        nonce: a_requester().nonce,
        pid: 2147483646,
        started: 1,
        parent: 1,
        parent_started: 1,
        boot: a_requester().boot,
    };
    let refused = end_here(
        &the_act(common.as_path()),
        &[AHolderTheActWeighed {
            at: String::from("namespace mnt:[1] holds it at /srv/holder"),
            namespace: String::from("mnt:[1]"),
            mounts: Vec::new(),
            proved,
            command: String::from("sleep"),
            session: proved.pid,
            how: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
            protected: false,
            spared: None,
            spared_by_group: String::new(),
        }],
        &[],
        &gone,
        false,
    )
    .expect_err("a requester that has gone stops the act");
    assert!(
        refused
            .said
            .contains("had already unmounted the clone from `fix-flaky-test`"),
        "the sentence names the state the removal is in: {}",
        refused.said
    );
    assert!(
        refused.said.contains("no further signal was sent"),
        "the sentence says what the act stopped doing: {}",
        refused.said
    );
    assert!(
        !refused.said.contains("nothing else was changed"),
        "the sentence does not claim nothing else changed, which is false of a slot already \
         unmounted: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A holder that left on its own is no failure of the act,
///  and the line of a holder the act did end survives it.
/// Why:
///  A task whose number names no process when the act pins it holds nothing and owes no ending,
///  so a removal whose destroy could finish went on,
///  and the person still reads which holder the act ended
///  (the alpha.58 read's Finding 6).
#[test]
fn a_holder_that_left_on_its_own_is_named_as_having_left_and_the_ended_one_keeps_its_line() {
    let common: PathBuf = fixture("the-act-one-left-one-ended");
    let (mut ended, ended_proved) = a_holder_of_this_control();
    // What: a task of the control's own that is gone before the act is asked, so its pair names no process.
    // Why:  a gone holder is the one ending the act meets without a signal that could reach a process the
    //       control did not start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = aHolderOfThisControl(); gone.kill(); gone.wait();
    // ```
    let (mut gone, gone_proved) = a_holder_of_this_control();
    gone.kill().expect("the control ends its own child");
    // What: the child the control ended, reaped under the deadline this file gives a child of the act's own.
    // Why:  a bare `wait` with no bound is the wait the guard refuses (`every_test_wait_is_bounded_tests.rs`), and
    //       this bound is the one the file already keeps for a child it waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(gone, seconds(THE_CHILDS_DEADLINE_SECONDS));
    // ```
    let _reaped: std::process::ExitStatus =
        wait_within(gone, Duration::from_secs(THE_CHILDS_DEADLINE_SECONDS))
            .expect("the control reaps its own child");
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[
            AHolderTheActWeighed {
                at: String::from("namespace mnt:[4026532001] holds it at /srv/first"),
                namespace: String::from("mnt:[4026532001]"),
                mounts: vec![crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHeldMount {
                    mount_id: 1,
                    mount_point: PathBuf::from("/srv/first"),
                }],
                proved: ended_proved,
                command: String::from("sleep"),
                session: 1,
                how: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
                protected: false,
                spared: None,
                spared_by_group: String::new(),
            },
            AHolderTheActWeighed {
                at: String::from("namespace mnt:[4026532002] holds it at /srv/second"),
                namespace: String::from("mnt:[4026532002]"),
                mounts: vec![crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHeldMount {
                    mount_id: 2,
                    mount_point: PathBuf::from("/srv/second"),
                }],
                proved: gone_proved,
                command: String::from("sleep"),
                session: 1,
                how: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
                protected: false,
                spared: None,
                spared_by_group: String::new(),
            },
        ],
        &[],
        &a_requester(),
        false,
    )
    .expect("a holder that left on its own is no failure of the act");
    let lines: Vec<String> = match made {
        WhereTheActWasMade::InThisCommand {
            lines,
        } => lines,
        other => panic!("the act went on in this command, not {other:?}"),
    };
    assert!(
        lines.iter().any(|line| return line.contains("/srv/first")
            && line.contains("exited-after-the-ask")),
        "the report names the holder the act ended: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("/srv/second") && line.contains("gone")),
        "the report names the holder that had left on its own: {lines:?}"
    );
    assert!(
        ended_within(&mut ended),
        "the holder the control started was ended"
    );
}

/// What:
///  The sentence of an act that could not end every holder names each holder it ended,
///  each it could not,
///  and the state the removal is in.
/// Why:
///  "nothing else was changed" was false of a slot whose clone was already unmounted,
///  and whose plan already stood,
///  and a sentence that named no holder it ended left a person's lost work with no record
///  (the alpha.58 read's Findings 6 and 10).
///  The two lists are the act's own words about its own stage,
///  which is a value this control states and no program's output.
#[test]
fn the_sentence_of_a_partly_ended_act_names_what_went_and_what_stayed() {
    let common: PathBuf = fixture("the-act-partly-ended-sentence");
    let ended: Vec<String> = vec![String::from(
        "two forces were given, so this removal ended the holder namespace mnt:[4026532001] holds it at /srv/first (exited-after-the-ask)",
    )];
    let left: Vec<String> = vec![String::from(
        "the holder namespace mnt:[4026532002] holds it at /srv/second (survived)",
    )];
    let said: String = the_act_that_could_not_end_every_holder(
        &the_act(common.as_path()),
        ended.as_slice(),
        left.as_slice(),
        false,
    );
    for expected in [
        "It ended:\n",
        "/srv/first",
        "It did not end:\n",
        "/srv/second",
        "had already unmounted the clone from `fix-flaky-test` and written its destruction plan",
        "Every holder named as not ended still holds what it held",
        "restores none of the processes this act ended",
        "Ways forward:",
    ] {
        assert!(
            said.contains(expected),
            "the sentence says {expected:?}: {said}"
        );
    }
    assert!(
        !said.contains("nothing else was changed"),
        "the sentence claims nothing else changed, which is false of a slot already unmounted: {said}"
    );
}

/// What:
///  A request naming a kind the table refuses is refused whole.
/// Why:
///  A locked holder's task is another round's ending,
///  and the table gives `stop-the-accounts-own-unit-and-go-on`,
///  which is not the blockers' end,
///  so no signal is sent to any holder of the request.
#[test]
fn a_request_naming_a_kind_the_table_refuses_ends_nothing() {
    let common: PathBuf = fixture("the-act-kind-refused");
    let (mut holder, proved) = a_holder_of_this_control();
    let refused = end_here(
        &the_act(common.as_path()),
        &[AHolderTheActWeighed {
            at: String::from("namespace mnt:[1] holds it at /srv/holder"),
            namespace: String::from("mnt:[1]"),
            mounts: Vec::new(),
            proved: AHolderProvedEndable {
                kind: HolderKind::TasklessNamespace,
                ..proved
            },
            command: String::from("sleep"),
            session: 1,
            how: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
            protected: false,
            spared: None,
            spared_by_group: String::new(),
        }],
        &[],
        &a_requester(),
        false,
    )
    .expect_err("a kind the table does not end by ending blockers refuses the whole request");
    assert!(
        refused.said.contains("taskless-namespace"),
        "the sentence names the kind: {}",
        refused.said
    );
    assert!(
        refused
            .said
            .contains("nothing was sent to any holder of the request"),
        "the sentence says the request was refused whole: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// Wait for a child the control started,
/// bounded by the control's own deadline,
/// so a control that asserts on a gone child does not race this host.
fn ended_within(child: &mut Child) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if child.try_wait().expect("the child answers").is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return false;
}

//region the refusal of a holder no arm of this removal ends

/// The slot a refused act's sentence names,
/// which is the slot the arm is asked about.
const A_SLOT_NO_ARM_MAY_END: &str = "the-slot-no-arm-ends";

/// The namespace the holder no arm of this removal ends stands in.
const THE_NAMESPACE_NO_ARM_MAY_END: &str = "mnt:[4026532011]";

/// The namespace the holder this command may not end in place stands in.
const THE_NAMESPACE_THIS_COMMAND_MAY_NOT_END: &str = "mnt:[4026532012]";

/// The claim a control plants on the slot,
/// named under the prefix the child reads the generations with.
const THE_CLAIMS_PREFIX: &str = "a-slot.claim";

/// How long a control waits for a child the act forked to end.
const THE_CHILDS_DEADLINE_SECONDS: u64 = 30;

/// What:
///  One process record in the kernel's own field order,
///  which the act's own reader parses.
/// Why:
///  The act reads `/proc/<pid>/stat` under the root it is handed,
///  so a control states a record in that file's grammar and the release reader reads it,
///  which keeps the control on the production path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = `${pid} (${comm}) S ${parent} ${group} ${session} 0 -1 4194560 0 ... ${started} ...`;
/// ```
fn a_stated_record(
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
///  One fixture process table a control writes,
///  a folder per process number,
///  each holding the record the control states.
/// Why:
///  The act's record read,
///  the caller walk and the namespace read are all reads of this tree,
///  so a control states a holder without a process of this machine,
///  and no signal can reach one it did not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aStatedProcessTable(folder); table.holding(1, 0, 1, 1, 1, 'a fixture');
/// ```
struct AStatedProcessTable {
    /// The tree the reader is pointed at.
    root: PathBuf,
}

impl AStatedProcessTable {
    /// A table under one control's own folder.
    fn under(folder: &Path) -> AStatedProcessTable {
        let root: PathBuf = folder.join("proc");
        std::fs::create_dir_all(root.as_path()).expect("the control's process table");
        return AStatedProcessTable {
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
        let entry: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(
            entry.join("stat"),
            a_stated_record(pid, parent, group, session, started, comm),
        )
        .expect("the process's own record");
    }

    /// What:
    ///  One holder's task folder,
    ///  with every read the act makes of it:
    ///  the two namespace links the table is listed by,
    ///  the control-group line the set compares,
    ///  and a working directory under the clone.
    /// Why:
    ///  The act weighs the tasks of the namespace the scan named,
    ///  so a control states them rather than mounting a copy of the clone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const task = aTaskOfTheTable(table.root, 1, '/srv/clone', 'mnt:[4026532011]');
    /// ```
    fn a_task_of(
        &self,
        pid: i32,
        clone_at: &Path,
        namespace: &str,
    ) -> PathBuf {
        let process: PathBuf = self.root.join(pid.to_string());
        let thread: PathBuf = process.join("task").join(pid.to_string());
        std::fs::create_dir_all(thread.join("ns").as_path())
            .expect("the thread's namespace folder");
        std::os::unix::fs::symlink(namespace, thread.join("ns").join("mnt"))
            .expect("the thread's namespace");
        std::fs::create_dir_all(process.join("ns").as_path())
            .expect("the process's namespace folder");
        std::os::unix::fs::symlink(namespace, process.join("ns").join("mnt"))
            .expect("the process's namespace");
        std::fs::create_dir_all(process.join("fd").as_path()).expect("the process's descriptors");
        std::fs::write(process.join("cgroup").as_path(), "0::/a-fixture-group\n")
            .expect("the process's control-group line");
        std::os::unix::fs::symlink(clone_at, process.join("cwd"))
            .expect("the process's working directory");
        std::os::unix::fs::symlink(Path::new("/"), process.join("root"))
            .expect("the process's root");
        std::fs::write(process.join("maps").as_path(), "").expect("the process's mappings");
        return process;
    }
}

/// One process record this machine answers,
/// read through the release reader.
fn the_live_record(number: i32) -> ProcessRecord {
    return match read_process_record(Path::new("/proc"), number) {
        ReadOutcome::Found(record) => record,
        other => panic!("this machine's record of {number} is {other:?}"),
    };
}

/// What:
///  One holder namespace the scan named,
///  with the one task the control wrote for it.
/// Why:
///  The scan names a namespace and one task of it,
///  and the act weighs every task the namespace read answers,
///  so the two values are the whole of what a control states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = { at, namespace, mounts: [{ mountId: 41, mountPoint }], task };
/// ```
fn a_holder_namespace(
    table: &AStatedProcessTable,
    pid: i32,
    clone_at: &Path,
    namespace: &str,
) -> AHolderTheScanNamed {
    return AHolderTheScanNamed {
        at: format!("namespace {namespace} holds it at the control's own folder"),
        namespace: String::from(namespace),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: clone_at.to_path_buf(),
        }],
        task: table.a_task_of(pid, clone_at, namespace),
    };
}

/// What:
///  The act the arm is asked to make,
///  over the control's own process table and its own claim.
/// Why:
///  The arm's own builder is the door a command reaches the act by,
///  so a control that drives it holds the whole path rather than the act's function alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { slot, dataset, commonDir, datasetGuid, planPath, holders, reread, rest, recordsRoot, claim, trace };
/// ```
fn the_request_the_arm_is_asked<'a>(
    common: &'a Path,
    records_root: &'a Path,
    holders: &'a [AHolderTheScanNamed],
) -> TheActToMake<'a> {
    return TheActToMake {
        slot: A_SLOT_NO_ARM_MAY_END,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: 7,
        plan_path: common.join("a-plan"),
        holders,
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root,
        claim: TheClaimTheChildTakesOver {
            file: common.join(format!("{THE_CLAIMS_PREFIX}.1")),
            prefix: OsStr::new(THE_CLAIMS_PREFIX).to_os_string(),
        },
        trace: TheForcedActsTrace {
            receipt: Box::leak(common.join("a-clone.forced-act-receipt").into_boxed_path()),
            lines: Box::leak(common.join("a-clone.forced-act-lines").into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// What:
///  The process id the claim a control planted names,
///  read back through the grammar a second command reads it with.
/// Why:
///  The child takes the claim over before it says its own session,
///  so a claim that still names the command is the one proof,
///  on every path,
///  that no child ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = decode(readFile(`${folder}/a-slot.claim.1`));
/// return record.kind === 'owned' ? record.pid : undefined;
/// ```
fn the_claim_s_owner(folder: &Path) -> Option<i64> {
    let text: String = std::fs::read_to_string(folder.join(format!("{THE_CLAIMS_PREFIX}.1")))
        .expect("the claim file a control planted");
    return match decode(text.as_str()) {
        Some(ClaimRecord::Owned {
            pid,
            ..
        }) => Some(pid),
        _other => None,
    };
}

/// What:
///  End and reap one child the act forked,
///  bounded by the control's own deadline,
///  so a red run of this control leaves no process behind.
/// Why:
///  A control that asserts the act refuses never sees a child,
///  and the run that shows the control failing is the one where the act forked:
///  that child is the control's to end on every path,
///  and only the number the act answered names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killpg(number, SIGKILL); waitpid(number, WNOHANG) until it answers or the deadline ends;
/// ```
fn end_the_child_the_act_forked(number: i32) {
    // SAFETY: the number is the one this control's own act answered, and its group is that child's.
    let _ended: libc::c_int = unsafe { libc::killpg(number, libc::SIGKILL) };
    let deadline: Instant = Instant::now() + Duration::from_secs(THE_CHILDS_DEADLINE_SECONDS);
    while Instant::now() < deadline {
        let mut status: libc::c_int = 0;
        // SAFETY: the status word is this call's own and the number is the act's own answer.
        let waited: libc::pid_t = unsafe { libc::waitpid(number, &mut status, libc::WNOHANG) };
        if waited != 0 {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the child {number} the act forked outlasted the control's own deadline");
}

/// What:
///  A process this command may not end in place,
///  started by the control and owned by it,
///  leading a session of its own.
/// Why:
///  A holder of the command's own session is the first reason the act hands a removal on,
///  so the control needs one such holder to make the act fork at all,
///  and it may not put itself in the holder's group:
///  a child in its own session is one the act reaches through the recorded session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnOwned(new Command('sleep').arg('120').preExec(setsid));
/// ```
fn a_holder_this_command_may_not_end() -> (Child, ProcessRecord) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    // SAFETY: `setsid` takes no argument and touches no memory of this process.
    unsafe {
        command.pre_exec(|| {
            let _made: libc::pid_t = libc::setsid();
            return Ok(());
        });
    }
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let record: ProcessRecord = the_live_record(child.id() as i32);
    return (child, record);
}

/// What:
///  A holder no force count ends is refused by the command before any child of its own is made.
/// Why:
///  The act hands a removal on when one holder is a process this command may not end in place,
///  and it reaches that decision with a list that also holds a process no arm of this removal ends.
///  Today the command forks,
///  prints the hand-over line,
///  and leaves a child that refuses the second holder and ends nothing,
///  so the person reads a line that promises the child will end the holders and a refusal only at a later command
///  (the release read's finding M4).
///  The command refuses instead,
///  in a sentence that names the holder,
///  and it starts no child:
///  the answer is a refusal and not a hand-over,
///  and the claim the command holds still names the command.
///  The first holder is a child this control started in a session of its own,
///  and the second is the machine's first process,
///  which the never-end set spares by its number on every machine,
///  so the control asserts the same facts wherever it runs.
#[test]
fn a_holder_no_arm_ends_is_refused_before_the_act_makes_a_child() {
    let common: PathBuf = fixture("the-act-refused-before-its-child");
    let (mut route_holder, route_record) = a_holder_this_command_may_not_end();
    let mine: ProcessRecord = the_live_record(std::process::id() as i32);
    let table: AStatedProcessTable = AStatedProcessTable::under(common.as_path());
    // What: the control's own record, whose session is the route holder's number, and the first process's record.
    // Why:  the recorded session is one of the two sets the command may not end in place, so the act asks for a child
    //  for that holder; and the child's request reads its own parent's record, which is the first process here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.holding(own.pid, 1, own.group, route.pid, own.started, 'a fixture');
    // table.holding(1, 0, 1, 1, 1, 'a fixture');
    // ```
    table.holding(
        mine.pid,
        1,
        mine.group,
        route_record.pid,
        mine.started,
        "a fixture",
    );
    table.holding(FIRST_PROCESS_NUMBER, 0, 1, 1, 1, "a fixture");
    table.holding(
        route_record.pid,
        1,
        route_record.pid,
        route_record.pid,
        route_record.started,
        "sleep",
    );
    let clone_at: PathBuf = common.join("the-clone");
    std::fs::create_dir_all(clone_at.as_path()).expect("the clone's own folder");
    let holders: Vec<AHolderTheScanNamed> = vec![
        a_holder_namespace(
            &table,
            route_record.pid,
            clone_at.as_path(),
            THE_NAMESPACE_THIS_COMMAND_MAY_NOT_END,
        ),
        a_holder_namespace(
            &table,
            FIRST_PROCESS_NUMBER,
            clone_at.as_path(),
            THE_NAMESPACE_NO_ARM_MAY_END,
        ),
    ];
    plant_claim_for_tests(
        common.as_path(),
        OsStr::new(THE_CLAIMS_PREFIX),
        1,
        i64::from(std::process::id()),
        "linux:42",
    );
    let request: TheActToMake<'_> =
        the_request_the_arm_is_asked(common.as_path(), table.root.as_path(), holders.as_slice());
    // What: the answer the arm gives and, where it forked, the child's number, which the control ends at once.
    // Why:  a control that asserts a refusal must not leave the child a red run forked, and the number the answer
    //  carries is the only thing that names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = arm.beforeTheRemovalActs(request);
    // if (made.kind === 'in-a-child-of-its-own-session') endTheChild(made.number);
    // ```
    let made: WhereTheActWasMade = TheForcedArmThisBuildHas.before_the_removal_acts(&request);
    let said: String = match made {
        WhereTheActWasMade::Refused {
            said,
        } => said,
        other => {
            if let WhereTheActWasMade::InAChildOfItsOwnSession {
                number,
                ..
            } = &other
            {
                end_the_child_the_act_forked(*number);
            }
            panic!(
                "a holder no force count ends is refused before this command makes a child, and the act answered \
                 {other:?}"
            );
        }
    };
    for expected in [
        "first process of the machine",
        "no force count ends it",
        "holds the clone at",
        "through its working directory",
        "this removal cannot end that process, so nothing was ended",
        "Nothing was destroyed, and the clone has left its slot",
        "had already unmounted it from 'the-slot-no-arm-ends' and written its destruction plan",
        "cancel-worktree-removal",
    ] {
        assert!(
            said.contains(expected),
            "the refusal says {expected:?}: {said}"
        );
    }
    assert!(
        said.contains(format!("process {FIRST_PROCESS_NUMBER} (").as_str()),
        "the refusal names the holder it refuses: {said}"
    );
    assert!(
        said.contains(THE_NAMESPACE_NO_ARM_MAY_END),
        "the refusal names the namespace the holder stood in: {said}"
    );
    assert!(
        !said.contains("child of its own session"),
        "the command refused rather than printing the hand-over line: {said}"
    );
    assert_eq!(
        the_claim_s_owner(common.as_path()),
        Some(i64::from(std::process::id())),
        "the claim the command holds still names the command, so no child took it over"
    );
    assert!(
        route_holder
            .try_wait()
            .expect("the holder answers")
            .is_none(),
        "nothing signalled the holder this command may not end in place"
    );
}

/// What:
///  The halves of the never-end set that no arm of this removal ends are refused,
///  and the halves a route ends are left to the act's own order.
/// Why:
///  The refusal is one rule over the half the weighing already answered,
///  so a rule that refused the requester's own unit would take a holder the detached child ends
///  and stop a removal that would have finished.
///  Each row is a value this control states and no program's output,
///  except its sentence,
///  which the release builds.
#[test]
fn the_halves_no_arm_ends_are_refused_and_the_halves_a_route_ends_are_left_alone() {
    let mut weighed: Vec<AHolderTheActWeighed> = vec![a_stated_holder(None, "")];
    assert_eq!(
        refuse_the_holders_no_arm_ends(
            A_SLOT_NO_ARM_MAY_END,
            &weighed,
            WhatTheRemovalHasChanged::NothingYet
        ),
        None,
        "a holder no half of the set spares is no refusal of this rule"
    );
    weighed = vec![a_stated_holder(
        Some(SparedBy::RequesterUnit),
        "run-1.scope",
    )];
    assert_eq!(
        refuse_the_holders_no_arm_ends(
            A_SLOT_NO_ARM_MAY_END,
            &weighed,
            WhatTheRemovalHasChanged::NothingYet
        ),
        None,
        "the requester's own unit is the half the detached child ends, so it is no refusal here"
    );
    for (half, reason) in [
        (SparedBy::Caller, "that process is a task of the unit"),
        (SparedBy::AboveTheRequesterUnit, "no force count ends it"),
        (
            SparedBy::TheFirstProcess,
            "the first process of the machine",
        ),
    ] {
        weighed = vec![
            a_stated_holder(None, ""),
            a_stated_holder(Some(half), "run-1.scope"),
        ];
        let refused = refuse_the_holders_no_arm_ends(
            A_SLOT_NO_ARM_MAY_END,
            &weighed,
            WhatTheRemovalHasChanged::NothingYet,
        )
        .expect("a half no arm of this removal ends refuses the act");
        assert!(
            refused.said.contains(reason),
            "the refusal of {half:?} says {reason:?}: {}",
            refused.said
        );
        assert!(
            refused
                .said
                .contains("Nothing was changed and nothing was ended"),
            "the refusal of {half:?} names the state its caller stated: {}",
            refused.said
        );
    }
}

/// What:
///  Whether one holder spares a half of the never-end set,
///  as the weighing would have answered it.
/// Why:
///  The rule reads the weighing's own field and nothing else,
///  so a control states the field and the group the sentence names,
///  and no control-group read of the machine decides what it proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { at, namespace, mounts: [], proved, command: 'sleep', session: 1, how: WorkingDirectory, protected: false, spared, sparedByGroup }
/// ```
fn a_stated_holder(
    spared: Option<SparedBy>,
    spared_by_group: &str,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: String::from("namespace mnt:[1] holds it at /srv/clone"),
        namespace: String::from("mnt:[4026532001]"),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: PathBuf::from("/srv/clone"),
        }],
        proved: AHolderProvedEndable {
            kind: HolderKind::SessionTask,
            pid: 4242,
            started: 900,
        },
        command: String::from("sleep"),
        session: 1,
        how: HowItHolds::WorkingDirectory,
        protected: false,
        spared,
        spared_by_group: String::from(spared_by_group),
    };
}

//endregion

//region the sentence of a caller record the act could not read

/// How many reads of the command's own record the act makes through its own reader before its caller read,
/// which is one:
/// the walk reads the caller once to compare it with the request's recorded identity,
/// and a caller whose parent is the first process needs no step after that.
/// Why:
///  A control states the record the walk needs and the kernel's silence for every read after it,
///  so the act reaches the refusal of its own caller read rather than the walk's.
///  The number is stated rather than counted at run time,
///  so a walk that reads one more time makes this control fail and say why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_READS_BEFORE_THE_CALLER_READ = 1;
/// ```
const THE_READS_BEFORE_THE_CALLER_READ: usize = 1;

/// What:
///  A caller record the kernel stops answering is refused in a sentence that names the state of the slot.
/// Why:
///  This is the act's own read of the command's record,
///  which is the last of the reads the act makes before the weighing,
///  and it was the one refusal of this file that named neither the clone's slot nor the plan that stands
///  nor a way forward
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M2).
///  The act is asked through its own builder,
///  which is the door both the command and its child reach it by,
///  and its reader is stated because the kernel answers no record of this account by refusing one.
///  No holder is read and none is signalled:
///  the act refuses before the weighing asks for a namespace's tasks.
#[test]
fn a_caller_record_the_kernel_stops_answering_is_refused_with_the_state_of_the_slot() {
    let common: PathBuf = fixture("the-act-caller-record-unreadable");
    let mine: ProcessRecord = the_live_record(std::process::id() as i32);
    let table: AStatedProcessTable = AStatedProcessTable::under(common.as_path());
    // What: the command's own record, whose parent is the first process, and the first process's own.
    // Why:  the request's recorded identity, the walk's first read and the recorded parent are all this table,
    //  so the one read the reader refuses is the act's caller read and no other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.holding(own.pid, 1, own.group, own.session, own.started, 'a fixture');
    // table.holding(1, 0, 1, 1, 1, 'a fixture');
    // ```
    table.holding(
        mine.pid,
        1,
        mine.group,
        mine.session,
        mine.started,
        "a fixture",
    );
    table.holding(FIRST_PROCESS_NUMBER, 0, 1, 1, 1, "a fixture");
    std::fs::write(
        table
            .root
            .join(FIRST_PROCESS_NUMBER.to_string())
            .join("cgroup"),
        "0::/a-fixture-group\n",
    )
    .expect("the first process's own control-group line");
    // What: how many times the act has read the command's own record through its reader.
    // Why:  the refusal is of a read that comes after the walk's,
    //  and the same number and start time answer both, so only the count tells them apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads = { count: 0 };
    // ```
    let reads: std::cell::Cell<usize> = std::cell::Cell::new(0);
    // What: a reader that answers the machine's own record until its caller read, and then answers "gone".
    // Why:  the kernel refuses no record of this account at rest,
    //  so the silence after the walk is the reader's here and the release's parser reads every other record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid) => { if (pid !== mine.pid) return readProcessRecord(table.root, pid);
    //   reads.count += 1; if (reads.count > THE_READS_BEFORE_THE_CALLER_READ) return { gone: true };
    //   return readProcessRecord(table.root, pid); };
    // ```
    let read = |pid: i32| {
        if pid != mine.pid {
            return read_process_record(table.root.as_path(), pid);
        }
        let already: usize = reads.get();
        reads.set(already + 1);
        if already >= THE_READS_BEFORE_THE_CALLER_READ {
            return ReadOutcome::Gone;
        }
        return read_process_record(table.root.as_path(), pid);
    };
    let request: TheActTheArmMakes<'_> = TheActTheArmMakes {
        records_root: table.root.as_path(),
        ..the_act(common.as_path())
    };
    let refused = make_the_act_of_one_requester(&request, read, the_command_own_line())
        .expect_err("a caller record the kernel stops answering refuses the act");
    for part in [
        "the processes a removal never ends could not be proved",
        "nothing was ended",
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
    assert!(
        reads.get() > THE_READS_BEFORE_THE_CALLER_READ,
        "the act read the command's own record past the walk, which is the read this control refuses: {}",
        reads.get()
    );
}

//endregion

//region a command whose own control-group line could not be read

/// What:
///  A holder namespace of the control's own,
///  stating the one task the control wrote,
///  and the control group that task's line prints.
/// Why:
///  The weighing asks a namespace read for its tasks,
///  and for each task's control-group line,
///  and only a mount of a fixture makes a task hold the clone;
///  a control states the read instead,
///  and the line is the fact this control's subject turns on:
///  a holder standing in the account's manager's own group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedHolderNamespace { constructor(readonly tasks, readonly line) {} theControlGroupLineOf() { return this.line; } }
/// ```
struct AStatedHolderNamespace {
    /// The tasks of the namespace,
    /// as `/proc` keeps them.
    tasks: Vec<PathBuf>,
    /// The control-group line each task's own file prints.
    line: String,
}

impl AHolderNamespacesTasks for AStatedHolderNamespace {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(self.tasks.clone());
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::Holds(HowItHolds::WorkingDirectory);
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from(THE_NAMESPACE_IN_THE_MANAGERS_OWN_GROUP));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(format!("0::{}\n", self.line));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// The namespace this control's one holder stands in.
const THE_NAMESPACE_IN_THE_MANAGERS_OWN_GROUP: &str = "mnt:[4026532013]";

/// What:
///  The control group the account's own user manager's processes stand in.
/// Why:
///  It is the group a removal must never end a holder of,
///  and it is a sibling of a session scope rather than a group below it,
///  so only the above-the-unit half of the never-end set spares it.
///  Copied from `the_never_end_set_tests.rs`,
///  which read it on this machine on 2026-11-29.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MANAGERS_OWN_SCOPE = '/user.slice/user-1000.slice/user@1000.service/init.scope';
/// ```
const THE_MANAGERS_OWN_SCOPE: &str = "/user.slice/user-1000.slice/user@1000.service/init.scope";

/// What:
///  A command no service manager started,
///  whose own control-group line could not be read,
///  refuses the whole act before it weighs a holder or signals anything.
/// Why:
///  The set's own-group half and its above-the-unit half are measured from that path,
///  and the holder here stands in the account's manager's own group,
///  which is a process no force count ends
///  (issue 6816,
///  and the answer under "Four Low findings of the forced removal").
///  Red on the tree before the mend,
///  where the read failed open,
///  the holder was no half of any set,
///  and the act went on to end it.
///  The command's own line is stated,
///  because the kernel answers this account's own file one way.
#[test]
fn a_command_whose_own_group_was_not_read_is_refused_before_any_signal_after_the_plan() {
    let common: PathBuf = fixture("the-act-own-group-unread");
    let (mut holder, proved) = a_holder_of_this_control();
    let mine: ProcessRecord = the_live_record(std::process::id() as i32);
    let table: AStatedProcessTable = AStatedProcessTable::under(common.as_path());
    table.holding(
        mine.pid,
        1,
        mine.group,
        mine.session,
        mine.started,
        "a fixture",
    );
    table.holding(FIRST_PROCESS_NUMBER, 0, 1, 1, 1, "a fixture");
    std::fs::write(
        table
            .root
            .join(FIRST_PROCESS_NUMBER.to_string())
            .join("cgroup"),
        "0::/a-fixture-group\n",
    )
    .expect("the first process's own control-group line");
    // What: the holder's own record, in the table the act reads, with the start time the kernel gave it.
    // Why:  the weighing asks a task's record before it asks what the task holds, and a number the table does not hold
    //  is a task the act could not weigh rather than a holder it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.holding(holder.pid, 1, holder.pid, holder.pid, holder.started, 'sleep');
    // ```
    table.holding(
        proved.pid,
        1,
        proved.pid,
        proved.pid,
        proved.started,
        "sleep",
    );
    let clone_at: PathBuf = common.join("the-clone");
    std::fs::create_dir_all(clone_at.as_path()).expect("the clone's own folder");
    let holders: Vec<AHolderTheScanNamed> = vec![a_holder_namespace(
        &table,
        proved.pid,
        clone_at.as_path(),
        THE_NAMESPACE_IN_THE_MANAGERS_OWN_GROUP,
    )];
    let namespaces: AStatedHolderNamespace = AStatedHolderNamespace {
        tasks: vec![table.root.join(proved.pid.to_string())],
        line: String::from(THE_MANAGERS_OWN_SCOPE),
    };
    let request: TheActTheArmMakes<'_> = TheActTheArmMakes {
        holders: holders.as_slice(),
        records_root: table.root.as_path(),
        namespaces: &namespaces,
        ..the_act(common.as_path())
    };
    let read = |pid: i32| return read_process_record(table.root.as_path(), pid);
    let line: TheCommandOwnLine = TheCommandOwnLine {
        unit: Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("claude-code-bash"),
        }),
        own_group: Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead {
            said: String::from("Permission denied (os error 13)"),
        }),
    };
    let refused = make_the_act_of_one_requester(&request, read, line)
        .expect_err("a command whose own group could not be read refuses the act");
    for part in [
        "this command's own control-group line could not be read",
        "`/proc/self/cgroup` could not be read (Permission denied (os error 13))",
        "cannot tell which of the holders it must never end",
        "Nothing was destroyed, and the clone has left its slot",
        "had already unmounted it from 'fix-flaky-test'",
        "cancel-worktree-removal -- fix-flaky-test",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder in the account's manager's own group"
    );
}

//endregion

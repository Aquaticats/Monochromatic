//! What:
//!  The controls of the act's own caller:
//!  a requester that has gone ends nothing,
//!  and a request that names a kind the table refuses ends nothing.
//! Why:
//!  The request's authority is the requester's own pin,
//!  so a command that went before the next signal stops the act,
//!  and a kind the table does not end by ending its blockers is refused whole
//!  rather than served in part.
//!  Every holder is a child this control started
//!  (`spawn_owned`),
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
};
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::test_support::{
    fixture,
    spawn_owned,
};
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::the_act_that_could_not_end_every_holder;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use std::ffi::OsStr;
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
        blind: &[],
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
///  The blind read refuses the act before any namespace is read,
///  and the other controls of this file call `end_here` with holders they
///  built themselves, so this read must exist and is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { processes: [], holds: [], cgroupLine: '', locked: false };
/// ```
pub(crate) struct AReadThisModuleNeverAsks;

impl crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks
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
    ) -> crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::TaskHolds {
        return crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from("this file's controls never weigh a holder"));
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
            how: crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
            protected: false,
            spared: None,
            spared_by_group: String::new(),
        }],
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
    let _reaped: std::process::ExitStatus = gone.wait().expect("the control reaps its own child");
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[
            AHolderTheActWeighed {
                at: String::from("namespace mnt:[4026532001] holds it at /srv/first"),
                namespace: String::from("mnt:[4026532001]"),
                mounts: vec![crate::foundation::the_holders_a_forced_removal_hands_over::AHeldMount {
                    mount_id: 1,
                    mount_point: PathBuf::from("/srv/first"),
                }],
                proved: ended_proved,
                command: String::from("sleep"),
                session: 1,
                how: crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
                protected: false,
                spared: None,
                spared_by_group: String::new(),
            },
            AHolderTheActWeighed {
                at: String::from("namespace mnt:[4026532002] holds it at /srv/second"),
                namespace: String::from("mnt:[4026532002]"),
                mounts: vec![crate::foundation::the_holders_a_forced_removal_hands_over::AHeldMount {
                    mount_id: 2,
                    mount_point: PathBuf::from("/srv/second"),
                }],
                proved: gone_proved,
                command: String::from("sleep"),
                session: 1,
                how: crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
                protected: false,
                spared: None,
                spared_by_group: String::new(),
            },
        ],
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
            how: crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds::WorkingDirectory,
            protected: false,
            spared: None,
            spared_by_group: String::new(),
        }],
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

/// What:
///  A scan that could not read a namespace it meant to refuses the act.
/// Why:
///  The act does not know what stands,
///  so force has nothing to pass and nothing may be ended;
///  the released command reached no such refusal at all.
#[test]
fn a_blind_read_refuses_the_act_before_any_signal() {
    let common: PathBuf = fixture("the-act-blind-read");
    let blind: Vec<String> = vec![String::from(
        "table-unreadable in mnt:[4026532001] through /proc/11/task/11: Permission denied",
    )];
    let mut act: TheActTheArmMakes<'_> = the_act(common.as_path());
    act.blind = blind.as_slice();
    let refused =
        super::make_the_act(&act).expect_err("a blind read refuses the act before any signal");
    for part in [
        "could not read every namespace it meant to",
        "table-unreadable in mnt:[4026532001]",
        "nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
}

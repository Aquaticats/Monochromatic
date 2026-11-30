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

/// A rest of a removal a control states, which finishes without acting.
pub struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the act.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// The act a control asks, over a fixture folder.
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

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// An identity whose process number names the local `init`,
/// which the kernel answers for and which is no child of this control:
/// a requester the pin proves alive, for a control whose subject is the table.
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
///  The holder is the control's own child, so a signal that was sent would end it.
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
            at: "namespace mnt:[1] holds it at /srv/holder",
            proved,
            protected: false,
        }],
        &gone,
        false,
    )
    .expect_err("a requester that has gone stops the act");
    assert!(
        refused
            .said
            .contains("went before the act ended its holders"),
        "the sentence says the requester went: {}",
        refused.said
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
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
            at: "namespace mnt:[1] holds it at /srv/holder",
            proved: AHolderProvedEndable {
                kind: HolderKind::TasklessNamespace,
                ..proved
            },
            protected: false,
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

/// Wait for a child the control started, bounded by the control's own deadline,
/// so a control that asserts on a gone child does not race this host.
#[allow(dead_code)]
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

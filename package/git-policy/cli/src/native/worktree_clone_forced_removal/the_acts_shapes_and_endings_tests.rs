//! What:
//!  The controls of the signal stage the act ends its weighed holders through:
//!  a requester that has gone ends nothing,
//!  a kind the table does not end is refused whole,
//!  a holder the never-end set spared refuses the act,
//!  a holder that went on its own does not stop the removal,
//!  and the two lines each ending leaves name the process and its command.
//! Why:
//!  These are the answers a person's command prints,
//!  so each is held here over children this control started
//!  (`spawn_owned`),
//!  and no control signals a process it did not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = endHere(request, weighed, requester, false);
//! expect(made.lines[0]).toContain('ended process 4242 (sleep)');
//! ```

use super::end_here;
/// What:
///  The sentence this folder's controls read the second half of,
///  which the folder's own file defines and hands its `tests` module as a child sees a parent's item.
/// Why:
///  The control that tries an awkward slot needs the function itself, not a copy of its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theActThatCouldNotEndEveryHolder } from './the_acts_shapes_and_endings.js';
/// ```
use super::the_act_that_could_not_end_every_holder;
use super::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::process::child_waited_for_within_a_ceiling::wait_within;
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
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
};
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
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

/// The namespace every control's holder stands in.
const A_HOLDER_NAMESPACE: &str = "mnt:[4026532011]";

/// The mount point every control's holder keeps the clone at.
const A_MOUNT_POINT: &str = "/srv/holder";

/// The longest a control waits for its own child.
const THE_CONTROLS_DEADLINE_SECONDS: u64 = 30;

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

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// What:
///  A namespace read a control states,
///  which this module's subject never asks.
/// Why:
///  `end_here` ends what the weighing named,
///  so the read it was given must exist and is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { tasks: [], holds: [], cgroupLine: '', locked: false };
/// ```
struct AReadThisModuleNeverAsks;

impl AHolderNamespacesTasks for AReadThisModuleNeverAsks {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Err(String::from(
            "this module's subject ends what the weighing named",
        ));
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from(
            "this module's subject ends what the weighing named",
        ));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from(
            "this module's subject ends what the weighing named",
        ));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// One read a control hands the act.
static A_READ: AReadThisModuleNeverAsks = AReadThisModuleNeverAsks;

/// The act a control asks,
/// over a fixture folder.
fn the_act(common: &Path) -> TheActTheArmMakes<'_> {
    return the_act_for(common, SLOT);
}

/// What:
///  The act a control asks,
///  over a fixture folder and the slot a control hands it.
/// Why:
///  One sentence of this folder prints the slot inside two commands,
///  so a control that tries an awkward value has to build the act from that value,
///  and the rest of the act is the same in every arm.
///  The lifetime is the slot's own,
///  because the act borrows the slot rather than copying it,
///  which is what the release's own request does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theActFor = (common: string, slot: string): TheActTheArmMakes => ({ slot, dataset: DATASET, commonDir: common, ... });
/// ```
fn the_act_for<'a>(
    common: &'a Path,
    slot: &'a str,
) -> TheActTheArmMakes<'a> {
    return TheActTheArmMakes {
        slot,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: 7,
        holders: &[],
        blind: &[],
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
        namespaces: &A_READ,
        detached: false,
        claim: TheClaimTheChildTakesOver {
            file: common.join("a-slot.claim.1"),
            prefix: std::ffi::OsString::from("a-slot.claim"),
        },
        trace: TheForcedActsTrace {
            receipt: Box::leak(common.join("a-receipt").into_boxed_path()),
            lines: Box::leak(common.join("a-lines").into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// One holder this control started and owns.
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

/// One weighed holder of this control's own child.
fn weighed(
    proved: AHolderProvedEndable,
    command: &str,
) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: format!("namespace {A_HOLDER_NAMESPACE} holds it at {A_MOUNT_POINT}"),
        namespace: String::from(A_HOLDER_NAMESPACE),
        mounts: vec![AHeldMount {
            mount_id: 41,
            mount_point: PathBuf::from(A_MOUNT_POINT),
        }],
        proved,
        command: String::from(command),
        session: proved.pid,
        how: HowItHolds::WorkingDirectory,
        protected: false,
        spared: None,
        spared_by_group: String::from("run-1.scope"),
    };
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

/// Wait for a child the control started,
/// bounded by the control's own deadline,
/// so a control that asserts on a gone child does not race this host.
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
///  A requester the kernel no longer answers for stops the act before the next signal.
/// Why:
///  The authority lasts only while the process that asked lives,
///  and a request whose requester is gone ends nothing.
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
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[weighed(proved, "sleep")],
        &gone,
        false,
    )
    .expect_err("a requester that has gone stops the act");
    assert!(
        refused
            .said
            .contains("went before the act had ended every holder"),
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
///  A taskless namespace has no task to signal,
///  and the table gives it an ending that is not the blockers' end,
///  so no signal is sent to any holder of the request.
#[test]
fn a_request_naming_a_kind_the_table_refuses_ends_nothing() {
    let common: PathBuf = fixture("the-act-kind-refused");
    let (mut holder, proved) = a_holder_of_this_control();
    let refused: AHolderItCannotEnd = end_here(
        &the_act(common.as_path()),
        &[weighed(
            AHolderProvedEndable {
                kind: HolderKind::TasklessNamespace,
                ..proved
            },
            "sleep",
        )],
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

/// What:
///  A holder the never-end set spared refuses the whole act,
///  and the sentence names the process and the half.
/// Why:
///  The design says a holder in the set refuses the removal in both arms,
///  and a person has to know which process to release and why it was spared.
#[test]
fn a_holder_the_never_end_set_spared_refuses_the_whole_act() {
    let common: PathBuf = fixture("the-act-spared-holder");
    let (mut holder, proved) = a_holder_of_this_control();
    let mut spared: AHolderTheActWeighed = weighed(proved, "bash");
    spared.spared = Some(SparedBy::RequesterUnit);
    let refused: AHolderItCannotEnd =
        end_here(&the_act(common.as_path()), &[spared], &a_requester(), false)
            .expect_err("a holder the removal never ends refuses the act");
    for part in [
        "(bash)",
        "holds the clone at /srv/holder through its working directory",
        "a task of the unit",
        "nothing was ended",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A holder the kernel reported gone does not stop the removal.
/// Why:
///  The act ended nothing of a process that went on its own,
///  and a removal that stopped for it would stop for nothing.
#[test]
fn a_holder_that_went_before_its_signal_does_not_stop_the_removal() {
    let common: PathBuf = fixture("the-act-holder-gone");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let mut child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let pid: i32 = child.id() as i32;
    let started: u64 = match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the control's own child has a record"),
    };
    let _ended = child.kill();
    // What: the child this control killed is reaped under the control's own bound.
    // Why:  a bare `wait` names no bound, and the guard that holds every wait in a control to one reads the deck's
    //  own helper as the repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, THE_CONTROLS_DEADLINE_SECONDS);
    // ```
    let _reaped = wait_within(child, Duration::from_secs(THE_CONTROLS_DEADLINE_SECONDS))
        .expect("the child this control killed is reaped within the control's bound");
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[weighed(
            AHolderProvedEndable {
                kind: HolderKind::SessionTask,
                pid,
                started,
            },
            "sleep",
        )],
        &a_requester(),
        false,
    )
    .expect("a holder that went on its own leaves the removal to go on");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("a holder that went on its own leaves the removal to go on, not {made:?}");
    };
    assert!(
        lines[0].contains("(gone)"),
        "the line says the holder was gone: {}",
        lines[0]
    );
}

/// What:
///  The line a person reads names the process by number and command word,
///  the namespace,
///  the mount point and the read that showed it held the clone,
///  and the journal line holds the same facts.
/// Why:
///  The design makes the journal the record of who a forced removal ended,
///  and the line is what the person at the terminal reads.
#[test]
fn the_line_names_the_process_and_the_journal_holds_the_same() {
    let common: PathBuf = fixture("the-act-line-names-the-process");
    let (mut holder, proved) = a_holder_of_this_control();
    let pid: i32 = proved.pid;
    let made: WhereTheActWasMade = end_here(
        &the_act(common.as_path()),
        &[weighed(proved, "sleep")],
        &a_requester(),
        false,
    )
    .expect("a holder in a session of its own is ended");
    let WhereTheActWasMade::InThisCommand {
        lines,
    } = made
    else {
        panic!("the holder is ended here, not {made:?}");
    };
    assert_eq!(
        lines.len(),
        2,
        "one line a person reads and one journal line"
    );
    for part in [
        format!("ended process {pid} (sleep)"),
        String::from("mount namespace mnt:[4026532011]"),
        String::from("which held the clone at /srv/holder through its working directory"),
        String::from("exited-after-the-ask"),
    ] {
        assert!(
            lines[0].contains(part.as_str()),
            "the line says {part}: {}",
            lines[0]
        );
    }
    for part in [
        String::from("forced-removal blocker-ended"),
        format!("pid={pid}"),
        String::from("started="),
        String::from("session="),
        String::from("found-by='working-directory'"),
        String::from("signals='TERM'"),
        String::from("result=exited-after-the-ask"),
    ] {
        assert!(
            lines[1].contains(part.as_str()),
            "the journal line says {part}: {}",
            lines[1]
        );
    }
    assert!(
        ended_within(&mut holder),
        "the holder the control started ended after the ask"
    );
}

/// What:
///  The two commands this sentence prints name the slot as exactly one shell word,
///  with the two words that end each command's own options before it,
///  for every awkward value a slot may hold.
/// Why:
///  The sentence tells a person to release a holder and then run one of these two commands,
///  and each command's operand is the slot they typed.
///  A slot is a folder name that may hold a space,
///  a quote,
///  a `$`,
///  a `;` or a line break,
///  and printed bare such a value reaches Git and this wrapper as several operands or as shell syntax,
///  while one that begins with a dash reaches them as an option.
///  Measured on Git 2.56.1:
///  `git worktree remove -rf` read `-rf` as options and refused with its usage,
///  and `git worktree remove -- -rf` removed that worktree.
///  Both sentences are issue 6818's own report of the first two.
///  The words are read back from the sentence by the parser the crate prints with,
///  so the assertion is about the bytes a person copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const value of everyValue()) {
///   const said = theActThatCouldNotEndEveryHolder(theActFor(fixture('x'), value.toString('utf8')), [], [], false);
///   expect(wordsOf(commandOf(said, 'git worktree remove'))).toEqual([...'git worktree remove --'.split(' '), value]);
///   expect(wordsOf(commandOf(said, 'git monochromatic-git-policy-cli cancel-worktree-removal'))).toEqual([...'git monochromatic-git-policy-cli cancel-worktree-removal --'.split(' '), value]);
/// }
/// ```
#[test]
fn the_two_commands_the_sentence_prints_name_the_slot_as_one_word() {
    use crate::testing::a_printed_command_and_its_words::{
        command_of,
        every_value,
        expect_words,
    };
    let common: PathBuf = fixture("the-act-sentence-commands-name-the-slot");
    let ended: Vec<String> = vec![String::from(
        "the holder namespace mnt:[1] holds it at /srv/first",
    )];
    let left: Vec<String> = vec![String::from(
        "the holder namespace mnt:[2] holds it at /srv/second",
    )];
    for value in every_value() {
        // What: the slot as the sentence's own parameter carries it, a text.
        // Why:  a byte that is not UTF-8 reaches a text as the replacement character,
        //       so the word the sentence prints is the word this control must compare with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = value.toString('utf8'); // the replacement characters included
        // ```
        let slot: String = String::from_utf8_lossy(value.as_slice()).into_owned();
        let said: String = the_act_that_could_not_end_every_holder(
            &the_act_for(common.as_path(), slot.as_str()),
            ended.as_slice(),
            left.as_slice(),
            false,
        );
        let commands: [String; 2] = [
            command_of(said.as_str(), "git worktree remove"),
            command_of(
                said.as_str(),
                "git monochromatic-git-policy-cli cancel-worktree-removal",
            ),
        ];
        // What: the words each command must present, in the order the sentence prints them.
        // Why:  one list per command says the whole set, and its last entry is the value's own bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = [
        //   [...'git worktree remove --'.split(' '), slot],
        //   [...'git monochromatic-git-policy-cli cancel-worktree-removal --'.split(' '), slot],
        // ].map((words) => words.map((word) => Buffer.from(word)));
        // ```
        let expected: [Vec<Vec<u8>>; 2] = [
            vec![
                b"git".to_vec(),
                b"worktree".to_vec(),
                b"remove".to_vec(),
                b"--".to_vec(),
                slot.as_bytes().to_vec(),
            ],
            vec![
                b"git".to_vec(),
                b"monochromatic-git-policy-cli".to_vec(),
                b"cancel-worktree-removal".to_vec(),
                b"--".to_vec(),
                slot.as_bytes().to_vec(),
            ],
        ];
        for (command, words) in commands.iter().zip(expected.iter()) {
            expect_words(command.as_str(), words).unwrap_or_else(|error| {
                panic!("the sentence about {value:?}: {error}\nsentence: {said}")
            });
        }
    }
}

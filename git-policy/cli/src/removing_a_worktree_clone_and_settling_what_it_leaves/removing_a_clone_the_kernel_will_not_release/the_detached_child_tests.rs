//! What:
//!  Controls for the detached child:
//!  the session and group it leads,
//!  the directory outside the clone it changes to,
//!  the hang-up it ignores,
//!  the identity it records itself by,
//!  the plan it rereads,
//!  the receipt and the progress file it leaves for a person,
//!  and what the request records of the session leader and the ancestors.
//! Why:
//!  Every claim this module makes about a process is one the kernel answers,
//!  and the round's worst defect after a signal sent to the wrong process is a child that outlives its control,
//!  so each control below holds the child through the number its own fork answered,
//!  waits for it,
//!  and ends it before it returns however the control ends (`OwnedDetachedChild`).
//!  No control here opens `/dev/zfs`,
//!  mounts anything,
//!  or speaks to this account's service manager:
//!  the act each child makes is the control's own closure writing a fixture file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, reread, (request) => theControlAct(request));
//! const owned = OwnedDetachedChild.of(child);
//! expect(owned.done()).toBe(0);
//! ```

use super::{
    THE_NOTHING_SAID_STEP,
    TheDetachRefused,
    detach,
    the_session_the_line_names,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
};
use crate::converting_the_main_checkout::single_owner_claim::{
    BusyOwner,
    plant_claim_for_tests,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_destruction_plan_a_control_plants::{
    ACloneAPlanNames,
    APlanAControlPlants,
    a_guid,
    plant,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::CallerChain;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::{
    CallerIdentity,
    OwnIdentityRefusal,
    the_requester_of_this_process,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::TheActsAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    parse_process_record,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::removal_progress_file::ProgressFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_the_child_makes::{
    THE_OUTSIDE_DIRECTORY,
    TheChildsRequest,
    TheHandedRequest,
    ThePlanToReread,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_childs_report::ChildRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holds_a_control_plants_for_the_child::{
    AChildHeld,
    a_child_held,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_line_the_child_says_its_session_in::{
    MAXIMUM_SESSION_LINE_BYTES,
    THE_CHILD_STOPPED_STEP,
    THE_FAILED_LINE,
    THE_SESSION_LINE,
    TheDetachedChild,
    read_the_session_line,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_progress_file_reads::ProgressReading;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_recorded_set_a_forced_act_may_end::{
    RecordedAncestry,
    RecordedProcess,
    SessionLeaderRefusal,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use std::ffi::OsStr;
use std::os::fd::RawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;
use std::time::Instant;

/// The prefix the claim a control hands its child is named under,
/// which is the value the child reads the generations with.
const THE_CLAIMS_PREFIX: &str = "a-slot.claim";

/// The heartbeat a control gives its progress file,
/// which is short enough to keep a file moving and is not the shipped period.
const A_CONTROLS_HEARTBEAT: Duration = Duration::from_millis(20);

/// How long a control waits for the child it owns,
/// which is a bound on the control's own wait and not on the code's promise.
const A_CONTROLS_DEADLINE: u64 = 30;

/// How many of the crate's give-up windows a control's own wait covers.
/// One whole window of it is slack over the bound the code gives the read of the child's first line,
/// so that a host which wakes the control's thread late spends the control's window,
/// and never the promise the code keeps.
const A_CONTROLS_WINDOWS_OVER_THE_CODES: u32 = 2;

/// How many of the crate's give-up windows a control holds the child for.
/// It is over the control's own window by the same slack,
/// so a command with no bound of its own is told apart from one that answers at its bound
/// by a whole window rather than by the milliseconds a fork costs.
const A_PLANTED_HOLD_OVER_THE_CODES: u32 = 3;

/// Where the planted hold stands for the control of the bound:
/// before the child takes the slot's claim over,
/// which is the state a claim folder that blocks the takeover leaves.
const A_HOLD_BEFORE_THE_CLAIM: bool = false;

/// One canonical dataset GUID a control files under.
fn a_dataset() -> DatasetGuid {
    return DatasetGuid::parse("18446744073709551615").expect("a canonical GUID");
}

/// The request's nonce.
fn a_nonce() -> RequestNonce {
    return RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
}

/// The boot a control's identity carries.
fn a_boot() -> String {
    return String::from("3f0a1b2c-4d5e-6f70-8192-a3b4c5d6e7f8");
}

/// What:
///  The identity of the command that hands the act over,
///  built by hand so a control's plan and request are the same values at every run.
/// Why:
///  The one read that cannot be made after the command exits is the command's own start time,
///  so the request carries an identity a control states rather than one a live machine happens to answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = { nonce, pid: 4242, started: 900, parent: 4241, parentStarted: 899, boot };
/// ```
fn a_commands_identity() -> CallerIdentity {
    return CallerIdentity {
        nonce: a_nonce(),
        pid: 4242,
        started: 900,
        parent: 4241,
        parent_started: 899,
        boot: a_boot(),
    };
}

/// What:
///  The two files a control's child files its answer and its lines in,
///  owned by the control so the value it hands outlives the call.
/// Why:
///  The child's answer is a pair of paths into the account's own record home,
///  and a control that built them inline would hand the fork a value its own frame owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheForcedActsTraceOwned { #receipt: string; #lines: string; borrowed() { return { receipt: this.#receipt, lines: this.#lines, nonce: '...' }; } }
/// ```
struct TheForcedActsTraceOwned {
    /// The file the answer is filed in.
    receipt: PathBuf,
    /// The file the act's own lines are filed in.
    lines: PathBuf,
}

impl TheForcedActsTraceOwned {
    /// The two files under one fixture folder.
    fn under(folder: &Path) -> TheForcedActsTraceOwned {
        return TheForcedActsTraceOwned {
            receipt: folder.join("a-clone.forced-act-receipt"),
            lines: folder.join("a-clone.forced-act-lines"),
        };
    }

    /// The value the child is handed.
    fn borrowed(&self) -> TheForcedActsTrace<'_> {
        return TheForcedActsTrace {
            receipt: self.receipt.as_path(),
            lines: self.lines.as_path(),
            nonce: "00112233445566778899aabbccddeeff",
        };
    }

    /// What the child filed as its answer,
    /// read the way the next command reads it.
    fn read(&self) -> Result<Option<CloneMountReceipt>, String> {
        // What: the answer's text, which is nothing when the child filed none.
        // Why:  a child that a call stopped before it had a request files nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readOrUndefined(this.#receipt);
        // ```
        let text: String = match std::fs::read_to_string(self.receipt.as_path()) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{error}")),
        };
        return match crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_parse::parse_receipt(
            text.as_str(),
        ) {
            Ok(receipt) => Ok(Some(receipt)),
            Err(refusal) => Err(format!("{refusal:?}")),
        };
    }
}

/// What:
///  The claim file a control's command holds when it forks,
///  planted in the control's own folder.
/// Why:
///  The child takes the claim over before it acts,
///  so a control whose subject is anything the child does afterwards needs a claim for the child to write over,
///  and the record it plants is the one `take_claim` writes rather than a text written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = plantAClaimIn(folder);   // folder/a-slot.claim.1
/// ```
fn a_claim_planted_in(folder: &Path) -> TheClaimTheChildTakesOver {
    plant_claim_for_tests(
        folder,
        OsStr::new(THE_CLAIMS_PREFIX),
        1,
        i64::from(std::process::id()),
        "linux:42",
    );
    return TheClaimTheChildTakesOver {
        file: folder.join(format!("{THE_CLAIMS_PREFIX}.1")),
        prefix: OsStr::new(THE_CLAIMS_PREFIX).to_os_string(),
    };
}

/// A progress file at a fixture directory,
/// owned by this account.
fn a_progress_file(directory: &Path) -> ProgressFile {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::DIRECTORY_MODE;
    use std::os::unix::fs::PermissionsExt as _;
    // The real results directory has an exact mode. A new fixture may inherit setgid or a private creation mask.
    std::fs::set_permissions(directory, std::fs::Permissions::from_mode(DIRECTORY_MODE))
        .expect("the fixture uses the results directory mode");
    let owner: u32 = std::fs::metadata(directory)
        .expect("the fixture folder's own facts")
        .uid();
    return ProgressFile::at(
        PathBuf::from(directory),
        owner,
        a_dataset(),
        a_nonce(),
        A_CONTROLS_HEARTBEAT,
    );
}

/// What:
///  The one child number a control owns until it has reaped it:
///  the number the control's own `fork` answered,
///  which names that child and the group it leads from the fork until the child is reaped.
/// Why:
///  A control that returned with the child still running would leave a process of the test binary's own act behind,
///  and a number taken from anywhere but its own fork could name another process:
///  the kernel cannot give this number to another process while this one is the child's parent and is alive,
///  and the child's own `setsid` makes the group number this same number,
///  so neither can move to a stranger before the reap.
///  The guard ends the group and reaps the child on the way out of the control,
///  on every path including a failed assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OwnedDetachedChild { #done = false; done(): number { killpg(...); return waitpid(...); } }
/// ```
struct OwnedDetachedChild {
    /// The child's number,
    /// which its group is named by too.
    number: libc::pid_t,
    /// Whether this guard has already ended and reaped it.
    finished: std::cell::Cell<bool>,
}

impl OwnedDetachedChild {
    /// Own the child one `detach` answered.
    fn of(child: &TheDetachedChild) -> OwnedDetachedChild {
        return OwnedDetachedChild {
            number: child.number,
            finished: std::cell::Cell::new(false),
        };
    }

    /// What:
    ///  Wait for the child to end,
    ///  bounded,
    ///  and answer the status it exited with,
    ///  or end its group and reap it when the control's own deadline passed.
    /// Why:
    ///  A control asserts on what the child did before it ends it,
    ///  so the wait comes first and the signal only where the child outlasted the control's own bound:
    ///  a control that signalled first would end its child before the act it means to read.
    ///  A child that outlasted the bound is the control's own failure,
    ///  and it is ended here so nothing of it is left behind,
    ///  and the guard's own end is the safety net for a failed assertion.
    fn done(&self) -> i32 {
        assert!(
            !self.finished.replace(true),
            "the child {} was already ended and reaped by this control",
            self.number
        );
        let mut status: libc::c_int = 0;
        let waited: libc::pid_t = wait_within(self.number, &mut status);
        if waited == self.number {
            return libc::WEXITSTATUS(status);
        }
        // SAFETY: the number is this control's own fork's answer and names the group that child leads.
        let _sent: libc::c_int = unsafe { libc::killpg(self.number, libc::SIGKILL) };
        let mut after: libc::c_int = 0;
        let reaped: libc::pid_t = wait_within(self.number, &mut after);
        assert!(
            reaped == self.number,
            "the control's own child {} outlasted {A_CONTROLS_DEADLINE} seconds and could not be reaped: {reaped} was answered",
            self.number
        );
        panic!(
            "the control's own child {} outlasted the control's {A_CONTROLS_DEADLINE} seconds, so the control ended and reaped it",
            self.number
        );
    }
}

impl Drop for OwnedDetachedChild {
    /// End and reap the child if the control did not.
    fn drop(&mut self) {
        if self.finished.replace(true) {
            return;
        }
        // SAFETY: the number is this control's own fork's answer and its group is that child's, and neither has been
        //  reaped or signalled by anything else in this control.
        let _sent: libc::c_int = unsafe { libc::killpg(self.number, libc::SIGKILL) };
        let mut status: libc::c_int = 0;
        let _reaped: libc::pid_t = wait_within(self.number, &mut status);
    }
}

/// What:
///  Wait for one child of this process to end,
///  bounded by a control's own deadline,
///  and answer what `waitpid` answered.
/// Why:
///  A control's wait must end even when the child it waits for never will,
///  and the bound is the control's own so a failing wait fails the control rather than the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitWithin(child: number, status: Int32Array): number;   // WNOHANG polls bounded by A_CONTROLS_DEADLINE
/// ```
fn wait_within(
    child: libc::pid_t,
    status: &mut libc::c_int,
) -> libc::pid_t {
    let deadline: std::time::Instant =
        std::time::Instant::now() + Duration::from_secs(A_CONTROLS_DEADLINE);
    loop {
        // SAFETY: the status word is this call's own and the number is one this control's own fork answered.
        let waited: libc::pid_t = unsafe { libc::waitpid(child, status, libc::WNOHANG) };
        if waited == child || waited < 0 {
            return waited;
        }
        if std::time::Instant::now() >= deadline {
            return 0;
        }
        // A look every millisecond, which is this control's own polling and never a thread that spins.
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///  One answer whose parse refused,
///  said in the control's words instead of the reader's.
/// Why:
///  A control that unwrapped a refusal with `expect` would read the reader's sentence rather than
///  its own when the child's own identity is what cannot be read.
fn the_record_of(
    proc_root: &Path,
    number: i32,
) -> ProcessRecord {
    let text: String = std::fs::read_to_string(proc_root.join(number.to_string()).join("stat"))
        .expect("the fixture's own process record");
    return match parse_process_record(number, text.as_str()) {
        ReadOutcome::Found(record) => record,
        _other => panic!("the fixture record of {number} is not one this reader reads"),
    };
}

/// What:
///  One `/proc/<pid>/stat` line for a fixture process table,
///  with the parent,
///  the group,
///  the session and the start time a control states.
/// Why:
///  The kernel's field order is the reader's own (`process_session_record.rs`),
///  and a control that wrote the whole line by hand would drift from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_stat_line(pid, parent, group, session, started): string;   // 20 fields, field 22 is the start
/// ```
fn a_stat_line(
    pid: i32,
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
    // Every field between the session and the start time is a number this reader never looks at.
    for _unused in 4..19 {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    return format!("{pid} (a fixture) {}\n", fields.join(" "));
}

/// What:
///  One process table a control writes:
///  a folder per process number,
///  each holding the record the control states.
/// Why:
///  The session leader and the ancestors are read from a table,
///  so a control makes the table it reads rather than depending on this machine's own processes.
struct AProcessTable {
    /// The folder the reader is pointed at.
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

    /// Write one process's record.
    fn holding(
        &self,
        pid: i32,
        parent: i32,
        group: i32,
        session: i32,
        started: u64,
    ) {
        let entry: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(
            entry.join("stat"),
            a_stat_line(pid, parent, group, session, started),
        )
        .expect("the process's own record");
    }

    /// The reader the walk and the recording take.
    fn read(
        &self,
        pid: i32,
    ) -> ReadOutcome {
        return read_process_record(self.root.as_path(), pid);
    }
}

/// What:
///  A pipe a control holds,
///  so a child that reads it waits on the control and not on a clock.
/// Why:
///  A control that slept would guess how long the child needs,
///  and a sleep is neither a bound nor a statement;
///  the pipe's end is the news.
fn a_pipe() -> (RawFd, RawFd) {
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is a live two-element array the call fills with the two descriptors it makes.
    let made: libc::c_int = unsafe { libc::pipe(ends.as_mut_ptr()) };
    assert_eq!(made, 0, "a pipe for a control's own child");
    return (ends[0], ends[1]);
}

/// Close one descriptor a control made.
fn close(descriptor: RawFd) {
    // SAFETY: the descriptor is this control's own and is closed exactly once.
    let _closed: libc::c_int = unsafe { libc::close(descriptor) };
}

/// Write one byte and close the end,
/// which is how a control lets a reading child go on.
fn let_the_child_go(write_end: RawFd) {
    let go: [u8; 1] = *b"x";
    // SAFETY: the byte is this control's own and the descriptor is the pipe's write end it holds.
    let _written: libc::ssize_t =
        unsafe { libc::write(write_end, go.as_ptr().cast::<libc::c_void>(), 1) };
    close(write_end);
}

/// Read one byte of the pipe,
/// and answer whether it arrived.
fn waits_on_the_control(read_end: RawFd) -> bool {
    let mut one: [u8; 1] = [0; 1];
    // SAFETY: the byte is this control's own and the descriptor is the pipe's read end the child inherited.
    let taken: libc::ssize_t =
        unsafe { libc::read(read_end, one.as_mut_ptr().cast::<libc::c_void>(), 1) };
    return taken == 1;
}

/// The answer a control's act files when it finished.
fn a_done_answer() -> TheActsAnswer {
    return TheActsAnswer {
        dataset: a_dataset(),
        nonce: a_nonce(),
        outcome: ReceiptOutcome::Done,
        failed_step: None,
        errno: None,
    };
}

/// What:
///  The request a control hands its child:
///  no recorded session and no ancestors,
///  the fixture folder the plan and the two files live in,
///  the command's own identity,
///  and the directory outside the clone.
/// Why:
///  A control whose subject is the session,
///  the directory or the identity does not need an ancestry,
///  and one whose subject is the ancestry builds its own request.
struct AHandedRequest {
    /// The recorded set the child may end.
    ancestry: RecordedAncestry,
    /// The two files the child files its answer and its lines in.
    trace: TheForcedActsTraceOwned,
    /// The progress file the child publishes in.
    progress: ProgressFile,
    /// The command's own identity.
    command: CallerIdentity,
    /// The folder the plan file is named under.
    folder: PathBuf,
    /// The claim the command hands the child,
    /// which the child writes its own record over.
    claim: TheClaimTheChildTakesOver,
}

impl AHandedRequest {
    /// One request over a fixture folder,
    /// with nothing recorded of a session or an ancestor.
    fn over(name: &str) -> AHandedRequest {
        let folder: PathBuf = fixture(name);
        return AHandedRequest {
            ancestry: RecordedAncestry {
                session: 1,
                session_leader: RecordedProcess {
                    number: 1,
                    started: 1,
                },
                ancestors: Vec::new(),
            },
            trace: TheForcedActsTraceOwned::under(folder.as_path()),
            progress: a_progress_file(folder.as_path()),
            command: a_commands_identity(),
            claim: a_claim_planted_in(folder.as_path()),
            folder,
        };
    }

    /// The value the child is handed.
    fn handed(&self) -> TheHandedRequest<'_> {
        return TheHandedRequest {
            ancestry: &self.ancestry,
            plan: ThePlanToReread {
                common_dir: self.folder.as_path(),
                dataset: a_dataset(),
            },
            trace: self.trace.borrowed(),
            progress: &self.progress,
            command: &self.command,
            outside: Path::new(THE_OUTSIDE_DIRECTORY),
            claim: &self.claim,
        };
    }
}

#[test]
fn the_child_starts_a_session_and_a_group_of_its_own_and_leaves_the_clones_directory() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-session");
    let marker: PathBuf = request.folder.join("the-act-ran");
    let handed: TheHandedRequest<'_> = request.handed();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let read: Result<String, String> = Ok(String::from("a plan"));
            return read;
        },
        |_request: &TheChildsRequest<'_, String>| {
            std::fs::write(marker.as_path(), b"ran").expect("the act's own marker");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    // SAFETY: `getpid` takes no argument and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    assert_ne!(
        child.session, mine,
        "the child leads a session of its own, which the command's own session is not"
    );
    assert_eq!(
        child.session, child.number,
        "the session is named by the child's own number, which is what `setsid(2)` makes"
    );
    assert_eq!(
        child.group, child.number,
        "the group is named by the child's own number, which is what `setsid(2)` makes"
    );
    assert_eq!(
        child.directory,
        Path::new(THE_OUTSIDE_DIRECTORY),
        "the child changed to the directory outside the clone"
    );
}

#[test]
fn the_child_records_itself_as_the_requester_and_the_command_as_its_parent() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-requester");
    let recorded: PathBuf = request.folder.join("the-requester");
    let handed: TheHandedRequest<'_> = request.handed();
    let command: CallerIdentity = request.command.clone();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let read: Result<String, String> = Ok(String::from("a plan"));
            return read;
        },
        |held: &TheChildsRequest<'_, String>| {
            let requester: &CallerIdentity = &held.requester;
            std::fs::write(
                recorded.as_path(),
                format!(
                    "{} {} {} {} {} {}",
                    requester.pid,
                    requester.started,
                    requester.parent,
                    requester.parent_started,
                    requester.nonce.as_str(),
                    requester.boot
                ),
            )
            .expect("the requester's own words");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    let said: String = std::fs::read_to_string(recorded.as_path()).expect("the requester's words");
    let fields: Vec<&str> = said.split(' ').collect();
    assert_eq!(
        fields.len(),
        6,
        "the requester's words are the six fields of one identity: {said}"
    );
    assert_eq!(
        fields[0],
        child.number.to_string(),
        "the requester the act is handed is the child itself and not the command"
    );
    assert_ne!(
        fields[1], "0",
        "the child's own start time is the kernel's and not a value this build made up"
    );
    assert_eq!(
        fields[2],
        command.pid.to_string(),
        "the parent the requester records is the command the child was forked from"
    );
    assert_eq!(
        fields[3],
        command.started.to_string(),
        "the parent's start time is the one the command read while it lived"
    );
    assert_eq!(
        fields[4],
        command.nonce.as_str(),
        "the property carries the request's nonce"
    );
    assert!(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::is_boot_id(fields[5]),
        "the property carries the boot the writing ran in, which the child reads from the kernel: {}",
        fields[5]
    );
}

#[test]
fn a_hang_up_sent_to_the_child_does_not_stop_the_act() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-hang-up");
    let marker: PathBuf = request.folder.join("the-act-survived-the-hang-up");
    let (read_end, write_end) = a_pipe();
    let handed: TheHandedRequest<'_> = request.handed();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let read: Result<String, String> = Ok(String::from("a plan"));
            return read;
        },
        |_request: &TheChildsRequest<'_, String>| {
            // The child holds a copy of both ends, so it closes the writing one before it reads.
            close(write_end);
            let let_go: bool = waits_on_the_control(read_end);
            assert!(let_go, "the control's own byte reached the child");
            close(read_end);
            std::fs::write(marker.as_path(), b"survived").expect("the act's own marker");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    // The signal is sent after `detach` returned, which is after the child ignored it:
    // the child writes its session line only once `SIGHUP`'s disposition is its ignore.
    // SAFETY: the number is this control's own fork's answer and names the child it started.
    let sent: libc::c_int = unsafe { libc::kill(child.number, libc::SIGHUP) };
    assert_eq!(sent, 0, "the hang-up reached the child");
    let_the_child_go(write_end);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child finished the act it was making");
    assert!(
        marker.exists(),
        "the act ran after the hang-up reached a child that ignores it"
    );
}

#[test]
fn the_child_rereads_the_plan_from_the_file_it_was_handed() {
    let name: &str = "detached-child-rereads-the-plan";
    let folder: PathBuf = fixture(name);
    let common_dir: PathBuf = folder.join("checkout");
    std::fs::create_dir_all(common_dir.as_path()).expect("the fixture's checkout folder");
    let clone: ACloneAPlanNames =
        ACloneAPlanNames::a_fixture_clone(common_dir.as_path(), "tank/clones/topic", a_guid(7));
    let planted: PathBuf = plant(&APlanAControlPlants::a_removals_first_write(clone));
    let request: AHandedRequest = AHandedRequest {
        ancestry: RecordedAncestry {
            session: 1,
            session_leader: RecordedProcess {
                number: 1,
                started: 1,
            },
            ancestors: Vec::new(),
        },
        trace: TheForcedActsTraceOwned::under(folder.as_path()),
        progress: a_progress_file(folder.as_path()),
        command: a_commands_identity(),
        claim: a_claim_planted_in(folder.as_path()),
        folder: common_dir.clone(),
    };
    let said: PathBuf = folder.join("the-plan-the-child-read");
    let handed: TheHandedRequest<'_> = TheHandedRequest {
        ancestry: &request.ancestry,
        plan: ThePlanToReread {
            common_dir: common_dir.as_path(),
            dataset: a_guid(7),
        },
        trace: request.trace.borrowed(),
        progress: &request.progress,
        command: &request.command,
        outside: Path::new(THE_OUTSIDE_DIRECTORY),
        claim: &request.claim,
    };
    let child: TheDetachedChild = detach(
        &handed,
        |plan: &ThePlanToReread<'_>| {
            return read_an_existing_plan(plan.common_dir, plan.dataset)
                .map_err(|refusal| return refusal.message(plan.common_dir))
                .and_then(|standing| {
                    return standing.ok_or_else(|| return String::from("no plan stands"));
                });
        },
        |held: &TheChildsRequest<'_, DestructionPlan>| {
            let plan: &DestructionPlan = &held.plan;
            std::fs::write(
                said.as_path(),
                format!("{} {}", plan.facts.run.as_str(), plan.facts.clone_dataset),
            )
            .expect("what the child read");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    let read: String = std::fs::read_to_string(said.as_path()).expect("what the child read");
    assert!(
        read.ends_with("tank/clones/topic"),
        "the child acted on the plan the removal filed at the file it was handed: {read}"
    );
    assert!(
        planted.exists(),
        "the plan the control planted is the one the child reread"
    );
}

#[test]
fn a_plan_the_child_cannot_reread_files_a_failed_receipt_and_makes_no_act() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-no-plan");
    let marker: PathBuf = request.folder.join("the-act-ran");
    let handed: TheHandedRequest<'_> = request.handed();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let refused: Result<DestructionPlan, String> =
                Err(String::from("the plan could not be read"));
            return refused;
        },
        |_request: &TheChildsRequest<'_, DestructionPlan>| {
            std::fs::write(marker.as_path(), b"ran").expect("the act's own marker");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(
        status, 1,
        "a child that saw no plan it could reread ends as one whose act failed"
    );
    assert!(
        !marker.exists(),
        "no act is made over a plan the child could not reread"
    );
    let receipt = request
        .trace
        .read()
        .expect("the answer's own file answers")
        .expect("the child filed an answer");
    assert!(
        receipt.outcome == ReceiptOutcome::Failed,
        "the answer a person reads afterwards says the act failed: {}",
        receipt.text()
    );
    assert_eq!(
        receipt.failed_step.as_deref(),
        Some("holder-blind"),
        "the failed answer names the read the act could not make: {}",
        receipt.text()
    );
}

#[test]
fn the_act_the_child_makes_files_the_receipt_a_person_reads_after_the_shell_is_gone() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-receipt");
    let handed: TheHandedRequest<'_> = request.handed();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let read: Result<String, String> = Ok(String::from("a plan"));
            return read;
        },
        |_request: &TheChildsRequest<'_, String>| return (a_done_answer(), Vec::new()),
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    let listing: Vec<String> = std::fs::read_dir(request.folder.as_path())
        .expect("the fixture folder")
        .map(|entry| {
            return entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .to_string();
        })
        .collect();
    let receipt = request
        .trace
        .read()
        .unwrap_or_else(|refusal| {
            panic!("the answer's own file refused: {refusal}; the folder holds {listing:?}")
        })
        .unwrap_or_else(|| panic!("the child filed no answer; the folder holds {listing:?}"));
    assert!(
        receipt.outcome == ReceiptOutcome::Done,
        "the file a person reads after the shell is gone says the act finished: {}",
        receipt.text()
    );
    assert_eq!(
        receipt.nonce.as_str(),
        a_nonce().as_str(),
        "the receipt answers the request's own nonce"
    );
}

#[test]
fn the_child_publishes_the_acts_first_stage_before_it_acts() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-progress");
    let stage_the_act_saw: PathBuf = request.folder.join("the-stage-the-act-saw");
    let handed: TheHandedRequest<'_> = request.handed();
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| {
            let read: Result<String, String> = Ok(String::from("a plan"));
            return read;
        },
        |held: &TheChildsRequest<'_, String>| {
            // What: the file's own reader, asked inside the act, is what a person sees at that instant.
            // Why:  the stage is published before the act reads anything, so an act that found no file would be a
            //  file written after the act began.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reading = request.handed.progress.read();
            // ```
            let reading: Result<ProgressReading, _> = held.handed.progress.read();
            let said: String = match reading {
                Ok(published) => published.stage.word().to_string(),
                Err(refusal) => format!("refused: {refusal}"),
            };
            std::fs::write(stage_the_act_saw.as_path(), said).expect("the stage the act saw");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child says which session it started");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    let status: i32 = owned.done();
    assert_eq!(status, 0, "the child ended as one that finished");
    let seen: String =
        std::fs::read_to_string(stage_the_act_saw.as_path()).expect("the stage the act saw");
    assert_eq!(
        seen, "preflight",
        "the act found the first stage already published"
    );
}

#[test]
fn a_recorded_process_names_only_the_number_and_start_time_the_walk_read() {
    let table: AProcessTable = AProcessTable::under("detached-child-reused-number");
    table.holding(4242, 1, 4242, 4242, 900);
    let record = the_record_of(table.root.as_path(), 4242);
    let recorded: RecordedProcess = RecordedProcess::of(&record);
    assert_eq!(
        recorded.number, 4242,
        "the entry records the number the walk read"
    );
    assert_eq!(
        recorded.started, 900,
        "the entry records the start time the same read answered"
    );
    assert!(
        recorded.names(&record),
        "the process the walk read is the one the entry names"
    );
    // What: the same number with another start time, which is what the kernel answers once it gives a gone process's
    //       number to a new one.
    // Why:  a request that compared numbers alone would end a process nobody asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(recorded.names({ ...record, started: 901 })).toBe(false);
    // ```
    let mut another = the_record_of(table.root.as_path(), 4242);
    another.started = 901;
    assert!(
        !recorded.names(&another),
        "a number the kernel gave another process is not the recorded one"
    );
}

#[test]
fn the_recorded_set_holds_the_session_leader_first_and_then_the_ancestors() {
    let table: AProcessTable = AProcessTable::under("detached-child-recorded-set");
    table.holding(700, 1, 700, 700, 100);
    table.holding(701, 700, 700, 700, 110);
    table.holding(702, 701, 700, 700, 120);
    let chain: CallerChain = CallerChain {
        caller: the_record_of(table.root.as_path(), 702),
        ancestors: vec![
            the_record_of(table.root.as_path(), 701),
            the_record_of(table.root.as_path(), 700),
        ],
    };
    let recorded: RecordedAncestry =
        RecordedAncestry::of_the_caller(&chain, |pid| return table.read(pid))
            .expect("the session's leader answers");
    assert_eq!(
        recorded.session, 700,
        "the set carries the session the command was started in"
    );
    assert_eq!(
        recorded.session_leader,
        RecordedProcess {
            number: 700,
            started: 100,
        },
        "the leader is the process whose number names the session"
    );
    let all: Vec<RecordedProcess> = recorded.processes();
    assert_eq!(
        all,
        vec![
            RecordedProcess {
                number: 700,
                started: 100,
            },
            RecordedProcess {
                number: 701,
                started: 110,
            },
            RecordedProcess {
                number: 700,
                started: 100,
            },
        ],
        "the leader comes first and every ancestor the walk read follows it"
    );
    assert!(
        recorded.names(&the_record_of(table.root.as_path(), 701)),
        "an ancestor is one of the recorded processes"
    );
    let mut another = the_record_of(table.root.as_path(), 701);
    another.started = 111;
    assert!(
        !recorded.names(&another),
        "an ancestor's number given to another process is not the recorded ancestor"
    );
}

#[test]
fn a_session_leader_the_kernel_gave_another_process_refuses_the_detach() {
    let table: AProcessTable = AProcessTable::under("detached-child-other-leader");
    table.holding(700, 1, 700, 700, 100);
    table.holding(701, 1, 701, 701, 110);
    let mut chain: CallerChain = CallerChain {
        caller: the_record_of(table.root.as_path(), 701),
        ancestors: Vec::new(),
    };
    chain.caller.session = 700;
    let refused = RecordedAncestry::of_the_caller(&chain, |_pid| {
        let mut another = table.read(701);
        if let ReadOutcome::Found(record) = &mut another {
            record.pid = 700;
            record.session = 701;
        }
        return another;
    })
    .expect_err("a number in another session is not the session's leader");
    assert_eq!(
        refused,
        SessionLeaderRefusal::AnotherProcess {
            pid: 700,
            found: 701,
        },
        "the refusal names the session, the number and the session the number now belongs to"
    );
}

#[test]
fn a_session_leader_that_has_gone_or_cannot_be_read_refuses_the_detach() {
    let table: AProcessTable = AProcessTable::under("detached-child-gone-leader");
    table.holding(701, 1, 701, 701, 110);
    let mut chain: CallerChain = CallerChain {
        caller: the_record_of(table.root.as_path(), 701),
        ancestors: Vec::new(),
    };
    chain.caller.session = 700;
    let gone = RecordedAncestry::of_the_caller(&chain, |_pid| return table.read(700))
        .expect_err("the table answers nothing for the leader");
    assert_eq!(
        gone,
        SessionLeaderRefusal::Gone {
            pid: 700,
        },
        "a leader the table does not answer for is a refusal and never a number to signal"
    );
    let blind = RecordedAncestry::of_the_caller(&chain, |_pid| {
        return ReadOutcome::Blind {
            errno: libc::EACCES,
            word: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord::HolderBlind,
        };
    })
    .expect_err("a read this process may not make is a refusal");
    assert_eq!(
        blind,
        SessionLeaderRefusal::Blind {
            pid: 700,
            errno: libc::EACCES,
        },
        "the refusal names the errno the read answered"
    );
}

#[test]
fn the_identity_a_command_reads_of_itself_names_the_process_that_reads_it() {
    let table: AProcessTable = AProcessTable::under("detached-child-own-identity");
    table.holding(4242, 4241, 4242, 4242, 900);
    table.holding(4241, 1, 4241, 4241, 899);
    let identity: CallerIdentity =
        the_requester_of_this_process(a_nonce(), table.root.as_path(), 4242)
            .expect("the fixture's own records answer");
    assert_eq!(
        identity.pid, 4242,
        "the identity names the process that read it"
    );
    assert_eq!(
        identity.started, 900,
        "the identity carries that process's start time"
    );
    assert_eq!(identity.parent, 4241, "the identity carries its parent");
    assert_eq!(
        identity.parent_started, 899,
        "the identity carries the parent's start time, which the parent's end would make unreadable"
    );
    assert!(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::is_boot_id(identity.boot.as_str()),
        "the identity carries the kernel's boot identifier"
    );
    let gone: OwnIdentityRefusal =
        the_requester_of_this_process(a_nonce(), table.root.as_path(), 4240)
            .expect_err("a number the table answers nothing for is a refusal");
    assert_eq!(
        gone,
        OwnIdentityRefusal::Gone {
            pid: 4240,
        },
        "a number that names no process is a refusal and never a value this build made up"
    );
    let no_parent: OwnIdentityRefusal =
        the_requester_of_this_process(a_nonce(), table.root.as_path(), 4241)
            .expect_err("the parent 1 is not in the fixture table");
    assert_eq!(
        no_parent,
        OwnIdentityRefusal::ParentGone {
            pid: 1,
        },
        "a parent no record answers for leaves no start time to record"
    );
}

#[test]
fn a_child_whose_parent_never_reads_its_line_still_makes_the_act() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-unread-line");
    let marker: PathBuf = request.folder.join("the-act-ran-with-nobody-reading");
    let (read_end, write_end) = a_pipe();
    // What: the parent's own end of the pipe is closed before the child exists, so the child's write has no reader
    //       at all and the parent can never read the line.
    // Why:  a parent that read the line first would let the write succeed through the pipe's buffer, and the case
    //       this control is about is the write that fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // close(readEnd);
    // ```
    close(read_end);
    let handed: TheHandedRequest<'_> = request.handed();
    // SAFETY: `fork` takes no argument, and the child below ends in `_exit` and never returns into the parent's frames.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the kernel forks the control's own child: {}",
        std::io::Error::last_os_error()
    );
    if child == 0 {
        // What: this branch is the child, and it is the one place this crate's own disposition of the broken pipe is
        //       set rather than inherited.
        // Why:  `write_all` drops a write that fails, which is only true while the ignored `SIGPIPE` the standard
        //       library sets at a program's start is still in place; a control that read it from whichever test ran
        //       first would pass or fail by the run's order (`AGENTS.md`'s SUF).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // signal(SIGPIPE, SIG_IGN); makesItsOwnSession(handed, writeEnd, reread, act);
        // ```
        // SAFETY: `signal` takes a signal number and a disposition and touches no memory of ours.
        unsafe {
            libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        }
        super::makes_its_own_session(
            &handed,
            write_end,
            |_plan: &ThePlanToReread<'_>| {
                let read: Result<String, String> = Ok(String::from("a plan"));
                return read;
            },
            |_held: &TheChildsRequest<'_, String>| {
                std::fs::write(marker.as_path(), b"acted").expect("the act's own marker");
                return (a_done_answer(), Vec::new());
            },
        );
    }
    // The parent holds no end at all: its reading end went above, and its copy of the writing end goes here.
    close(write_end);
    let mut status: libc::c_int = 0;
    let waited: libc::pid_t = wait_within(child, &mut status);
    assert_eq!(
        waited, child,
        "the child ended within the control's own {A_CONTROLS_DEADLINE} seconds, so its status is read"
    );
    assert!(
        libc::WIFEXITED(status),
        "the child ended by exiting and not by a signal: {status}"
    );
    assert_eq!(
        libc::WEXITSTATUS(status),
        0,
        "the child ended as one whose act finished"
    );
    assert!(
        marker.exists(),
        "the act ran although the parent never read the line the child said before it"
    );
    let receipt = request
        .trace
        .read()
        .expect("the answer's own file answers")
        .expect("the child filed an answer with nobody waiting for it");
    assert!(
        receipt.outcome == ReceiptOutcome::Done,
        "the file a person reads afterwards says the act finished: {}",
        receipt.text()
    );
}

#[test]
fn the_session_line_a_child_writes_is_bounded_and_read_back_field_by_field() {
    let line: String = format!("{} 4242 group 4242 cwd /", THE_SESSION_LINE);
    assert!(
        line.len() < MAXIMUM_SESSION_LINE_BYTES,
        "the line this build writes is inside the bound the parent reads under"
    );
    let child: TheDetachedChild =
        read_the_session_line(4242, line.as_str()).expect("the line this build writes");
    assert_eq!(
        child,
        TheDetachedChild {
            number: 4242,
            session: 4242,
            group: 4242,
            directory: PathBuf::from("/"),
        },
        "the parent reads the session, the group and the directory out of the line"
    );
    let other = read_the_session_line(4242, "other 4242 group 4242 cwd /")
        .expect_err("a line this build did not write is refused");
    assert!(
        other.said.contains(THE_SESSION_LINE),
        "the refusal names the word the line must begin with: {}",
        other.said
    );
}

/// What:
///  The child takes the slot's claim over before it acts,
///  so while it works the claim names the child and a second command on the slot is refused with
///  the moment the forced act began.
/// Why:
///  The command that forked the child returns at once and ends,
///  so a claim that still named it would say the slot is free for the whole of the act,
///  and two destroyers of one clone is the state the design forbids
///  (the alpha.58 read's finding 4).
///  The claim is read while the child waits on the control's own pipe,
///  which is the only moment the state exists.
#[test]
fn the_child_takes_the_slots_claim_over_before_it_acts() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-claim");
    let (read_end, write_end) = a_pipe();
    let handed: TheHandedRequest<'_> = request.handed();
    let waited: PathBuf = request.folder.join("the-act-waited-for-the-control");
    let child: TheDetachedChild = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| return Ok(()),
        |_held: &TheChildsRequest<'_, ()>| {
            // The act waits for the control, so the claim can be read while the child still works.
            assert!(
                waits_on_the_control(read_end),
                "the control lets the child go"
            );
            std::fs::write(waited.as_path(), "the act ran").expect("the act's own mark");
            return (a_done_answer(), Vec::new());
        },
    )
    .expect("the child started its session");
    let owned: OwnedDetachedChild = OwnedDetachedChild::of(&child);
    // What: the claim as a second command on the slot reads it, while this child still acts.
    // Why:  this is the read a second removal makes before it writes anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = liveOwnerOf(folder, prefix);   // names the child, with the moment
    // ```
    let owner: BusyOwner =
        match crate::converting_the_main_checkout::single_owner_claim::take_claim(
            request.folder.as_path(),
            OsStr::new(THE_CLAIMS_PREFIX),
        )
        .expect("the claim answers")
        {
            crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Busy(owner) => {
                owner
            }
            crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(_claim) => {
                panic!("a second command took the claim while the child still acts")
            }
        };
    assert_eq!(
        owner.pid,
        i64::from(child.number),
        "the claim names the child, not the command that forked it"
    );
    assert!(
        owner.forced_act_since.is_some(),
        "the refusal says when the forced act began: {owner:?}"
    );
    let text: String = std::fs::read_to_string(
        request
            .folder
            .join(format!("{THE_CLAIMS_PREFIX}.1"))
            .as_path(),
    )
    .expect("the claim file reads");
    assert!(
        text.contains("act=forced-act"),
        "the claim file a person may read says the owner is a forced act: {text:?}"
    );
    let_the_child_go(write_end);
    close(read_end);
    assert_eq!(owned.done(), 0, "the act finished");
    assert!(waited.exists(), "the child made the act");
}

/// What:
///  The command answers at the bound it gives the read of the child's first line,
///  rather than waiting for a child whose claim's takeover is stuck.
/// Why:
///  The child takes the slot's claim over before it says which session it started,
///  and that step reads a folder,
///  allocates and flushes to disk,
///  so a held allocator lock or a slow flush leaves the command holding the terminal and the claim.
///  The bound is the crate's own give-up window,
///  and the control's own wait is a multiple of it,
///  so a host that wakes this control's own thread late spends the control's window,
///  and never the promise the code keeps.
#[test]
fn the_command_answers_at_the_bound_when_the_child_says_nothing() {
    let request: AHandedRequest = AHandedRequest::over("detached-child-held-before-its-claim");
    let number_file: PathBuf = request.folder.join("the-held-childs-number");
    let window: TimeoutWindow =
        TimeoutWindow::of_the_constants().expect("this build's three waits are set");
    let bound: Duration = window.give_up();
    let control_window: Duration = bound * A_CONTROLS_WINDOWS_OVER_THE_CODES;
    // What: the pipe the held child waits on, whose writing end only this control holds.
    // Why:  closing that end is what lets the child go on once the command has given up, so the control spends the
    //  bound the code keeps and never the span it planted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [heldOn, release] = aPipe();
    // ```
    let (held_on, release): (RawFd, RawFd) = a_pipe();
    let handed: TheHandedRequest<'_> = request.handed();
    let started: Instant = Instant::now();
    let held: AChildHeld = a_child_held(
        bound * A_PLANTED_HOLD_OVER_THE_CODES,
        number_file.as_path(),
        held_on,
        release,
        A_HOLD_BEFORE_THE_CLAIM,
    );
    let answer: Result<TheDetachedChild, TheDetachRefused> = detach(
        &handed,
        |_plan: &ThePlanToReread<'_>| return Ok(()),
        |_held: &TheChildsRequest<'_, ()>| return (a_done_answer(), Vec::new()),
    );
    let waited: Duration = started.elapsed();
    drop(held);
    close(release);
    close(held_on);
    // What: the child the command gave up on, named by the file that child wrote its own number into.
    // Why:  the command answers a refusal rather than a handle, so this file is the one record of which process
    //  the control must end before it asserts anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = Number(readText(numberFile));
    // ```
    let written: String = std::fs::read_to_string(number_file.as_path()).unwrap_or_default();
    let number: i32 = written.trim().parse().unwrap_or(0);
    assert!(
        number > 0,
        "the held child wrote its own process number at {} before it waited: {written:?}",
        number_file.display()
    );
    let owned: OwnedDetachedChild = OwnedDetachedChild {
        number,
        finished: std::cell::Cell::new(false),
    };
    assert_eq!(
        owned.done(),
        0,
        "the child the command gave up on went on and made the act, so the bound took nothing from it",
    );
    assert!(
        waited < control_window,
        "the command answers within the bound it gives the read of the child's first line, and never after the control's own {control_window:?}: it waited {waited:?}",
    );
    let refusal: ChildRefusal = match answer {
        Ok(child) => panic!(
            "a child that said nothing within {bound:?} is a refusal and not a session, and this one answered session {} in {}",
            child.session,
            child.directory.display()
        ),
        Err(TheDetachRefused::TheActMayBeRunning(refusal)) => refusal,
        Err(TheDetachRefused::NoActFollows(refusal)) => panic!(
            "a child that said nothing within {bound:?} may be running, and this refusal says no act follows: {refusal:?}"
        ),
    };
    assert_eq!(
        refusal.calling, THE_NOTHING_SAID_STEP,
        "the refusal names the step the child was at when it said nothing: {refusal:?}",
    );
    assert!(
        refusal.said.contains("did not say"),
        "the refusal says what a person meets: {}",
        refusal.said
    );
}

/// What:
///  Of every answer a child can leave the parent once it exists,
///  only the child's own word that a call stopped it before it acted leaves no act following.
/// Why:
///  A command that stopped waiting,
///  or read an empty line,
///  or a line that is not text,
///  or one this build cannot read,
///  does not know that the child did not go on,
///  and a command that took any of them for "nothing was ended" released the slot's claim over a child
///  that was making the act (issue 6899).
///  The one word that proves nothing follows is the child's own failed line,
///  so every other answer must read as "the act may be running".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theSessionTheLineNames(pid, '')).toThrow('the-act-may-be-running');
/// expect(theSessionTheLineNames(pid, 'failed claim none')).toThrow('no-act-follows');
/// ```
#[test]
fn only_the_childs_own_word_that_a_call_stopped_it_leaves_no_act_following() {
    let the_childs_number: libc::pid_t = 4242;
    let a_line_that_says_a_call_stopped_the_child: String = format!("{THE_FAILED_LINE} claim none");
    let a_line_this_build_reads: String =
        format!("{THE_SESSION_LINE} {the_childs_number} group {the_childs_number} cwd /");
    // Two bytes no UTF-8 text holds (`0xff` never appears in it), so the line is not text whatever follows.
    let a_line_that_is_not_text: [u8; 2] = [0xff, 0xfe];
    let a_line_that_names_no_directory: String =
        format!("{THE_SESSION_LINE} {the_childs_number} group {the_childs_number}");
    let the_session: TheDetachedChild =
        the_session_the_line_names(the_childs_number, a_line_this_build_reads.as_bytes())
            .expect("a line this build writes names the session");
    assert_eq!(
        the_session.number, the_childs_number,
        "the handle is the fork's answer"
    );
    let stopped: TheDetachRefused = the_session_the_line_names(
        the_childs_number,
        a_line_that_says_a_call_stopped_the_child.as_bytes(),
    )
    .expect_err("the child's own failed line is a refusal");
    assert!(
        matches!(&stopped, TheDetachRefused::NoActFollows(refusal) if refusal.calling == THE_CHILD_STOPPED_STEP),
        "the child's word that a call stopped it before it acted is the one answer no act follows: {stopped:?}"
    );
    for (what_the_child_left, bytes) in [
        ("it ended before it said anything", Vec::new()),
        (
            "it wrote a line that is not text",
            a_line_that_is_not_text.to_vec(),
        ),
        (
            "it wrote a line that names no directory",
            a_line_that_names_no_directory.into_bytes(),
        ),
    ] {
        let answer: TheDetachRefused =
            the_session_the_line_names(the_childs_number, bytes.as_slice())
                .expect_err("a line no session can be read from is a refusal");
        assert!(
            matches!(answer, TheDetachRefused::TheActMayBeRunning(_)),
            "{what_the_child_left}, and a child that did that may be running: {answer:?}"
        );
    }
}

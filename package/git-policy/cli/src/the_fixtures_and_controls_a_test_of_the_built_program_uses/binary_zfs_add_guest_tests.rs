//! What:
//!  Plan step 10's arms in the throwaway guest:
//!  the whole register-first add from the claimed slot to a verified fill,
//!  a second add at the filled slot,
//!  a kill at each phase and the resume after it,
//!  what each kill leaves,
//!  the pool's full answer at the snapshot,
//!  and the two arms a boot and a power cut split in half:
//!  T27's record read after the guest rebooted and after its dataset was exported and imported,
//!  and T28's flushed write read back after the guest lost power.
//! Why:
//!  The route writes a real registration,
//!  a real snapshot,
//!  a real clone and a real mount,
//!  so no control on a person's machine may run it:
//!  these arms run only where `CLI_GIT_ZFS_ADD_GUEST` names a disposable guest
//!  (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
//!  the `zfs-add-*` steps,
//!  on OpenZFS 2.4.4 in an `mvm` Ubuntu guest).
//!  A run without the variable prints `SKIP` and returns,
//!  and the driver's suite step refuses to count that as a pass.
//!  The arm mounts the clone with the kernel's own `mount` as root rather than through the handler's attach:
//!  the attach is step 4's arm,
//!  already green,
//!  and this step's subject is the order from the claim to the fill.
//!  The add's own wait and verification read the mount the table shows,
//!  whichever program made it.
//!  T27 and T28 each span a reboot or a power cut,
//!  so each is split into a `before` half and an `after` half,
//!  which `CLI_GIT_ZFS_ADD_PHASE` names.
//!  The `before` half writes what the `after` half reads,
//!  and the driver's own steps put the cut between them,
//!  at `zfs-add-boot-*` and at `zfs-add-power-*`.
//!  A run of the suite without that variable prints one `UNRUN` line per split arm and returns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const add = runAdd(slot); await mountWhenTheCloneAppears(slot); assertFilled(add);
//! ```

#![cfg(target_os = "linux")]

/// What:
///  `wait_under_bound` is the crate's bounded wait for a child a caller started itself,
///  and `Answer` and `LineBound` are what it takes and answers.
/// Why:
///  the bound a site of this file gets is a `Duration` beside the wait,
///  and the wait's own reading of a command's line states none,
///  so the bound is passed whole;
///  `main`'s re-export removal names each item at the module that defines it,
///  so the two names come from the file that defines them and the wait from the file that holds it.
use crate::support_observation_bound::wait_under_bound;
use crate::support_observation_bound_what_the_wait_answers_with::{
    Answer,
    LineBound,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    BindingRecord,
    FolderIdentity,
    Phase,
    SettleReason,
    parse_binding,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::RequestForm;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    ReadinessRecord,
    ReadyState,
    SweepState,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderField,
    CloneFolderIdentity,
    HoldCloneSlotRequest,
    SLOT_IDENTITY_STORE_PATH,
    SlotIdentityStore,
    StoreRefusal,
    hold_the_worktrees_parent,
    observe_the_clone_slot_under_root_control,
    publish_parent_identity_under_root_control,
    publish_slot_identity_under_root_control,
    replace_parent_identity_under_root_control,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::ReadinessFile;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountOperation,
    parse_mount_intent,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::os::unix::fs::{
    MetadataExt as _,
    PermissionsExt as _,
};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable the guest driver sets.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_ADD_GUEST";

/// The checkout root the driver mounted the design's dataset at.
const ROOT_VARIABLE: &str = "CLI_GIT_ZFS_ADD_ROOT";

/// The pool the driver made.
pub(super) const POOL_VARIABLE: &str = "CLI_GIT_ZFS_ADD_POOL";

/// The OpenZFS userspace the arm's own reads use.
pub(super) const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_ADD_SBIN";

/// The stop switch the kills use.
const STOP_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_STOP_AFTER";

/// The seconds the control delays the add's own stop signal,
/// so a stop falls into the gap between writing its request and ending itself.
/// Why:
///  the test's poll asks the handler every `POLL`,
///  a tenth of a second,
///  and this gives the old helper several passes to answer a request the stopped add must leave waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_GAP_SECONDS = 5;
/// ```
const STOP_GAP_SECONDS: u64 = 5;

/// The folder the product installs its root half into.
const INSTALLED_ROOT_HALF_FOLDER: &str = "/usr/libexec/monochromatic-git-policy-cli";

/// The installed name of the root half the account asks for its help.
const INSTALLED_ROOT_HALF_NAME: &str = "history_event-mount_git_worktree_clone_datasets";

/// The clone-local property an add writes its origin snapshot mount request on.
const ORIGIN_SNAPSHOT_REQUEST_PROPERTY: &str =
    "org.monochromatic:git-worktree-origin-snapshot-mount-request";

/// The folder the root half mounts one add's origin snapshot at.
const ORIGIN_SNAPSHOT_MOUNTS_FOLDER: &str = "/run/git-worktree-clone-mount-sweeps/origin-snapshots";

/// The folder the root half files origin snapshot mount receipts in.
const ORIGIN_SNAPSHOT_RECEIPTS_FOLDER: &str = "/run/git-worktree-origin-snapshot-mount-results";

/// What:
///  A root half older than the origin snapshot mount request stands at the installed path,
///  and is replaced by this build's when the value drops.
/// Why:
///  The old-order arms must keep exercising the capture-before-snapshot path and its proof refusal.
struct RootHalfWithoutTheRequest {
    wrapper: PathBuf,
}

impl Drop for RootHalfWithoutTheRequest {
    fn drop(&mut self) {
        let link: PathBuf =
            PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        let _restored: std::io::Result<()> =
            std::os::unix::fs::symlink(&self.wrapper, link.as_path());
    }
}

/// What the installed root half was before a `zed` handler start set it aside:
/// a symlink target,
/// a file's bytes and mode,
/// or nothing.
enum InstalledRootHalfSetAside {
    Symlink(PathBuf),
    File(Vec<u8>, std::fs::Permissions),
    Absent,
}

impl InstalledRootHalfSetAside {
    fn take() -> Self {
        let link: PathBuf =
            PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
        match std::fs::symlink_metadata(link.as_path()) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Self::Symlink(
                    std::fs::read_link(link.as_path()).expect("the old root half link reads"),
                );
            }
            Ok(metadata) => {
                let bytes: Vec<u8> =
                    std::fs::read(link.as_path()).expect("the old root half reads");
                return Self::File(bytes, metadata.permissions());
            }
            Err(_) => return Self::Absent,
        }
    }
}

impl Drop for InstalledRootHalfSetAside {
    fn drop(&mut self) {
        let link: PathBuf =
            PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        match self {
            Self::Symlink(target) => {
                std::os::unix::fs::symlink(target, link.as_path())
                    .expect("the old root half link returns");
            }
            Self::File(bytes, permissions) => {
                std::fs::write(link.as_path(), bytes.as_slice())
                    .expect("the old root half returns");
                std::fs::set_permissions(link.as_path(), permissions.clone())
                    .expect("the old root half's mode returns");
            }
            Self::Absent => {}
        }
    }
}

/// The kernel's mount number of the mount standing at `path`,
/// or zero.
fn mount_id_at(path: &Path) -> u64 {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
    let wanted: String = path.display().to_string();
    for line in table.lines() {
        if line.split(' ').nth(4) == Some(wanted.as_str()) {
            return line
                .split(' ')
                .next()
                .and_then(|id| return id.parse().ok())
                .unwrap_or(0);
        }
    }
    return 0;
}

/// A command of the main checkout that hears of another worktree's add:
/// only a `git worktree` command prints anything about it.
const NEXT_COMMAND: &[&str] = &["worktree", "list"];

/// The checkout dataset's leaf name the design fixes.
const CHECKOUT_LEAF: &str = "monochromatic-git-checkout";

/// The container's leaf name the design fixes.
const CONTAINER_LEAF: &str = "monochromatic-git-worktree-clone-datasets";

/// How long the arm waits for one phase of the add or for a mount.
const WAIT: Duration = Duration::from_secs(60);

/// What:
///  `COMMAND_CEILING` is how long one program this file starts may take before the arm ends it.
/// Why:
///  every wait of this file has a bound of its own,
///  and a `zfs` a full pool holds,
///  or an add that never answers,
///  would otherwise hold a whole guest run;
///  the value is the crate's own wall clock for one command the harness runs,
///  `supervisor_limits::SHARED.backstop` (`binary_supervisor_limits.rs`,
///  ten minutes),
///  which is the same figure `TIME_BOUND_SECONDS` and `NATIVE_GIT_BOUND_SECONDS` carry
///  and the same clock the supervisor's own `timeout` line gives a wrapped command.
///  What this bound gives up is the supervisor's progress window:
///  these commands are started without the shared `timeout` line,
///  so a program that is alive and making no progress spends the whole clock before the arm fails,
///  which is a failure at a named ceiling and never a hang.
///  `WAIT` above stays the smaller window for the arm's own poll of one phase,
///  which is the control's own patience beside the code's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_CEILING = supervisorLimits.SHARED.backstop; // 600_000 ms
/// ```
pub(super) const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// What:
///  `fn the_child_has_ended_without_reaping(child: &Child) -> bool` answers whether the add this arm started has
///  ended,
///  read from the process's own record so the child stays unreaped for the wait that follows.
/// Why:
///  the arm mounts the clone while the add runs,
///  so it looks at the add on every turn of its poll,
///  and `Child::try_wait` reaps the add on the turn it ended,
///  which leaves the bounded wait beside it with no process whose start time it can read.
///  `/proc/<pid>/stat`'s third field is the process's state,
///  and `Z` (a zombie) or `X` (gone) is a process that has ended and is not yet reaped.
///  A record that is not there is an ending too:
///  the process left and nothing of it is left to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChildHasEndedWithoutReaping(child: ChildProcess): boolean {
///   const stat = read(`/proc/${child.pid}/stat`);
///   if (stat === null) return true;
///   return ['Z', 'X'].includes(stat.slice(stat.lastIndexOf(')') + 2, stat.lastIndexOf(')') + 3));
/// }
/// ```
fn the_child_has_ended_without_reaping(child: &Child) -> bool {
    let record: String = match std::fs::read_to_string(format!("/proc/{}/stat", child.id())) {
        Ok(text) => text,
        // What: no record of this number is the process having gone.
        // Why:  a number that names no process cannot be waited for any longer, and the arm goes on to its read.
        Err(_gone) => return true,
    };
    // What: `rsplit_once(')')` cuts the record after the command's own name, which is written in brackets and may
    //  hold a space or a bracket of its own.
    // Why:  the state is the first word after that name, and a name nobody cut off would be read as the state.
    let Some((_, after_the_name)) = record.rsplit_once(')') else {
        return true;
    };
    let Some(state) = after_the_name.split_whitespace().next() else {
        return true;
    };
    return state == "Z" || state == "X";
}

/// What:
///  A child frozen with `SIGSTOP` for as long as a root handler pass runs,
///  and continued again when this value drops.
/// Why:
///  Under the AppArmor `zed` profile the real handler can run only from the installed path,
///  so a control that plants an old root half there must move it aside for each handler pass.
///  A child that read that path during the pass would see this build's root half instead of the planted one,
///  so the child stands still from before the swap until the planted file is back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = pauseChild(child); // SIGSTOP
/// try { runHandler(); } finally { held.release(); } // SIGCONT
/// ```
struct ChildFrozenForTheRootHandler {
    /// The process number this file's own start returned,
    /// which only this control signals.
    pid: libc::pid_t,
}

impl Drop for ChildFrozenForTheRootHandler {
    fn drop(&mut self) {
        // What: `libc::kill(pid, SIGCONT)` lets the frozen child run again.
        // Why:  a child left frozen would hold the rest of the arm until the test ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(child.pid, 'SIGCONT');
        // ```
        let _continued: libc::c_int = unsafe { libc::kill(self.pid, libc::SIGCONT) };
    }
}

/// What:
///  Freeze `child` with `SIGSTOP` and wait until the kernel shows it stopped,
///  or answer nothing when it has already ended.
/// Why:
///  The handler pass must not overlap any instruction the child runs that reads the installed root half.
///  Waiting for the stopped state before the caller swaps the file closes the window a bare signal leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const frozen = stopChild(child); // waits until /proc/<pid>/stat says T
/// ```
fn freeze_the_child_for_the_root_handler(child: &Child) -> Option<ChildFrozenForTheRootHandler> {
    if the_child_has_ended_without_reaping(child) {
        return None;
    }
    // What: the child's own process number as the signal call takes it.
    // Why:  the number came from this control's start of the child, never from a search or a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: libc::pid_t =
        libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
    let stopped: libc::c_int = unsafe { libc::kill(pid, libc::SIGSTOP) };
    if stopped != 0 {
        return None;
    }
    let started: Instant = Instant::now();
    loop {
        let record: String = match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(text) => text,
            Err(_gone) => {
                return Some(ChildFrozenForTheRootHandler {
                    pid,
                });
            }
        };
        // What: the state letter after the command's bracketed name in the process record.
        // Why:  `T` is a stopped process and `t` a tracing stop, both of which will not run until continued.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = record.slice(record.lastIndexOf(')') + 2, record.lastIndexOf(')') + 3);
        // ```
        let state: Option<&str> = record
            .rsplit_once(')')
            .and_then(|(_before, after)| return after.split_whitespace().next());
        if matches!(state, Some("T") | Some("t")) {
            return Some(ChildFrozenForTheRootHandler {
                pid,
            });
        }
        if matches!(state, Some("Z") | Some("X") | None) {
            return None;
        }
        assert!(
            started.elapsed() < WAIT,
            "the child did not stop for the root handler pass before the bound"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///  `fn output_of_the_started_child(child: Child) -> Output` waits for a child this file started itself and answers
///  its status and both streams.
/// Why:
///  the add runs while the arm mounts its clone,
///  so the add's wait cannot be the one `output_of_within_bound` makes;
///  this wait drains both pipes on threads of its own,
///  bounds the wait by `COMMAND_CEILING`,
///  and at the bound ends the child and says so rather than waiting for ever.
///  the group is the one `spawn_owned` made the add lead,
///  which is the add's own process number,
///  so an add that reaches the ceiling ends with everything it started.
///  `refuse_a_second_ending` is the crate's own reading of the answer,
///  so an add that reached the ceiling fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = waitUnderBound(child, child.id, { kept: COMMAND_CEILING, stated: null }, new Uint8Array());
/// answer.refuseASecondEnding(); return answer.output;
/// ```
pub(super) fn output_of_the_started_child(child: Child) -> Output {
    // What: the group the add leads, which `spawn_owned` made the add's own process number.
    // Why:  an add that reaches the ceiling must end together with what the add started.
    let group: libc::pid_t =
        libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
    let answer: Answer = wait_under_bound(
        child,
        Some(group),
        LineBound {
            kept: COMMAND_CEILING,
            stated: None,
        },
        // What: no input, because this arm's commands are given theirs before the wait.
        // Why:  an empty slice leaves the child's standard input as the caller set it.
        b"",
    );
    answer.refuse_a_second_ending("the add this arm started", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// The variable naming which half of a split arm this run is.
const PHASE_VARIABLE: &str = "CLI_GIT_ZFS_ADD_PHASE";

/// The half that writes the record the next half reads.
const BEFORE: &str = "before";

/// The half that reads that record back on the other side of the boot or the cut.
const AFTER: &str = "after";

/// The slot the boot arm fills.
/// The red control replaces the folder of `BOOT_PLANT_SLOT` instead.
const BOOT_SLOT: &str = "boot";

/// The slot whose folder the red control replaces,
/// so that the record cannot match it.
const BOOT_PLANT_SLOT: &str = "boot-plant";

/// The slot the power-loss arm fills.
const POWER_SLOT: &str = "power";
/// The slot the log-only draft arm fills.
const LOG_DRAFT_SLOT: &str = "log-draft";
/// The draft's name in the interrupted clone.
const LOG_DRAFT_NAME: &str = "log-draft.txt";
/// The draft bytes flushed into the clone's intent log.
const LOG_DRAFT_BYTES: &[u8] = b"a flushed draft after the restore\n";

/// The variable that makes the power-loss arm's before half cut the guest's power,
/// once its own work is done.
const CUT_VARIABLE: &str = "CLI_GIT_ZFS_ADD_CUT_POWER";

/// The release the Ubuntu guest driver builds and installs under `extra/`.
const OPENZFS_RELEASE: &str = "2.4.4-1";

/// The device fixture's explicit release selects a guest with its own preloaded module.
const MODULE_RELEASE_VARIABLE: &str = "MONOCHROMATIC_ZFS_FIXTURE_MODULE_RELEASE";

/// What the before halves keep on the guest's own root disk,
/// which a reboot and a cut both keep.
const KEPT_FOLDER: &str = "/root/zfs-add-kept";

/// The pause between two looks at the pool while the add runs.
const POLL: Duration = Duration::from_millis(100);

/// Whether this run is inside the guest,
/// or a skip line on every other machine.
pub(super) fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP binary_zfs_add_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// One required fixture variable.
fn required(variable: &str) -> String {
    return std::env::var(variable).unwrap_or_else(|_error| {
        panic!("{variable} is unset inside the guest, so this arm has no fixture to run against")
    });
}

/// An idle history event can be held after another test has used the sweep allowance.
/// The handler admits an unanswered request in the same window.
/// Leave the actual budget in place and keep serving the add until the existing deadline.
fn idle_sweep_waits_for_work(
    code: Option<i32>,
    report: &str,
) -> bool {
    use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::handler_mode_dispatch::EXIT_REFUSED;
    return code == Some(EXIT_REFUSED)
        && report.lines().any(|line| {
            return line.starts_with("held: the pass budget is spent for this window (")
                && line.ends_with("asks the next trigger to sweep.");
        });
}

/// What:
///  What each log gained since `before`,
///  log after log.
/// Why:
///  Every commit service of these arms keeps a log of its own.
///  The new lines of one can stand before the old lines of another,
///  so one length over all of them cuts in an old log and leaves the new lines out.
///  A log that became shorter was begun anew,
///  so all of it is new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [log, text] of now) gained += text.slice(before.get(log)?.length ?? 0);
/// ```
fn gained_since(
    before: &BTreeMap<PathBuf, String>,
    now: &BTreeMap<PathBuf, String>,
) -> String {
    let mut gained: String = String::new();
    for (log, text) in now {
        let known: usize = before.get(log).map_or(0, String::len);
        gained.push_str(text.get(known..).unwrap_or(text.as_str()));
    }
    return gained;
}

/// The lines of a new service are read although an earlier service's log follows its own.
#[test]
fn the_new_lines_of_one_service_log_are_read_beside_an_older_log() {
    let new_service: PathBuf = PathBuf::from("a-new-service.log");
    let ended_service: PathBuf = PathBuf::from("b-ended-service.log");
    let old_lines: &str = "landed the commit\nexiting\n";
    let new_line: &str = "the clone is kept\n";
    let before: BTreeMap<PathBuf, String> =
        BTreeMap::from([(ended_service.clone(), String::from(old_lines))]);
    let mut now: BTreeMap<PathBuf, String> = before.clone();
    let _none: Option<String> = now.insert(new_service, String::from(new_line));
    assert_eq!(gained_since(&before, &now), new_line);
    let begun_anew: BTreeMap<PathBuf, String> =
        BTreeMap::from([(ended_service, String::from(new_line))]);
    assert_eq!(gained_since(&before, &begun_anew), new_line);
}

/// A refused pass is an error unless it names the idle event allowance.
#[test]
fn only_the_named_idle_sweep_can_wait_for_the_next_request() {
    use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::handler_mode_dispatch::EXIT_REFUSED;
    let line = "held: the pass budget is spent for this window (1000 ms spent, 1000 ms allowed in 60 s from 2026-12-22T05:37:51.003Z). The mark /run/git-worktree-clone-mount-sweeps/another-pass-is-due asks the next trigger to sweep.";
    assert!(idle_sweep_waits_for_work(Some(EXIT_REFUSED), line));
    assert!(!idle_sweep_waits_for_work(None, line));
    assert!(!idle_sweep_waits_for_work(
        Some(EXIT_REFUSED),
        "the clone cannot be mounted"
    ));
    assert!(!idle_sweep_waits_for_work(
        Some(EXIT_REFUSED),
        "held: the pass budget is spent for this window ("
    ));
}

/// Put the shared source file,
/// its permissions,
/// the cache pin and the arm's slot back when dropped,
/// even when an arm fails before its own cleanup.
struct SharedFixtureRestore {
    fixture: Fixture,
    slot: std::cell::RefCell<Option<String>>,
}

/// One Git command of the cleanup whose failure must not panic while a test unwinds.
fn quiet_fixture_git(
    fixture: &Fixture,
    arguments: &[&str],
) {
    let mut command: Command = Command::new("/usr/bin/git");
    command
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .args(arguments);
    let _ = output_of_within_bound(&mut command, COMMAND_CEILING);
}

impl Fixture {
    /// Keep this arm's shared source file,
    /// permissions and slot clean even if it panics.
    fn shared_restore(
        &self,
        slot: Option<&str>,
    ) -> SharedFixtureRestore {
        return SharedFixtureRestore {
            fixture: <Fixture as Clone>::clone(self),
            slot: std::cell::RefCell::new(slot.map(String::from)),
        };
    }
}

impl SharedFixtureRestore {
    /// Name the slot the cleanup clears if the arm ends early.
    fn watch(
        &self,
        slot: &str,
    ) {
        let _old: Option<String> = self.slot.replace(Some(String::from(slot)));
    }

    /// Forget the current slot after the arm cleared it itself.
    fn forget(&self) {
        let _old: Option<String> = self.slot.replace(None);
    }
}

impl Drop for SharedFixtureRestore {
    fn drop(&mut self) {
        let current: Option<String> = self.slot.borrow().clone();
        let fixture: Fixture = <Fixture as Clone>::clone(&self.fixture);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            if let Some(name) = current.as_deref() {
                fixture.clear_the_slot(name);
            }
        }));
        let source_fixture: Fixture = <Fixture as Clone>::clone(&self.fixture);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            if !source_fixture.root.join(".git").is_dir() {
                return;
            }
            let _ = std::fs::write(source_fixture.root.join(PROOF_RETRY_FILE), PROOF_RETRY_BASE);
            let _ = std::fs::set_permissions(
                source_fixture.root.join(PROOF_RETRY_FILE),
                std::fs::Permissions::from_mode(0o644),
            );
            let _ = std::fs::remove_file(source_fixture.root.join("notes-from-source.txt"));
            let _ = std::fs::remove_dir_all(source_fixture.root.join("sub"));
            let exclude: PathBuf = source_fixture.common().join("info").join("exclude");
            if let Ok(bytes) = std::fs::read(exclude.as_path()) {
                let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                let mut kept: String = String::new();
                for line in text.lines() {
                    if line != "sub/.cache/" {
                        kept.push_str(line);
                        kept.push('\n');
                    }
                }
                if kept.is_empty() {
                    let _ = std::fs::remove_file(exclude.as_path());
                } else {
                    let _ = std::fs::write(exclude.as_path(), kept.as_bytes());
                }
            }
            quiet_fixture_git(&source_fixture, &["add", "--", PROOF_RETRY_FILE]);
            quiet_fixture_git(
                &source_fixture,
                &[
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "restore plain",
                    "--",
                    PROOF_RETRY_FILE,
                ],
            );
            source_fixture.write_the_cache_pin();
        }));
    }
}

/// The fixture the arm drives.
#[derive(Clone)]
pub(super) struct Fixture {
    /// The checkout root.
    pub(super) root: PathBuf,
    /// The pool's name.
    pub(super) pool: String,
    /// The OpenZFS userspace.
    pub(super) sbin: String,
    /// Both the Git command and its root handler must use the selected program.
    pub(super) wrapper: PathBuf,
}

/// Only the freshly allocated device and directory number may change between empty guest pools.
/// The guest owner,
/// permissions,
/// dataset evidence and both ACLs remain mandatory.
fn freshly_allocated_parent(
    empty: bool,
    changes: &[CloneFolderField],
) -> bool {
    return empty
        && !changes.is_empty()
        && changes.iter().all(|field| {
            return matches!(field, CloneFolderField::Device | CloneFolderField::Inode);
        });
}

/// The disposable guest retained its device and allocated a new inode on a real pool replacement.
/// Never adopt a change in a nonempty checkout or one that also changes ownership.
#[test]
fn only_a_fresh_guest_checkout_accepts_reallocated_directory_numbers() {
    use CloneFolderField::{
        Device,
        Inode,
        Owner,
    };
    assert!(freshly_allocated_parent(true, &[Device]));
    assert!(freshly_allocated_parent(true, &[Inode]));
    assert!(freshly_allocated_parent(true, &[Device, Inode]));
    assert!(!freshly_allocated_parent(false, &[Inode]));
    assert!(!freshly_allocated_parent(true, &[Inode, Owner]));
    assert!(!freshly_allocated_parent(true, &[]));
}

impl Fixture {
    /// The fixture the driver prepared,
    /// with its repository and its handler readiness written.
    pub(super) fn prepare() -> Fixture {
        let fixture: Fixture = Fixture::bare();
        fixture.retire_the_services_of_this_guest();
        fixture.adopt_the_guest();
        return fixture;
    }

    /// What:
    ///  Write what the guest must hold again after it rebooted or lost power:
    ///  the repository,
    ///  its worktrees folder,
    ///  the handler's readiness and the wrapper's link.
    /// Why:
    ///  The readiness report lives in `/run`,
    ///  which a boot empties,
    ///  and a half after a cut must publish this boot's own identifier before any add reads it.
    fn adopt_the_guest(&self) {
        // The guest driver mounts an empty dataset after recreating the pool.
        // Even a checkout with only a worktrees folder must keep its old identity.
        let fresh_checkout: bool = std::fs::read_dir(&self.root)
            .expect("the guest checkout must already be mounted")
            .next()
            .is_none();
        self.make_the_repository();
        self.make_the_worktrees_folder();
        self.publish_the_worktrees_parent_record(fresh_checkout);
        self.publish_the_readiness();
        self.make_the_wrapper_link();
    }

    /// What:
    ///  Publish the root-owned store's `.parent` record for this fixture's `.claude/worktrees` folder.
    /// Why:
    ///  A fresh add at a slot the mount handler has not recorded declines to Git's own checkout,
    ///  unless the store holds the parent identity the boot gate writes;
    ///  the guest fixture is the boot setup's stand-in,
    ///  so it writes the same record with the product's own writer.
    fn publish_the_worktrees_parent_record(
        &self,
        fresh_checkout: bool,
    ) {
        let store: &Path = Path::new(SLOT_IDENTITY_STORE_PATH);
        let container: &Path = store.parent().expect("the store has a containing folder");
        std::fs::create_dir_all(container).expect("the store's container folder");
        std::fs::set_permissions(container, std::fs::Permissions::from_mode(0o755))
            .expect("the store container's mode");
        let identity: CloneFolderIdentity = self.worktrees_parent_identity();
        match publish_parent_identity_under_root_control(store, &identity, &identity) {
            Ok(()) => {}
            Err(StoreRefusal::ParentAlreadyRecorded {
                fields,
                ..
            }) if freshly_allocated_parent(fresh_checkout, &fields) => {
                // The disposable guest's root disk keeps the record across a pool
                // replacement. Both the device and parent inode can be newly assigned.
                // Use the explicit root handover and retain all slot records.
                self.adopt_the_changed_worktrees_parent();
                println!("adopted the newly allocated parent for the fresh guest checkout");
            }
            Err(error) => panic!("the parent identity did not publish: {error:?}"),
        }
    }

    /// Record an explicit fixture handover through the root adoption operation.
    /// Initial publication refuses to replace an existing record with a different owner.
    fn adopt_the_changed_worktrees_parent(&self) {
        let store: &Path = Path::new(SLOT_IDENTITY_STORE_PATH);
        replace_parent_identity_under_root_control(store, &self.worktrees_parent_identity())
            .expect("the root store adopts the fixture's new owner");
    }

    /// Read the identity the boot gate reads,
    /// after the guest has set the folder's owner.
    /// It carries the GUID of the checkout's dataset,
    /// so the record holds when a power cut gives the dataset another device number.
    fn worktrees_parent_identity(&self) -> CloneFolderIdentity {
        return match hold_the_worktrees_parent(self.root.as_path()) {
            Ok(held) => held.identity,
            Err(refusal) => panic!("the worktrees parent cannot be held: {refusal:?}"),
        };
    }

    /// What:
    ///  Put in place what the built root handler reads for this fixture:
    ///  its configuration,
    ///  this boot's probe record,
    ///  and the account cache dataset with the pin that records it.
    /// Why:
    ///  The proof-retry controls run the built handler's real attach and unmount protocol,
    ///  so the handler must find the design's configuration,
    ///  a passed probe for this boot,
    ///  and the pinned cache dataset its unmount turn opens its staging folder under.
    pub(super) fn prepare_the_real_handler(&self) {
        super::zfs_sweep_guest::write_configuration(
            self.root.as_path(),
            Some(self.container().as_str()),
            Some(self.checkout().as_str()),
        );
        super::zfs_sweep_guest::write_passing_probe_record();
        self.make_the_cache_and_pin();
    }

    /// The dataset mounted as the account's cache for the handler's unmount turn.
    fn cache_dataset(&self) -> String {
        return format!("{}/add-user-cache", self.pool);
    }

    /// The root-owned pin file the handler checks the account cache against.
    fn cache_pin_path() -> PathBuf {
        return PathBuf::from("/var/lib/monochromatic-git-policy-cli/user-cache-pin");
    }

    /// Make the cache dataset mounted at `/root/.cache` and write its pin.
    fn make_the_cache_and_pin(&self) {
        let cache: String = self.cache_dataset();
        if !self.dataset_stands(cache.as_str()) {
            self.zfs_ok(&[
                "create",
                "-p",
                "-o",
                "mountpoint=/root/.cache",
                cache.as_str(),
            ]);
        }
        self.write_the_cache_pin();
    }

    /// Record the mounted cache dataset and its root inode in the pin file.
    fn write_the_cache_pin(&self) {
        let facts: std::fs::Metadata =
            std::fs::metadata("/root/.cache").expect("the account cache's metadata");
        let pin: String = format!(
            "{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{}\",\"root-inode\":\"{}\",\"device\":\"{}\"}}\n",
            self.cache_dataset(),
            facts.ino(),
            facts.dev()
        );
        let path: PathBuf = Self::cache_pin_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("the pin folder");
        }
        std::fs::write(path.as_path(), pin).expect("the cache pin is written");
        std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o644))
            .expect("the pin's mode");
    }

    /// Remove the pin so a settle's staging folder refuses until it is restored.
    fn remove_the_cache_pin(&self) {
        let _removed: std::io::Result<()> = std::fs::remove_file(Self::cache_pin_path());
    }

    /// The clone made last,
    /// or nothing when the container holds none.
    /// While an add or a recovery is served,
    /// that is the clone whose request a real history event would name.
    fn clone_made_last(&self) -> Option<String> {
        let container: String = self.container();
        let listed: Output = self.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-s",
            "createtxg",
            "-d",
            "1",
            "-t",
            "filesystem",
            container.as_str(),
        ]);
        if !listed.status.success() {
            return None;
        }
        return String::from_utf8_lossy(listed.stdout.as_slice())
            .lines()
            .rfind(|name| return *name != container)
            .map(String::from);
    }

    /// Run one pass of the built root handler's default sweep,
    /// started the way ZFS starts it:
    /// a real history event names its pool and its dataset.
    /// Without the dataset the handler cannot see that the event's clone waits for an answer,
    /// and once its budget of one second per minute is spent it holds the sweep,
    /// so the request waits until its bound.
    pub(super) fn run_the_real_handler(&self) {
        self.run_the_real_handler_naming(self.clone_made_last());
    }

    /// One pass of the built root handler for a history event that names `named`,
    /// a line printed when the pass is held for its spent budget.
    fn run_the_real_handler_naming(
        &self,
        named: Option<String>,
    ) {
        // What: every simulated history event gets a sweep window of its own.
        // Why:  the arm polls the handler far faster than ZFS events arrive, and a spent budget would make the sweep refuse an add's pending origin snapshot request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // forgetTheSweepWindow(); runHandler(named);
        // ```
        super::zfs_sweep_guest::forget_the_sweep_window();
        let binary: PathBuf =
            super::support_installed_name::installed_name_for("add-handler", &self.wrapper);
        // What: under `zed` the handler starts at the installed path, so an old-root stand-in there is
        //  set aside for this start and put back after it.
        // Why:  the `zed` profile allows executing the handler only at its installed path, and the old-root
        //  controls need their help text at that same path while the real handler still mounts clones.
        let restored: Option<InstalledRootHalfSetAside> = if crate::zfs_zed_profile_is_enforced() {
            let set_aside: InstalledRootHalfSetAside = InstalledRootHalfSetAside::take();
            crate::support_installed_name::install_root_half(self.wrapper.as_path());
            Some(set_aside)
        } else {
            None
        };
        let mut command: Command = if restored.is_some() {
            super::support_installed_name::installed_handler_command()
        } else {
            super::support_installed_name::handler_command(binary.as_path())
        };
        command
            .env(
                "PATH",
                format!(
                    "{}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
                    self.sbin
                ),
            )
            .env(
                "LD_LIBRARY_PATH",
                format!("{}/lib", self.sbin.trim_end_matches("/sbin")),
            );
        if let Some(clone) = named {
            command
                .env("ZEVENT_POOL", self.pool.as_str())
                .env("ZEVENT_HISTORY_DSNAME", clone);
        }
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the root handler's sweep runs within the arm's ceiling");
        if idle_sweep_waits_for_work(
            output.status.code(),
            &String::from_utf8_lossy(&output.stderr),
        ) {
            println!(
                "HELD {}",
                String::from_utf8_lossy(&output.stderr).trim_end()
            );
        }
        if !output.status.success()
            && !idle_sweep_waits_for_work(
                output.status.code(),
                &String::from_utf8_lossy(&output.stderr),
            )
        {
            panic!(
                "the root handler sweep failed ({:?}): stdout `{}`, stderr `{}`",
                output.status.code(),
                String::from_utf8_lossy(output.stdout.as_slice()),
                String::from_utf8_lossy(output.stderr.as_slice())
            );
        }
    }

    /// What:
    ///  Run one pass of the real root handler while `child` is frozen,
    ///  so no instruction of the child reads the installed root half during the swap.
    /// Why:
    ///  A control that planted an old root half there must have it stand for every look the child makes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const frozen = freezeChild(child);
    /// try { runTheRealHandler(); } finally { frozen.release(); }
    /// ```
    pub(super) fn run_the_real_handler_while_the_child_is_frozen(
        &self,
        child: &Child,
    ) {
        // What: the freeze is held across the handler call, and its drop continues the child after the old file is back.
        // Why:  the handler's own drop restores the planted root half before this guard continues the child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // using frozen = freezeTheChild(child);
        // this.runTheRealHandler();
        // ```
        let _frozen: Option<ChildFrozenForTheRootHandler> =
            freeze_the_child_for_the_root_handler(child);
        self.run_the_real_handler();
    }

    /// What:
    ///  Serve the real handler until this test's add child ends.
    /// Why:
    ///  an add started with no stop switch waits for the handler to answer its requests.
    pub(super) fn serve_the_real_handler_until_end(
        &self,
        child: &Child,
    ) {
        self.serve_the_real_handler_until_the_child_ends(child, None);
    }

    /// What:
    ///  Serve the real handler until this test's add child ends,
    ///  never answering a request the add wrote at its stop boundary.
    /// Why:
    ///  the stop switch ends the add right after it writes its request,
    ///  and a handler pass in that gap would answer a request the stopped add's state must leave waiting;
    ///  while the child stands still nothing it writes changes,
    ///  so after freezing it this helper reads the waiting properties before it serves.
    pub(super) fn serve_the_real_handler_until_end_at_stop(
        &self,
        child: &Child,
        name: &str,
        stop_after: &str,
    ) {
        self.serve_the_real_handler_until_the_child_ends(child, Some((name, stop_after)));
    }

    /// Serve the real handler until `child` ends,
    /// leaving the stop's own request waiting when one is named.
    fn serve_the_real_handler_until_the_child_ends(
        &self,
        child: &Child,
        stop: Option<(&str, &str)>,
    ) {
        let started: Instant = Instant::now();
        while started.elapsed() < WAIT {
            if the_child_has_ended_without_reaping(child) {
                return;
            }
            self.run_the_real_handler_unless_a_stopped_request_waits(child, stop);
            std::thread::sleep(POLL);
        }
        panic!("the add did not end before the bound while the real handler served it");
    }

    /// Run one handler pass with `child` frozen,
    /// unless the request its stop writes is waiting.
    fn run_the_real_handler_unless_a_stopped_request_waits(
        &self,
        child: &Child,
        stop: Option<(&str, &str)>,
    ) {
        // What: the child frozen across the handler pass and the look at its waiting properties.
        // Why:  the look must see the same bytes the child left, and the guard continues it when this returns.
        let _frozen: Option<ChildFrozenForTheRootHandler> =
            freeze_the_child_for_the_root_handler(child);
        if let Some((name, stop_after)) = stop
            && self.the_stop_request_waits(name, stop_after)
        {
            return;
        }
        self.run_the_real_handler();
    }

    /// Whether the request the add writes just before `stop_after` is waiting on the slot's clone.
    fn the_stop_request_waits(
        &self,
        name: &str,
        stop_after: &str,
    ) -> bool {
        let clone: String = self.clone(name);
        if !self.dataset_stands(clone.as_str()) {
            return false;
        }
        if stop_after == "mount-intent" {
            return self.intent_value(clone.as_str()).ends_with(":mount");
        }
        if stop_after == "origin-snapshot-mount-request" {
            let request: String = self.zfs_value(ORIGIN_SNAPSHOT_REQUEST_PROPERTY, clone.as_str());
            return request.split('|').nth(2) == Some("mount");
        }
        return false;
    }

    /// Serve the real handler until the add writes a new waiting marker or ends.
    fn serve_the_real_handler_until_the_next_hold_or_end(
        &self,
        child: &Child,
        until: &Path,
        previous: &str,
    ) -> Option<String> {
        let started: Instant = Instant::now();
        loop {
            if the_child_has_ended_without_reaping(child) {
                return None;
            }
            self.run_the_real_handler_while_the_child_is_frozen(child);
            let now: String = waiting_text(until);
            if !now.is_empty() && now != previous {
                return Some(now);
            }
            assert!(
                started.elapsed() < WAIT,
                "the add did not reach its next hold or end before the bound while the real handler served it"
            );
            std::thread::sleep(POLL);
        }
    }

    /// Run one add to its end while the built root handler serves its attach and unmount requests.
    fn run_add_with_the_real_handler(
        &self,
        name: &str,
    ) -> Output {
        let mut command: Command = self.add_command(name, None);
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        self.serve_the_real_handler_until_end(&child);
        return output_of_the_started_child(child);
    }

    /// The command that removes one slot through the built wrapper.
    fn remove_command(
        &self,
        name: &str,
    ) -> Command {
        let mut command: Command = Command::new(self.bin_folder().join("git"));
        command
            .args([
                "worktree",
                "remove",
                "--force",
                "--",
                self.slot(name).to_str().expect("a text path"),
            ])
            .current_dir(self.root.as_path())
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.bin_folder().display()),
            )
            .env("HOME", self.home_folder())
            .env("XDG_RUNTIME_DIR", self.runtime_folder())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
            )
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        return command;
    }

    /// The fixture paths before it touches the pool,
    /// for the halves that must import the pool before they can read or write anything on it.
    pub(super) fn bare() -> Fixture {
        let root: PathBuf = PathBuf::from(required(ROOT_VARIABLE));
        let pool: String = required(POOL_VARIABLE);
        let sbin: String = required(SBIN_VARIABLE);
        return Fixture {
            root,
            pool,
            sbin,
            wrapper: PathBuf::from(crate::support_program_names_and_time_bound::built_wrapper()),
        };
    }

    /// The checkout's dataset name.
    fn checkout(&self) -> String {
        return format!("{}/ROOT/home/{CHECKOUT_LEAF}", self.pool);
    }

    /// The clone container's dataset name.
    fn container(&self) -> String {
        return format!("{}/ROOT/home/{CONTAINER_LEAF}", self.pool);
    }

    /// The common Git directory.
    pub(super) fn common(&self) -> PathBuf {
        return self.root.join(".git");
    }

    /// The records' home.
    fn home(&self) -> PathBuf {
        return self
            .common()
            .join("monochromatic-git-policy-cli")
            .join("worktree-clones")
            .join("v1");
    }

    /// The slot at one name.
    pub(super) fn slot(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.root.join(".claude").join("worktrees").join(name);
    }

    /// The clone dataset at one name.
    pub(super) fn clone(
        &self,
        name: &str,
    ) -> String {
        return format!("{}/{}", self.container(), name);
    }

    /// A repository with two files,
    /// one commit,
    /// and the trash place ignored.
    /// The arms share one checkout,
    /// so the second arm finds the first's commit.
    fn make_the_repository(&self) {
        if self.root.join(".git").is_dir() {
            return;
        }
        std::fs::write(self.root.join(".gitignore"), b".claude/\n").expect("the ignore rule");
        std::fs::write(self.root.join("plain.txt"), b"plain\n").expect("the tracked file");
        std::fs::write(self.root.join("second.txt"), b"second\n").expect("the second file");
        std::fs::write(
            self.root.join("Cargo.toml"),
            b"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n",
        )
        .expect("the root Cargo manifest");
        std::fs::create_dir_all(self.root.join("kept").join("target"))
            .expect("the kept target folder");
        std::fs::write(
            self.root.join("kept").join("Cargo.toml"),
            b"[package]\nname = \"kept\"\nversion = \"0.0.0\"\n",
        )
        .expect("the kept package manifest");
        std::fs::write(
            self.root.join("kept").join("target").join("kept.txt"),
            b"kept\n",
        )
        .expect("the tracked file below a target folder");
        // A file written in the same second as the index is a racy entry, which
        // the clean check refuses to vouch for; the fixture waits one second so
        // the index's record proves the bytes.
        std::thread::sleep(std::time::Duration::from_secs(1));
        self.git(&["init", "--quiet", "--initial-branch=main"]);
        self.git(&["add", "."]);
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ]);
    }

    /// The folder the route's slots live in.
    fn make_the_worktrees_folder(&self) {
        let parent: PathBuf = self.root.join(".claude").join("worktrees");
        std::fs::create_dir_all(parent.as_path()).expect("the worktrees folder");
        std::fs::set_permissions(parent.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("the folder's mode");
    }

    /// The readiness report the add's preflight requires,
    /// written as the boot unit would.
    fn publish_the_readiness(&self) {
        let file: ReadinessFile = ReadinessFile::live();
        file.prepare().expect("the readiness directory");
        let boot: String = std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .expect("this boot's identifier")
            .trim()
            .to_string();
        let record: ReadinessRecord = ReadinessRecord {
            boot,
            pool_name: self.pool.clone(),
            pool_state: ReadyState::Ready,
            checkout_path: self.root.display().to_string(),
            checkout_state: ReadyState::Ready,
            sweep_nonce: None,
            sweep_state: SweepState::Never,
            time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        };
        file.publish(&record).expect("the readiness report");
    }

    /// The folder the wrapper is linked into,
    /// outside the checkout so the source stays clean.
    pub(super) fn bin_folder(&self) -> PathBuf {
        return PathBuf::from("/root/zfs-add-bin");
    }

    /// The home folder the wrappers and Git run with,
    /// outside the checkout.
    pub(super) fn home_folder(&self) -> PathBuf {
        return PathBuf::from("/root/zfs-add-home");
    }

    /// The session's runtime folder,
    /// which the account companion keeps its scratch in,
    /// made beside the home folder so the add's own environment is the one a session gives it.
    pub(super) fn runtime_folder(&self) -> PathBuf {
        let folder: PathBuf = PathBuf::from("/root/zfs-add-runtime");
        std::fs::create_dir_all(folder.as_path()).expect("the runtime folder");
        std::fs::set_permissions(folder.as_path(), std::fs::Permissions::from_mode(0o700))
            .expect("the runtime folder's mode");
        return folder;
    }

    /// Retire every commit service a control of this guest left running,
    /// so only the service of the waking command can claim the ask it makes.
    /// Why:
    ///  A service lives three hours idle and watches this repository's work queue.
    ///  An earlier test's service could claim the waking command's maintenance item
    ///  and settle the add without the hold this arm asked for.
    fn retire_the_services_of_this_guest(&self) {
        let mut sockets: Vec<PathBuf> = Vec::new();
        let mut runtime_dirs: Vec<PathBuf> = vec![self.runtime_folder()];
        if let Ok(listing) = std::fs::read_dir("/run/cli-git-arm") {
            for entry in listing.flatten() {
                runtime_dirs.push(entry.path());
            }
        }
        for runtime in runtime_dirs {
            let socket_dir: PathBuf = runtime.join("monochromatic-git-policy-cli");
            let Ok(listing) = std::fs::read_dir(socket_dir.as_path()) else {
                continue;
            };
            for entry in listing.flatten() {
                if entry.path().extension().is_some_and(|found| {
                    return found == "sock";
                }) {
                    sockets.push(entry.path());
                }
            }
        }
        for socket in &sockets {
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(
                &git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket.clone()),
            );
        }
        let started: Instant = Instant::now();
        let bound: std::time::Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER;
        while started.elapsed() < bound
            && sockets.iter().any(|socket| {
                return socket.exists();
            })
        {
            std::thread::sleep(POLL);
        }
    }

    /// The test build can die at an exact step.
    /// The release excludes those switches.
    /// Only after that step may the guest use a separately verified release for recovery.
    fn select_recovery_program(&mut self) {
        let Some(program) = std::env::var_os("CLI_GIT_ZFS_ADD_RECOVERY_WRAPPER") else {
            return;
        };
        let path = PathBuf::from(program);
        assert!(
            path.is_absolute() && path.is_file(),
            "expected a guest executable at {}",
            path.display()
        );
        self.wrapper = path;
        self.make_the_wrapper_link();
        eprintln!(
            "using {} for both recovery and the mount handler",
            self.wrapper.display()
        );
    }

    /// The link the arm starts as `git`.
    pub(super) fn make_the_wrapper_link(&self) {
        let bin: PathBuf = self.bin_folder();
        std::fs::create_dir_all(bin.as_path()).expect("the bin folder");
        std::fs::create_dir_all(self.home_folder().as_path()).expect("the home folder");
        let link: PathBuf = bin.join("git");
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        std::os::unix::fs::symlink(&self.wrapper, link.as_path()).expect("the wrapper's git link");
        self.make_the_installed_root_copy_link();
    }

    /// What:
    ///  Put this build's root half at the path the account half asks for its help,
    ///  as the product's install puts it there.
    /// Why:
    ///  With it there the add's help probe names the origin snapshot mount request,
    ///  so the add takes the new order:
    ///  the snapshot first and the capture from it.
    fn make_the_installed_root_copy_link(&self) {
        let folder: PathBuf = PathBuf::from(INSTALLED_ROOT_HALF_FOLDER);
        std::fs::create_dir_all(folder.as_path()).expect("the root half's folder");
        let link: PathBuf = folder.join(INSTALLED_ROOT_HALF_NAME);
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        std::os::unix::fs::symlink(&self.wrapper, link.as_path())
            .expect("the installed root half's link");
    }

    /// What:
    ///  Put a root half at the installed path whose help names no origin snapshot mount request,
    ///  like a release older than this one.
    /// Why:
    ///  The old-order arms must keep testing the capture-before-snapshot path,
    ///  and the new root half would make every add take the new order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const old = fixture.root_half_without_the_request(); // restores on drop
    /// ```
    fn root_half_without_the_request(&self) -> RootHalfWithoutTheRequest {
        let link: PathBuf =
            PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        std::fs::write(
            link.as_path(),
            b"#!/bin/sh\necho 'usage: history_event-mount_git_worktree_clone_datasets'\nexit 0\n",
        )
        .expect("the old root half is written");
        std::fs::set_permissions(link.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("the old root half's mode");
        return RootHalfWithoutTheRequest {
            wrapper: self.wrapper.clone(),
        };
    }

    /// Run one `zfs` command and answer its output.
    pub(super) fn zfs(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.openzfs("zfs", arguments);
    }

    /// Run one OpenZFS program and answer its output.
    fn openzfs(
        &self,
        program: &str,
        arguments: &[&str],
    ) -> Output {
        // What: one OpenZFS program of the guest, built as the command the bounded wait takes.
        // Why:  a pool command a full pool or a busy dataset holds answering would hold the guest run, and the arm's
        //  ceiling is what ends it.
        let mut command: Command = Command::new(program);
        command
            .args(arguments)
            .env(
                "PATH",
                format!(
                    "{}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
                    self.sbin
                ),
            )
            .env(
                "LD_LIBRARY_PATH",
                format!("{}/lib", self.sbin.trim_end_matches("/sbin")),
            );
        return output_of_within_bound(&mut command, COMMAND_CEILING)
            .unwrap_or_else(|error| panic!("{program} {arguments:?} could not run: {error}"));
    }

    /// Run one `zfs` command and require success.
    pub(super) fn zfs_ok(
        &self,
        arguments: &[&str],
    ) {
        let output: Output = self.zfs(arguments);
        assert!(
            output.status.success(),
            "zfs {arguments:?} was refused: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }

    /// Run one `zpool` command and require success.
    fn zpool_ok(
        &self,
        arguments: &[&str],
    ) {
        let output: Output = self.openzfs("zpool", arguments);
        assert!(
            output.status.success(),
            "zpool {arguments:?} was refused: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }

    /// One `zfs get -H -o value <property>` answer,
    /// trimmed.
    fn zfs_value(
        &self,
        property: &str,
        dataset: &str,
    ) -> String {
        let output: Output = self.zfs(&["get", "-H", "-o", "value", property, dataset]);
        assert!(
            output.status.success(),
            "zfs get {property} {dataset} was refused: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// Check the storage pool's identity independently of the root dataset that shares its name.
    fn check_the_pool_guid(
        &self,
        record: &BindingRecord,
    ) {
        let output: Output =
            self.openzfs("zpool", &["get", "-H", "-o", "value", "guid", &self.pool]);
        assert!(
            output.status.success(),
            "zpool get guid {} was refused: {}",
            self.pool,
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        let live: String = String::from_utf8(output.stdout).expect("the pool's decimal GUID");
        assert_ne!(
            live.trim(),
            self.dataset_guid(&self.pool),
            "the guest must distinguish the pool from its root dataset"
        );
        assert_eq!(
            record.pool_guid.file_name(),
            live.trim(),
            "poolGuid must match zpool get guid for {}",
            self.pool
        );
    }

    /// The live GUID of one dataset,
    /// as the record writes it.
    fn dataset_guid(
        &self,
        dataset: &str,
    ) -> String {
        return self.zfs_value("guid", dataset);
    }

    /// The live GUID of one dataset,
    /// or nothing when it does not stand.
    /// Why one question and not a look followed by a read:
    ///  the commit service destroys what a stopped add left,
    ///  and it may do so between the two.
    fn guid_if_it_stands(
        &self,
        dataset: &str,
    ) -> Option<String> {
        let output: Output = self.zfs(&["get", "-H", "-o", "value", "guid", dataset]);
        if !output.status.success() {
            return None;
        }
        return Some(
            String::from_utf8_lossy(output.stdout.as_slice())
                .trim()
                .to_string(),
        );
    }

    /// The device number the kernel assigned the checkout's mount,
    /// which `F16` says is anonymous and need not come back,
    /// and which the record therefore never holds.
    fn device_of_the_slot(
        &self,
        name: &str,
    ) -> u64 {
        return std::fs::metadata(self.slot(name).as_path())
            .expect("the slot folder's metadata")
            .dev();
    }

    /// Whether a dataset answers the pool.
    pub(super) fn dataset_stands(
        &self,
        dataset: &str,
    ) -> bool {
        return self
            .zfs(&["list", "-H", "-o", "name", dataset])
            .status
            .success();
    }

    /// Run one real Git command in the checkout and require success.
    pub(super) fn git(
        &self,
        arguments: &[&str],
    ) -> String {
        // What: one real Git command of the fixture, built as the command the bounded wait takes.
        // Why:  a Git a lock or a slow disk holds answering would hold the guest run, and the arm's ceiling ends it.
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(self.root.as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
            )
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .args(arguments);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .unwrap_or_else(|error| panic!("git {arguments:?} could not run: {error}"));
        assert!(
            output.status.success(),
            "git {arguments:?} was refused ({:?}): stdout `{}`, stderr `{}`",
            output.status.code(),
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    }

    /// The binding one slot holds,
    /// or nothing.
    fn binding(
        &self,
        name: &str,
    ) -> Option<BindingRecord> {
        let path: PathBuf = self.home().join(format!("{name}.binding"));
        let text: String = std::fs::read_to_string(path.as_path()).ok()?;
        return Some(
            parse_binding(text.as_bytes())
                .unwrap_or_else(|refusal| panic!("the binding of {name} is refused: {refusal:?}")),
        );
    }

    /// One wrapper command of the add,
    /// with the harness's hermetic environment and its streams captured.
    fn add_command_runner(&self) -> Command {
        return self.command_runner_with_program(self.bin_folder().join("git").as_path());
    }

    /// One command with the add's hermetic environment and captured streams.
    fn command_runner_with_program(
        &self,
        program: &Path,
    ) -> Command {
        let mut command: Command = Command::new(program);
        command
            .current_dir(self.root.as_path())
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.bin_folder().display()),
            )
            .env("HOME", self.home_folder())
            .env("XDG_RUNTIME_DIR", self.runtime_folder())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
            )
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .env_remove(STOP_VARIABLE)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        return command;
    }

    /// One wrapper command in a chosen directory under an AppArmor profile.
    fn wrapper_under_profile_at(
        &self,
        directory: &Path,
        profile: &str,
        arguments: &[&str],
    ) -> Command {
        let aa_exec: PathBuf = aa_exec_program();
        let mut command: Command = self.command_runner_with_program(aa_exec.as_path());
        command.current_dir(directory);
        command.args(["--profile", profile, "--"]);
        command.arg(self.bin_folder().join("git"));
        command.args(arguments);
        return command;
    }

    /// What:
    ///  One add's command under `strace`,
    ///  with its first `tgkill` delayed so the stop switch's signal falls after the last step's request.
    /// Why:
    ///  the stop switch sends itself `SIGKILL` the line after it writes its request,
    ///  and that gap is too short for the arm's poll to see;
    ///  delaying the signal makes the request wait in the open for a handler pass,
    ///  as a slow host leaves it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const command = straceAdd(addCommand(name, stopAfter), trace, 5);
    /// ```
    fn add_command_with_the_stop_delayed(
        &self,
        name: &str,
        stop_after: &str,
        trace: &Path,
    ) -> Command {
        // What: the add's command before the tracer wraps it.
        // Why:  the tracer needs the same words, directory and environment the add starts with.
        let inner: Command = self.add_command(name, Some(stop_after));
        // What: the installed `strace`,
        //  which delays the add's own first signal in the test build.
        // Why:  the guest's package list installs it, and no other tracer reaches the request-write gap.
        let tracer: PathBuf = super::strace::strace_program().expect("strace is installed");
        // What: the traced add command.
        // Why:  its `--inject` line holds the `tgkill` call that the stop switch sends itself.
        let mut command: Command = Command::new(tracer);
        command
            .arg("--quiet")
            .arg(format!("--output={}", trace.display()))
            .arg("--trace=tgkill")
            .arg(format!(
                "--inject=tgkill:delay_enter={STOP_GAP_SECONDS}s:when=1"
            ))
            .arg(inner.get_program())
            .args(inner.get_args());
        // What: the outer command starts with no inherited variables,
        //  and the inner command's own variables are copied onto it.
        // Why:  the add's hermetic environment must reach the wrapper unchanged through the tracer.
        command.env_clear();
        for (key, setting) in inner.get_envs() {
            if let Some(value) = setting {
                command.env(key, value);
            }
        }
        if let Some(directory) = inner.get_current_dir() {
            command.current_dir(directory);
        }
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        return command;
    }

    /// One add's command,
    /// with the harness's hermetic environment.
    fn add_command(
        &self,
        name: &str,
        stop_after: Option<&str>,
    ) -> Command {
        let mut command: Command = self.add_command_runner();
        command.args([
            "worktree",
            "add",
            self.slot(name).to_str().expect("a text path"),
        ]);
        if let Some(step) = stop_after {
            command.env(STOP_VARIABLE, step);
        }
        return command;
    }

    /// One add's command that makes a named branch at the slot.
    pub(super) fn add_command_making_a_branch(
        &self,
        name: &str,
        branch: &str,
    ) -> Command {
        let mut command: Command = self.add_command_runner();
        command.args([
            "worktree",
            "add",
            "-b",
            branch,
            self.slot(name).to_str().expect("a text path"),
        ]);
        return command;
    }

    /// Run one add to its end,
    /// mounting the clone when it appears.
    pub(super) fn run_add(
        &self,
        name: &str,
    ) -> Output {
        // What: the add, started in a group of its own and ended with this test thread however the arm ends.
        // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next arm.
        let mut command: Command = self.add_command(name, None);
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        self.mount_when_the_clone_appears(name, &child);
        return output_of_the_started_child(child);
    }

    /// Run one add while nothing answers its mount requests,
    /// so a clone that stands unmounted stays unmounted until the add has answered.
    /// Why:
    ///  `run_add` mounts the clone as soon as it sees it,
    ///  and the words of an answer that names the mount would then depend on which of the two came first.
    pub(super) fn run_add_while_nothing_mounts(
        &self,
        name: &str,
    ) -> Output {
        let mut command: Command = self.add_command(name, None);
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        return output_of_the_started_child(child);
    }

    /// While the add runs,
    /// serve the clone's mount and unmount requests at the slot as root,
    /// and file the receipt the unmount request waits for.
    fn mount_when_the_clone_appears(
        &self,
        name: &str,
        child: &Child,
    ) {
        let started: Instant = Instant::now();
        while started.elapsed() < WAIT {
            // What: the poll asks whether the add ended, read without reaping it.
            // Why:  `Child::try_wait` would reap the add, and the bounded wait beside this poll reads the add's own
            //  start time from the process's record.
            if the_child_has_ended_without_reaping(child) {
                return;
            }
            self.serve_one_clone_step(name);
            std::thread::sleep(POLL);
        }
    }

    /// What:
    ///  Serve one poll of the clone's durable intent as the guest's own mount and receipt stand-in.
    /// Why:
    ///  The add's proof-retry settle asks the handler to unmount and waits for its receipt,
    ///  while this fixture mounts the clone as root and runs no handler;
    ///  this step answers each request with the kernel's own mount and the product's receipt.
    ///  The receipt is the crate's own writer,
    ///  so its grammar is proved by the same reader the add uses.
    ///  A mount request first publishes the slot's first-observation identity record,
    ///  as the built root handler's sweep does before its attach,
    ///  so the clone this stand-in mounts carries the record a later removal's unmount turn requires.
    fn serve_one_clone_step(
        &self,
        name: &str,
    ) {
        let clone: String = self.clone(name);
        let slot: PathBuf = self.slot(name);
        if !self.dataset_stands(clone.as_str()) || !slot.is_dir() {
            return;
        }
        self.serve_one_origin_snapshot_step(clone.as_str());
        let intent: String = self.intent_value(clone.as_str());
        if intent.ends_with(":mount") && self.mounted_at(slot.as_path()) == false {
            self.ensure_the_slot_identity_record(name);
            // What: the mount of the add's clone at its slot, built as the command the bounded wait takes.
            // Why:  a `mount` the kernel holds answering would hold the guest run.
            let mut mount: Command = Command::new("/usr/bin/mount");
            mount.args([
                "-t",
                "zfs",
                "-o",
                "nosuid,nodev",
                clone.as_str(),
                slot.to_str().expect("a text path"),
            ]);
            let _mounted: Output = output_of_within_bound(&mut mount, COMMAND_CEILING)
                .expect("the mount runs and answers within the arm's ceiling");
            return;
        }
        if intent.ends_with(":unmount") {
            if self.mounted_at(slot.as_path()) {
                // What: the unmount of one slot's clone, built as the command the bounded wait takes.
                // Why:  a `umount` the kernel holds answering would hold the guest run.
                let mut unmount: Command = Command::new("/usr/bin/umount");
                unmount.arg(slot.as_path());
                let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                    .expect("the unmount runs and answers within the arm's ceiling");
                assert!(
                    unmounted.status.success(),
                    "the clone at {} cannot be unmounted: {}",
                    slot.display(),
                    String::from_utf8_lossy(unmounted.stderr.as_slice())
                );
            }
            let parsed =
                parse_mount_intent(intent.as_str()).expect("the unmount intent is the route's own");
            assert_eq!(parsed.operation, MountOperation::Unmount);
            let nonce: RequestNonce = parsed.nonce;
            let Some(guid) = self.guid_if_it_stands(clone.as_str()) else {
                return;
            };
            let dataset: DatasetGuid =
                DatasetGuid::parse(guid.as_str()).expect("the clone's GUID is canonical");
            let receipt: CloneMountReceipt = CloneMountReceipt {
                dataset,
                operation: MountOperation::Unmount,
                nonce,
                outcome: ReceiptOutcome::Done,
                mount: None,
                failed_step: None,
                errno: None,
                boot: this_boot(),
                time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice(),
                said: None,
            };
            ReceiptsFolder::live()
                .publish(&receipt)
                .expect("the unmount receipt is filed");
        }
    }

    /// What:
    ///  Publish this slot's first-observation identity record when the store holds none,
    ///  before the stand-in mounts the clone over the empty slot folder.
    /// Why:
    ///  The built root handler's sweep records the slot folder's identity before its attach,
    ///  and the unmount turn of a removal served by that handler requires the record;
    ///  this fixture is the handler's stand-in for the mount request,
    ///  so it writes the slot's own record with the product's own writer and never another slot's.
    fn ensure_the_slot_identity_record(
        &self,
        name: &str,
    ) {
        let store: &Path = Path::new(SLOT_IDENTITY_STORE_PATH);
        // What: open the store the way root does before reading whether this slot has a record.
        // Why:  a record already standing belongs to this slot's earlier mount and is reused as the route does.
        let held: SlotIdentityStore = match SlotIdentityStore::open_under_root_control(store) {
            Ok(held) => held,
            Err(refusal) => panic!(
                "the slot identity store does not open: {}",
                refusal.message()
            ),
        };
        match held.slot(name) {
            Ok(_recorded) => return,
            Err(StoreRefusal::NoSlotRecord {
                ..
            }) => {}
            Err(refusal) => panic!(
                "the slot identity record at `{name}` cannot be read: {}",
                refusal.message()
            ),
        }
        // What: observe the empty slot folder and publish its identity, the two calls the sweep makes.
        // Why:  only the folder the step opens is recorded, and a publication that lost a race keeps the winner's record.
        let request: HoldCloneSlotRequest = HoldCloneSlotRequest {
            checkout: self.root.as_path(),
            slot: name,
            store,
        };
        let observed = match observe_the_clone_slot_under_root_control(&request) {
            Ok(observed) => observed,
            Err(refusal) => panic!(
                "the slot `{name}` cannot be observed before its clone mounts: {}",
                refusal.message()
            ),
        };
        match publish_slot_identity_under_root_control(
            store,
            name,
            &observed.slot_identity,
            &observed.parent_identity,
        ) {
            Ok(()) => {}
            Err(StoreRefusal::SlotAlreadyRecorded {
                ..
            }) => {}
            Err(refusal) => panic!(
                "the slot identity record at `{name}` does not publish: {}",
                refusal.message()
            ),
        }
    }

    /// What:
    ///  Serve one poll of the clone's origin snapshot mount or unmount request
    ///  as the guest's own read-only mount and receipt stand-in.
    /// Why:
    ///  The add asks the installed root half to mount its origin snapshot read-only at a private path
    ///  and reads the capture from there,
    ///  while this fixture mounts the snapshot as root and runs no handler;
    ///  this step answers the request with the kernel's own read-only mount and the product's receipt.
    fn serve_one_origin_snapshot_step(
        &self,
        clone: &str,
    ) {
        let request: String = self.zfs_value(ORIGIN_SNAPSHOT_REQUEST_PROPERTY, clone);
        let fields: Vec<&str> = request.split('|').collect();
        if fields.len() != 9 || fields[0] != "v1" {
            return;
        }
        let nonce: String = String::from(fields[1]);
        let operation: &str = fields[2];
        let Ok(clone_guid) = DatasetGuid::parse(fields[3]) else {
            return;
        };
        let Ok(request_nonce) = RequestNonce::parse(nonce.as_str()) else {
            return;
        };
        let receipts: ReceiptsFolder =
            ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0);
        let nonce_folder: PathBuf = Path::new(ORIGIN_SNAPSHOT_MOUNTS_FOLDER).join(nonce.as_str());
        let private: PathBuf = nonce_folder.join("snapshot");
        let already_done = receipts
            .read(clone_guid)
            .ok()
            .flatten()
            .is_some_and(|receipt| {
                return receipt.nonce == request_nonce
                    && receipt.operation == MountOperation::Mount
                    && receipt.outcome == ReceiptOutcome::Done;
            });
        match (operation, already_done) {
            ("mount", true) if private.is_dir() => return,
            ("mount", _) => {
                let origin: String = self.zfs_value("origin", clone);
                if origin.is_empty() {
                    return;
                }
                let base: &Path = Path::new(ORIGIN_SNAPSHOT_MOUNTS_FOLDER);
                std::fs::create_dir_all(base).expect("the origin snapshot mounts folder");
                std::fs::set_permissions(base, std::fs::Permissions::from_mode(0o711))
                    .expect("the mounts folder's mode");
                let _made: std::io::Result<()> = std::fs::remove_dir_all(nonce_folder.as_path());
                std::fs::create_dir_all(nonce_folder.as_path()).expect("the private folder");
                std::fs::set_permissions(
                    nonce_folder.as_path(),
                    std::fs::Permissions::from_mode(0o711),
                )
                .expect("the private folder's mode");
                std::fs::create_dir(private.as_path()).expect("the snapshot mount point");
                std::fs::set_permissions(private.as_path(), std::fs::Permissions::from_mode(0o711))
                    .expect("the mount point's mode");
                let mut mount: Command = Command::new("/usr/bin/mount");
                mount.args([
                    "-t",
                    "zfs",
                    "-o",
                    "ro,nosuid,nodev,noexec",
                    origin.as_str(),
                    private.to_str().expect("a text path"),
                ]);
                let mounted: Output = output_of_within_bound(&mut mount, COMMAND_CEILING)
                    .expect("the read-only snapshot mount runs within the arm's ceiling");
                assert!(
                    mounted.status.success(),
                    "the snapshot {origin} cannot be mounted read-only at {}: {}",
                    private.display(),
                    String::from_utf8_lossy(mounted.stderr.as_slice())
                );
                let facts: std::fs::Metadata =
                    std::fs::metadata(private.as_path()).expect("the private mount's metadata");
                let mount_id: u64 = mount_id_at(private.as_path());
                let receipt: CloneMountReceipt = CloneMountReceipt {
                    dataset: clone_guid,
                    operation: MountOperation::Mount,
                    nonce: request_nonce,
                    outcome: ReceiptOutcome::Done,
                    mount: Some(
                        git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptMountIdentity {
                            mount_id,
                            device: facts.dev(),
                            inode: facts.ino(),
                            source: origin,
                            canonical_path: private.display().to_string(),
                        },
                    ),
                    failed_step: None,
                    errno: None,
                    said: None,
                    boot: this_boot(),
                    time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice(),
                };
                if receipts.prepare().is_ok() {
                    receipts
                        .publish(&receipt)
                        .expect("the origin snapshot mount receipt is filed");
                }
            }
            ("unmount", _) => {
                if self.mounted_at(private.as_path()) {
                    let mut unmount: Command = Command::new("/usr/bin/umount");
                    unmount.arg(private.as_path());
                    let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                        .expect("the snapshot unmount runs within the arm's ceiling");
                    assert!(
                        unmounted.status.success(),
                        "the snapshot mount at {} cannot be unmounted: {}",
                        private.display(),
                        String::from_utf8_lossy(unmounted.stderr.as_slice())
                    );
                }
                let _removed: std::io::Result<()> = std::fs::remove_dir_all(nonce_folder.as_path());
                let receipt: CloneMountReceipt = CloneMountReceipt {
                    dataset: clone_guid,
                    operation: MountOperation::Unmount,
                    nonce: request_nonce,
                    outcome: ReceiptOutcome::Done,
                    mount: None,
                    failed_step: None,
                    errno: None,
                    said: None,
                    boot: this_boot(),
                    time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice(),
                };
                if receipts.prepare().is_ok() {
                    receipts
                        .publish(&receipt)
                        .expect("the origin snapshot unmount receipt is filed");
                }
            }
            _ => {}
        }
    }

    /// The clone's durable mount or unmount request property,
    /// trimmed.
    fn intent_value(
        &self,
        clone: &str,
    ) -> String {
        let output: Output = self.zfs(&[
            "get",
            "-H",
            "-o",
            "value",
            "org.monochromatic:git-worktree-clone-mount-desired-state",
            clone,
        ]);
        return String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// Whether a mount stands at one path in this process's table.
    fn mounted_at(
        &self,
        path: &Path,
    ) -> bool {
        let table: String =
            std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
        let wanted: String = path.display().to_string();
        return table
            .lines()
            .any(|line| return line.split(' ').nth(4) == Some(wanted.as_str()));
    }

    /// Unmount the slot,
    /// destroy the clone and the origin snapshot,
    /// remove the registration and the records,
    /// so the next arm starts from nothing.
    pub(super) fn clear_the_slot(
        &self,
        name: &str,
    ) {
        let slot: PathBuf = self.slot(name);
        let clone: String = self.clone(name);
        let clone_guid: String = self.guid_if_it_stands(clone.as_str()).unwrap_or_default();
        let table: String = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        for line in table.lines() {
            let Some(point) = line.split(' ').nth(4) else {
                continue;
            };
            if !point.starts_with(ORIGIN_SNAPSHOT_MOUNTS_FOLDER) {
                continue;
            }
            let mut unmount: Command = Command::new("/usr/bin/umount");
            unmount.arg(point);
            let _unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                .expect("the cleanup's snapshot unmount runs and answers within the arm's ceiling");
            let _removed: std::io::Result<()> = std::fs::remove_dir_all(point);
        }
        if !clone_guid.is_empty() {
            let _gone: std::io::Result<()> = std::fs::remove_file(
                Path::new(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER).join(clone_guid.as_str()),
            );
        }
        if self.mounted_at(slot.as_path()) {
            // What: the cleanup's own `umount`, built as the command the bounded wait takes.
            // Why:  a `umount` the kernel holds answering would hold the guest run, and the ceiling ends it.
            let mut command: Command = Command::new("/usr/bin/umount");
            command.arg(slot.as_path());
            let _unmounted: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
                .expect("the cleanup unmount runs and answers within the arm's ceiling");
        }
        // A clone the control killed may be in a service try's proof: ask the try to give way and
        // retry its destroy while the try lets the temporary snapshot go.
        let home: PathBuf = self.home();
        let _made: std::io::Result<()> = std::fs::create_dir_all(home.as_path());
        let give_way: PathBuf = home.join(format!("{name}.give-way"));
        std::fs::write(give_way.as_path(), format!("pid={}\n", std::process::id()))
            .expect("the give-way word is written");
        let mut destroyed: Output = self.zfs(&["destroy", "-r", "-f", clone.as_str()]);
        for _try_number in 0..200 {
            if destroyed.status.success() || !self.dataset_stands(clone.as_str()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            destroyed = self.zfs(&["destroy", "-r", "-f", clone.as_str()]);
        }
        let _removed_word: std::io::Result<()> = std::fs::remove_file(give_way.as_path());
        let snapshots: Output = self.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-t",
            "snapshot",
            self.checkout().as_str(),
        ]);
        for snapshot in String::from_utf8_lossy(snapshots.stdout.as_slice()).lines() {
            if snapshot.contains("git-worktree-clone-origin-") {
                let _gone: Output = self.zfs(&["destroy", snapshot]);
            }
        }
        // What: the registration's own `git worktree remove`, built as the command the bounded wait takes.
        // Why:  a Git that waits for a lock would hold the guest run, and the arm's ceiling ends it.
        let mut remove: Command = Command::new("/usr/bin/git");
        remove
            .current_dir(self.root.as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
            )
            .args([
                "worktree",
                "remove",
                "--force",
                "--force",
                slot.to_str().expect("a text path"),
            ]);
        let _removed: Output = output_of_within_bound(&mut remove, COMMAND_CEILING)
            .expect("the cleanup removal runs and answers within the arm's ceiling");
        let records: PathBuf = self
            .common()
            .join("monochromatic-git-policy-cli")
            .join("worktree-clones");
        let _cleared: std::io::Result<()> = std::fs::remove_dir_all(records.as_path());
        let claims: PathBuf = self
            .common()
            .join("monochromatic-git-policy-cli-worktree-copy");
        let _claims: std::io::Result<()> = std::fs::remove_dir_all(claims.as_path());
        let store_slot: PathBuf = Path::new(SLOT_IDENTITY_STORE_PATH).join(name);
        let _slot: std::io::Result<()> = std::fs::remove_file(store_slot.as_path());
        if let Ok(entries) = std::fs::read_dir("/root/.cache") {
            for entry in entries.flatten() {
                if entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("monochromatic-git-policy-cli-staging-")
                {
                    let _gone: std::io::Result<()> = std::fs::remove_dir_all(entry.path());
                }
            }
        }
    }

    /// What:
    ///  Clear one slot's own mount,
    ///  its clone,
    ///  its registration and its records,
    ///  so a split arm run twice starts from nothing.
    /// Why:
    ///  A split arm's `before` half is run again for the red control,
    ///  and the filled slot it left would refuse the second add,
    ///  while another slot's record and clone must stand.
    fn clear_one_slot(
        &self,
        name: &str,
    ) {
        self.unmount(name);
        let clone: String = self.clone(name);
        let _destroyed: Output = self.zfs(&["destroy", clone.as_str()]);
        let slot: PathBuf = self.slot(name);
        // What: the registration's own `git worktree remove`, built as the command the bounded wait takes.
        // Why:  a Git that waits for a lock would hold the guest run, and the arm's ceiling ends it.
        let mut remove: Command = Command::new("/usr/bin/git");
        remove
            .current_dir(self.root.as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
            )
            .args([
                "worktree",
                "remove",
                "--force",
                "--force",
                slot.to_str().expect("a text path"),
            ]);
        let _removed: Output = output_of_within_bound(&mut remove, COMMAND_CEILING)
            .expect("the cleanup removal runs and answers within the arm's ceiling");
        for form in ["binding", "origin-inventory", "clone-inventory"] {
            let _gone: std::io::Result<()> =
                std::fs::remove_file(self.home().join(format!("{name}.{form}")));
        }
        // What: remove this slot's own identity record last.
        // Why:  a later arm at the same name must never take this arm's record for its own.
        let store_slot: PathBuf = Path::new(SLOT_IDENTITY_STORE_PATH).join(name);
        let _slot_record: std::io::Result<()> = std::fs::remove_file(store_slot.as_path());
    }

    /// Unmount one slot's clone,
    /// so the folder below it answers again,
    /// and answer whether a mount was there.
    fn unmount(
        &self,
        name: &str,
    ) -> bool {
        let slot: PathBuf = self.slot(name);
        if !self.mounted_at(slot.as_path()) {
            return false;
        }
        // What: this arm's own unmount of one slot's clone, built as the command the bounded wait takes.
        // Why:  a `umount` the kernel holds answering would hold the guest run.
        let mut command: Command = Command::new("/usr/bin/umount");
        command.arg(slot.as_path());
        let unmounted: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the unmount runs and answers within the arm's ceiling");
        assert!(
            unmounted.status.success(),
            "the clone at {} cannot be unmounted: {}",
            slot.display(),
            String::from_utf8_lossy(unmounted.stderr.as_slice())
        );
        return true;
    }

    /// What:
    ///  Bring the pool back the way the driver's pool step left it:
    ///  the module,
    ///  the import,
    ///  the datasets' keys,
    ///  the checkout's mount and a shared parent.
    /// Why:
    ///  The pool is made with `cachefile=none`,
    ///  so nothing imports it at boot,
    ///  and a dataset with no key loaded mounts nothing.
    ///  The import is skipped when the pool answers,
    ///  so the half after a cut may run against a pool another half already imported.
    fn import_the_pool(&self) {
        self.load_the_module();
        let listed: Output =
            self.openzfs("zpool", &["list", "-H", "-o", "name", self.pool.as_str()]);
        if !listed.status.success() {
            let folder: &Path = self
                .root
                .parent()
                .expect("the folder the pool's image sits beside the checkout's mountpoint");
            // `-f` because a guest that did not export the pool before it went down leaves it importing only when it is
            // forced, and `-N` because the checkout's key is not loaded yet, so the mount is made below instead; the pool
            // is this guest's own, so nothing else can hold it.
            self.zpool_ok(&[
                "import",
                "-f",
                "-N",
                "-d",
                folder.to_str().expect("a text path"),
                self.pool.as_str(),
            ]);
        }
        if self.zfs_value("keystatus", self.checkout().as_str()) != "available" {
            self.zfs_ok(&["load-key", "-a"]);
        }
        if self.zfs_value("mounted", self.checkout().as_str()) != "yes" {
            self.zfs_ok(&["mount", self.checkout().as_str()]);
        }
        self.make_the_checkout_shared();
    }

    /// What:
    ///  Make the guest's own OpenZFS module the loaded one.
    /// Why:
    ///  On Ubuntu the first pool command could autoload the distribution's module without the type
    ///  information the wrapper reads.
    ///  The driver installs its own modules for that guest.
    ///  A guest with an explicit release loads its own module on each boot.
    ///  Check it before any pool command and never try to replace it with files from the Ubuntu recipe.
    fn load_the_module(&self) {
        let loaded: String = std::fs::read_to_string("/sys/module/zfs/version")
            .unwrap_or_default()
            .trim()
            .to_string();
        if let Some(expected) = std::env::var_os(MODULE_RELEASE_VARIABLE) {
            assert!(!expected.is_empty(), "{MODULE_RELEASE_VARIABLE} is empty");
            assert_eq!(
                std::ffi::OsStr::new(&loaded),
                expected,
                "load the module selected by {MODULE_RELEASE_VARIABLE} before the guest test"
            );
            assert!(
                Path::new("/sys/kernel/btf/zfs").is_file(),
                "the guest's selected module must publish its type information at /sys/kernel/btf/zfs"
            );
            return;
        }
        if loaded == OPENZFS_RELEASE {
            return;
        }
        if !loaded.is_empty() {
            for module in ["zfs", "spl"] {
                // What: the removal of one loaded module, built as the command the bounded wait takes.
                // Why:  a `modprobe` that waits for a reference to go would hold the guest run.
                let mut remove: Command = Command::new("/usr/sbin/modprobe");
                remove.args(["--remove", module]);
                let _removed: Output = output_of_within_bound(&mut remove, COMMAND_CEILING)
                    .unwrap_or_else(|error| {
                        panic!("modprobe --remove {module} could not run: {error}")
                    });
            }
        }
        let kernel: String = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .expect("this kernel's release")
            .trim()
            .to_string();
        for module in ["spl", "zfs"] {
            let path: String = format!("/lib/modules/{kernel}/extra/{module}.ko");
            // What: the insertion of one module, built as the command the bounded wait takes.
            // Why:  an `insmod` the kernel holds would hold the guest run.
            let mut insert: Command = Command::new("/usr/sbin/insmod");
            insert.arg(path.as_str());
            let inserted: Output = output_of_within_bound(&mut insert, COMMAND_CEILING)
                .unwrap_or_else(|error| panic!("insmod {path} could not run: {error}"));
            assert!(
                inserted.status.success(),
                "insmod {path} was refused: {}",
                String::from_utf8_lossy(inserted.stderr.as_slice())
            );
        }
        let now: String = std::fs::read_to_string("/sys/module/zfs/version")
            .expect("the module's release")
            .trim()
            .to_string();
        assert_eq!(
            now, OPENZFS_RELEASE,
            "the guest runs the OpenZFS module the driver built"
        );
    }

    /// Make the checkout's mount shared,
    /// as the driver's pool step left it,
    /// and as the real setup's propagation step leaves the checkout.
    fn make_the_checkout_shared(&self) {
        // What: the `mount --make-shared` of the checkout, built as the command the bounded wait takes.
        // Why:  a `mount` the kernel holds answering would hold the guest run.
        let mut command: Command = Command::new("/usr/bin/mount");
        command.args(["--make-shared", self.root.to_str().expect("a text path")]);
        let made: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the mount runs and answers within the arm's ceiling");
        assert!(
            made.status.success(),
            "the checkout's mount cannot be made shared: {}",
            String::from_utf8_lossy(made.stderr.as_slice())
        );
    }

    /// Unmount everything mounted below the checkout's mountpoint,
    /// which an export refuses while it stands.
    fn unmount_below_the_checkout(&self) {
        let prefix: String = format!("{}/", self.root.display());
        let table: String =
            std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
        for line in table.lines() {
            let Some(point) = line.split(' ').nth(4) else {
                continue;
            };
            let path: String = point.replace("\\040", " ");
            if path.starts_with(prefix.as_str()) {
                // What: the unmount of one folder below the checkout, built as the command the bounded wait takes.
                // Why:  a `umount` the kernel holds answering would hold the guest run.
                let mut command: Command = Command::new("/usr/bin/umount");
                command.arg(path.as_str());
                let _unmounted: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
                    .expect("the unmount runs and answers within the arm's ceiling");
            }
        }
    }

    /// What:
    ///  Export the pool and import it again,
    ///  which T27's second read needs.
    /// Why:
    ///  An export ends every mount and unloads every key,
    ///  so the import must bring back the keys and the checkout's mount,
    ///  which is exactly the state the record must survive.
    fn export_and_import_the_pool(&self) {
        self.unmount_below_the_checkout();
        self.zpool_ok(&["export", "-f", self.pool.as_str()]);
        self.import_the_pool();
    }

    /// One slot's binding bytes,
    /// or nothing.
    fn binding_bytes(
        &self,
        name: &str,
    ) -> Option<Vec<u8>> {
        return std::fs::read(self.home().join(format!("{name}.binding"))).ok();
    }

    /// What:
    ///  Keep one file on the guest's own root disk,
    ///  flushed,
    ///  for the half on the other side of a reboot or a cut.
    /// Why:
    ///  The kept copy is what the after half compares the pool's record with,
    ///  so it must survive the same loss,
    ///  and a write that is not flushed there would be lost by the very cut this arm makes.
    fn keep(
        &self,
        name: &str,
        bytes: &[u8],
    ) {
        let folder: PathBuf = PathBuf::from(KEPT_FOLDER);
        std::fs::create_dir_all(folder.as_path()).expect("the kept folder");
        let path: PathBuf = folder.join(name);
        let mut file: std::fs::File = std::fs::File::create(path.as_path())
            .unwrap_or_else(|error| panic!("{} cannot be made: {error}", path.display()));
        file.write_all(bytes)
            .unwrap_or_else(|error| panic!("{} cannot be written: {error}", path.display()));
        file.sync_all()
            .unwrap_or_else(|error| panic!("{} cannot be flushed: {error}", path.display()));
    }

    /// One file kept before the reboot or the cut,
    /// or a panic naming what is missing.
    fn kept(
        &self,
        name: &str,
    ) -> Vec<u8> {
        let path: PathBuf = PathBuf::from(KEPT_FOLDER).join(name);
        return std::fs::read(path.as_path()).unwrap_or_else(|error| {
            panic!(
                "{} was kept before the reboot or the cut and cannot be read ({error})",
                path.display()
            )
        });
    }
}

impl Fixture {
    /// One wrapper command in a chosen directory,
    /// with the harness's hermetic environment and its streams captured.
    fn wrapper_command_at(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Command {
        let mut command: Command = self.add_command_runner();
        command.current_dir(directory);
        command.args(arguments);
        return command;
    }

    /// Whether the commit service still has a try to make or is making one.
    fn a_try_is_owed(&self) -> bool {
        let work: PathBuf = self
            .common()
            .join("monochromatic-git-policy-cli")
            .join("work");
        for state in ["pending", "claimed", "recovering"] {
            let Ok(listing) = std::fs::read_dir(work.join(state)) else {
                continue;
            };
            if listing.flatten().next().is_some() {
                return true;
            }
        }
        let Ok(records) = std::fs::read_dir(self.home()) else {
            return false;
        };
        for record in records.flatten() {
            if record.file_name().to_string_lossy().ends_with(".attempt") {
                let said: String = std::fs::read_to_string(record.path()).unwrap_or_default();
                if said.contains("state=asked") || said.contains("state=running") {
                    return true;
                }
            }
        }
        return false;
    }

    /// What the commit services of these arms have written,
    /// by the log each keeps.
    fn the_service_logs(&self) -> BTreeMap<PathBuf, String> {
        let folder: PathBuf = self.runtime_folder().join("monochromatic-git-policy-cli");
        let mut written: BTreeMap<PathBuf, String> = BTreeMap::new();
        let Ok(listing) = std::fs::read_dir(folder) else {
            return written;
        };
        for entry in listing.flatten() {
            if entry
                .path()
                .extension()
                .is_some_and(|found| return found == "log")
            {
                let text: String = std::fs::read_to_string(entry.path()).unwrap_or_default();
                let _earlier: Option<String> = written.insert(entry.path(), text);
            }
        }
        return written;
    }

    /// What:
    ///  Run the next command in the main checkout,
    ///  serve the built root handler until the commit service it asked has tried,
    ///  and run one more command,
    ///  which says what the try came to.
    ///  The answer is the second command's,
    ///  with the first one's standard error and what the service logged meanwhile in front of its own.
    /// Why:
    ///  A command in another worktree asks the service and does not wait,
    ///  and a try says why it compares in the service's log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runTheNextCommand(): Output;
    /// ```
    fn run_the_next_command(&self) -> Output {
        return self.run_the_next_command_as(&|fixture| {
            return fixture.run_wrapper_at_with_handler(fixture.root.as_path(), NEXT_COMMAND);
        });
    }

    /// A commit in the main checkout,
    /// whose upkeep is where the service looks again at an add a person has changed,
    /// and the next command,
    /// which says what that came to.
    fn run_the_next_command_after_a_commit(&self) -> Output {
        return self.run_the_next_command_as(&|fixture| {
            let committed: Output = fixture.run_wrapper_at_with_handler(
                fixture.root.as_path(),
                &["commit", "--allow-empty", "--quiet", "--message=upkeep"],
            );
            assert!(
                committed.status.success(),
                "the commit lands: {}",
                String::from_utf8_lossy(committed.stderr.as_slice())
            );
            return fixture.run_wrapper_at_with_handler(fixture.root.as_path(), NEXT_COMMAND);
        });
    }

    /// The same around a command a caller makes.
    fn run_the_next_command_as(
        &self,
        command: &dyn Fn(&Fixture) -> Output,
    ) -> Output {
        let logged: BTreeMap<PathBuf, String> = self.the_service_logs();
        let first: Output = command(self);
        self.serve_the_real_handler_until("the service's try", &|| {
            return !self.a_try_is_owed();
        });
        let mut second: Output = command(self);
        let mut said: Vec<u8> = first.stderr;
        said.extend_from_slice(gained_since(&logged, &self.the_service_logs()).as_bytes());
        said.append(&mut second.stderr);
        println!(
            "the next command said: {}",
            String::from_utf8_lossy(said.as_slice())
        );
        second.stderr = said;
        return second;
    }

    /// One command of the main checkout that can reach a commit service of its own,
    /// which tries to settle and holds at `step` until `release` stands.
    fn a_command_that_wakes_the_service(
        &self,
        step: &str,
        release: &Path,
    ) -> Output {
        let mut command: Command = self.the_waking_command(step, release);
        let child: Child = spawn_owned(&mut command).expect("the command starts");
        self.serve_the_real_handler_until_end(&child);
        return output_of_the_started_child(child);
    }

    /// The same command while no root handler runs,
    /// so a clone that stands unmounted is still unmounted when the service's try looks at it.
    /// Why:
    ///  One pass of the root handler mounts such a clone,
    ///  and the try would then find it mounted and keep the record's phase.
    fn a_command_that_wakes_the_service_while_nothing_mounts(
        &self,
        step: &str,
        release: &Path,
    ) -> Output {
        let mut command: Command = self.the_waking_command(step, release);
        return output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the waking command runs and answers within the arm's ceiling");
    }

    /// The command that reaches a commit service of its own,
    /// with the step that service holds at.
    fn the_waking_command(
        &self,
        step: &str,
        release: &Path,
    ) -> Command {
        self.retire_the_services_of_this_guest();
        let mut command: Command = self.wrapper_command_at(self.root.as_path(), NEXT_COMMAND);
        // A service keeps the environment it started with, so an arm that holds a step starts one of its own.
        let runtime: PathBuf = PathBuf::from("/run/cli-git-arm")
            .join(release.file_name().expect("a release file has a name"));
        std::fs::create_dir_all(runtime.as_path()).expect("the arm's runtime folder");
        std::fs::set_permissions(runtime.as_path(), std::fs::Permissions::from_mode(0o700))
            .expect("the runtime folder is private");
        command
            .env("XDG_RUNTIME_DIR", runtime.as_path())
            .env(
                "CLI_GIT_TEST_ONLY_SESSION_RUNTIME_DIRECTORY",
                runtime.as_path(),
            )
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", step)
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release);
        return command;
    }

    /// Serve the built root handler until `met` answers true.
    fn serve_the_real_handler_until(
        &self,
        what: &str,
        met: &dyn Fn() -> bool,
    ) {
        let started: Instant = Instant::now();
        while !met() {
            if started.elapsed() >= WAIT {
                self.print_what_kept_the_try_owed();
                panic!("{what} did not happen");
            }
            self.run_the_real_handler();
            std::thread::sleep(POLL);
        }
    }

    /// Print the work and attempt records that kept a try owed,
    /// with their ages,
    /// and the last lines of every service log.
    fn print_what_kept_the_try_owed(&self) {
        let now = std::time::SystemTime::now();
        let work: PathBuf = self
            .common()
            .join("monochromatic-git-policy-cli")
            .join("work");
        for state in ["pending", "claimed", "recovering"] {
            let Ok(listing) = std::fs::read_dir(work.join(state)) else {
                continue;
            };
            for entry in listing.flatten() {
                let path = entry.path();
                let age = entry
                    .metadata()
                    .ok()
                    .and_then(|facts| return facts.modified().ok())
                    .and_then(|modified| return now.duration_since(modified).ok());
                let content = std::fs::read_to_string(path.as_path()).unwrap_or_default();
                eprintln!(
                    "kept the try owed: {} age={age:?} content:\n{content}",
                    path.display()
                );
            }
        }
        if let Ok(records) = std::fs::read_dir(self.home()) {
            for entry in records.flatten() {
                if !entry.file_name().to_string_lossy().ends_with(".attempt") {
                    continue;
                }
                let path = entry.path();
                let age = entry
                    .metadata()
                    .ok()
                    .and_then(|facts| return facts.modified().ok())
                    .and_then(|modified| return now.duration_since(modified).ok());
                let content = std::fs::read_to_string(path.as_path()).unwrap_or_default();
                eprintln!(
                    "kept the try owed: {} age={age:?} content:\n{content}",
                    path.display()
                );
            }
        }
        for (path, text) in self.the_service_logs() {
            let lines: Vec<&str> = text.lines().rev().take(40).collect();
            eprintln!(
                "service log {} last lines:\n{}",
                path.display(),
                lines.into_iter().rev().collect::<Vec<&str>>().join("\n")
            );
        }
    }

    /// Wait until `met` answers true without running the root handler.
    /// Why:
    ///  A control that wants an unmounted clone to stay unmounted while a try notes it
    ///  must not run a root-handler pass that mounts it again.
    fn wait_without_serving_the_handler(
        &self,
        what: &str,
        met: &dyn Fn() -> bool,
    ) {
        let started: Instant = Instant::now();
        while !met() {
            assert!(started.elapsed() < WAIT, "{what} did not happen");
            std::thread::sleep(POLL);
        }
    }

    /// What the record of the service's try says about one slot's add.
    fn the_try_of(
        &self,
        name: &str,
    ) -> String {
        return std::fs::read_to_string(self.home().join(format!("{name}.attempt")))
            .unwrap_or_default();
    }

    /// Run one wrapper command in a chosen directory without serving the handler.
    fn run_wrapper_at_without_handler(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Output {
        let mut command: Command = self.wrapper_command_at(directory, arguments);
        return output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the wrapper command runs and answers within the arm's ceiling");
    }

    /// Run one wrapper command in a chosen directory while the built root handler serves its requests.
    fn run_wrapper_at_with_handler(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Output {
        let mut command: Command = self.wrapper_command_at(directory, arguments);
        let child: Child = spawn_owned(&mut command).expect("the wrapper command starts");
        self.serve_the_real_handler_until_end(&child);
        return output_of_the_started_child(child);
    }

    /// The doctor report of this fixture's repository as one text.
    fn doctor_report(&self) -> String {
        let output: Output = self.run_wrapper_at_without_handler(
            self.root.as_path(),
            &["monochromatic-git-policy-cli", "doctor", "--every-line"],
        );
        let mut text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        text.push_str(String::from_utf8_lossy(output.stderr.as_slice()).as_ref());
        return text;
    }

    /// Whether one snapshot name still stands on the checkout dataset.
    fn snapshot_stands(
        &self,
        snapshot: &str,
    ) -> bool {
        let listed: Output = self.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-t",
            "snapshot",
            self.checkout().as_str(),
        ]);
        return String::from_utf8_lossy(listed.stdout.as_slice()).contains(snapshot);
    }
}

/// What:
///  Issue 7133's guest controls:
///  an add ended at each step after its clone was made is settled by the next wrapper command,
///  which either finishes the exchange or rolls the add back and says which,
///  `doctor` fails a slot whose `.git` is the copied administration,
///  and no Git command runs against that copy.
/// Why:
///  The incident of 2026-12-20 left a mounted worktree whose `.git` was a copy of the checkout's administration,
///  `doctor` passed its registration,
///  and a Git command there would have committed into the copy.
///  Each step has a test of its own,
///  so one run names every step that fails.
///  A test kills the add at its step's own boundary,
///  asserts the state that kill leaves,
///  runs the next wrapper command through the built root handler,
///  and asserts the clone,
///  registration,
///  snapshot and records that ending leaves.
fn the_next_command_settles_an_add_ended_at(
    step: &str,
    expected_copied_admin: Option<bool>,
    ready_to_exchange: bool,
) {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: String = format!("recover-{step}");
    fixture.clear_the_slot(name.as_str());
    let mut command: Command = fixture.add_command(name.as_str(), Some(step));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end_at_stop(&child, name.as_str(), step);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at {step}: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    fixture.select_recovery_program();
    let record: BindingRecord = fixture
        .binding(name.as_str())
        .unwrap_or_else(|| panic!("the {step} kill left a binding"));
    let slot: PathBuf = fixture.slot(name.as_str());
    let dot_git: PathBuf = slot.join(".git");
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(dot_git.as_path())
        .unwrap_or_else(|error| panic!("the {step} slot's .git cannot be examined: {error}"));
    let copied_admin: bool = metadata.is_dir();
    if let Some(expected) = expected_copied_admin {
        assert_eq!(
            copied_admin, expected,
            "the {step} slot holds the copied administration exactly when expected"
        );
    }
    if copied_admin {
        let report: String = fixture.doctor_report();
        assert!(
            report.contains("zfs: registration: finding:"),
            "doctor fails the copied administration at {step}: {report}"
        );
        assert!(
            report.contains("copied Git administration"),
            "doctor names the copied administration at {step}: {report}"
        );
        assert!(
            report.contains("finishes the exchange or rolls the unfinished add back"),
            "doctor names the repair at {step}: {report}"
        );
    }
    // The recovery mounts a clone that was never mounted before it judges it (issue 7138), so it needs the root handler at
    // every step, also after an add whose own mount request nobody answered.
    let next: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        next.status.success(),
        "the next wrapper command succeeds after the {step} kill: {said}"
    );
    if ready_to_exchange {
        assert!(
            said.contains(&format!(
                "finished the exchange for the unfinished ZFS add at `{name}`"
            )),
            "the next command says it finished the exchange at {step}: {said}"
        );
        let finished: BindingRecord = fixture
            .binding(name.as_str())
            .unwrap_or_else(|| panic!("the finished add left its record after {step}"));
        assert_eq!(
            finished.phase,
            Phase::Filled,
            "the {step} recovery filled the record"
        );
        assert!(
            std::fs::symlink_metadata(slot.join(".git").as_path())
                .expect("the finished slot's .git")
                .is_file(),
            "the finished slot holds the pointer after {step}"
        );
        assert!(
            fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
            "the clone stands after finishing the exchange at {step}"
        );
        assert!(
            fixture.mounted_at(slot.as_path()),
            "the clone stays mounted at {step}"
        );
        assert_eq!(
            fixture.porcelain(name.as_str()),
            "",
            "the finished worktree is clean at {step}"
        );
    } else {
        assert!(
            said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
            "the next command says it rolled the add back at {step}: {said}"
        );
        assert!(
            fixture.binding(name.as_str()).is_none(),
            "the rollback removed the binding at {step}"
        );
        assert!(
            !fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
            "the rollback destroyed the clone at {step}"
        );
        assert!(
            !fixture.snapshot_stands(record.origin_snapshot.as_str()),
            "the rollback destroyed the origin snapshot at {step}"
        );
        assert!(
            !fixture
                .common()
                .join("worktrees")
                .join(name.as_str())
                .exists(),
            "the rollback removed the registration at {step}"
        );
        assert!(
            !fixture.mounted_at(slot.as_path()),
            "the rollback unmounted the clone at {step}"
        );
        assert!(
            std::fs::symlink_metadata(slot.join(".git").as_path()).is_err(),
            "the rolled-back slot holds no .git at {step}"
        );
    }
    fixture.clear_the_slot(name.as_str());
}

/// An add killed once its clone was made,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_clone_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("clone", Some(false), false);
}

/// An add killed once its clone was written into the inventory,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_clone_inventory_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("clone-inventory", Some(false), false);
}

/// An add killed once it recorded that it will ask for the mount,
/// and nobody mounted the clone,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_mount_intent_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("mount-intent", None, false);
}

/// An add killed once its clone was mounted,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_mount_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("mount", Some(true), false);
}

/// An add killed once it recorded the proof of its clone,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_proof_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("proof", Some(true), false);
}

/// One clone brought into the state found on 2026-12-23,
/// with two hourly snapshots made by hand.
struct ProofRefusedGoneClone {
    /// The binding the service reads.
    record: BindingRecord,
    /// The clone dataset.
    clone: String,
    /// The two snapshots of the clone.
    snapshots: [String; 2],
}

/// Stop one real add after its leave-outs,
/// when its proof records match its manifest,
/// and leave its clone in the 2026-12-23 state:
/// worktree and registration gone,
/// binding at `settling` with reason `proof`,
/// and two hourly snapshots of the clone.
fn prepare_a_proof_refused_gone_clone(
    fixture: &Fixture,
    name: &str,
    changed: bool,
) -> ProofRefusedGoneClone {
    return a_proof_refused_gone_clone_of_an_add_stopped_at(fixture, name, changed, "leave-outs");
}

/// [`prepare_a_proof_refused_gone_clone`] with the add stopped at a step a control chooses:
/// at `proof` nothing has been written into the clone.
fn a_proof_refused_gone_clone_of_an_add_stopped_at(
    fixture: &Fixture,
    name: &str,
    changed: bool,
    step: &str,
) -> ProofRefusedGoneClone {
    let mut start: Command = fixture.add_command(name, Some(step));
    let child: Child = spawn_owned(&mut start).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert_eq!(
        output.status.signal(),
        Some(libc::SIGKILL),
        "the add stopped at {step}: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut record: BindingRecord = fixture.binding(name).expect("the add left its binding");
    let clone: String = fixture.clone(name);
    let slot: PathBuf = fixture.slot(name);
    if changed {
        std::fs::write(
            slot.join("plain.txt").as_path(),
            b"changed inside the clone\n",
        )
        .expect("the person's changed file writes");
    }
    if fixture.mounted_at(slot.as_path()) {
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(slot.as_path());
        let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
            .expect("the clone unmounts within the ceiling");
        assert!(
            unmounted.status.success(),
            "the clone at {} cannot be unmounted: {}",
            slot.display(),
            String::from_utf8_lossy(unmounted.stderr.as_slice())
        );
    }
    std::fs::remove_dir_all(slot.as_path()).expect("the worktree folder is gone");
    let registration: PathBuf = fixture.common().join("worktrees").join(name);
    std::fs::remove_dir_all(registration.as_path()).expect("the Git registration folder is gone");
    record.phase = Phase::Settling;
    record.settle_reason = Some(SettleReason::Proof);
    let binding_path: PathBuf = fixture.home().join(format!("{name}.binding"));
    std::fs::write(binding_path.as_path(), record.encode()).expect("the changed binding writes");
    let snapshots: [String; 2] = [
        format!("{clone}@autosnap_2026-12-23_14:00:02_hourly"),
        format!("{clone}@autosnap_2026-12-23_15:00:01_hourly"),
    ];
    for snapshot in &snapshots {
        fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
    }
    return ProofRefusedGoneClone {
        record,
        clone,
        snapshots,
    };
}

/// Every dataset and snapshot of the guest pool,
/// sorted for comparison.
fn the_guest_pools_objects(fixture: &Fixture) -> Vec<String> {
    let output: Output = fixture.zfs(&[
        "list",
        "-H",
        "-o",
        "name",
        "-t",
        "all",
        "-r",
        fixture.pool.as_str(),
    ]);
    assert!(
        output.status.success(),
        "zfs list -t all -r {} failed: {}",
        fixture.pool,
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut names: Vec<String> = String::from_utf8_lossy(output.stdout.as_slice())
        .lines()
        .map(String::from)
        .collect();
    names.sort();
    return names;
}

/// How long a pass waits for the look of a commit service an add started.
///  The looks of this suite take seconds;
///  a longer one is a finding,
///  and the lines of the pass then say who holds it.
const LONGEST_LOOK_OF_ANOTHER_SERVICE: Duration = Duration::from_secs(120);

/// Run one service pass while the real root handler serves its mount and unmount requests.
///  An add asks the commit service of its own to look through what it set aside,
///  and that service may be at it when this pass comes.
///  One look at a time is the rule,
///  so the pass steps back then,
///  and is made again until the other look has ended.
fn run_one_service_pass(fixture: &Fixture) -> Vec<String> {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_thread = std::sync::Arc::clone(&stop);
    let serving: Fixture = <Fixture as std::clone::Clone>::clone(fixture);
    let handler = std::thread::spawn(move || {
        while !stop_thread.load(std::sync::atomic::Ordering::SeqCst) {
            serving.run_the_real_handler();
            std::thread::sleep(POLL);
        }
    });
    let deadline: Instant = Instant::now() + LONGEST_LOOK_OF_ANOTHER_SERVICE;
    let lines: Vec<String> = loop {
        let said: Vec<String> =
            git_policy_cli::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::the_live_settling_proof_refused_clones::settle_the_live_proof_refused_clones(
                fixture.common().as_path(),
            );
        let another_looks: bool = said
            .iter()
            .any(|line| return line.contains("is looking through the set-aside clones"));
        if !another_looks || Instant::now() >= deadline {
            break said;
        }
        std::thread::sleep(POLL);
    };
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    handler.join().expect("the handler serving thread joins");
    return lines;
}

/// The service settles a proof-refused clone whose worktree is gone,
/// destroys its two hourly snapshots and its origin snapshot,
/// and leaves every other object standing;
/// a changed file makes the proof fail and leaves everything standing,
/// with the sentence said once.
#[test]
fn the_service_settles_a_proof_refused_gone_clone_and_keeps_a_changed_one() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let first: &str = "service-settles-gone";
    fixture.clear_the_slot(first);
    let gone: ProofRefusedGoneClone = prepare_a_proof_refused_gone_clone(&fixture, first, false);
    let before: Vec<String> = the_guest_pools_objects(&fixture);
    let before_text: Output = fixture.zfs(&["list", "-t", "all", "-r", fixture.pool.as_str()]);
    println!(
        "zfs list -t all before the service pass:\n{}",
        String::from_utf8_lossy(before_text.stdout.as_slice())
    );
    let removed: [String; 4] = [
        gone.clone.clone(),
        gone.snapshots[0].clone(),
        gone.snapshots[1].clone(),
        gone.record.origin_snapshot.clone(),
    ];
    for name in &removed {
        assert!(
            before.contains(name),
            "{name} stands before the pass: {before:?}"
        );
    }
    let lines: Vec<String> = run_one_service_pass(&fixture);
    println!("service pass lines: {lines:?}");
    assert!(
        lines.iter().any(|line| {
            return line.contains("settled the proof-refused clone of the gone worktree")
                && line.contains("destroyed 2 of its own snapshots");
        }),
        "the service settled the clone: {lines:?}"
    );
    let after: Vec<String> = the_guest_pools_objects(&fixture);
    let after_text: Output = fixture.zfs(&["list", "-t", "all", "-r", fixture.pool.as_str()]);
    println!(
        "zfs list -t all after the service pass:\n{}",
        String::from_utf8_lossy(after_text.stdout.as_slice())
    );
    let mut expected: Vec<String> = before
        .iter()
        .filter(|name| return !removed.contains(name))
        .cloned()
        .collect();
    expected.sort();
    assert_eq!(
        after, expected,
        "only the clone, its snapshots and its origin snapshot go"
    );
    assert!(fixture.binding(first).is_none(), "the binding is removed");
    assert!(
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::settling_clone_notices(fixture.common().as_path()).is_empty(),
        "a settled clone writes no notice"
    );
    let second: &str = "service-keeps-changed";
    fixture.clear_the_slot(second);
    let kept: ProofRefusedGoneClone = prepare_a_proof_refused_gone_clone(&fixture, second, true);
    let kept_before: Vec<String> = the_guest_pools_objects(&fixture);
    let kept_text: Output = fixture.zfs(&["list", "-t", "all", "-r", fixture.pool.as_str()]);
    println!(
        "zfs list -t all before the changed clone pass:\n{}",
        String::from_utf8_lossy(kept_text.stdout.as_slice())
    );
    let kept_lines: Vec<String> = run_one_service_pass(&fixture);
    println!("changed clone service lines: {kept_lines:?}");
    assert!(
        kept_lines
            .iter()
            .any(|line| return line.contains("left the proof-refused clone")),
        "the changed clone stays in settling: {kept_lines:?}"
    );
    let kept_after: Vec<String> = the_guest_pools_objects(&fixture);
    let kept_after_text: Output = fixture.zfs(&["list", "-t", "all", "-r", fixture.pool.as_str()]);
    println!(
        "zfs list -t all after the changed clone pass:\n{}",
        String::from_utf8_lossy(kept_after_text.stdout.as_slice())
    );
    assert_eq!(
        kept_after, kept_before,
        "a failed proof leaves every object standing"
    );
    assert!(fixture.binding(second).is_some(), "the binding stands");
    let notices = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::settling_clone_notices(fixture.common().as_path());
    assert_eq!(notices.len(), 1, "one notice stands");
    let mut shown: Vec<u8> = Vec::new();
    for notice in notices {
        notice.show(&mut shown).expect("the notice is shown");
    }
    let said: String = String::from_utf8(shown).expect("the notice is text");
    assert!(said.contains("could not prove"), "{said}");
    assert!(said.contains("Ways forward"), "{said}");
    assert!(said.contains("zfs destroy -r -- "), "{said}");
    assert!(!said.contains("add again"), "{said}");
    let again: Vec<String> = run_one_service_pass(&fixture);
    assert!(
        again
            .iter()
            .any(|line| return line.contains("left the proof-refused clone")),
        "the changed clone is still left in settling: {again:?}"
    );
    assert!(
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::settling_clone_notices(fixture.common().as_path()).is_empty(),
        "the sentence is said once"
    );
    let _ = (&kept.record, &kept.clone, &kept.snapshots);
    for snapshot in &kept.snapshots {
        fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    }
    fixture.clear_the_slot(second);
}

/// The one line of the report that speaks of settling clones.
fn the_settling_clones_line(report: &str) -> String {
    let lines: Vec<&str> = report
        .lines()
        .filter(|line| return line.starts_with("zfs: settling-clones: "))
        .collect();
    assert_eq!(lines.len(), 1, "one settling-clones line: {report}");
    return String::from(lines[0]);
}

/// ZFS's own `used` of one object of the guest's pool.
fn the_used_bytes_of(
    fixture: &Fixture,
    object: &str,
) -> String {
    let output: Output = fixture.zfs(&["list", "-H", "-p", "-o", "used", "-t", "all", object]);
    assert!(
        output.status.success(),
        "zfs list of {object} failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from(String::from_utf8_lossy(output.stdout.as_slice()).trim());
}

/// `doctor` lists a clone the service left in settling once a pass had time to finish it,
/// with the notice's own words and the room ZFS counts,
/// and changes nothing.
#[test]
fn doctor_lists_a_clone_left_in_settling_longer_than_a_pass_takes() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "doctor-lists-settling";
    fixture.clear_the_slot(name);
    let kept: ProofRefusedGoneClone = prepare_a_proof_refused_gone_clone(&fixture, name, true);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("left the proof-refused clone")),
        "the changed clone stays in settling: {lines:?}"
    );
    let just_begun: String = the_settling_clones_line(&fixture.doctor_report());
    println!("doctor, just after the pass: {just_begun}");
    assert!(
        just_begun.starts_with("zfs: settling-clones: pass: "),
        "{just_begun}"
    );
    // The record's last write is moved two days back: the age is what doctor reads, and no control waits it out.
    let binding_path: PathBuf = fixture.home().join(format!("{name}.binding"));
    let two_days: Duration = Duration::from_secs(2 * 24 * 60 * 60);
    std::fs::File::options()
        .write(true)
        .open(binding_path.as_path())
        .expect("the binding opens")
        .set_modified(std::time::SystemTime::now() - two_days)
        .expect("the binding's write time is set back");
    let objects_before: Vec<String> = the_guest_pools_objects(&fixture);
    let binding_before: Vec<u8> = std::fs::read(binding_path.as_path()).expect("the binding reads");
    let origin_used: String = the_used_bytes_of(&fixture, kept.record.origin_snapshot.as_str());
    let line: String = the_settling_clones_line(&fixture.doctor_report());
    println!("doctor, two days later: {line}");
    assert!(
        line.starts_with("zfs: settling-clones: finding: overdue: "),
        "{line}"
    );
    assert!(
        line.contains(format!("the clone `{}` of the slot `{name}`", kept.clone).as_str()),
        "{line}"
    );
    assert!(line.contains("has been settling for 2 d 0 h"), "{line}");
    assert!(line.contains("could not prove that the clone"), "{line}");
    assert!(line.contains("What to do: "), "{line}");
    assert!(line.contains("then commit in this repository"), "{line}");
    assert!(
        line.contains(
            format!(
                "the origin snapshot `{}` holds ",
                kept.record.origin_snapshot
            )
            .as_str()
        ),
        "{line}"
    );
    assert!(
        line.contains(format!("MiB ({origin_used} bytes)").as_str()),
        "{origin_used}: {line}"
    );
    assert!(line.contains("so settling it frees about "), "{line}");
    assert_eq!(
        the_guest_pools_objects(&fixture),
        objects_before,
        "doctor destroys nothing"
    );
    assert_eq!(
        std::fs::read(binding_path.as_path()).expect("the binding reads"),
        binding_before,
        "doctor writes no record"
    );
    let mut shown: Vec<u8> = Vec::new();
    for notice in git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::settling_clone_notices(fixture.common().as_path()) {
        notice.show(&mut shown).expect("the notice is shown");
    }
    let after_shown: String = the_settling_clones_line(&fixture.doctor_report());
    println!("doctor, after the notice was said: {after_shown}");
    assert!(
        after_shown.contains("could not prove that the clone"),
        "{after_shown}"
    );
    // The line names the destroy, and the service's next pass does the rest.
    assert!(!after_shown.contains("add again"), "{after_shown}");
    // It asks for the GUID again first, so a clone made anew under the same name is never destroyed by it.
    let destroy: String = format!("&& zfs destroy -r -- {}`", kept.clone);
    assert!(after_shown.contains(destroy.as_str()), "{after_shown}");
    fixture.zfs_ok(&["destroy", "-r", "--", kept.clone.as_str()]);
    let next_pass: Vec<String> = run_one_service_pass(&fixture);
    println!("the pass after the destroy: {next_pass:?}");
    assert!(
        fixture.binding(name).is_none(),
        "the records are gone: {next_pass:?}"
    );
    assert!(
        !the_guest_pools_objects(&fixture).contains(&kept.record.origin_snapshot),
        "the origin snapshot is destroyed: {next_pass:?}"
    );
    let ended: String = the_settling_clones_line(&fixture.doctor_report());
    assert!(ended.starts_with("zfs: settling-clones: pass: "), "{ended}");
    fixture.clear_the_slot(name);
}

/// An add killed once it moved the folders a worktree does not take into the trash,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_leave_outs_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("leave-outs", Some(true), false);
}

/// An add killed once it wrote the index,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_index_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("index", Some(true), false);
}

/// An add killed once it restored the changed files,
/// is rolled back by the next command.
#[test]
fn an_add_ended_at_restore_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("restore", Some(true), false);
}

/// An add killed once it wrote the trash entry,
/// so the exchange is ready,
/// is finished by the next command.
#[test]
fn an_add_ended_at_trash_entry_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("trash-entry", Some(true), true);
}

/// An add killed once it published the registration,
/// so the exchange is ready,
/// is finished by the next command.
#[test]
fn an_add_ended_at_publish_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("publish", Some(true), true);
}

/// An add killed once it exchanged the pointer,
/// is finished by the next command.
#[test]
fn an_add_ended_at_exchange_is_settled_by_the_next_wrapper_command() {
    the_next_command_settles_an_add_ended_at("exchange", Some(false), true);
}

/// What:
///  A wrapper command started inside a slot whose `.git` is the copied administration:
///  it never hands that folder to Git,
///  and it finishes the prepared exchange first,
///  and its Git then reads the registration through the pointer.
/// Why:
///  The incident's loss begins when a person or agent runs Git in that folder;
///  the built wrapper must settle the slot before Git runs there.
#[test]
fn a_wrapper_command_inside_a_copied_slot_finishes_the_exchange_before_git_runs() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "recover-inside";
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("trash-entry"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.mount_when_the_clone_appears(name, &child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the add was killed"
    );
    fixture.select_recovery_program();
    let slot: PathBuf = fixture.slot(name);
    assert!(
        slot.join(".git").is_dir(),
        "the slot holds the copied administration"
    );
    let ran: Output =
        fixture.run_wrapper_at_with_handler(slot.as_path(), &["status", "--porcelain"]);
    let said: String = String::from_utf8_lossy(ran.stderr.as_slice()).into_owned();
    assert!(
        ran.status.success(),
        "the wrapper command run inside the slot succeeds after finishing the exchange: {said}"
    );
    assert!(
        said.contains(&format!(
            "finished the exchange for the unfinished ZFS add at `{name}`"
        )),
        "the command says it finished the exchange: {said}"
    );
    assert!(
        slot.join(".git").is_file(),
        "the slot holds the pointer before Git runs"
    );
    assert_eq!(
        String::from_utf8_lossy(ran.stdout.as_slice()).trim(),
        "",
        "Git read the worktree through its registration pointer"
    );
    fixture.clear_the_slot(name);
}

/// What:
///  A record whose clone GUID names another live dataset keeps the changed clone,
///  its snapshot,
///  its registration,
///  its records and its mount instead of destroying them.
/// Why:
///  A name reused by another clone answers another GUID,
///  and a rollback that replaced the recorded GUID with the live one would destroy what this add did not make.
#[test]
fn a_changed_clone_identity_survives_a_recovery() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "recover-changed-identity";
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("mount"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    let record: BindingRecord = fixture.binding(name).expect("the kill left a binding");
    let binding_path: PathBuf = fixture.home().join(format!("{name}.binding"));
    let text: String = std::fs::read_to_string(binding_path.as_path()).expect("the binding reads");
    let mut changed: String = String::new();
    for line in text.lines() {
        if let Some(_value) = line.strip_prefix("cloneGuid=") {
            changed.push_str("cloneGuid=1234567890123456789\n");
        } else {
            changed.push_str(line);
            changed.push('\n');
        }
    }
    std::fs::write(binding_path.as_path(), changed.as_bytes()).expect("the altered binding");
    std::fs::set_permissions(
        binding_path.as_path(),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the binding mode");
    let refused: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert!(
        refused.status.success(),
        "a changed clone identity leaves the main checkout usable: {said}"
    );
    assert!(said.contains("answers GUID"), "{said}");
    assert!(said.contains("its records stay"), "{said}");
    let slot: PathBuf = fixture.slot(name);
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the changed clone stands"
    );
    assert!(
        fixture.snapshot_stands(record.origin_snapshot.as_str()),
        "the origin snapshot stands"
    );
    assert!(
        fixture.common().join("worktrees").join(name).exists(),
        "the registration stands"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stays mounted"
    );
    assert!(
        slot.join(".git").is_dir(),
        "the copied administration stays at the slot"
    );
    let after: BindingRecord = fixture.binding(name).expect("the changed binding stands");
    assert_eq!(
        after.clone_guid,
        Some(DatasetGuid::parse("1234567890123456789").expect("the changed GUID parses"))
    );
    fixture.clear_the_slot(name);
}

/// What:
///  A person's file written into an interrupted mounted slot keeps the tree,
///  clone,
///  snapshot and records until the person removes it,
///  and then the next command rolls the add back.
/// Why:
///  The fill's last digest does not match a tree a person wrote into,
///  and the wrapper must refuse to destroy work it cannot prove is its own.
#[test]
fn a_persons_edit_in_an_interrupted_mounted_slot_is_kept() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "recover-person-edit";
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("index"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    fixture.select_recovery_program();
    let slot: PathBuf = fixture.slot(name);
    let note: PathBuf = slot.join("person-note.txt");
    std::fs::write(note.as_path(), b"kept\n").expect("the person's file");
    let refused: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert!(
        refused.status.success(),
        "the edit only stops recovery: {said}"
    );
    assert!(said.contains("cannot prove that the worktree"), "{said}");
    assert!(said.contains("tree differs"), "{said}");
    assert!(said.contains("are kept"), "{said}");
    assert_eq!(
        std::fs::read(note.as_path()).expect("the person's file stands"),
        b"kept\n"
    );
    let record: BindingRecord = fixture.binding(name).expect("the binding stands");
    assert!(fixture.dataset_stands(fixture.clone(name).as_str()));
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    assert!(fixture.common().join("worktrees").join(name).exists());
    assert!(fixture.mounted_at(slot.as_path()));
    std::fs::remove_file(note.as_path()).expect("the person removes the file");
    let next: Output = fixture.run_the_next_command_after_a_commit();
    let next_said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        next.status.success(),
        "the next command rolls the add back after the file goes: {next_said}"
    );
    assert!(
        next_said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{next_said}"
    );
    fixture.clear_the_slot(name);
}

/// A repeated add must not adopt a new working file before an interrupted restore.
#[test]
fn a_draft_in_the_working_folder_survives_a_repeated_add() {
    if !guest() {
        return;
    }
    a_draft_between_fill_steps("recover-working-draft", "draft-before-restore");
}

/// The same protection covers a draft among the copied administrative files.
#[test]
fn a_draft_in_the_copied_git_folder_survives_another_fill_step() {
    if !guest() {
        return;
    }
    a_draft_between_fill_steps("recover-intervening-draft", ".git/draft-before-restore");
}

/// Retrying a mounted add checks for a draft before writing another checkpoint.
/// A later rollback must still see the draft.
fn a_draft_between_fill_steps(
    name: &str,
    relative: &str,
) {
    let mut fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let slot = fixture.slot(name);
    let draft = slot.join(relative);
    let contents = b"work in progress\n";
    for step in ["index", "origin-inventory", "clone-inventory", "restore"] {
        // Only the setup steps need the test switches. The restore must refuse the draft on its own.
        if step == "restore" {
            fixture.select_recovery_program();
        }
        let mut command = fixture.add_command(name, Some(step));
        let child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let stopped = output_of_the_started_child(child);
        let message = String::from_utf8_lossy(&stopped.stderr);
        assert_eq!(
            fixture
                .binding(name)
                .expect("the mount record survives")
                .phase,
            Phase::Mounted,
            "the retry lost the mounted phase during {step}"
        );
        if step != "restore" {
            assert_eq!(
                stopped.status.signal(),
                Some(libc::SIGKILL),
                "the add must stop at {step}: {message}"
            );
            if step == "index" {
                std::fs::write(&draft, contents).expect("a draft in the interrupted clone");
            }
        } else {
            assert!(!stopped.status.success(), "the retry accepted the draft");
            assert!(
                message.contains("tree differs"),
                "the retry must refuse before reaching restore: {message}"
            );
            assert_eq!(
                std::fs::read(&draft).expect("the retry kept the draft"),
                contents
            );
        }
    }
    let refused = fixture.run_the_next_command();
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(
        refused.status.success(),
        "the draft must stop rollback and allow status in main: {said}"
    );
    // The retry has recorded which path kept the tree,
    // so this command looks at that path alone and names it.
    assert!(
        said.contains(relative)
            && said.contains("still differs from the tree the add started from"),
        "the kept draft must be named: {said}"
    );
    assert!(fixture.mounted_at(&slot));
    assert_eq!(std::fs::read(&draft).expect("the draft is kept"), contents);
    std::fs::remove_file(&draft).expect("the owner took the draft away");
    let next = fixture.run_the_next_command_after_a_commit();
    let after = String::from_utf8_lossy(&next.stderr);
    assert!(next.status.success(), "{after}");
    assert!(
        after.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{after}"
    );
    fixture.clear_the_slot(name);
}

/// What:
///  A same-sized overwrite of a file the fill wrote keeps the tree,
///  clone,
///  snapshot and records,
///  writing the old bytes back still keeps them,
///  and the supported removal command clears the slot while the saved work stays.
/// Why:
///  Equal dataset byte totals do not prove a tree unchanged:
///  a same-sized rewrite inside the open transaction group leaves them unchanged,
///  and only the tree digest the fill wrote catches it.
///  The digest records modification and change times,
///  so writing the old bytes back does not restore the digest;
///  after a real edit a person saves the work elsewhere and removes the worktree.
#[test]
fn a_same_sized_overwrite_in_an_interrupted_mounted_slot_is_kept() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "recover-same-size";
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("index"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    fixture.select_recovery_program();
    let slot: PathBuf = fixture.slot(name);
    let tracked: PathBuf = slot.join("plain.txt");
    let original: Vec<u8> = std::fs::read(tracked.as_path()).expect("the fill's file reads");
    // A stopped retry can leave this shared fixture at a different commit.
    // Change the bytes read from that commit without changing the file length.
    let replacement: Vec<u8> = original.iter().map(|byte| return !*byte).collect();
    assert_ne!(
        original, replacement,
        "a nonempty file must actually change"
    );
    assert_eq!(
        replacement.len(),
        original.len(),
        "the overwrite has the same length as the fill's file"
    );
    std::fs::write(tracked.as_path(), replacement.as_slice()).expect("the same-sized overwrite");
    let refused: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert!(
        refused.status.success(),
        "the overwritten tree still allows status in main: {said}"
    );
    assert!(said.contains("cannot prove that the worktree"), "{said}");
    assert!(said.contains("tree differs"), "{said}");
    assert!(said.contains("are kept"), "{said}");
    assert!(
        said.contains("modification time and change time"),
        "the refusal says why writing the old bytes back does not clear it: {said}"
    );
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the overwritten file stands"),
        replacement
    );
    let record: BindingRecord = fixture.binding(name).expect("the binding stands");
    assert!(fixture.dataset_stands(fixture.clone(name).as_str()));
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    assert!(fixture.common().join("worktrees").join(name).exists());
    assert!(fixture.mounted_at(slot.as_path()));
    std::fs::write(tracked.as_path(), original.as_slice())
        .expect("the person writes the old bytes back");
    let still_refused: Output = fixture.run_the_next_command();
    let still_said: String = String::from_utf8_lossy(still_refused.stderr.as_slice()).into_owned();
    assert!(
        still_refused.status.success(),
        "restoring the old bytes must still allow status in main: {still_said}"
    );
    assert!(
        still_said.contains(&format!("the unfinished ZFS add at `{name}` stays")),
        "{still_said}"
    );
    let report: String = fixture.doctor_report();
    assert!(report.contains("tree differs"), "{report}");
    let saved: PathBuf = fixture.home_folder().join("saved-overwrite.txt");
    std::fs::write(saved.as_path(), replacement.as_slice()).expect("the work is saved elsewhere");
    let mut removal: Command = fixture.remove_command(name);
    let removal_child: Child = spawn_owned(&mut removal).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&removal_child);
    let removed: Output = output_of_the_started_child(removal_child);
    let removed_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(removed.stdout.as_slice()),
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(
        removed.status.success(),
        "the supported removal clears the edited slot: {removed_said}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the removal destroyed the clone: {removed_said}"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the removal left no clone mount: {removed_said}"
    );
    assert!(
        !fixture.common().join("worktrees").join(name).exists(),
        "the removal cleared the registration: {removed_said}"
    );
    assert!(
        fixture.binding(name).is_none(),
        "the removal closed the binding: {removed_said}"
    );
    assert_eq!(
        std::fs::read(saved.as_path()).expect("the saved work stands"),
        replacement
    );
    fixture.clear_the_slot(name);
}

/// What:
///  The short names of the snapshots that stand on the checkout dataset now.
/// Why:
///  Every arm of one share uses the same checkout,
///  and the commit service destroys what an earlier arm left there while a later arm runs,
///  so a count taken at one moment says nothing about another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (await zfs('list', '-t', 'snapshot', checkout)).lines.map((line) => line.split('@').at(-1));
/// ```
fn checkout_snapshot_names(fixture: &Fixture) -> Vec<String> {
    let snapshots: Output = fixture.zfs(&[
        "list",
        "-H",
        "-o",
        "name",
        "-t",
        "snapshot",
        fixture.checkout().as_str(),
    ]);
    return String::from_utf8_lossy(snapshots.stdout.as_slice())
        .lines()
        .map(|line| return line.rsplit('@').next().unwrap_or("").to_string())
        .filter(|name| return !name.is_empty())
        .collect();
}

#[test]
fn the_add_makes_a_verified_clone_and_a_second_add_refuses() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let stood_before: Vec<String> = checkout_snapshot_names(&fixture);
    let output: Output = fixture.run_add("whole");
    assert!(
        output.status.success(),
        "the whole add failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice())
            .contains("made the worktree as a ZFS clone"),
        "the add says what it made"
    );
    let record: BindingRecord = fixture.binding("whole").expect("the add's binding");
    fixture.check_the_pool_guid(&record);
    assert_eq!(record.phase, Phase::Filled);
    assert!(
        record.clone_guid.is_some(),
        "the clone's identity is recorded"
    );
    assert!(
        record.origin_snapshot_guid.is_some(),
        "the snapshot's identity is recorded"
    );
    let slot: PathBuf = fixture.slot("whole");
    assert!(
        slot.join(".git").is_file(),
        "the slot holds the saved pointer"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted at the slot"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("plain.txt")).expect("the tracked file"),
        "plain\n"
    );
    // What: the filled worktree's own `git status`, built as the command the bounded wait takes.
    // Why:  a Git that waits for a lock would hold the guest run, and the arm's ceiling ends it.
    let mut status_command: Command = Command::new("/usr/bin/git");
    status_command
        .current_dir(slot.as_path())
        .args(["status", "--porcelain"]);
    let status: Output = output_of_within_bound(&mut status_command, COMMAND_CEILING)
        .expect("the status runs and answers within the arm's ceiling");
    assert_eq!(
        String::from_utf8_lossy(status.stdout.as_slice()).trim(),
        "",
        "the filled worktree is clean"
    );
    // What: the checkout's own `git worktree list`, built as the command the bounded wait takes.
    // Why:  a Git that waits for a lock would hold the guest run.
    let mut listed_command: Command = Command::new("/usr/bin/git");
    listed_command
        .current_dir(fixture.root.as_path())
        .args(["worktree", "list", "--porcelain"]);
    let listed: Output = output_of_within_bound(&mut listed_command, COMMAND_CEILING)
        .expect("the listing runs and answers within the arm's ceiling");
    assert!(
        String::from_utf8_lossy(listed.stdout.as_slice())
            .contains(slot.display().to_string().as_str()),
        "Git lists the worktree"
    );
    // What: the trash place of the clone, which the add keeps until the worktree is removed.
    // Why:  a ZFS clone's set-aside directories and its copied Git administration share blocks with the source
    //       snapshot, so the service leaves the whole trash with its manifest; the kept manifest is what tells the
    //       later commands that the trash is ordinary state of this worktree.
    let trash: PathBuf = slot.join(".claude").join("cli-git-trash");
    assert!(
        trash.is_dir(),
        "the clone's trash place stays after the add returns"
    );
    let mut trashes: Vec<PathBuf> = std::fs::read_dir(trash.as_path())
        .expect("the trash place lists")
        .filter_map(|trash_entry| return trash_entry.ok().map(|entry| return entry.path()))
        .collect();
    trashes.sort();
    assert_eq!(trashes.len(), 1, "one add leaves one trash");
    let manifest: Vec<u8> =
        std::fs::read(trashes[0].join(".manifest")).expect("the trash's own manifest stays");
    assert!(
        manifest.starts_with(b"k"),
        "the clone's trash is marked kept: {}",
        String::from_utf8_lossy(manifest.as_slice())
    );
    // T22: the origin inventory is the checkout's snapshots as `zfs list` reads them.
    let home: PathBuf = fixture.home();
    let origin: git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::InventoryRecord =
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::read_inventory(
            home.as_path(),
            "whole",
            git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::InventoryKind::Origin,
        )
        .expect("the origin inventory reads");
    let listed_names: Vec<String> = checkout_snapshot_names(&fixture);
    let recorded: Vec<String> = origin
        .entries
        .iter()
        .filter(|entry| {
            return entry.kind
                == git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::EntryKind::Snapshot;
        })
        .map(|entry| return entry.name.clone())
        .collect();
    for name in &listed_names {
        assert!(recorded.contains(name), "the inventory records {name}");
    }
    for name in &recorded {
        assert!(
            listed_names.contains(name) || stood_before.contains(name),
            "the inventory names {name}, which stood neither before the add nor after it: before {stood_before:?}, after {listed_names:?}"
        );
    }
    assert_eq!(
        origin.bounds,
        record.origin_snapshot.as_str(),
        "the inventory is bounded by the add's snapshot"
    );
    // T25: prune keeps a locked registration whose underlay pointer is gone.
    // What: the arm's own unmount of the whole slot, built as the command the bounded wait takes.
    // Why:  a `umount` the kernel holds answering would hold the guest run.
    let mut unmount: Command = Command::new("/usr/bin/umount");
    unmount.arg(slot.as_path());
    let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
        .expect("the unmount runs and answers within the arm's ceiling");
    assert!(unmounted.status.success(), "the clone unmounts");
    let _pointer_gone: std::io::Result<()> = std::fs::remove_file(slot.join(".git"));
    // What: the checkout's own `git worktree prune`, built as the command the bounded wait takes.
    // Why:  a Git that waits for a lock would hold the guest run.
    let mut prune: Command = Command::new("/usr/bin/git");
    prune
        .current_dir(fixture.root.as_path())
        .args(["worktree", "prune", "--verbose"]);
    let pruned: Output = output_of_within_bound(&mut prune, COMMAND_CEILING)
        .expect("the prune runs and answers within the arm's ceiling");
    assert!(
        pruned.status.success(),
        "prune succeeds: {}",
        String::from_utf8_lossy(pruned.stderr.as_slice())
    );
    let registration: PathBuf = fixture.common().join("worktrees").join("whole");
    assert!(
        registration.is_dir(),
        "the managed lock keeps the registration through prune"
    );
    assert!(
        fixture.dataset_stands(fixture.clone("whole").as_str()),
        "the clone stands through prune"
    );
    assert_eq!(
        fixture
            .binding("whole")
            .expect("the record reads after prune")
            .phase,
        Phase::Filled
    );
    let again: Output = fixture.run_add("whole");
    assert!(
        !again.status.success(),
        "a second add at a filled slot is refused"
    );
    assert!(
        String::from_utf8_lossy(again.stderr.as_slice()).contains("already a whole ZFS clone"),
        "the refusal says the worktree is whole"
    );
    fixture.clear_the_slot("whole");
}

/// Once the pointer has a place in the manifest,
/// resuming the add only publishes the prepared index and exchanges the pointer.
/// A missing rollback checkpoint cannot justify another restore over a person's edit.
#[test]
fn an_add_after_pointer_preparation_keeps_a_draft_without_a_rollback_digest() {
    if !guest() {
        return;
    }
    let mut fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name = "draft-after-pointer";
    fixture.clear_the_slot(name);
    let mut command = fixture.add_command(name, Some("trash-entry"));
    let child = spawn_owned(&mut command).expect("the add starts");
    fixture.mount_when_the_clone_appears(name, &child);
    let stopped = output_of_the_started_child(child);
    assert_eq!(stopped.status.signal(), Some(libc::SIGKILL));
    let slot = fixture.slot(name);
    assert!(slot.join(".git").is_dir());
    let tracked = slot.join("plain.txt");
    let original = std::fs::read(&tracked).expect("the filled file");
    let draft = b"written after the pointer was prepared\n";
    assert_ne!(original, draft);
    std::fs::write(&tracked, draft).expect("a draft in the mounted slot");
    std::fs::remove_file(fixture.home().join(format!("{name}.fill-tree")))
        .expect("the rollback checkpoint is taken away");
    fixture.select_recovery_program();
    let resumed = fixture.run_add(name);
    assert!(
        resumed.status.success(),
        "the repeated add must finish the prepared exchange: {}",
        String::from_utf8_lossy(&resumed.stderr)
    );
    assert!(slot.join(".git").is_file());
    assert_eq!(std::fs::read(&tracked).expect("the draft"), draft);
    std::fs::write(tracked, original).expect("the test restores its disposable file");
    fixture.clear_the_slot(name);
}

#[test]
fn a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    // A failed step must leave no slot and no comparison clone for the arms after this one.
    let restore: SharedFixtureRestore = fixture.shared_restore(None);
    // The resume may compare the interrupted clone with a second one,
    // and only the real handler serves a clone the arm has not named.
    fixture.prepare_the_real_handler();
    // Each arm kills the add after one step's write and then runs the same add
    // again, which resumes it. The phase the kill leaves is the last one that
    // step wrote.
    let arms: [(&str, Phase); 10] = [
        ("slot-identity", Phase::Slot),
        ("git-add", Phase::Slot),
        ("registered", Phase::Registered),
        ("clone", Phase::Snapshotted),
        ("clone-inventory", Phase::Cloned),
        ("origin-snapshot-mount-request", Phase::Cloned),
        ("mount", Phase::Cloned),
        ("index", Phase::Mounted),
        ("trash-entry", Phase::Mounted),
        ("exchange", Phase::Mounted),
    ];
    for (step, left) in arms {
        let name: String = format!("kill-{step}");
        restore.watch(name.as_str());
        // What: the add this arm kills at one step, started in a group of its own and ended with this test thread.
        // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next arm.
        let mut command: Command = fixture.add_command(name.as_str(), Some(step));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        // What: the killed add's own status and streams, from the bounded wait for a child this arm started.
        // Why:  `Child::wait_with_output` waits with no end, and a kill the add's switch never made would hold the
        //  guest run.
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the control's switch killed the add at {step} ({:?}); the add said `{}`",
            killed.status.code(),
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        let record: BindingRecord = fixture
            .binding(name.as_str())
            .unwrap_or_else(|| panic!("the {step} kill left a binding"));
        assert_eq!(
            record.phase, left,
            "the {step} kill left the phase the step before it wrote"
        );
        match step {
            "slot-identity" => assert!(
                fixture.slot(name.as_str()).is_dir(),
                "the slot stands after the kill"
            ),
            "git-add" => {
                let slot: PathBuf = fixture.slot(name.as_str());
                assert!(
                    slot.join(".git").is_file(),
                    "Git\'s pointer stands and no scan has adopted it"
                );
                assert!(
                    !fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                    "no clone was made"
                );
            }
            "registered" => {
                let slot: PathBuf = fixture.slot(name.as_str());
                assert!(
                    slot.join(".git").is_file(),
                    "the registration's pointer stands"
                );
                assert!(
                    !fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                    "no clone was made"
                );
            }
            "clone" => assert!(
                fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                "the clone stands although its identity is not recorded"
            ),
            _later => {
                assert!(
                    fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                    "the clone stands"
                );
            }
        }
        let resumed: Output = fixture.run_add_with_the_real_handler(name.as_str());
        assert!(
            resumed.status.success(),
            "the resume after {step} failed: {}",
            String::from_utf8_lossy(resumed.stderr.as_slice())
        );
        let finished: BindingRecord = fixture
            .binding(name.as_str())
            .expect("the resumed add's binding");
        assert_eq!(
            finished.phase,
            Phase::Filled,
            "the resume after {step} filled the worktree"
        );
        assert!(
            finished.clone_guid.is_some(),
            "the resume after {step} recorded the clone's identity"
        );
        fixture.clear_the_slot(name.as_str());
        restore.forget();
    }
}

#[test]
fn a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _old_root_half = fixture.root_half_without_the_request();
    std::fs::write(fixture.root.join("big.bin"), vec![7u8; 1024 * 1024]).expect("the big file");
    std::thread::sleep(std::time::Duration::from_secs(1));
    fixture.git(&["add", "big.bin"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "big",
    ]);
    // The capture is written before the snapshot, so the pool fills at the one
    // moment no other state can tell the test about: the add holds itself after
    // the capture until the control's release file stands.
    // Outside the pool: the release is written while the pool is full.
    let release: PathBuf = PathBuf::from("/root/zfs-hold-release");
    let waiting: PathBuf = release.with_extension("waiting");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> = std::fs::remove_file(waiting.as_path());
    let filler: String = format!("{}/filler", fixture.pool);
    fixture.zfs_ok(&[
        "create",
        "-o",
        "mountpoint=/root/zfs-filler",
        "-o",
        "compression=off",
        filler.as_str(),
    ]);
    let mut command: Command = fixture.add_command("full", None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    // What: the add this arm holds at its capture, started in a group of its own and ended with this test thread.
    // Why:  an add left held after its arm would keep the pool's only free space claimed for the next arm.
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: Instant = Instant::now();
    while !waiting.exists() && started.elapsed() < WAIT {
        std::thread::sleep(POLL);
    }
    assert!(
        waiting.exists(),
        "the add reached the capture before the bound"
    );
    // The filler takes the pool's free space with zeros that do not compress.
    // What: the `dd` that takes the pool's free space, built as the command the bounded wait takes.
    // Why:  the filler writes until the pool refuses, and a `dd` past that would hold the guest run.
    let mut filler_command: Command = Command::new("/usr/bin/dd");
    filler_command.args(["if=/dev/zero", "of=/root/zfs-filler/fill", "bs=1M"]);
    let _filled: Output = output_of_within_bound(&mut filler_command, COMMAND_CEILING)
        .expect("dd runs and answers within the arm's ceiling");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    // What: the add's own status and streams, from the bounded wait for a child this arm started.
    // Why:  the add is held at its capture until the arm releases it, so its wait is the one bounded helper's.
    let output: Output = output_of_the_started_child(child);
    // The pool is freed before any assertion, so a failed arm never leaves the
    // next one with no space.
    let _gone: Output = fixture.zfs(&["destroy", "-r", "-f", filler.as_str()]);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !output.status.success(),
        "the add with a full pool is refused: {said}"
    );
    assert!(
        said.contains("ENOSPC") || said.contains("No space left"),
        "the refusal names the pool's space: {said}"
    );
    let record: BindingRecord = fixture.binding("full").expect("the refused add's binding");
    assert_eq!(
        record.phase,
        Phase::Registered,
        "the snapshot's refusal leaves the registration phase"
    );
    assert!(
        fixture.slot("full").join(".git").is_file(),
        "the slot and its pointer stand"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone("full").as_str()),
        "no clone was made"
    );
    let _released: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let resumed: Output = fixture.run_add("full");
    assert!(
        resumed.status.success(),
        "the resume after the full pool failed: {}",
        String::from_utf8_lossy(resumed.stderr.as_slice())
    );
    assert_eq!(
        fixture.binding("full").expect("the resumed binding").phase,
        Phase::Filled
    );
    fixture.clear_the_slot("full");
    let _big_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join("big.bin"));
    fixture.git(&["add", "-A"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "big gone",
    ]);
}

//region A commit whose plain Git LFS files its clean filter reports modified

/// The entries directly below one folder,
/// sorted,
/// leaving out the top-level `.git` entry when `skip_git` says so.
/// Why:
///  Two worktrees of one commit differ in their `.git` pointer alone,
///  apart from the clone's carried ignored `.claude` folder,
///  and every other entry is compared by name and bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (dir, skipTop) => readdirSync(dir).filter((name) => !(skipTop && (name === '.git' || name === '.claude'))).sort();
/// ```
fn entry_names_in(
    directory: &Path,
    skip_top: bool,
) -> Vec<std::ffi::OsString> {
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for listed in std::fs::read_dir(directory).expect("the folder lists") {
        let entry: std::fs::DirEntry = listed.expect("one entry");
        let name: std::ffi::OsString = entry.file_name();
        if skip_top && (name == ".git" || name == ".claude") {
            continue;
        }
        names.push(name);
    }
    names.sort();
    return names;
}

/// What:
///  Assert that two worktrees hold the same files with the same bytes and executable bits,
///  apart from each one's top-level `.git` entry and the clone's carried ignored `.claude` folder.
/// Why:
///  The add must leave exactly what plain Git's own checkout of the commit leaves,
///  and comparing names,
///  bytes and modes proves that beyond the one file the arm created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = [''];
/// while (pending.length) for (const name of names(join(left, at))) compareBytes(join(left, at, name), join(right, at, name));
/// ```
fn assert_the_same_worktree_files(
    left: &Path,
    right: &Path,
) {
    let mut pending: Vec<PathBuf> = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let top: bool = relative.as_os_str().is_empty();
        let left_names: Vec<std::ffi::OsString> =
            entry_names_in(left.join(&relative).as_path(), top);
        let right_names: Vec<std::ffi::OsString> =
            entry_names_in(right.join(&relative).as_path(), top);
        assert_eq!(
            left_names,
            right_names,
            "the entries below `{}` match",
            relative.display()
        );
        for name in left_names {
            let child: PathBuf = relative.join(&name);
            let left_path: PathBuf = left.join(&child);
            let right_path: PathBuf = right.join(&child);
            let left_found: std::fs::Metadata =
                std::fs::symlink_metadata(left_path.as_path()).expect("the left entry");
            let right_found: std::fs::Metadata =
                std::fs::symlink_metadata(right_path.as_path()).expect("the right entry");
            assert_eq!(
                left_found.file_type().is_dir(),
                right_found.file_type().is_dir(),
                "`{}` has the same kind",
                child.display()
            );
            if left_found.file_type().is_dir() {
                pending.push(child);
                continue;
            }
            assert_eq!(
                std::fs::read(left_path.as_path()).expect("the left file"),
                std::fs::read(right_path.as_path()).expect("the right file"),
                "`{}` holds the same bytes",
                child.display()
            );
            assert_eq!(
                left_found.permissions().mode() & 0o100,
                right_found.permissions().mode() & 0o100,
                "`{}` has the same executable bit",
                child.display()
            );
        }
    }
}

/// What:
///  Adding a commit whose plain videos,
///  fonts and PDFs fall under the LFS rules and whose clean filter reports them modified
///  succeeds on the clone route and leaves exactly the files plain Git's checkout leaves.
/// Why:
///  Commit 389007173c8 added the LFS patterns while 36 such files stayed plain blobs;
///  plain Git makes the worktree with status 0 and shows those files modified,
///  and the wrapper refused its own worktree with
///  `a tracked file of the restored worktree differs from its index entry`.
///  The filter here has the LFS rule's shape without needing a remote:
///  clean adds a marker and smudge leaves the bytes as they are,
///  so only the commit-caused difference exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePlainFiles(); commit(); configureShiftFilter(); writeLfsAttributes(); commit();
/// expect(add -b branch slot target).status === 0;
/// assertSameTree(slot, plainGitCheckout(target));
/// ```
#[test]
fn an_add_accepts_plain_lfs_files_its_clean_filter_reports_modified() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let source_commit: String = fixture.head_commit();
    let plain_files: [(&str, &[u8]); 4] = [
        ("clip.mp4", b"plain mp4 bytes\n"),
        ("font.woff2", b"plain woff2 bytes\n"),
        ("font.ttf", b"plain ttf bytes\n"),
        ("doc.pdf", b"plain pdf bytes\n"),
    ];
    for (name, bytes) in plain_files {
        std::fs::write(fixture.root.join(name), bytes)
            .expect("a plain file under a later LFS pattern");
    }
    fixture.git(&["add", "--", "clip.mp4", "font.woff2", "font.ttf", "doc.pdf"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "plain files",
    ]);
    fixture.git(&["config", "filter.lfs.clean", "sed s/^/pointer:/"]);
    fixture.git(&["config", "filter.lfs.smudge", "cat"]);
    fixture.git(&["config", "filter.lfs.required", "true"]);
    std::fs::write(
        fixture.root.join(".gitattributes"),
        b"*.mp4 filter=lfs diff=lfs merge=lfs -text\n*.woff2 filter=lfs diff=lfs merge=lfs -text\n*.ttf filter=lfs diff=lfs merge=lfs -text\n*.pdf filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("the LFS rules");
    fixture.git(&["add", "--", ".gitattributes"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "LFS rules",
    ]);
    let target: String = fixture.head_commit();
    let plain: PathBuf = PathBuf::from("/root/zfs-add-plain-lfs-filter");
    let plain_text: String = plain.display().to_string();
    let _ = std::fs::remove_dir_all(plain.as_path());
    fixture.git(&["worktree", "prune"]);
    fixture.git(&[
        "worktree",
        "add",
        "--detach",
        plain_text.as_str(),
        target.as_str(),
    ]);
    let plain_status: String = fixture.git(&["-C", plain_text.as_str(), "status", "--porcelain"]);
    for (name, _bytes) in plain_files {
        let wanted: String = format!(" M {name}");
        assert!(
            plain_status
                .lines()
                .any(|line| return line == wanted.as_str()),
            "plain Git calls {name} modified: {plain_status:?}"
        );
    }
    fixture.git(&["reset", "--hard", source_commit.as_str()]);
    let slot: &str = "plain-lfs-filter";
    let branch: &str = "feat/plain-lfs-filter-target";
    fixture.clear_the_slot(slot);
    fixture.delete_branch_when_it_stands(branch);
    let mut command: Command = fixture.add_command_making_a_branch(slot, branch);
    command.arg(target.as_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.mount_when_the_clone_appears(slot, &child);
    let added: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
    assert!(
        added.status.success(),
        "the add of the commit whose plain LFS files its clean filter reports modified failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add took the clone route: {said}"
    );
    assert_the_same_worktree_files(fixture.slot(slot).as_path(), plain.as_path());
    fixture.clear_the_slot(slot);
    fixture.delete_branch_when_it_stands(branch);
    fixture.git(&["worktree", "remove", "--force", plain_text.as_str()]);
    fixture.git(&["config", "--remove-section", "filter.lfs"]);
    fixture.git(&["reset", "--hard", source_commit.as_str()]);
}

//endregion A commit whose plain Git LFS files its clean filter reports modified

//region The dirty checkout, restored to the commit the add asks for

/// The slot the dirty arm fills.
const DIRTY_SLOT: &str = "dirty";

/// The slot the clean control fills.
const CLEAN_SLOT: &str = "clean";

/// The ignored path the dirty arm's source carries,
/// which the restore must leave in place.
const CARRIED: &str = ".claude/kept-cache";

impl Fixture {
    /// One add of a named commit-ish,
    /// with the harness's hermetic environment.
    fn add_command_at(
        &self,
        name: &str,
        commit: Option<&str>,
    ) -> Command {
        let mut command: Command = self.add_command(name, None);
        if let Some(wanted) = commit {
            command.arg(wanted);
        }
        return command;
    }

    /// Run one add of a named commit-ish to its end,
    /// mounting the clone when it appears.
    fn run_add_at(
        &self,
        name: &str,
        commit: Option<&str>,
    ) -> Output {
        // What: the add, started in a group of its own and ended with this test thread however the arm ends.
        // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next arm.
        let mut command: Command = self.add_command_at(name, commit);
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        self.mount_when_the_clone_appears(name, &child);
        // What: the add's own status and streams, from the bounded wait for a child this arm started.
        // Why:  `Child::wait_with_output` waits with no end.
        return output_of_the_started_child(child);
    }

    /// The commit `HEAD` names in the checkout,
    /// as hexadecimal.
    fn head_commit(&self) -> String {
        // What: the checkout's own `git rev-parse HEAD`, built as the command the bounded wait takes.
        // Why:  a Git that waits for a lock would hold the guest run, and the arm's ceiling ends it.
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(self.root.as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .args(["rev-parse", "HEAD"]);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("rev-parse runs and answers within the arm's ceiling");
        assert!(
            output.status.success(),
            "the checkout's HEAD cannot be read: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// A clean worktree of one slot,
    /// as the person's own Git reads it.
    fn porcelain(
        &self,
        name: &str,
    ) -> String {
        let slot: PathBuf = self.slot(name);
        // What: the slot's own `git status --porcelain`, built as the command the bounded wait takes.
        // Why:  a Git that waits for a lock would hold the guest run.
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(slot.as_path())
            .args(["status", "--porcelain"]);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the status runs and answers within the arm's ceiling");
        return String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// One file's bytes at the commit the slot's `HEAD` names.
    fn slot_file_at_head(
        &self,
        name: &str,
        file: &str,
    ) -> Vec<u8> {
        let slot: PathBuf = self.slot(name);
        // What: the slot's own `git show HEAD:<file>`, built as the command the bounded wait takes.
        // Why:  a Git that waits for a lock would hold the guest run.
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(slot.as_path())
            .args(["show", format!("HEAD:{file}").as_str()]);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the show runs and answers within the arm's ceiling");
        assert!(
            output.status.success(),
            "git show HEAD:{file} in {name} failed: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return output.stdout;
    }
}

/// What:
///  T9,
///  in the guest where a real clone and a real mount exist:
///  an add from a main checkout with uncommitted edits and a `HEAD` other than
///  the commit it asks for makes a worktree equal to Git's own checkout of that commit,
///  carrying the ignored files and none of the edits.
/// Why:
///  This is plan step 11's own subject,
///  and the interim it replaces sent such an add to Git's own checkout:
///  a route that restored nothing would pass a test
///  that only asserted the add succeeded,
///  so the arm compares the tree with what Git's checkout of the same commit holds and asserts each kind of change was
///  undone.
///  The clean control is the same fixture and the same commit with no edits,
///  so a failure names whether the dirt or the route is what refused.
#[test]
fn a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(None);
    let first: String = fixture.head_commit();
    // The commit the add asks for, which the checkout does not stand on.
    std::fs::write(fixture.root.join("plain.txt"), b"second plain\n")
        .expect("the second commit's file");
    fixture.git(&["add", "--", "plain.txt"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "second",
    ]);
    let second: String = fixture.head_commit();
    // The main checkout as the person left it: the first commit's tree and edits.
    fixture.git(&["reset", "--hard", first.as_str()]);
    std::fs::write(fixture.root.join("plain.txt"), b"an uncommitted edit\n").expect("the edit");
    std::fs::remove_file(fixture.root.join("second.txt"))
        .expect("the tracked file is deleted in the source");
    std::fs::write(fixture.root.join("notes.txt"), b"untracked\n")
        .expect("an untracked file no rule ignores");
    std::fs::create_dir_all(fixture.root.join(".claude")).expect("the ignored folder");
    std::fs::write(fixture.root.join(CARRIED), b"kept\n")
        .expect("an ignored file the clone carries");
    fixture.clear_the_slot(DIRTY_SLOT);
    let dirty: Output = fixture.run_add_at(DIRTY_SLOT, Some(second.as_str()));
    let said: String = String::from_utf8_lossy(dirty.stderr.as_slice()).into_owned();
    assert!(
        dirty.status.success(),
        "the add of a dirty checkout failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the dirty add took the clone route: {said}"
    );
    let slot: PathBuf = fixture.slot(DIRTY_SLOT);
    assert_eq!(
        std::fs::read_to_string(slot.join("plain.txt")).expect("the tracked file"),
        "second plain\n",
        "the worktree holds the commit's bytes, not the source's edit"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("second.txt"))
            .expect("the tracked file the source deleted"),
        "second\n",
        "a tracked file the source deleted is restored"
    );
    assert!(
        !slot.join("notes.txt").exists(),
        "an untracked file no ignore rule covers goes, as Git's own checkout leaves it"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join(CARRIED)).expect("the ignored file"),
        "kept\n",
        "the ignored state the snapshot carried stays"
    );
    assert_eq!(
        fixture.porcelain(DIRTY_SLOT),
        "",
        "the filled worktree is what a clean checkout of that commit is"
    );
    // The clean control: the same commit, the same fixture, no edits.
    fixture.git(&["reset", "--hard", second.as_str()]);
    let _notes_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join("notes.txt"));
    fixture.clear_the_slot(CLEAN_SLOT);
    let clean: Output = fixture.run_add_at(CLEAN_SLOT, Some(second.as_str()));
    let control_said: String = String::from_utf8_lossy(clean.stderr.as_slice()).into_owned();
    assert!(
        clean.status.success(),
        "the control's add failed: {control_said}"
    );
    assert!(
        control_said.contains("made the worktree as a ZFS clone"),
        "the control takes the clone route: {control_said}"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.slot(CLEAN_SLOT).join("plain.txt"))
            .expect("the control's file"),
        "second plain\n"
    );
    assert_eq!(
        fixture.porcelain(CLEAN_SLOT),
        "",
        "the control's worktree is clean"
    );
    fixture.clear_the_slot(DIRTY_SLOT);
    fixture.clear_the_slot(CLEAN_SLOT);
    // The checkout goes back to what every other arm expects: the first commit's
    // tree and no untracked or edited file.
    fixture.git(&["reset", "--hard", first.as_str()]);
    let _carried_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join(CARRIED));
    let _the_untracked_file_gone: std::io::Result<()> =
        std::fs::remove_file(fixture.root.join("notes.txt"));
}

/// What:
///  The starts of one Git subcommand that also carry `required_word` when one is named,
///  read from the events Git writes to the file `GIT_TRACE2_EVENT` names.
/// Why:
///  A count of Git processes holds how often one ZFS add asks Git for the same answer,
///  and a trace sees every child the wrapper starts without changing the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const starts = (trace, subcommand, required) => events(trace).filter((e) => e.argv.includes(subcommand) && (!required || e.argv.includes(required)));
/// ```
fn starts_of_git_subcommand(
    trace: &Path,
    subcommand: &str,
    required_word: Option<&str>,
) -> Vec<String> {
    let events: String = std::fs::read_to_string(trace).expect("Git wrote its events");
    let mut starts: Vec<String> = Vec::new();
    for line in events.lines() {
        let event: serde_json::Value = serde_json::from_str(line).expect("one JSON event a line");
        if event["event"] != "start" {
            continue;
        }
        let words: Vec<&str> = event["argv"]
            .as_array()
            .expect("the words of a start")
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect();
        if !words.contains(&subcommand) {
            continue;
        }
        if let Some(needed) = required_word
            && !words.contains(&needed)
        {
            continue;
        }
        starts.push(words.join(" "));
    }
    return starts;
}

/// What:
///  One whole ZFS add from a dirty main checkout starts the Git listings and statuses this test counts,
///  and prints them as a measurement line.
/// Why:
///  The first writer read the counts from the code;
///  only a real add in the ZFS guest shows how many of each Git process actually start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace = '/root/zfs-add-dirty-events.jsonl'; const add = runAdd({ env: { GIT_TRACE2_EVENT: trace } });
/// console.log(countsOf({ lsFilesOthers: startsOf(trace, 'ls-files', '--others'), status: startsOf(trace, 'status') }));
/// ```
#[test]
fn a_dirty_checkout_add_counts_the_git_listings_it_starts() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let first: String = fixture.head_commit();
    std::fs::write(fixture.root.join("plain.txt"), b"second plain\n")
        .expect("the second commit's file");
    fixture.git(&["add", "--", "plain.txt"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "second",
    ]);
    let second: String = fixture.head_commit();
    fixture.git(&["reset", "--hard", first.as_str()]);
    std::fs::write(fixture.root.join("plain.txt"), b"an uncommitted edit\n").expect("the edit");
    std::fs::remove_file(fixture.root.join("second.txt"))
        .expect("the tracked file is deleted in the source");
    std::fs::write(fixture.root.join("notes.txt"), b"untracked\n")
        .expect("an untracked file no rule ignores");
    std::fs::create_dir_all(fixture.root.join(".claude")).expect("the ignored folder");
    std::fs::write(fixture.root.join(CARRIED), b"kept\n")
        .expect("an ignored file the clone carries");
    fixture.clear_the_slot(DIRTY_SLOT);
    let trace: PathBuf = PathBuf::from("/root/zfs-add-dirty-events.jsonl");
    let _stale_trace: std::io::Result<()> = std::fs::remove_file(trace.as_path());
    let mut command: Command = fixture.add_command_at(DIRTY_SLOT, Some(second.as_str()));
    command.env("GIT_TRACE2_EVENT", trace.as_path());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.mount_when_the_clone_appears(DIRTY_SLOT, &child);
    let dirty: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(dirty.stderr.as_slice()).into_owned();
    assert!(
        dirty.status.success(),
        "the add of a dirty checkout failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the dirty add took the clone route: {said}"
    );
    let ls_files_others: Vec<String> =
        starts_of_git_subcommand(trace.as_path(), "ls-files", Some("--others"));
    let statuses: Vec<String> = starts_of_git_subcommand(trace.as_path(), "status", None);
    println!(
        "MEASUREMENT zfs-add-dirty ls-files-others={} status={}",
        ls_files_others.len(),
        statuses.len()
    );
    fixture.clear_the_slot(DIRTY_SLOT);
    fixture.git(&["reset", "--hard", first.as_str()]);
    let _carried_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join(CARRIED));
    let _notes_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join("notes.txt"));
}

/// The slot the one-status counting arm fills.
const ONE_STATUS_SLOT: &str = "one-status";

/// What:
///  A clean add of a checkout with an untracked file and an ignored file starts one `git status` on its clone,
///  one `git ls-files --others` for the stage's untracked list and no `git ls-files --ignored`.
/// Why:
///  One status run answers the clone's ignored paths and tracked-file question;
///  a count of the Git programs the add starts shows that saving without a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const starts = traceEvents(trace);
/// expect(counts.status).toBe(2); // the source check and the clone
/// expect(counts.lsFilesOthers).toBe(3); // the source scan, the stage list and the proof
/// expect(counts.lsFilesIgnored).toBe(0);
/// expect(counts.diffFilesQuiet).toBe(0);
/// ```
#[test]
fn a_clean_checkout_add_asks_one_status_for_the_clone_questions() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let head: String = fixture.head_commit();
    std::fs::write(fixture.root.join("notes.txt"), b"untracked\n")
        .expect("an untracked file no rule ignores");
    std::fs::create_dir_all(fixture.root.join(".claude")).expect("the ignored folder");
    std::fs::write(fixture.root.join(CARRIED), b"kept\n")
        .expect("an ignored file the clone carries");
    fixture.clear_the_slot(ONE_STATUS_SLOT);
    let trace: PathBuf = PathBuf::from("/root/zfs-add-one-status-events.jsonl");
    let _stale_trace: std::io::Result<()> = std::fs::remove_file(trace.as_path());
    let mut command: Command = fixture.add_command_at(ONE_STATUS_SLOT, Some(head.as_str()));
    command.env("GIT_TRACE2_EVENT", trace.as_path());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.mount_when_the_clone_appears(ONE_STATUS_SLOT, &child);
    let added: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
    assert!(
        added.status.success(),
        "the add of the checkout with an untracked file failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add took the clone route: {said}"
    );
    let ls_files_others: Vec<String> =
        starts_of_git_subcommand(trace.as_path(), "ls-files", Some("--others"));
    let ignored_listings: Vec<String> =
        starts_of_git_subcommand(trace.as_path(), "ls-files", Some("--ignored"));
    let statuses: Vec<String> = starts_of_git_subcommand(trace.as_path(), "status", None);
    let diff_files: Vec<String> =
        starts_of_git_subcommand(trace.as_path(), "diff-files", Some("--quiet"));
    println!(
        "MEASUREMENT zfs-add-one-status ls-files-others={} ls-files-ignored={} status={} diff-files-quiet={}",
        ls_files_others.len(),
        ignored_listings.len(),
        statuses.len(),
        diff_files.len()
    );
    assert_eq!(
        ls_files_others.len(),
        3,
        "the source scan, the stage list and the proof list untracked paths once each: {ls_files_others:?}"
    );
    assert!(
        ignored_listings.is_empty(),
        "no listing asks Git for the clone's ignored paths alone: {ignored_listings:?}"
    );
    assert_eq!(
        statuses.len(),
        2,
        "the source status and the clone's one status run: {statuses:?}"
    );
    assert!(
        statuses.iter().any(|line| {
            return line.contains("--porcelain=v2")
                && line.contains("--untracked-files=normal")
                && line.contains("--ignored=matching")
                && line.contains("--ignore-submodules=untracked");
        }),
        "the clone's status asks ignored paths, untracked paths and the tracked change: {statuses:?}"
    );
    assert!(
        diff_files.is_empty(),
        "no diff-files asks what the clone's status answered: {diff_files:?}"
    );
    fixture.clear_the_slot(ONE_STATUS_SLOT);
    let _carried_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join(CARRIED));
    let _notes_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join("notes.txt"));
}

/// The slot the changed `.gitattributes` arm fills.
const CHANGED_ATTRIBUTES_SLOT: &str = "changed-attributes";

/// What:
///  A changed `.gitattributes` file in the main checkout makes the route decline in one line,
///  and Git's own checkout writes the worktree with the commit's attributes,
///  leaving the main checkout's change untouched.
/// Why:
///  Another session's uncommitted `.gitattributes` rules must decide neither the new worktree's bytes
///  nor whether the add ends.
///  The route declines to the ladder,
///  which ends in Git's own checkout,
///  and the file on disk differs between the two rule sets
///  (`eol=crlf` in the commit and `eol=lf` changed here).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const added = runAdd('changed-attributes');
/// expect(stderr(added)).toContain('managed add declined: ');
/// expect(readFile('slot/plain.txt')).toEqual("plain\r\n");
/// expect(readFile('.gitattributes')).toEqual("plain.txt text eol=lf\n");
/// ```
#[test]
fn a_changed_attributes_file_in_the_main_checkout_declines_to_gits_checkout() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let first: String = fixture.head_commit();
    std::fs::write(
        fixture.root.join(".gitattributes"),
        b"plain.txt text eol=crlf\n",
    )
    .expect("the commit's attributes");
    fixture.git(&["add", "--", ".gitattributes"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "attributes",
    ]);
    let changed: &[u8] = b"plain.txt text eol=lf\n";
    std::fs::write(fixture.root.join(".gitattributes"), changed).expect("the changed attributes");
    fixture.clear_the_slot(CHANGED_ATTRIBUTES_SLOT);
    let added: Output = fixture.run_add(CHANGED_ATTRIBUTES_SLOT);
    let said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
    assert!(
        added.status.success(),
        "the add from a checkout with a changed .gitattributes failed: {said}"
    );
    assert!(
        said.lines().any(|line| {
            return line.starts_with("managed add declined: ")
                && line.contains(".gitattributes")
                && line.contains("this slot takes the reflink or ordinary Git route.");
        }),
        "the add declines in one line and names the route: {said}"
    );
    assert!(
        !said.contains("made the worktree as a ZFS clone"),
        "Git's own checkout made the worktree, with no clone: {said}"
    );
    let slot: PathBuf = fixture.slot(CHANGED_ATTRIBUTES_SLOT);
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).expect("the checked-out file"),
        b"plain\r\n",
        "the file on disk follows the commit's eol=crlf rule, not the changed eol=lf rule"
    );
    assert_eq!(
        std::fs::read(fixture.root.join(".gitattributes")).expect("the changed attributes"),
        changed,
        "the changed .gitattributes in the main checkout is untouched afterwards"
    );
    fixture.clear_the_slot(CHANGED_ATTRIBUTES_SLOT);
    fixture.git(&["reset", "--hard", first.as_str()]);
    fixture.git(&["branch", "--delete", "--force", CHANGED_ATTRIBUTES_SLOT]);
}

//endregion The dirty checkout, restored to the commit the add asks for

//region A write between the capture and the snapshot, on one attempt and on every attempt

/// The release file the proof-retry control holds one add at and releases.
const PROOF_RETRY_ONCE_RELEASE: &str = "/root/zfs-proof-retry-once-release";

/// The release file the every-attempt control holds one add at and releases each attempt.
const PROOF_RETRY_EVERY_RELEASE: &str = "/root/zfs-proof-retry-every-release";

/// The tracked file the two proof-retry controls save and commit while the add is held at its capture.
const PROOF_RETRY_FILE: &str = "plain.txt";

/// The bytes the repository starts with,
/// which the controls restore once done.
const PROOF_RETRY_BASE: &[u8] = b"plain\n";

/// What:
///  The text the hold wrote to its waiting marker,
///  or empty text when it has not written one.
/// Why:
///  The marker carries the time the hold began,
///  and the stamp never repeats in one process,
///  so a later text is a later hold of the same add.
fn waiting_text(until: &Path) -> String {
    return std::fs::read_to_string(until.with_extension("waiting")).unwrap_or_default();
}

/// What:
///  Wait until the held add writes a waiting marker whose text differs from `previous`.
/// Why:
///  The add writes its marker inside the hold,
///  so reading a changed marker is where a control safely saves and commits between capture and snapshot.
fn wait_for_waiting_change(
    fixture: &Fixture,
    child: &Child,
    until: &Path,
    previous: &str,
) -> String {
    let started: Instant = Instant::now();
    loop {
        fixture.run_the_real_handler_while_the_child_is_frozen(child);
        let now: String = waiting_text(until);
        if !now.is_empty() && now != previous {
            return now;
        }
        assert!(
            !the_child_has_ended_without_reaping(child),
            "the add ended before it reached the hold at {}",
            until.display()
        );
        assert!(
            started.elapsed() < WAIT,
            "the add did not write its waiting marker {} before the bound",
            until.with_extension("waiting").display()
        );
        std::thread::sleep(POLL);
    }
}

/// Wait for the add's hold at the capture while the real root handler serves its requests.
/// Why:
///  A hold at the capture in the new order is reached only after the root handler mounts the origin snapshot,
///  so the handler must answer while the arm waits for the waiting marker.
fn wait_for_the_capture_hold_serving_the_handler(
    fixture: &Fixture,
    child: &Child,
    release: &Path,
) -> String {
    let started: Instant = Instant::now();
    loop {
        fixture.run_the_real_handler_while_the_child_is_frozen(child);
        let waiting: String =
            std::fs::read_to_string(release.with_extension("waiting")).unwrap_or_default();
        if !waiting.is_empty() {
            return waiting;
        }
        assert!(
            !the_child_has_ended_without_reaping(child),
            "the add ended before it reached the capture hold"
        );
        assert!(
            started.elapsed() < WAIT,
            "the add did not reach the capture hold while the real handler served it"
        );
        std::thread::sleep(POLL);
    }
}

impl Fixture {
    /// What:
    ///  Save and commit `PROOF_RETRY_FILE` with `bytes` in the main checkout.
    /// Why:
    ///  Both proof-retry controls write between the capture and the snapshot through the person's own Git,
    ///  which is the write issue 6974 met.
    fn save_and_commit_the_proof_retry_file(
        &self,
        bytes: &[u8],
        message: &str,
    ) {
        std::fs::write(self.root.join(PROOF_RETRY_FILE), bytes).expect("the saved file");
        self.git(&["add", "--", PROOF_RETRY_FILE]);
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            message,
        ]);
    }

    /// A failed run can leave both its branch and a committed working file behind.
    /// Start the next add from its own fixture commit,
    /// even on a reused guest.
    fn prepare_repeated_capture(
        &self,
        name: &str,
    ) {
        self.clear_the_slot(name);
        self.delete_branch_when_it_stands(name);
        if std::fs::read(self.root.join(PROOF_RETRY_FILE)).expect("the fixture file")
            != PROOF_RETRY_BASE
        {
            self.restore_the_proof_retry_file();
        }
    }

    /// Put `PROOF_RETRY_FILE` back to the bytes every other arm expects,
    /// and commit that.
    fn restore_the_proof_retry_file(&self) {
        self.save_and_commit_the_proof_retry_file(PROOF_RETRY_BASE, "restore plain");
    }
}

/// What:
///  T29,
///  the issue 6974 control that proves a retry:
///  one save and commit to the main checkout between a held capture and its snapshot refuses the first clone,
///  the add settles only that clone and snapshot,
///  takes a new record and snapshot at the same slot,
///  and makes the worktree as a ZFS clone on the second attempt.
/// Why:
///  The issue's fair run wrote one file while eleven adds ran and nine fell to the ignored-file copy;
///  this arm reproduces one such write deterministically at the capture hold,
///  then requires the second attempt and a filled clone with the new record's identities checked against the pool.
#[test]
fn a_write_between_the_capture_and_the_snapshot_still_makes_a_clone() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some("proof-retry-once"));
    fixture.prepare_the_real_handler();
    let release: PathBuf = PathBuf::from(PROOF_RETRY_ONCE_RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.prepare_repeated_capture("proof-retry-once");
    let mut command: Command = fixture.add_command("proof-retry-once", None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String = wait_for_waiting_change(&fixture, &child, release.as_path(), "");
    fixture.save_and_commit_the_proof_retry_file(
        b"written once between capture and snapshot\n",
        "write between capture and snapshot",
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add with one write between capture and snapshot failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "the add names the refused first attempt: {said}"
    );
    assert!(
        said.contains("taking a new record and snapshot for attempt 2 of 2"),
        "the add names the retry it takes: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the second attempt makes the clone: {said}"
    );
    assert!(
        !said.contains("the frozen proof refused all"),
        "the retry keeps the add off Git's own checkout: {said}"
    );
    let last: String = said
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .next_back()
        .unwrap_or("")
        .to_string();
    assert!(
        last.contains("made the worktree as a ZFS clone"),
        "the last line says which route made the worktree: {last}"
    );
    let record: BindingRecord = fixture
        .binding("proof-retry-once")
        .expect("the add's binding");
    fixture.check_the_pool_guid(&record);
    assert_eq!(
        record.phase,
        Phase::Filled,
        "the second attempt filled the clone"
    );
    assert!(
        record.clone_guid.is_some(),
        "the second clone's identity is recorded"
    );
    assert!(
        record.origin_snapshot_guid.is_some(),
        "the second snapshot's identity is recorded"
    );
    assert!(
        fixture.mounted_at(fixture.slot("proof-retry-once").as_path()),
        "the second attempt's clone is mounted at the slot"
    );
    assert_eq!(
        fixture.porcelain("proof-retry-once"),
        "",
        "the filled worktree is clean"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.slot("proof-retry-once").join(PROOF_RETRY_FILE))
            .expect("the worktree's tracked file"),
        "plain\n",
        "the worktree holds the commit the add asked for, not the later save"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot("proof-retry-once");
    fixture.restore_the_proof_retry_file();
}

/// What:
///  T30,
///  the issue 6974 control that spends the bound:
///  a save and commit between capture and snapshot on every attempt refuses both clones,
///  and the add settles them and finishes the worktree with Git's own checkout,
///  saying which route made the worktree and why.
/// Why:
///  A retry that never stops would keep a writer's batch waiting forever;
///  this arm requires the second refusal to fall back,
///  leaves Git's own checkout at the same slot,
///  and requires the last line to name the route,
///  the bound and the last refusal.
#[test]
fn a_write_on_every_attempt_ends_with_gits_own_checkout_and_the_reason() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some("proof-retry-every"));
    fixture.prepare_the_real_handler();
    let _ignored = write_ignored_node_modules(&fixture);
    let release: PathBuf = PathBuf::from(PROOF_RETRY_EVERY_RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.prepare_repeated_capture("proof-retry-every");
    let mut command: Command = fixture.add_command("proof-retry-every", None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let first: String = wait_for_waiting_change(&fixture, &child, release.as_path(), "");
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the first attempt\n",
        "write on attempt one",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the first attempt");
    let _second: String = fixture
        .serve_the_real_handler_until_the_next_hold_or_end(
            &child,
            release.as_path(),
            first.as_str(),
        )
        .expect("the add reaches its second attempt's hold");
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the second attempt\n",
        "write on attempt two",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the second attempt");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that fell back to Git's own checkout failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "the add names the refused first attempt: {said}"
    );
    assert!(
        said.contains("taking a new record and snapshot for attempt 2 of 2"),
        "the add names the retry it takes: {said}"
    );
    assert!(
        said.contains("the frozen proof refused all 2 attempts"),
        "the add names the spent bound: {said}"
    );
    assert!(
        said.contains("made the worktree at") && said.contains("with Git's own checkout"),
        "the add says which route made the worktree: {said}"
    );
    assert!(
        said.contains("differs"),
        "the add names the proof's last refusal: {said}"
    );
    assert!(
        !said.contains("nothing writing the main checkout"),
        "the add no longer gives advice a batch cannot follow: {said}"
    );
    let last: String = said
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .next_back()
        .unwrap_or("")
        .to_string();
    assert!(
        last.contains("made the worktree at") && last.contains("with Git's own checkout"),
        "the last line says which route made the worktree: {last}"
    );
    let slot: PathBuf = fixture.slot("proof-retry-every");
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the fallback leaves no clone mounted at the slot"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone("proof-retry-every").as_str()),
        "the fallback destroys the clone it made"
    );
    assert!(
        slot.join(".git").is_file(),
        "Git's own checkout writes the slot's pointer file"
    );
    assert_eq!(
        fixture.porcelain("proof-retry-every"),
        "",
        "Git's own checkout leaves a clean worktree"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join(PROOF_RETRY_FILE)).expect("the worktree's tracked file"),
        "plain\n",
        "Git's own checkout holds the commit the add asked for"
    );
    assert!(
        fixture.binding("proof-retry-every").is_none(),
        "the fallback removes its binding"
    );
    assert_ignored_node_modules_usable(&fixture, "proof-retry-every", said.as_str());
    assert_last_line_says_what_the_worktree_has(said.as_str());
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot("proof-retry-every");
    fixture.restore_the_proof_retry_file();
}

//region An add that meets a held index lock

/// What:
///  Issue 7120's own case:
///  an add whose main checkout holds an `index.lock` ends with the worktree made as a ZFS clone,
///  whether the lock is the commit service's marked lock,
///  a live Git command's,
///  a lock whose holder has gone,
///  or a lock another command took after the preflight had passed.
/// Why:
///  The preflight looked at the live checkout before the snapshot existed,
///  so a lock taken after it is already inside the window the route proves;
///  the source check now serves a held lock as a dirty source and the restore's proof decides,
///  and the copied lock must leave with the administrative directory the add sets aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(lock, marked); expect(runAdd('lock-marked').status).toBe(0);
/// ```
#[test]
fn an_add_goes_through_while_another_command_holds_the_index_lock() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let lock: PathBuf = fixture.common().join("index.lock");
    // Arm 1: the commit service's marked lock, built by the service's own writer.
    let marked: String =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text(
            0,
            &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity,
        )
        .expect("this process has a marker identity");
    std::fs::write(lock.as_path(), marked.as_bytes()).expect("the marked lock");
    let marked_output: Output = fixture.run_add("lock-marked");
    let marked_said: String = String::from_utf8_lossy(marked_output.stderr.as_slice()).into_owned();
    assert!(
        marked_output.status.success(),
        "the add with the commit service's marked lock failed: {marked_said}"
    );
    assert!(
        marked_said.contains("made the worktree as a ZFS clone"),
        "the marked-lock add made the clone: {marked_said}"
    );
    assert_eq!(
        fixture.binding("lock-marked").expect("the binding").phase,
        Phase::Filled
    );
    assert_eq!(
        fixture.porcelain("lock-marked"),
        "",
        "the worktree the marked-lock add made is clean"
    );
    assert!(
        fixture.slot("lock-marked").join(".git").is_file(),
        "the copied administration, with its lock, was set aside and the slot holds the pointer"
    );
    let trashes: PathBuf = fixture
        .slot("lock-marked")
        .join(".claude")
        .join("cli-git-trash");
    let trash: PathBuf = std::fs::read_dir(trashes.as_path())
        .expect("the clone's trash lists")
        .filter_map(|entry| return entry.ok().map(|found| return found.path()))
        .next()
        .expect("the clone's trash has its directory");
    let mut copied_lock_in_trash: bool = false;
    for entry in std::fs::read_dir(trash.as_path()).expect("the trash's entries list") {
        let path: PathBuf = entry.expect("a trash entry").path();
        if path.is_dir() && path.join("index.lock").is_file() {
            copied_lock_in_trash = true;
            break;
        }
    }
    assert!(
        copied_lock_in_trash,
        "the copied index.lock left the clone with the copied Git administration in the trash"
    );
    std::fs::remove_file(lock.as_path()).expect("the marked lock goes");
    fixture.clear_the_slot("lock-marked");
    // Arm 2: a lock whose holder has gone, left by a short-lived child that exited.
    let mut writer: Command = Command::new("/bin/sh");
    writer
        .args([
            "-c",
            "printf 'a lock left by a process that has gone\\n' > \"$1\"",
            "sh",
        ])
        .arg(lock.as_path());
    let writer_child: Child = spawn_owned(&mut writer).expect("the short-lived lock writer starts");
    let writer_ended: std::process::ExitStatus =
        wait_within(writer_child, COMMAND_CEILING).expect("the lock writer ends");
    assert!(writer_ended.success(), "the lock writer exited 0");
    assert!(
        lock.exists(),
        "the lock its ended writer left stands with no holder"
    );
    let gone_output: Output = fixture.run_add("lock-gone");
    let gone_said: String = String::from_utf8_lossy(gone_output.stderr.as_slice()).into_owned();
    assert!(
        gone_output.status.success(),
        "the add over a lock whose holder is gone failed: {gone_said}"
    );
    assert!(
        gone_said.contains("made the worktree as a ZFS clone"),
        "the gone-holder add made the clone: {gone_said}"
    );
    assert_eq!(
        fixture.binding("lock-gone").expect("the binding").phase,
        Phase::Filled
    );
    assert_eq!(fixture.porcelain("lock-gone"), "");
    std::fs::remove_file(lock.as_path()).expect("the gone holder's lock goes");
    fixture.clear_the_slot("lock-gone");
    // Arm 3: a live Git command holding index.lock through its editor, still running while the add finishes.
    let head_before: String = fixture.head_commit();
    std::fs::write(fixture.root.join("plain.txt"), b"live edit\\n")
        .expect("the edit the live commit holds");
    let ready: PathBuf = fixture.home_folder().join("live-index-editor-ready");
    let let_go: PathBuf = fixture.home_folder().join("live-index-editor-go");
    let editor: PathBuf = fixture.home_folder().join("live-index-editor.sh");
    let _stale_ready: std::io::Result<()> = std::fs::remove_file(ready.as_path());
    let _stale_go: std::io::Result<()> = std::fs::remove_file(let_go.as_path());
    std::fs::write(
        editor.as_path(),
        format!(
            "#!/bin/sh\nprintf 'the live commit\\n' > \"$1\"\ntouch '{}'\nwhile [ ! -e '{}' ]; do sleep 0.05; done\nexit 0\n",
            ready.display(),
            let_go.display()
        )
        .as_bytes(),
    )
    .expect("the live editor");
    std::fs::set_permissions(editor.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the live editor's mode");
    let mut commit: Command = Command::new("/usr/bin/git");
    commit
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_EDITOR", editor.as_path())
        .env("EDITOR", editor.as_path())
        .args(["commit", "--all", "--quiet"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let live_child: Child = spawn_owned(&mut commit).expect("the live commit starts");
    let live_began: Instant = Instant::now();
    while !ready.exists() {
        assert!(
            live_began.elapsed() < WAIT,
            "the live commit never opened its editor"
        );
        std::thread::sleep(POLL);
    }
    assert!(
        lock.exists(),
        "the live Git command holds index.lock through its editor"
    );
    let live_output: Output = fixture.run_add("lock-live");
    let live_said: String = String::from_utf8_lossy(live_output.stderr.as_slice()).into_owned();
    assert!(
        live_output.status.success(),
        "the add while a live Git held index.lock failed: {live_said}"
    );
    assert!(
        live_said.contains("made the worktree as a ZFS clone"),
        "the live-lock add made the clone: {live_said}"
    );
    assert_eq!(
        fixture.binding("lock-live").expect("the binding").phase,
        Phase::Filled
    );
    assert_eq!(fixture.porcelain("lock-live"), "");
    std::fs::write(let_go.as_path(), b"go\n").expect("the live editor finishes");
    let live_ended: std::process::ExitStatus =
        wait_within(live_child, COMMAND_CEILING).expect("the live commit ends");
    assert!(live_ended.success(), "the live commit landed: {live_ended}");
    fixture.clear_the_slot("lock-live");
    fixture.git(&["reset", "--hard", head_before.as_str()]);
    // Arm 4: index.lock taken after the preflight passed and the capture was written, before the snapshot.
    let release: PathBuf = PathBuf::from("/root/zfs-index-lock-after-capture-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let _old_root_half_arm4 = fixture.root_half_without_the_request();
    let mut held: Command = fixture.add_command("lock-after-preflight", None);
    held.env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let held_child: Child = spawn_owned(&mut held).expect("the held add starts");
    let _previous: String = wait_for_waiting_change(&fixture, &held_child, release.as_path(), "");
    std::fs::write(
        lock.as_path(),
        b"a lock taken after the preflight passed and the capture was written\n",
    )
    .expect("the lock taken after the capture");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.mount_when_the_clone_appears("lock-after-preflight", &held_child);
    let after_output: Output = output_of_the_started_child(held_child);
    let after_said: String = String::from_utf8_lossy(after_output.stderr.as_slice()).into_owned();
    assert!(
        after_output.status.success(),
        "the add with a lock taken after the preflight failed: {after_said}"
    );
    assert!(
        after_said.contains("made the worktree as a ZFS clone"),
        "the after-preflight lock add made the clone: {after_said}"
    );
    assert_eq!(
        fixture
            .binding("lock-after-preflight")
            .expect("the binding")
            .phase,
        Phase::Filled
    );
    assert_eq!(fixture.porcelain("lock-after-preflight"), "");
    std::fs::remove_file(lock.as_path()).expect("the after-preflight lock goes");
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot("lock-after-preflight");
}

//endregion An add that meets a held index lock

/// The slot the refused-settle next-add control fills.
const PROOF_RETRY_NEXT_SLOT: &str = "proof-retry-next";

/// The slot the refused-settle removal control fills.
const PROOF_RETRY_REMOVE_SLOT: &str = "proof-retry-remove";

/// The slot the person-write control fills.
const PROOF_RETRY_PERSON_SLOT: &str = "proof-retry-person";

/// The release file the refused-settle controls hold the add at before the snapshot.
const PROOF_RETRY_FAILED_RELEASE: &str = "/root/zfs-proof-retry-failed-release";

/// The file a person writes into the half-filled worktree.
const PROOF_RETRY_PERSON_FILE: &str = "written-by-a-person.txt";

impl Fixture {
    /// What:
    ///  Leave one slot with a mounted half-filled clone and a refused settle.
    /// Why:
    ///  The cache pin is removed so the settle's staging folder refuses before the unmount request,
    ///  which leaves the binding at `settling` with its marker,
    ///  the tree digest and the mounted clone.
    fn leave_a_half_filled_worktree(
        &self,
        slot: &str,
    ) -> String {
        return self.leave_a_half_filled_worktree_made_by(slot, None);
    }

    /// Leave one half-filled slot whose first add was given an optional new branch,
    /// whose request the resent add names as a branch instead.
    fn leave_a_half_filled_worktree_made_by(
        &self,
        slot: &str,
        branch: Option<&str>,
    ) -> String {
        let _old_root_half = self.root_half_without_the_request();
        let release: PathBuf = PathBuf::from(PROOF_RETRY_FAILED_RELEASE);
        let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
        let _stale_waiting: std::io::Result<()> =
            std::fs::remove_file(release.with_extension("waiting"));
        self.clear_the_slot(slot);
        self.remove_the_cache_pin();
        let mut command: Command = match branch {
            Some(named) => self.add_command_making_a_branch(slot, named),
            None => self.add_command(slot, None),
        };
        command
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        let _held: String = wait_for_waiting_change(self, &child, release.as_path(), "");
        self.save_and_commit_the_proof_retry_file(
            format!("written before the refused settle at {slot}\n").as_bytes(),
            format!("write before a refused settle at {slot}").as_str(),
        );
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
        self.serve_the_real_handler_until_end(&child);
        let output: Output = output_of_the_started_child(child);
        let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            !output.status.success(),
            "the add whose settle cannot make its staging folder must fail: {said}"
        );
        assert!(
            said.contains("the frozen proof refused attempt 1 of 2"),
            "the first attempt's proof refused: {said}"
        );
        assert!(
            said.contains(&format!("the settle of `{slot}` stopped")),
            "the refused settle says what stopped: {said}"
        );
        assert!(
            said.contains(&format!("run the add again at `{slot}`")),
            "the refusal names the next add: {said}"
        );
        assert!(
            said.contains(&format!("git worktree remove --force -- {slot}")),
            "the refusal names the removal: {said}"
        );
        let record: BindingRecord = self.binding(slot).expect("the add's binding");
        assert_eq!(
            record.phase,
            Phase::Settling,
            "the refused settle stayed settling"
        );
        assert_eq!(record.settle_reason, Some(SettleReason::Proof));
        assert!(record.clone_guid.is_some());
        let marker: String = std::fs::read_to_string(self.home().join(format!("{slot}.settle")))
            .expect("the settle marker");
        assert!(
            !marker.contains("tree=")
                && marker.contains(&format!("nonce={}", record.nonce.as_str())),
            "the marker names this add's settle and carries no whole-tree digest: {marker}"
        );
        assert!(
            self.dataset_stands(self.clone(slot).as_str()),
            "the clone the settle kept still stands"
        );
        assert!(
            self.mounted_at(self.slot(slot).as_path()),
            "the clone the settle kept stays mounted"
        );
        let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
        return said;
    }

    /// What:
    ///  Start one process in a mount namespace of its own after the clone is mounted at the slot.
    /// Why:
    ///  A namespace made after the mount inherits a copy of the clone's mount at the slot,
    ///  which is the holder the real root handler's scan finds before the settle's unmount.
    fn start_a_mount_namespace_holder(
        &self,
        slot: &Path,
    ) -> Child {
        let mut command: Command = Command::new("unshare");
        command
            .args(["--mount", "sh", "-c", "exec sleep 600"])
            .env("PATH", "/usr/bin:/bin")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child: Option<Child> =
            Some(spawn_owned(&mut command).expect("the holder's unshare starts"));
        let pid: u32 = child.as_ref().expect("the holder was just started").id();
        let wanted: String = slot.display().to_string();
        let started: Instant = Instant::now();
        loop {
            if let Some(active) = child.as_mut()
                && let Ok(Some(_)) = active.try_wait()
            {
                panic!("the holder ended before its mount namespace showed the clone at {wanted}");
            }
            if started.elapsed() >= WAIT {
                if let Some(mut active) = child.take() {
                    let _killed: std::io::Result<()> = active.kill();
                    let _reaped: std::io::Result<std::process::ExitStatus> =
                        wait_within(active, COMMAND_CEILING);
                }
                panic!(
                    "the holder's mount namespace did not show the clone at {wanted} before the bound"
                );
            }
            let table: String = format!("/proc/{pid}/mountinfo");
            if let Ok(text) = std::fs::read_to_string(table.as_str())
                && text
                    .lines()
                    .any(|line| return line.split(' ').nth(4) == Some(wanted.as_str()))
            {
                return child.take().expect("the holder is still held");
            }
            std::thread::sleep(POLL);
        }
    }

    /// End one holder this test started and reap it.
    fn end_a_mount_namespace_holder(
        &self,
        child: Child,
    ) {
        let pid: u32 = child.id();
        let mut signal: Command = Command::new("sh");
        signal.args(["-c", format!("kill -TERM {pid}").as_str()]);
        let _signalled: Output = output_of_within_bound(&mut signal, COMMAND_CEILING)
            .expect("the holder's signal runs and answers within the arm's ceiling");
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(child, COMMAND_CEILING);
    }

    /// Whether one process's own mount table still shows a mount at the slot.
    fn process_mounts_file(
        child: &Child,
        slot: &Path,
    ) -> bool {
        let wanted: String = slot.display().to_string();
        let Ok(table) = std::fs::read_to_string(format!("/proc/{}/mountinfo", child.id())) else {
            return false;
        };
        return table
            .lines()
            .any(|line| return line.split(' ').nth(4) == Some(wanted.as_str()));
    }

    /// Run the real handler while waiting until the add writes a new waiting marker.
    fn serve_the_real_handler_until_the_next_hold(
        &self,
        child: &Child,
        until: &Path,
        previous: &str,
    ) -> String {
        let started: Instant = Instant::now();
        loop {
            if the_child_has_ended_without_reaping(child) {
                panic!(
                    "the add ended before it reached the hold at {}",
                    until.display()
                );
            }
            self.run_the_real_handler_while_the_child_is_frozen(child);
            let now: String = waiting_text(until);
            if !now.is_empty() && now != previous {
                return now;
            }
            assert!(
                started.elapsed() < WAIT,
                "the add did not reach its next hold at {} before the bound",
                until.display()
            );
            std::thread::sleep(POLL);
        }
    }

    /// The branch the slot's worktree has checked out.
    fn checked_out_branch(
        &self,
        name: &str,
    ) -> String {
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(self.slot(name).as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .args(["rev-parse", "--abbrev-ref", "HEAD"]);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the branch read runs and answers within the arm's ceiling");
        assert!(
            output.status.success(),
            "the slot's branch could not be read: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// Delete a branch the branch control made,
    /// when it still stands.
    fn delete_branch_when_it_stands(
        &self,
        branch: &str,
    ) {
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .current_dir(self.root.as_path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home_folder())
            .args(["branch", "--delete", "--force", branch]);
        let _deleted: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the branch deletion runs and answers within the arm's ceiling");
    }
}

/// What:
///  T31,
///  a settle refused for a missing cache pin leaves the slot in a state the next add continues:
///  the pin is restored and the next add settles the clone and finishes the clone route.
/// Why:
///  A refused settle may not leave a slot only a hand repair clears;
///  the marker and binding name the slot the next add resumes.
#[test]
fn a_refused_settle_leaves_a_state_the_next_add_continues() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some(PROOF_RETRY_NEXT_SLOT));
    fixture.prepare_the_real_handler();
    let _said: String = fixture.leave_a_half_filled_worktree(PROOF_RETRY_NEXT_SLOT);
    fixture.write_the_cache_pin();
    let output: Output = fixture.run_add_with_the_real_handler(PROOF_RETRY_NEXT_SLOT);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the next add did not finish the refused settle: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the next add finished the clone route: {said}"
    );
    let record: BindingRecord = fixture.binding(PROOF_RETRY_NEXT_SLOT).expect("the binding");
    assert_eq!(record.phase, Phase::Filled);
    assert!(fixture.mounted_at(fixture.slot(PROOF_RETRY_NEXT_SLOT).as_path()));
    fixture.clear_the_slot(PROOF_RETRY_NEXT_SLOT);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

/// What:
///  T32,
///  a settle refused for a missing cache pin leaves the slot in a state `git worktree remove` clears:
///  the pin is restored and the person's removal takes the clone,
///  its snapshots and its records.
/// Why:
///  The removal's own command is the second way out of a half-filled worktree,
///  and the refused settle's state must not block it.
#[test]
fn a_refused_settle_leaves_a_state_git_worktree_remove_clears() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some(PROOF_RETRY_REMOVE_SLOT));
    fixture.prepare_the_real_handler();
    let _said: String = fixture.leave_a_half_filled_worktree(PROOF_RETRY_REMOVE_SLOT);
    fixture.write_the_cache_pin();
    let mut command: Command = fixture.remove_command(PROOF_RETRY_REMOVE_SLOT);
    let child: Child = spawn_owned(&mut command).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        output.status.success(),
        "git worktree remove did not clear the refused settle: {said}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(PROOF_RETRY_REMOVE_SLOT).as_str()),
        "the removal destroyed the clone: {said}"
    );
    assert!(
        !fixture.mounted_at(fixture.slot(PROOF_RETRY_REMOVE_SLOT).as_path()),
        "the removal left no clone mount"
    );
    assert!(
        fixture.binding(PROOF_RETRY_REMOVE_SLOT).is_none(),
        "the removal closed the binding: {said}"
    );
    fixture.clear_the_slot(PROOF_RETRY_REMOVE_SLOT);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

/// What:
///  T33,
///  a person's write into a half-filled worktree is kept and named:
///  the next add sets the clone aside and finishes beside it,
///  and the commit service keeps the clone with the write and names it.
/// Why:
///  A later resume must never destroy what a person wrote after the failed add,
///  and it must not make the person wait while every entry is read.
#[test]
fn a_person_write_into_a_half_filled_worktree_is_kept_and_named() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some(PROOF_RETRY_PERSON_SLOT));
    fixture.prepare_the_real_handler();
    let _said: String = fixture.leave_a_half_filled_worktree(PROOF_RETRY_PERSON_SLOT);
    fixture.write_the_cache_pin();
    let slot: PathBuf = fixture.slot(PROOF_RETRY_PERSON_SLOT);
    std::fs::write(
        slot.join(PROOF_RETRY_PERSON_FILE),
        b"kept what a person wrote\n",
    )
    .expect("the person's file is written into the half-filled worktree");
    let finished: Output = fixture.run_add_with_the_real_handler(PROOF_RETRY_PERSON_SLOT);
    let finished_said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert!(
        finished.status.success(),
        "the next add goes on beside the written clone: {finished_said}"
    );
    assert!(finished_said.contains("is set aside"), "{finished_said}");
    assert!(
        finished_said.contains("made the worktree as a ZFS clone"),
        "the next add finished the clone route: {finished_said}"
    );
    untouched_clone::require_that_the_service_keeps_the_written_clone(
        &fixture,
        PROOF_RETRY_PERSON_SLOT,
        &[PROOF_RETRY_PERSON_FILE],
        b"kept what a person wrote\n",
    );
    untouched_clone::remove_the_new_worktree(&fixture, PROOF_RETRY_PERSON_SLOT);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

//endregion A write between the capture and the snapshot, on one attempt and on every attempt

//region A file written before the add's snapshot

/// The ignored folder these arms write their files in.
const MAPPED_FOLDER: &str = "mapped-measure";

/// The bytes of the file the two single-file arms write.
const MAPPED_FILE_BYTES: usize = 64 * 1024;

/// The bytes of one file of the measurement:
///  500 KiB.
const MEASURED_FILE_BYTES: usize = 500 * 1024;

/// How many files the larger measurement writes.
const MEASURED_FILE_COUNT: usize = 2000;

/// What:
///  One file's bytes,
///  a repeating ramp from 1 to 255 shifted around the cycle by `shift`.
/// Why:
///  Every byte is non-zero,
///  so a page the snapshot did not receive reads as zeros and is visible,
///  and the repeated ramp still compresses to almost nothing in the pool.
///  Two shifts that differ by a value that is not a multiple of 255 produce contents that differ in every byte,
///  so a measurement round never reads bytes an earlier round left in the dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const content = Uint8Array.from({ length }, (_, i) => ((i + shift) % 255) + 1);
/// ```
fn mapped_file_content(
    length: usize,
    shift: usize,
) -> Vec<u8> {
    // What: a writable buffer of `length` zero bytes that the loop below fills.
    // Why:  the buffer is the file's content, and every byte takes a non-zero value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(length);
    // ```
    let mut bytes: Vec<u8> = vec![0; length];
    for (offset, byte) in bytes.iter_mut().enumerate() {
        // What: a byte between 1 and 255 taken from the offset's shifted position in a 255-byte cycle.
        // Why:  a zero would hide a page the snapshot lacked, and `shift` separates one round's bytes from another's.
        *byte = (((offset + shift) % 255) + 1) as u8;
    }
    return bytes;
}

/// What:
///  One shared mapping of a file,
///  kept open while `msync` is called on it.
/// Why:
///  `msync` names the mapped address,
///  and unmapping in `Drop` releases the mapping however the arm ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedMapping = { address: number; length: number };
/// ```
struct SharedMapping {
    /// The address the kernel returned from `mmap`.
    address: *mut libc::c_void,
    /// The number of bytes mapped at `address`.
    length: usize,
}

impl Drop for SharedMapping {
    /// What:
    ///  Unmap the mapping.
    /// Why:
    ///  A mapping lives until the process unmaps it,
    ///  and this value owns that mapping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// munmap(this.address, this.length);
    /// ```
    fn drop(&mut self) {
        // What: `munmap` drops the shared mapping of the file from this process's address space.
        // Why:  the mapping is no longer needed, and another process's writes are never visible through it.
        // Gotcha: a mapped page stays dirty in the page cache after `munmap`, so this is no sync.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void result; // munmap(this.address, this.length)
        // ```
        // SAFETY: the address and length came from one successful `mmap` of this file.
        let _answer: libc::c_int = unsafe { libc::munmap(self.address, self.length) };
    }
}

/// What:
///  Create one file of `length` zero bytes.
/// Why:
///  Mapping writes only the pages it touches,
///  and the file must already have the mapped length so every byte is in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fd = open(path, 'w'); ftruncate(fd, length); close(fd);
/// ```
fn create_sized_file(
    path: &Path,
    length: usize,
) {
    // What: the new file, opened for reading and writing and truncated to nothing before it is sized.
    // Why:  `mmap` needs a descriptor open for writing, and `set_len` gives the file its length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = open(path, { read: true, write: true, create: true, truncate: true });
    // ```
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("the sized file opens");
    file.set_len(length as u64)
        .expect("the file takes its length");
}

/// What:
///  Write `bytes` into the file through a shared memory mapping and leave the mapping open.
/// Why:
///  Linkers write their output this way,
///  and the bytes stay in the page cache until the kernel writes them back;
///  the returned mapping lets a caller call `msync` on it,
///  and dropping it unmaps it without any sync.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mapping = mmap(null, bytes.length, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
/// mapping.set(bytes);
/// ```
fn map_and_write(
    path: &Path,
    bytes: &[u8],
) -> SharedMapping {
    // What: brings the descriptor's raw integer into scope so `mmap` can name it.
    // Why:  `libc::mmap` takes a file descriptor number rather than a Rust `File`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = file.fd;
    // ```
    use std::os::fd::AsRawFd as _;
    // What: the existing file, opened for reading and writing.
    // Why:  a shared writable mapping needs both permissions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = open(path, { read: true, write: true });
    // ```
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .expect("the mapped file opens");
    let length: usize = bytes.len();
    // What: `mmap` asks the kernel for a shared mapping of the whole file at any free address,
    //  with `PROT_READ | PROT_WRITE` access and `MAP_SHARED` so changes reach the file's page cache.
    // Why:  writing through the mapping is how a linker writes its output, and the dirty pages stay unwritten
    //  until the kernel's writeback runs or a caller asks for a sync.
    // Gotcha: a private mapping (`MAP_PRIVATE`) would never reach the file, and the kernel may move or reject a
    //  mapping whose descriptor is closed before the map, so the file stays alive until this line returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = mmap(null, length, PROT_READ | PROT_WRITE, MAP_SHARED, file.fd, 0);
    // ```
    // SAFETY: the descriptor is open for reading and writing, and the file's length was set to `length`.
    let address: *mut libc::c_void = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            file.as_raw_fd(),
            0,
        )
    };
    assert_ne!(address, libc::MAP_FAILED, "the file maps");
    // What: copies the bytes straight into the mapped memory, with no system call and no sync.
    // Why:  this is the write the arm wants to observe in the page cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Uint8Array(address, length).set(bytes);
    // ```
    // SAFETY: the mapping is `length` bytes long and `bytes` is exactly that long.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), address.cast::<u8>(), length);
    }
    return SharedMapping {
        address,
        length,
    };
}

/// What:
///  Write `bytes` through a shared mapping into every path and answer every mapping.
/// Why:
///  A caller that only wants the dirty pages drops the answer at once,
///  which unmaps the files without syncing them;
///  the `msync` arm keeps the mappings to call `msync` on each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mappings = paths.map((path) => mapAndWrite(path, bytes));
/// ```
fn dirty_through_shared_mappings(
    paths: &[PathBuf],
    bytes: &[u8],
) -> Vec<SharedMapping> {
    // What: the mappings, one per path, all kept alive until the caller drops the list.
    // Why:  the `msync` arm needs every mapping's address, and the other arms unmap when the list goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings: SharedMapping[] = [];
    // ```
    let mut mappings: Vec<SharedMapping> = Vec::with_capacity(paths.len());
    for path in paths {
        mappings.push(map_and_write(path.as_path(), bytes));
    }
    return mappings;
}

/// What:
///  Ask the kernel to sync the filesystem of `folder`,
///  and answer how long the call took.
/// Why:
///  `syncfs` is one of the methods the measurement tries before the snapshot;
///  it waits for the filesystem's write round,
///  unlike the asynchronous calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = open(folder); const t0 = now(); syncfs(file.fd); return now() - t0;
/// ```
fn syncfs_seconds(folder: &Path) -> Duration {
    // What: brings the folder descriptor's raw integer into scope for `libc::syncfs`.
    // Why:  the system call takes a descriptor number, not a Rust `File`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = held.fd;
    // ```
    use std::os::fd::AsRawFd as _;
    // What: an open descriptor on the folder whose filesystem is to be synced.
    // Why:  `syncfs` syncs the filesystem of the descriptor it is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = open(folder);
    // ```
    let held: std::fs::File = std::fs::File::open(folder).expect("the folder opens for its sync");
    let started: Instant = Instant::now();
    // What: `syncfs` asks the kernel to write back the whole filesystem of this folder and waits.
    // Why:  the measurement asks whether this wait makes the snapshot hold mapped bytes.
    // Gotcha: it waits for the filesystem's write round, which is what the add avoids on purpose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = syncfs(held.fd);
    // ```
    // SAFETY: the descriptor is open for the folder whose mount `syncfs` is asked about.
    let answer: libc::c_int = unsafe { libc::syncfs(held.as_raw_fd()) };
    let elapsed: Duration = started.elapsed();
    assert_eq!(
        answer,
        0,
        "syncfs was refused: {}",
        std::io::Error::last_os_error()
    );
    return elapsed;
}

/// What:
///  Sync the checkout's filesystem without timing it,
///  so every round starts from clean pages.
/// Why:
///  A previous arm's unsynced pages must not be written back by the kernel's own flusher during the next arm's
///  snapshot and make that arm's method look as if it worked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncfsSeconds(fixture.root);
/// ```
fn sync_the_checkout(fixture: &Fixture) {
    let _seconds: Duration = syncfs_seconds(fixture.root.as_path());
}

/// What:
///  Dirty every file through a shared mapping,
///  call `sync_file_range` with only `SYNC_FILE_RANGE_WRITE` on each,
///  and answer how long the calls took.
/// Why:
///  The flag starts writeback without waiting for it,
///  so the measurement shows whether the snapshot still receives the bytes without the add paying for a disk
///  write round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirty(paths, bytes); const t0 = now(); for (const path of paths) syncFileRange(path, 0, 0, SYNC_FILE_RANGE_WRITE); return now() - t0;
/// ```
fn measure_sync_file_range(
    fixture: &Fixture,
    paths: &[PathBuf],
    bytes: &[u8],
) -> Duration {
    // What: brings each descriptor's raw integer into scope for `libc::sync_file_range`.
    // Why:  the system call takes a descriptor number, not a Rust `File`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = file.fd;
    // ```
    use std::os::fd::AsRawFd as _;
    sync_the_checkout(fixture);
    drop(dirty_through_shared_mappings(paths, bytes));
    let started: Instant = Instant::now();
    for path in paths {
        // What: the measured file, opened for reading and writing.
        // Why:  `sync_file_range` needs a descriptor on the file whose pages are started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = open(path, { read: true, write: true });
        // ```
        let file: std::fs::File = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .expect("the measured file opens");
        // What: `sync_file_range` with offset and nbytes zero names the whole file,
        //  and the only flag is `SYNC_FILE_RANGE_WRITE`.
        // Why:  the flag starts writeback of dirty pages and does not wait for it.
        // Gotcha: without a `WAIT` flag it neither waits nor reports write errors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = sync_file_range(file.fd, 0, 0, SYNC_FILE_RANGE_WRITE);
        // ```
        // SAFETY: the descriptor is open for the file whose dirty pages are started.
        let answer: libc::c_int =
            unsafe { libc::sync_file_range(file.as_raw_fd(), 0, 0, libc::SYNC_FILE_RANGE_WRITE) };
        assert_eq!(
            answer,
            0,
            "sync_file_range was refused: {}",
            std::io::Error::last_os_error()
        );
    }
    return started.elapsed();
}

/// What:
///  Dirty every file through a shared mapping,
///  call `msync(MS_ASYNC)` on each mapping,
///  and answer how long the calls took.
/// Why:
///  `MS_ASYNC` asks for writeback without waiting;
///  on Linux since 2.6.19 it is a no-op,
///  so the measurement shows whether it moves anything before the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mappings = dirty(paths, bytes); const t0 = now(); for (const m of mappings) msync(m.address, m.length, MS_ASYNC); return now() - t0;
/// ```
fn measure_msync(
    fixture: &Fixture,
    paths: &[PathBuf],
    bytes: &[u8],
) -> Duration {
    sync_the_checkout(fixture);
    let mappings: Vec<SharedMapping> = dirty_through_shared_mappings(paths, bytes);
    let started: Instant = Instant::now();
    for mapping in &mappings {
        // What: `msync` with `MS_ASYNC` schedules a writeback of the mapped range and returns at once.
        // Why:  the measurement asks whether the scheduled writeback reaches the snapshot.
        // Gotcha: on Linux since 2.6.19 this call does nothing at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = msync(mapping.address, mapping.length, MS_ASYNC);
        // ```
        // SAFETY: the address and length are one live shared mapping of this file.
        let answer: libc::c_int =
            unsafe { libc::msync(mapping.address, mapping.length, libc::MS_ASYNC) };
        assert_eq!(
            answer,
            0,
            "msync was refused: {}",
            std::io::Error::last_os_error()
        );
    }
    return started.elapsed();
}

/// What:
///  Dirty every file through a shared mapping,
///  call `syncfs` on the checkout,
///  and answer how long the call took.
/// Why:
///  It is the one call of the measurement that syncs the whole filesystem in one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirty(paths, bytes); return syncfsSeconds(fixture.root);
/// ```
fn measure_syncfs(
    fixture: &Fixture,
    paths: &[PathBuf],
    bytes: &[u8],
) -> Duration {
    sync_the_checkout(fixture);
    drop(dirty_through_shared_mappings(paths, bytes));
    return syncfs_seconds(fixture.root.as_path());
}

/// What:
///  Dirty every file through a shared mapping,
///  call `fdatasync` on each file,
///  and answer how long the calls took.
/// Why:
///  `fdatasync` waits for each file's data to reach stable storage,
///  so the measurement shows the cost of a per-file wait for a disk write round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirty(paths, bytes); const t0 = now(); for (const path of paths) fdatasync(open(path)); return now() - t0;
/// ```
fn measure_fdatasync(
    fixture: &Fixture,
    paths: &[PathBuf],
    bytes: &[u8],
) -> Duration {
    // What: brings each descriptor's raw integer into scope for `libc::fdatasync`.
    // Why:  the system call takes a descriptor number, not a Rust `File`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = file.fd;
    // ```
    use std::os::fd::AsRawFd as _;
    sync_the_checkout(fixture);
    drop(dirty_through_shared_mappings(paths, bytes));
    let started: Instant = Instant::now();
    for path in paths {
        // What: the measured file, opened for reading and writing.
        // Why:  `fdatasync` needs a descriptor on the file whose data is written back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = open(path, { read: true, write: true });
        // ```
        let file: std::fs::File = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .expect("the measured file opens");
        // What: `fdatasync` writes the file's dirty data back and waits until it is on disk.
        // Why:  the measurement shows the cost of waiting for one file's disk write round.
        // Gotcha: this waits for the disk,
        //  which is the wait the add avoids on purpose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = fdatasync(file.fd);
        // ```
        // SAFETY: the descriptor is open for the file whose data is written back.
        let answer: libc::c_int = unsafe { libc::fdatasync(file.as_raw_fd()) };
        assert_eq!(
            answer,
            0,
            "fdatasync was refused: {}",
            std::io::Error::last_os_error()
        );
    }
    return started.elapsed();
}

/// What:
///  Take a snapshot of the checkout,
///  mount a clone of it,
///  and answer whether every measured file in the clone holds `expected`'s bytes.
/// Why:
///  A clone shows exactly what the snapshot holds,
///  so reading the clone answers whether a method made the bytes reach the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot(checkout); clone(snapshot, container + '/' + label); mount(clone, mountPoint);
/// const holds = paths.every((path) => read(clonePath(path)) == expected); unmount(); destroy(clone); destroy(snapshot); return holds;
/// ```
fn snapshot_holds(
    fixture: &Fixture,
    label: &str,
    paths: &[PathBuf],
    expected: &[u8],
) -> bool {
    let checkout: String = fixture.checkout();
    let snapshot: String = format!("{checkout}@mapped-measure-{label}");
    let clone: String = format!("{}/mapped-measure-{label}", fixture.container());
    let mount_point: PathBuf = PathBuf::from("/root/zfs-mapped-measure-mounts").join(label);
    std::fs::create_dir_all(mount_point.as_path()).expect("the measurement mount point");
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
    fixture.zfs_ok(&["clone", snapshot.as_str(), clone.as_str()]);
    // What: the kernel mount of the clone at the measurement's own mount point, built as the bounded wait takes it.
    // Why:  a clone of the container inherits a legacy mount point and is read through its own mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await run(mount, ['-t', 'zfs', '-o', 'nosuid,nodev', clone, mountPoint]);
    // ```
    let mut mount: Command = Command::new("/usr/bin/mount");
    mount.args([
        "-t",
        "zfs",
        "-o",
        "nosuid,nodev",
        clone.as_str(),
        mount_point.to_str().expect("a text mount path"),
    ]);
    let mounted: Output = output_of_within_bound(&mut mount, COMMAND_CEILING)
        .expect("the measurement mount answers within the arm's ceiling");
    assert!(
        mounted.status.success(),
        "the measurement clone {clone} cannot be mounted: {}",
        String::from_utf8_lossy(mounted.stderr.as_slice())
    );
    let mut holds: bool = true;
    for path in paths {
        // What: the measured file's path below the checkout, without the checkout's own prefix.
        // Why:  the clone has the same layout as the checkout, so the relative path names the same file there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = path.slice(checkout.length + 1);
        // ```
        let relative: &Path = path
            .strip_prefix(fixture.root.as_path())
            .expect("the measured file stands under the checkout");
        let in_clone: PathBuf = mount_point.join(relative);
        if std::fs::read(in_clone.as_path()).expect("the clone's measured file") != expected {
            holds = false;
            break;
        }
    }
    // What: the measured clone's unmount, built as the bounded wait takes it.
    // Why:  the clone must be unmounted before it can be destroyed,
    //  and an unmount the kernel holds answering would hold the guest run.
    let mut unmount: Command = Command::new("/usr/bin/umount");
    unmount.arg(mount_point.as_path());
    let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
        .expect("the measurement unmount answers within the arm's ceiling");
    assert!(
        unmounted.status.success(),
        "the measurement clone {clone} cannot be unmounted: {}",
        String::from_utf8_lossy(unmounted.stderr.as_slice())
    );
    fixture.zfs_ok(&["destroy", "-r", "-f", clone.as_str()]);
    fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    let _removed: std::io::Result<()> = std::fs::remove_dir(mount_point.as_path());
    return holds;
}

/// What:
///  Time one method on `paths`,
///  check whether the snapshot after it holds the bytes,
///  and print both.
/// Why:
///  The printed lines are the measurement a reader reads out of the guest's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seconds = measure(); const holds = snapshotHolds(paths); console.log(`MEASUREMENT ...`);
/// ```
fn measure_and_report(
    fixture: &Fixture,
    method: &str,
    size: &str,
    paths: &[PathBuf],
    expected: &[u8],
    measure: impl FnOnce() -> Duration,
) {
    let seconds: Duration = measure();
    let label: String = format!("{method}-{size}");
    let holds: bool = snapshot_holds(fixture, label.as_str(), paths, expected);
    // What: one line naming the method, the count and size of its files, its time and whether the snapshot held the bytes.
    // Why:  a reader of the guest's log reads every method's answer from these lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`MEASUREMENT mapped-mend method=${method} files=${paths.length} file_bytes=${MEASURED_FILE_BYTES} seconds=${seconds} snapshot_holds_bytes=${holds}`);
    // ```
    println!(
        "MEASUREMENT mapped-mend method={method} files={} file_bytes={MEASURED_FILE_BYTES} seconds={:.3} snapshot_holds_bytes={holds}",
        paths.len(),
        seconds.as_secs_f64()
    );
}

/// What:
///  Put the arm's ignore rule and folder back,
///  and clear its slot,
///  however the arm ends.
/// Why:
///  The arms share one checkout,
///  so a failure must leave the next arm the repository it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// onDrop(() => { if (slot) clearSlot(slot); removeDir(folder); restoreExclude(before); });
/// ```
struct MappedFixtureRestore {
    /// The checkout whose slot,
    /// folder and ignore rule the arm changed.
    fixture: Fixture,
    /// The slot of the add the arm made,
    /// or none for an arm that makes no worktree.
    slot: Option<String>,
    /// The bytes `.git/info/exclude` held before the arm added its rule.
    exclude_before: Option<Vec<u8>>,
    /// The ignored folder the arm made and the guard removes.
    removed_folder: PathBuf,
    /// The stand-in chromapm program the arm put on the wrapper's search path.
    chromapm_stand_in: Option<PathBuf>,
}

impl Drop for MappedFixtureRestore {
    /// What:
    ///  Clear the arm's slot,
    ///  remove its ignored folder and stand-in and put `.git/info/exclude` back.
    /// Why:
    ///  The next arm shares this checkout and must not see this arm's files or ignore rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { if (slot) clearSlot(slot); rmSync(folder); removeChromapm(); writeExclude(before); } catch {}
    /// ```
    fn drop(&mut self) {
        let fixture: Fixture = <Fixture as Clone>::clone(&self.fixture);
        let slot: Option<String> = self.slot.clone();
        let exclude_before: Option<Vec<u8>> = self.exclude_before.clone();
        let removed_folder: PathBuf = self.removed_folder.clone();
        let chromapm_stand_in: Option<PathBuf> = self.chromapm_stand_in.clone();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            if let Some(name) = slot.as_deref() {
                fixture.clear_the_slot(name);
            }
            let _removed: std::io::Result<()> = std::fs::remove_dir_all(removed_folder.as_path());
            if let Some(program) = chromapm_stand_in {
                if let Some(folder) = program.parent() {
                    let _removed_fake: std::io::Result<()> =
                        std::fs::remove_file(folder.join(".chromapm-answer"));
                }
                let _removed_program: std::io::Result<()> = std::fs::remove_file(program);
            }
            let exclude: PathBuf = fixture.common().join("info").join("exclude");
            match exclude_before {
                Some(bytes) => {
                    let _written: std::io::Result<()> = std::fs::write(exclude.as_path(), bytes);
                }
                None => {
                    let _removed_exclude: std::io::Result<()> =
                        std::fs::remove_file(exclude.as_path());
                }
            }
        }));
    }
}

/// What:
///  Add the arm's ignored folder rule to `.git/info/exclude` and answer the file's earlier bytes.
/// Why:
///  The measured files must be ignored,
///  so the checkout stays clean,
///  and the earlier bytes let the guard put the file back exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = readFileOrUndefined(exclude); appendLineIfMissing(exclude, rule); return before;
/// ```
fn ignore_folder(
    fixture: &Fixture,
    rule: &str,
) -> Option<Vec<u8>> {
    let path: PathBuf = fixture.common().join("info").join("exclude");
    std::fs::create_dir_all(path.parent().expect("the exclude file has a parent"))
        .expect("the info folder");
    let before: Option<Vec<u8>> = std::fs::read(path.as_path()).ok();
    let mut text: String = before
        .as_deref()
        .map(|bytes| return String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default();
    if !text.lines().any(|line| return line == rule) {
        text.push_str(rule);
        text.push('\n');
    }
    std::fs::write(path.as_path(), text.as_bytes()).expect("the ignore rule is written");
    return before;
}

/// What:
///  Put a chromapm stand-in on the wrapper's search path that answers for whole target folders only.
/// Why:
///  The guest has no chromapm;
///  the stand-in proves the add asks for whole Cargo build folders and leaves a tracked target folder alone.
fn install_chromapm_stand_in(fixture: &Fixture) -> PathBuf {
    let folder: PathBuf = fixture.bin_folder();
    std::fs::create_dir_all(folder.as_path()).expect("the bin folder");
    let answer: PathBuf = folder.join(".chromapm-answer");
    std::fs::write(answer.as_path(), b"target\0kept/target\0").expect("the answer file");
    let program: PathBuf = folder.join("chromapm");
    let script: &str = "#!/bin/sh\ncase \" $* \" in\n  *\" --whole-build-folders \"*) ;;\n  *) echo 'missing --whole-build-folders' >&2; exit 3 ;;\nesac\nexec cat \"$(dirname \"$0\")/.chromapm-answer\"\n";
    std::fs::write(program.as_path(), script.as_bytes()).expect("the stand-in is written");
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in is executable");
    return program;
}

/// What:
///  The result of an arm that writes a file and adds a worktree at a slot.
/// Why:
///  The guard lives until the test ends,
///  and the path names the same file in the new worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddAfterWrite = { restore: MappedFixtureRestore; worktree: string };
/// ```
struct AddAfterWrite {
    /// Clears the slot,
    /// folder and ignore rule when the test ends.
    _restore: MappedFixtureRestore,
    /// The same file in the new worktree.
    worktree: PathBuf,
}

/// What:
///  Prepare the fixture,
///  write one ignored file through `write`,
///  add a worktree,
///  and answer the paths and the guard.
/// Why:
///  The proof and its control differ only in how the same bytes reach the file before the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = prepare(); ignoreFolder(); write(source); runAdd(slot); return { worktree };
/// ```
fn add_after_writing(
    slot: &str,
    file_name: &str,
    write: impl FnOnce(&Path),
) -> AddAfterWrite {
    let fixture: Fixture = Fixture::prepare();
    fixture.clear_the_slot(slot);
    let exclude_before: Option<Vec<u8>> = ignore_folder(&fixture, "mapped-measure/");
    let restore: MappedFixtureRestore = MappedFixtureRestore {
        fixture: <Fixture as Clone>::clone(&fixture),
        slot: Some(String::from(slot)),
        exclude_before,
        removed_folder: fixture.root.join(MAPPED_FOLDER),
        chromapm_stand_in: None,
    };
    let folder: PathBuf = fixture.root.join(MAPPED_FOLDER);
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the ignored folder");
    let source: PathBuf = folder.join(file_name);
    write(source.as_path());
    let output: Output = fixture.run_add(slot);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add failed: {said}");
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add made no ZFS clone: {said}"
    );
    let worktree: PathBuf = fixture.slot(slot).join(MAPPED_FOLDER).join(file_name);
    return AddAfterWrite {
        _restore: restore,
        worktree,
    };
}

/// What:
///  A Cargo target folder written through a shared memory map shortly before the add's snapshot is absent from the worktree,
///  while a tracked file below another target folder stays.
/// Why:
///  The Git program leaves out whole Cargo build folders,
///  so no mapped file in one reaches the worktree,
///  and a tracked file keeps its target folder and itself.
#[test]
fn a_cargo_target_folder_written_before_the_add_snapshot_does_not_reach_the_worktree() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let slot: &str = "target-before-add";
    fixture.clear_the_slot(slot);
    let exclude_before: Option<Vec<u8>> = ignore_folder(&fixture, "target/");
    let restore: MappedFixtureRestore = MappedFixtureRestore {
        fixture: <Fixture as Clone>::clone(&fixture),
        slot: Some(String::from(slot)),
        exclude_before,
        removed_folder: fixture.root.join("target"),
        chromapm_stand_in: Some(install_chromapm_stand_in(&fixture)),
    };
    let folder: PathBuf = fixture.root.join("target").join("debug");
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(fixture.root.join("target"));
    std::fs::create_dir_all(folder.as_path()).expect("the target folder");
    let content: Vec<u8> = mapped_file_content(MAPPED_FILE_BYTES, 0);
    let source: PathBuf = folder.join("mapped.bin");
    create_sized_file(source.as_path(), content.len());
    drop(map_and_write(source.as_path(), content.as_slice()));
    let output: Output = fixture.run_add(slot);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add failed: {said}");
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add made no ZFS clone: {said}"
    );
    let source_bytes: Vec<u8> = std::fs::read(source.as_path()).expect("the source file reads");
    assert_eq!(
        source_bytes, content,
        "the source holds the bytes it mapped"
    );
    let worktree: PathBuf = fixture.slot(slot);
    assert!(
        std::fs::symlink_metadata(worktree.join("target")).is_err(),
        "the new worktree holds no Cargo target folder: {said}"
    );
    let tracked: PathBuf = worktree.join("kept").join("target").join("kept.txt");
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the tracked target file reads"),
        b"kept\n",
        "a tracked file below a target folder stays in the worktree"
    );
    drop(restore);
}

/// What:
///  The same bytes written with `write` shortly before the add's snapshot are whole in the worktree.
/// Why:
///  This is the control beside the mapped-file arm:
///  an ordinary write reaches the dataset's transaction group before the snapshot,
///  so it must arrive whole.
#[test]
fn a_plain_file_written_before_the_add_snapshot_arrives_whole_in_the_worktree() {
    if !guest() {
        return;
    }
    let content: Vec<u8> = mapped_file_content(MAPPED_FILE_BYTES, 0);
    let written: AddAfterWrite =
        add_after_writing("plain-before-add", "plain-write.bin", |path: &Path| {
            std::fs::write(path, content.as_slice()).expect("the plain write");
        });
    let arrived: Vec<u8> =
        std::fs::read(written.worktree.as_path()).expect("the worktree file reads");
    assert_eq!(
        arrived, content,
        "the worktree holds the bytes an ordinary write made before the snapshot"
    );
}

/// What:
///  Measure what mends a file written through a shared map before a snapshot,
///  for one file and for two thousand files of 500 KiB:
///  `sync_file_range` with only `SYNC_FILE_RANGE_WRITE`,
///  `msync(MS_ASYNC)`,
///  `syncfs` on the checkout,
///  and `fdatasync` on each file.
/// Why:
///  The owner asked which of them makes the snapshot hold the bytes and what each costs in time,
///  so the repair can choose one that does not pay for a disk write round the add avoids.
#[test]
fn what_mends_a_file_written_before_the_add_snapshot() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let exclude_before: Option<Vec<u8>> = ignore_folder(&fixture, "mapped-measure/");
    let _restore: MappedFixtureRestore = MappedFixtureRestore {
        fixture: <Fixture as Clone>::clone(&fixture),
        slot: None,
        exclude_before,
        removed_folder: fixture.root.join(MAPPED_FOLDER),
        chromapm_stand_in: None,
    };
    let folder: PathBuf = fixture.root.join(MAPPED_FOLDER);
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the measured folder");
    let one_path: PathBuf = folder.join("one.bin");
    create_sized_file(one_path.as_path(), MEASURED_FILE_BYTES);
    let many_folder: PathBuf = folder.join("many");
    std::fs::create_dir_all(many_folder.as_path()).expect("the measured files' folder");
    let mut many: Vec<PathBuf> = Vec::with_capacity(MEASURED_FILE_COUNT);
    for number in 0..MEASURED_FILE_COUNT {
        let path: PathBuf = many_folder.join(format!("{number:04}.bin"));
        create_sized_file(path.as_path(), MEASURED_FILE_BYTES);
        many.push(path);
    }
    for name in ["dirty_expire_centisecs", "dirty_writeback_centisecs"] {
        let value: String = std::fs::read_to_string(format!("/proc/sys/vm/{name}"))
            .unwrap_or_else(|_error| return String::from("unknown"));
        println!("MEASUREMENT mapped-mend vm {name}={}", value.trim());
    }
    let one_paths: Vec<PathBuf> = vec![one_path];
    let mut shift: usize = 0;
    for (size, paths) in [
        ("one", one_paths.as_slice()),
        ("two_thousand", many.as_slice()),
    ] {
        {
            let content: Vec<u8> = mapped_file_content(MEASURED_FILE_BYTES, shift);
            shift += 31;
            measure_and_report(
                &fixture,
                "sync_file_range",
                size,
                paths,
                content.as_slice(),
                || return measure_sync_file_range(&fixture, paths, content.as_slice()),
            );
        }
        {
            let content: Vec<u8> = mapped_file_content(MEASURED_FILE_BYTES, shift);
            shift += 31;
            measure_and_report(
                &fixture,
                "msync_MS_ASYNC",
                size,
                paths,
                content.as_slice(),
                || return measure_msync(&fixture, paths, content.as_slice()),
            );
        }
        {
            let content: Vec<u8> = mapped_file_content(MEASURED_FILE_BYTES, shift);
            shift += 31;
            measure_and_report(&fixture, "syncfs", size, paths, content.as_slice(), || {
                return measure_syncfs(&fixture, paths, content.as_slice());
            });
        }
        {
            let content: Vec<u8> = mapped_file_content(MEASURED_FILE_BYTES, shift);
            shift += 31;
            measure_and_report(
                &fixture,
                "fdatasync",
                size,
                paths,
                content.as_slice(),
                || return measure_fdatasync(&fixture, paths, content.as_slice()),
            );
        }
    }
}

//endregion A file written before the add's snapshot

//region A holder in another mount namespace and an add that names the branch

/// The slot the holder arm fills.
const PROOF_RETRY_HELD_SLOT: &str = "proof-retry-held";

/// The release file the holder arm holds its add at,
/// once at the capture and once at the proof.
const PROOF_RETRY_HELD_RELEASE: &str = "/root/zfs-proof-retry-held-release";

/// The slot the branch arm fills.
const PROOF_RETRY_BRANCH_SLOT: &str = "proof-retry-branch";

/// The branch the first add of the branch arm makes,
/// which the resending add names as its target.
const PROOF_RETRY_BRANCH: &str = "fix/proof-retry-branch";

/// What:
///  T34,
///  a process in a mount namespace of its own that was started between the first mount and the proof
///  leaves a copy of the clone's mount that the real root handler's scan finds.
///  The add cannot unmount its first clone,
///  and it still ends with a right worktree at the slot,
///  without unmounting anything while that process holds the mount.
/// Why:
///  On 2026-12-15 a test process in its own mount namespace held the clone while the add settled a refused proof;
///  the handler answered `cancelled` and the add left no worktree and records a person had to remove by hand.
///  The clone and its snapshot stay mounted as the worktree's own,
///  the holder keeps its mount,
///  and the tree equals Git's own checkout of the commit the add asked for.
#[test]
fn a_holder_in_another_mount_namespace_still_leaves_a_right_worktree() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some(PROOF_RETRY_HELD_SLOT));
    fixture.prepare_the_real_handler();
    let release: PathBuf = PathBuf::from(PROOF_RETRY_HELD_RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.clear_the_slot(PROOF_RETRY_HELD_SLOT);
    let mut command: Command = fixture.add_command(PROOF_RETRY_HELD_SLOT, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture,proof")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let first: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    fixture.save_and_commit_the_proof_retry_file(
        b"written between the capture and the snapshot\n",
        "write between capture and snapshot for the holder arm",
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the capture hold");
    let second: String = fixture.serve_the_real_handler_until_the_next_hold(
        &child,
        release.as_path(),
        first.as_str(),
    );
    assert!(
        !second.is_empty(),
        "the add reached its proof hold after the mount"
    );
    let slot: PathBuf = fixture.slot(PROOF_RETRY_HELD_SLOT);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted at the slot when the holder starts"
    );
    let holder: Child = fixture.start_a_mount_namespace_holder(slot.as_path());
    assert!(
        Fixture::process_mounts_file(&holder, slot.as_path()),
        "the holder's namespace copies the clone's mount at the slot"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof hold");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add with another mount namespace holding its clone failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add names the route that made the worktree: {said}"
    );
    assert!(
        Fixture::process_mounts_file(&holder, slot.as_path()),
        "the holder's mount was not unmounted while it held it"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stays mounted at the slot as the worktree"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(PROOF_RETRY_HELD_SLOT).as_str()),
        "the clone the add could not put away stands as the worktree's own"
    );
    let record: BindingRecord = fixture
        .binding(PROOF_RETRY_HELD_SLOT)
        .expect("the add's binding");
    assert_eq!(record.phase, Phase::Filled, "the worktree is whole");
    assert_eq!(
        fixture.porcelain(PROOF_RETRY_HELD_SLOT),
        "",
        "the worktree is what a clean checkout of the asked commit is"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join(PROOF_RETRY_FILE)).expect("the tracked file"),
        "plain\n",
        "the worktree holds the commit the add asked for, not the later save"
    );
    assert!(
        !fixture
            .home()
            .join(format!("{PROOF_RETRY_HELD_SLOT}.settle"))
            .exists(),
        "the settle marker is gone after the worktree is whole"
    );
    fixture.end_a_mount_namespace_holder(holder);
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(PROOF_RETRY_HELD_SLOT);
    fixture.restore_the_proof_retry_file();
}

/// What:
///  T35,
///  an add that stopped after its proof refused and left the branch it made
///  is continued by the next add naming that branch at the same slot,
///  which the driver of the agents sends after a failed attempt.
/// Why:
///  On 2026-12-15 the second add named the branch the first add had made,
///  and the wrapper refused it as a different request because the record held `branch` and the new add gave `commit`.
///  The second add continues the record,
///  settles the refused clone and finishes the worktree on the branch.
#[test]
fn adding_the_branch_a_stopped_add_made_continues_it() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some(PROOF_RETRY_BRANCH_SLOT));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(PROOF_RETRY_BRANCH_SLOT);
    let _said: String = fixture
        .leave_a_half_filled_worktree_made_by(PROOF_RETRY_BRANCH_SLOT, Some(PROOF_RETRY_BRANCH));
    let stopped: BindingRecord = fixture
        .binding(PROOF_RETRY_BRANCH_SLOT)
        .expect("the stopped add's binding");
    assert_eq!(
        stopped.request.form(),
        RequestForm::Branch,
        "the stopped add recorded that it asked to make a branch"
    );
    assert_eq!(
        stopped.request.argument(),
        Some(PROOF_RETRY_BRANCH.as_bytes()),
        "the stopped add recorded the branch it made"
    );
    fixture.write_the_cache_pin();
    let mut command: Command =
        fixture.add_command_at(PROOF_RETRY_BRANCH_SLOT, Some(PROOF_RETRY_BRANCH));
    let child: Child = spawn_owned(&mut command).expect("the resending add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add naming the branch the stopped add made failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the resending add finished the clone route: {said}"
    );
    let record: BindingRecord = fixture
        .binding(PROOF_RETRY_BRANCH_SLOT)
        .expect("the binding");
    assert_eq!(record.phase, Phase::Filled);
    assert_eq!(
        fixture.checked_out_branch(PROOF_RETRY_BRANCH_SLOT),
        PROOF_RETRY_BRANCH,
        "the worktree has the branch the stopped add made checked out"
    );
    assert_eq!(
        fixture.porcelain(PROOF_RETRY_BRANCH_SLOT),
        "",
        "the worktree is what a clean checkout of the branch is"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.slot(PROOF_RETRY_BRANCH_SLOT).join(PROOF_RETRY_FILE))
            .expect("the tracked file"),
        "plain\n",
        "the worktree holds the branch's commit, not the later save"
    );
    fixture.clear_the_slot(PROOF_RETRY_BRANCH_SLOT);
    fixture.delete_branch_when_it_stands(PROOF_RETRY_BRANCH);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

//endregion A holder in another mount namespace and an add that names the branch

/// What:
///  An add killed at each stop between its clone and its first mount record,
///  with and without a draft,
///  rolls back clean when untouched and keeps a draft.
/// Why:
///  A missing mount record of this add compares with the binding's origin snapshot,
///  and no change record can explain a draft,
///  so only an untouched clone rolls back.
#[test]
fn an_add_stopped_before_its_mount_record_compares_with_its_origin_snapshot() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let _restore = fixture.shared_restore(Some("no-record-clone"));
    for stop in ["clone", "clone-inventory", "mount-intent"] {
        for with_draft in [false, true] {
            let name: String = format!(
                "no-record-{stop}-{}",
                if with_draft { "draft" } else { "clean" }
            );
            _restore.watch(name.as_str());
            fixture.clear_the_slot(name.as_str());
            let mut command: Command = fixture.add_command(name.as_str(), Some(stop));
            let child: Child = spawn_owned(&mut command).expect("the add starts");
            fixture.serve_the_real_handler_until_end_at_stop(&child, name.as_str(), stop);
            let killed: Output = output_of_the_started_child(child);
            assert_eq!(
                killed.status.signal(),
                Some(libc::SIGKILL),
                "the switch killed the add at {stop}: {}",
                String::from_utf8_lossy(killed.stderr.as_slice())
            );
            fixture.select_recovery_program();
            let slot: PathBuf = fixture.slot(name.as_str());
            let draft_bytes: &[u8] = b"a draft before the mount record\n";
            if with_draft {
                if !fixture.mounted_at(slot.as_path()) {
                    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
                    let mut mount: Command = Command::new("/usr/bin/mount");
                    mount.args([
                        "-t",
                        "zfs",
                        "-o",
                        "nosuid,nodev",
                        fixture.clone(name.as_str()).as_str(),
                        slot.to_str().expect("the slot path"),
                    ]);
                    let mounted: Output = output_of_within_bound(&mut mount, COMMAND_CEILING)
                        .expect("the fixture mounts the clone");
                    assert!(
                        mounted.status.success(),
                        "the fixture mounts the clone at {stop}: {}",
                        String::from_utf8_lossy(mounted.stderr.as_slice())
                    );
                }
                let draft: PathBuf = slot.join("draft.txt");
                let mut file: std::fs::File =
                    std::fs::File::create(draft.as_path()).expect("the draft opens");
                file.write_all(draft_bytes).expect("the draft is written");
                file.sync_all().expect("the draft is flushed");
                drop(file);
                let mut unmount: Command = Command::new("/usr/bin/umount");
                unmount.arg(slot.as_path());
                let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                    .expect("the fixture unmounts the clone");
                assert!(
                    unmounted.status.success(),
                    "the fixture unmounts the clone at {stop}: {}",
                    String::from_utf8_lossy(unmounted.stderr.as_slice())
                );
            }
            let next: Output = fixture.run_the_next_command();
            let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
            assert!(
                next.status.success(),
                "the next command succeeds at {stop}: {said}"
            );
            if with_draft {
                assert!(
                    said.contains("cannot prove") && said.contains("are kept"),
                    "the draft keeps the tree at {stop}: {said}"
                );
                assert_eq!(
                    std::fs::read(slot.join("draft.txt").as_path()).unwrap_or_else(|error| {
                        panic!(
                            "the draft cannot be read at {stop} ({error}); mounted at the slot: {}, clone stands: {}, the next command said: {said}",
                            fixture.mounted_at(slot.as_path()),
                            fixture.dataset_stands(fixture.clone(name.as_str()).as_str())
                        )
                    }),
                    draft_bytes,
                    "the draft survives at {stop}"
                );
                assert!(fixture.dataset_stands(fixture.clone(name.as_str()).as_str()));
            } else {
                assert!(
                    said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
                    "the clean add rolls back at {stop}: {said}"
                );
                assert!(!fixture.dataset_stands(fixture.clone(name.as_str()).as_str()));
                assert!(!fixture.mounted_at(slot.as_path()));
            }
            fixture.clear_the_slot(name.as_str());
        }
    }
}

//region The two arms a boot and a power cut split in half

/// This boot's identifier,
/// which a reboot and a power cut both change.
fn this_boot() -> String {
    return std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .expect("this boot's identifier")
        .trim()
        .to_string();
}

/// What:
///  The half of a split arm this run was asked for,
///  or nothing with one line saying the arm runs in its own steps.
/// Why:
///  A reboot and a power cut sit between the two halves of one arm,
///  so the suite's own run can hold neither,
///  and the driver's steps name the half they run.
fn requested_half(arm: &str) -> Option<String> {
    let Ok(half) = std::env::var(PHASE_VARIABLE) else {
        println!(
            "UNRUN {arm} is split across a reboot or a power cut and runs only in its own driver step ({PHASE_VARIABLE} is unset)"
        );
        return None;
    };
    assert!(
        half == BEFORE || half == AFTER,
        "{PHASE_VARIABLE}={half} names no half of {arm}; it takes {BEFORE} or {AFTER}"
    );
    return Some(half);
}

/// What:
///  Read one slot's record back,
///  and compare its bytes and its phase and the identities it keeps with what was kept,
///  and with the live system.
/// Why:
///  The whole point of an identity is that it still names the same object after a boot or an export,
///  so a comparison against a value read in the same breath would prove nothing;
///  the record's bytes are compared with the copy taken before the reboot or the cut.
fn read_the_record_back(
    fixture: &Fixture,
    slot: &str,
    when: &str,
) -> BindingRecord {
    let kept: Vec<u8> = fixture.kept(format!("{slot}.binding").as_str());
    let path: PathBuf = fixture.home().join(format!("{slot}.binding"));
    let bytes: Vec<u8> = std::fs::read(path.as_path()).unwrap_or_else(|error| {
        panic!(
            "{} cannot be read {when} ({error}), so the record this arm wrote before it is gone",
            path.display()
        )
    });
    assert_eq!(
        bytes, kept,
        "the record at {slot} differs from the copy this arm kept {when}, so the write the route flushed did not read back"
    );
    let record: BindingRecord = parse_binding(bytes.as_slice()).unwrap_or_else(|refusal| {
        panic!("the record at {slot} is not this grammar's {when}: {refusal:?}")
    });
    assert_eq!(
        record.phase,
        Phase::Filled,
        "the record at {slot} still records the fill {when}"
    );
    let recorded: FolderIdentity = record
        .slot_identity
        .unwrap_or_else(|| panic!("the record at {slot} keeps no slotIdentity= {when}"));
    let live: FolderIdentity = FolderIdentity::of_folder(fixture.slot(slot).as_path())
        .expect("the slot folder's identity");
    assert_eq!(
        recorded,
        live,
        "the record's slotIdentity= differs from the slot folder's own inode and birth time {when}: recorded {}, live {}",
        recorded.encode(),
        live.encode()
    );
    fixture.check_the_pool_guid(&record);
    let guid: String = fixture.dataset_guid(fixture.checkout().as_str());
    assert_eq!(
        record.checkout_dataset_guid.file_name(),
        guid,
        "the record's checkoutDatasetGuid= differs from the live dataset's GUID {when}: recorded {}, live {guid}",
        record.checkout_dataset_guid.file_name()
    );
    println!(
        "MEASUREMENT read-back slot={slot} when=\"{when}\" slot-identity={} checkout-guid={guid} clone-guid={} device={} bytes-match=yes",
        recorded.encode(),
        record
            .clone_guid
            .map(|clone| return clone.file_name())
            .unwrap_or_else(|| return String::from("-")),
        fixture.device_of_the_slot(slot)
    );
    return record;
}

/// What:
///  The half before the reboot:
///  two whole adds,
///  each record's identities checked against the live folder and the live dataset,
///  and the record and this boot's identifier kept on the guest's own disk.
/// Why:
///  T27 must read a record whose `slotIdentity=` and `checkoutDatasetGuid=` are real,
///  because two wrong values compare equal just as well as two right ones.
///  The second slot is the red control's,
///  planted over after the reboot.
fn boot_before(fixture: &Fixture) {
    for name in [BOOT_SLOT, BOOT_PLANT_SLOT] {
        fixture.clear_one_slot(name);
        let output: Output = fixture.run_add(name);
        let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(output.status.success(), "the add at {name} failed: {said}");
        assert!(
            said.contains("made the worktree as a ZFS clone"),
            "the add at {name} took the ordinary worktree path instead of the clone route, so no record was written: {said}"
        );
        let record: BindingRecord = fixture
            .binding(name)
            .unwrap_or_else(|| panic!("the filled add at {name} wrote no binding"));
        assert_eq!(
            record.phase,
            Phase::Filled,
            "the add at {name} filled the worktree"
        );
        // The recorded identity is the empty slot folder's, and the clone now covers that path:
        // the unmount makes the folder answer again, and nothing below writes to it.
        fixture.unmount(name);
        let recorded: FolderIdentity = record
            .slot_identity
            .unwrap_or_else(|| panic!("the record at {name} keeps no slotIdentity="));
        let live: FolderIdentity = FolderIdentity::of_folder(fixture.slot(name).as_path())
            .expect("the slot folder's identity");
        assert_eq!(
            recorded, live,
            "the record at {name} names the slot folder's own inode and birth time"
        );
        fixture.check_the_pool_guid(&record);
        let guid: String = fixture.dataset_guid(fixture.checkout().as_str());
        assert_eq!(
            record.checkout_dataset_guid.file_name(),
            guid,
            "the record at {name} names the checkout dataset's live GUID"
        );
        let bytes: Vec<u8> = fixture
            .binding_bytes(name)
            .unwrap_or_else(|| panic!("the record at {name} cannot be read"));
        fixture.keep(format!("{name}.binding").as_str(), bytes.as_slice());
        println!(
            "MEASUREMENT before-reboot slot={name} slot-identity={} checkout-guid={guid} clone-guid={} device={} bytes={} boot-id={}",
            recorded.encode(),
            record
                .clone_guid
                .map(|clone| return clone.file_name())
                .unwrap_or_else(|| return String::from("-")),
            fixture.device_of_the_slot(name),
            bytes.len(),
            this_boot()
        );
    }
    fixture.keep("boot-id", this_boot().as_bytes());
}

/// What:
///  The half after the reboot:
///  the record read back once the guest has booted again,
///  and again after its dataset was exported and imported.
/// Why:
///  That is T27's second sentence,
///  and the boot identifier kept before the reboot is what proves the guest really booted.
fn boot_after(fixture: &Fixture) {
    let before: String =
        String::from_utf8(fixture.kept("boot-id")).expect("the kept boot identifier");
    let now: String = this_boot();
    assert_ne!(
        now, before,
        "the boot identifier is still {now}, so this half ran without the guest booting"
    );
    read_the_record_back(fixture, BOOT_SLOT, "after the guest rebooted");
    fixture.export_and_import_the_pool();
    read_the_record_back(
        fixture,
        BOOT_SLOT,
        "after the dataset was exported and imported",
    );
}

/// What:
///  The red control's half:
///  the slot folder was replaced,
///  so the record's `slotIdentity=` must no longer match it,
///  and this must fail naming both.
/// Why:
///  An arm whose comparison cannot fail proves nothing;
///  the driver's own step plants the replacement and requires this run's refusal.
fn boot_plant(fixture: &Fixture) {
    let record: BindingRecord = fixture
        .binding(BOOT_PLANT_SLOT)
        .unwrap_or_else(|| panic!("the planted slot's record cannot be read"));
    let recorded: FolderIdentity = record
        .slot_identity
        .unwrap_or_else(|| panic!("the planted slot's record keeps no slotIdentity="));
    let live: FolderIdentity = FolderIdentity::of_folder(fixture.slot(BOOT_PLANT_SLOT).as_path())
        .expect("the planted slot folder's identity");
    assert_eq!(
        recorded,
        live,
        "the record's slotIdentity= no longer names the slot folder, so this arm is what refuses a record whose identity did not survive: recorded {}, live {}",
        recorded.encode(),
        live.encode()
    );
}

/// What:
///  The half before the guest loses power for the log-only draft arm:
///  a killed add at restore leaves its clone mounted and its proof record written;
///  the arm writes and flushes a draft in the slot,
///  runs no pool sync after that,
///  prints `zdb -i` for the clone's intent log,
///  and cuts the guest's power at once.
/// Why:
///  The draft must be only in the dataset's intent log when the copy loses power:
///  `File::sync_all` flushes the file data to the log,
///  no `zpool sync` or `zfs sync` commits its transaction group afterward,
///  the clone stays mounted until the cut,
///  and the cut follows the fsync before `zfs_txg_timeout` closes that transaction group.
///  `zdb -i <clone>` reads the dataset's intent log,
///  so its output in this half records what the log holds.
///  The next boot replays the log only when the clone is mounted.
fn log_draft_power_before(fixture: &Fixture) {
    fixture.prepare_the_real_handler();
    fixture.clear_one_slot(LOG_DRAFT_SLOT);
    let mut command: Command = fixture.add_command(LOG_DRAFT_SLOT, Some("restore"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at restore: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(LOG_DRAFT_SLOT);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted after the restore kill"
    );
    let draft: PathBuf = slot.join(LOG_DRAFT_NAME);
    let mut file: std::fs::File = std::fs::File::create(draft.as_path()).expect("the draft opens");
    file.write_all(LOG_DRAFT_BYTES)
        .expect("the draft is written");
    file.sync_all()
        .expect("fsync flushes the draft into the log");
    drop(file);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stays mounted until the cut"
    );
    let intent_log: Output =
        fixture.openzfs("zdb", &["-i", fixture.clone(LOG_DRAFT_SLOT).as_str()]);
    fixture.keep("log-draft.bytes", LOG_DRAFT_BYTES);
    fixture.keep("log-draft.boot-id", this_boot().as_bytes());
    println!(
        "MEASUREMENT log-draft slot={LOG_DRAFT_SLOT} fsync=1 syncs_after=0 mounted=1 zdb_i_status={:?} zdb_i={:?} boot-id={}",
        intent_log.status.code(),
        String::from_utf8_lossy(intent_log.stdout.as_slice())
            .lines()
            .take(12)
            .collect::<Vec<&str>>(),
        this_boot()
    );
    if std::env::var(CUT_VARIABLE).is_ok() {
        cut_the_power();
    }
}

/// What:
///  The half after the log-only draft arm's power cut:
///  the next command meets the unmounted clone,
///  mounts it so its intent log replays,
///  and keeps the tree because the draft is unexplained.
fn log_draft_power_after(fixture: &Fixture) {
    let before: String =
        String::from_utf8(fixture.kept("log-draft.boot-id")).expect("the kept boot identifier");
    let now: String = this_boot();
    assert_ne!(
        now, before,
        "the boot identifier is still {now}, so this half ran without the guest losing power"
    );
    let expected: Vec<u8> = fixture.kept("log-draft.bytes");
    let slot: PathBuf = fixture.slot(LOG_DRAFT_SLOT);
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the reboot left the clone unmounted"
    );
    let next: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        next.status.success(),
        "the next command succeeds after the cut: {said}"
    );
    assert!(
        said.contains("cannot prove") && said.contains("are kept"),
        "the flushed draft keeps the tree after replay: {said}"
    );
    assert_eq!(
        std::fs::read(slot.join(LOG_DRAFT_NAME).as_path()).expect("the draft survives"),
        expected,
        "the flushed draft in the log survived the cut and the next command"
    );
    println!(
        "MEASUREMENT log-draft-after slot={LOG_DRAFT_SLOT} bytes={} bytes-match=yes boot-id={now}",
        expected.len()
    );
    assert!(fixture.dataset_stands(fixture.clone(LOG_DRAFT_SLOT).as_str()));
    fixture.clear_one_slot(LOG_DRAFT_SLOT);
}

/// What:
///  The half before the guest loses power:
///  one whole add,
///  its record kept and this boot's identifier kept,
///  then the guest's own power cut,
///  with no orderly shutdown behind it.
/// Why:
///  The record's last write is the routed one the arm reads back,
///  and it is the flushed one,
///  and a read or a second write after it would change what the cut is asked about.
///  The cut is made here rather than by a command after this run ends,
///  because ZFS commits a transaction group within `zfs_txg_timeout` seconds of its first change (F12)
///  and a cut that waits for a round trip can land after that commit,
///  which would answer a different question.
fn power_before(fixture: &Fixture) {
    fixture.clear_one_slot(POWER_SLOT);
    let output: Output = fixture.run_add(POWER_SLOT);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add at {POWER_SLOT} failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add at {POWER_SLOT} took the ordinary worktree path instead of the clone route, so there is no record to lose: {said}"
    );
    let bytes: Vec<u8> = fixture
        .binding_bytes(POWER_SLOT)
        .unwrap_or_else(|| panic!("the filled add at {POWER_SLOT} wrote no binding"));
    let record: BindingRecord = parse_binding(bytes.as_slice()).unwrap_or_else(|refusal| {
        panic!("the record at {POWER_SLOT} is not this grammar's: {refusal:?}")
    });
    assert_eq!(
        record.phase,
        Phase::Filled,
        "the add at {POWER_SLOT} filled the worktree, so its last record write is the filled one"
    );
    fixture.keep("power.binding", bytes.as_slice());
    fixture.keep("power.boot-id", this_boot().as_bytes());
    println!(
        "MEASUREMENT before-cut slot={POWER_SLOT} phase={:?} bytes={} slot-identity={} device={} sysrq-mask={} boot-id={}",
        record.phase,
        bytes.len(),
        record
            .slot_identity
            .expect("the filled record keeps the slot's identity")
            .encode(),
        fixture.device_of_the_slot(POWER_SLOT),
        std::fs::read_to_string("/proc/sys/kernel/sysrq")
            .expect("the sysrq mask")
            .trim(),
        this_boot()
    );
    if std::env::var(CUT_VARIABLE).is_ok() {
        cut_the_power();
    }
}

/// What:
///  Take the guest's power at once:
///  the kernel's own immediate reboot,
///  which does not sync and does not unmount anything.
/// Why:
///  `mvm` offers no verb that powers a guest off and keeps its disk
///  (`mvm destroy` runs `virsh destroy` and then deletes the storage),
///  so the deepest loss reachable here is the one the guest can make of itself,
///  and it is reachable only from inside through `mvm exec` anyway.
///  `b` is "immediately reboot the system without syncing or unmounting your disks"
///  (`Documentation/admin-guide/sysrq.rst`).
///  So the guest's page cache is gone with it,
///  and its ZFS in memory,
///  and every unwritten byte of the pool's image.
fn cut_the_power() {
    let written: std::io::Result<()> = std::fs::write("/proc/sysrq-trigger", b"b");
    panic!("the kernel did not take the power cut ({written:?}), so this half cannot answer T28");
}

/// What:
///  The half after the cut:
///  the record the route flushed must read back whole,
///  with the identities it keeps still naming the live folder and dataset.
/// Why:
///  That is T28,
///  and the guest's boot identifier is what proves it really lost power.
fn power_after(fixture: &Fixture) {
    let before: String =
        String::from_utf8(fixture.kept("power.boot-id")).expect("the kept boot identifier");
    let now: String = this_boot();
    assert_ne!(
        now, before,
        "the boot identifier is still {now}, so this half ran without the guest losing power"
    );
    read_the_record_back(fixture, POWER_SLOT, "after the guest lost power");
}

/// What:
///  T27:
///  the boot arm reads a record written before the guest rebooted,
///  and again after the dataset was exported and imported.
/// Why:
///  The record keeps a folder's inode and birth time and the dataset's GUID,
///  and whether those still answer the same values after a boot is what step 8's boot arm owes,
///  and what this design's M7 owes,
///  and this arm runs it once for both.
#[test]
fn the_boot_arm_reads_a_record_written_before_the_guest_rebooted() {
    if !guest() {
        return;
    }
    let Some(half) = requested_half("the boot arm") else {
        return;
    };
    let fixture: Fixture = Fixture::bare();
    // The first half imports too, because a half is run again after a cut that left the pool unimported, and the import
    // is skipped when the pool already answers.
    fixture.import_the_pool();
    if half == BEFORE {
        fixture.adopt_the_guest();
        boot_before(&fixture);
        return;
    }
    fixture.adopt_the_guest();
    if std::env::var("CLI_GIT_ZFS_ADD_PLANT").is_ok() {
        boot_plant(&fixture);
        return;
    }
    boot_after(&fixture);
}

/// What:
///  T28:
///  a write the route flushed is read back after the guest loses power without an orderly shutdown.
/// Why:
///  The design flushes every record write on the strength of a source reading (`F12`),
///  and M6 is the run that decides whether the name and the bytes are still there after a cut.
#[test]
fn a_flushed_write_is_read_back_after_the_guest_loses_power() {
    if !guest() {
        return;
    }
    let Some(half) = requested_half("the power-loss arm") else {
        return;
    };
    let fixture: Fixture = Fixture::bare();
    // The first half imports too, because a half is run again after a cut that left the pool unimported, and the import
    // is skipped when the pool already answers.
    fixture.import_the_pool();
    if half == BEFORE {
        fixture.adopt_the_guest();
        power_before(&fixture);
        return;
    }
    fixture.adopt_the_guest();
    power_after(&fixture);
}

/// What:
///  A person writes and flushes a draft in the slot of an interrupted add,
///  the guest loses power,
///  and after the restart the next command mounts the clone,
///  replays the log,
///  and keeps the draft.
/// Why:
///  `SPACE_WRITTEN` counts neither log blocks nor a dataset's unmounted log,
///  and a destroy throws the log away;
///  mounting first replays it so the fresh-copy proof sees the draft.
#[test]
fn a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut() {
    if !guest() {
        return;
    }
    let Some(half) = requested_half("the log-only draft power arm") else {
        return;
    };
    let mut fixture: Fixture = Fixture::bare();
    fixture.import_the_pool();
    if half == BEFORE {
        fixture.adopt_the_guest();
        log_draft_power_before(&fixture);
        return;
    }
    fixture.adopt_the_guest();
    let cache = fixture.cache_dataset();
    if fixture.dataset_stands(cache.as_str())
        && fixture.zfs_value("mounted", cache.as_str()) != "yes"
    {
        fixture.zfs_ok(&["mount", cache.as_str()]);
    }
    fixture.prepare_the_real_handler();
    fixture.select_recovery_program();
    log_draft_power_after(&fixture);
}

//endregion The two arms a boot and a power cut split in half

//region The grant split, as the delegated account

/// Choice 3C's split at the boundary a person meets,
/// with the account the delegation names.
#[path = "binary_zfs_add_grants_guest_tests.rs"]
mod grants;

/// The controls of the settle that destroys a clone nobody wrote into without comparing it,
/// and of the writes that keep one.
#[path = "binary_zfs_add_untouched_clone_guest_tests.rs"]
mod untouched_clone;

/// An add cut off after its clean step that settles by itself,
/// and a typed removal that wins over a held try.
#[path = "binary_zfs_add_unfinished_guest_tests.rs"]
mod unfinished_add;

/// A service that died while it proved a gone clone at its private slot.
#[path = "binary_zfs_add_settle_death_guest_tests.rs"]
mod settle_death;

/// Files in the bare slot folder below an unmounted clone are kept before the mount returns.
#[path = "binary_zfs_add_slot_entries_guest_tests.rs"]
mod slot_entries;

//endregion The grant split, as the delegated account

/// Both files are written after the mount has recorded its untouched tree.
/// A concurrent commit before the snapshot made the captured index stale.
/// The add must go on beside this clone and leave both files in it for the commit service to keep.
#[test]
fn a_persons_draft_after_mount_is_not_an_input_to_a_fresh_retry() {
    if !guest() {
        return;
    }
    let fixture = Fixture::prepare();
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some("proof-draft-before-settle"));
    fixture.prepare_the_real_handler();
    let name = "proof-draft-before-settle";
    let release = PathBuf::from(KEPT_FOLDER).join(name);
    std::fs::create_dir_all(KEPT_FOLDER).expect("guest control folder");
    let _previous = std::fs::remove_file(&release);
    let _previous_wait = std::fs::remove_file(release.with_extension("waiting"));
    fixture.clear_the_slot(name);
    let mut command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture,proof")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", &release)
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let child = spawn_owned(&mut command).expect("add with holds");
    let captured = fixture.serve_the_real_handler_until_the_next_hold(&child, &release, "");
    fixture.save_and_commit_the_proof_retry_file(
        b"main changed while the snapshot was pending\n",
        "change main before the snapshot",
    );
    std::fs::write(&release, b"release\n").expect("release the capture");
    let mut last = fixture.serve_the_real_handler_until_the_next_hold(&child, &release, &captured);
    let slot = fixture.slot(name);
    assert!(fixture.mounted_at(&slot));
    let copied = slot.join(".git");
    assert!(copied.is_dir());
    let draft = b"a draft written after mount\n";
    std::fs::write(slot.join(PROOF_RETRY_PERSON_FILE), draft).expect("working draft");
    std::fs::write(copied.join(PROOF_RETRY_PERSON_FILE), draft).expect("copied Git draft");
    std::fs::write(&release, b"release\n").expect("release the first proof");
    while let Some(held) =
        fixture.serve_the_real_handler_until_the_next_hold_or_end(&child, &release, &last)
    {
        last = held;
        std::fs::write(&release, b"release\n").expect("release the next attempt");
    }
    let output = output_of_the_started_child(child);
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("the frozen proof refused attempt"),
        "{message}"
    );
    assert!(
        output.status.success(),
        "the add goes on beside the written clone: {message}"
    );
    assert!(message.contains("is set aside"), "{message}");
    assert!(
        !slot.join(PROOF_RETRY_PERSON_FILE).exists(),
        "the new worktree is made of the new snapshot"
    );
    untouched_clone::require_that_the_service_keeps_the_written_clone(
        &fixture,
        name,
        &[PROOF_RETRY_PERSON_FILE, ".git/written-by-a-person.txt"],
        draft,
    );
    untouched_clone::remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

/// Make the state of the failed add independent of the other commands in the same repository.
/// Real Git must see only the original repository until the copied administration is gone.
#[test]
fn an_unproved_mount_only_blocks_commands_that_need_that_worktree() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let _restore = fixture.shared_restore(Some("no-mount-digest"));
    let name = "no-mount-digest";
    fixture.clear_the_slot(name);
    let mut command = fixture.add_command(name, Some("index"));
    let child = spawn_owned(&mut command).expect("add before interruption");
    fixture.serve_the_real_handler_until_end(&child);
    let killed = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    fixture.select_recovery_program();
    let slot = fixture.slot(name);
    let administration = slot.join(".git");
    assert!(administration.is_dir());
    let draft = slot.join("draft.txt");
    let original = b"not committed\n";
    std::fs::write(&draft, original).expect("personal draft");
    let file = git_policy_cli::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name(name);
    std::fs::remove_file(fixture.home().join(file)).expect("model a missing tree record");

    fixture.select_recovery_program();
    let main =
        fixture.run_wrapper_at_with_handler(&fixture.root, &["rev-parse", "--show-toplevel"]);
    let quiet = String::from_utf8_lossy(&main.stderr);
    assert!(
        main.status.success(),
        "a different worktree remains usable: {quiet}"
    );
    assert_eq!(
        String::from_utf8_lossy(&main.stdout).trim(),
        fixture.root.to_str().expect("fixture path")
    );
    assert!(
        !quiet.contains(name),
        "an ordinary command elsewhere reads no other worktree's record: {quiet}"
    );
    let told = fixture.run_the_next_command_as(&|arm| {
        return arm.run_wrapper_at_with_handler(&arm.root, NEXT_COMMAND);
    });
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success(), "the worktrees are listed: {said}");
    assert!(
        said.contains(name) && said.contains("cannot prove") && said.contains("are kept"),
        "{said}"
    );
    assert!(!said.contains("this command did not run"), "{said}");

    let path = slot.to_str().expect("fixture worktree");
    let own = administration.to_str().expect("copied administration");
    let option = format!("--git-dir={own}");
    for args in [
        vec!["-C", path, "rev-parse", "--show-toplevel"],
        vec!["--git-dir", own, "rev-parse", "--git-dir"],
        vec![option.as_str(), "rev-parse", "--git-dir"],
        vec!["--work-tree", path, "status", "--porcelain"],
    ] {
        let blocked = fixture.run_wrapper_at_without_handler(&fixture.root, &args);
        let diagnostic = String::from_utf8_lossy(&blocked.stderr);
        assert!(
            !blocked.status.success(),
            "the copied slot must stay unavailable: {args:?}"
        );
        assert!(diagnostic.contains(name), "{args:?}: {diagnostic}");
        assert!(blocked.stdout.is_empty(), "the query reached Git: {args:?}");
    }
    let registration = fixture.common().join("worktrees").join(name);
    let registered = registration.to_str().expect("worktree registration");
    let against_registration = fixture.run_wrapper_at_without_handler(
        &fixture.root,
        &["--git-dir", registered, "rev-parse", "--absolute-git-dir"],
    );
    assert!(
        !against_registration.status.success() && against_registration.stdout.is_empty(),
        "a query reached a registration that recovery can remove: {registered}"
    );
    for (variable, value) in [
        ("GIT_DIR", own),
        ("GIT_WORK_TREE", path),
        ("GIT_DIR", registered),
    ] {
        let mut selected =
            fixture.wrapper_command_at(&fixture.root, &["rev-parse", "--absolute-git-dir"]);
        selected.env(variable, value);
        let answer =
            output_of_within_bound(&mut selected, COMMAND_CEILING).expect("explicit target");
        assert!(
            !answer.status.success() && answer.stdout.is_empty(),
            "an environment target reached Git: {variable}={value}"
        );
    }
    let blocked = fixture.run_wrapper_at_without_handler(&slot, &["rev-parse", "--show-toplevel"]);
    assert!(!blocked.status.success() && blocked.stdout.is_empty());
    assert!(fixture.mounted_at(&slot));
    assert_eq!(std::fs::read(&draft).expect("draft survives"), original);
    fixture.clear_the_slot(name);
}

/// A delayed mount receipt can leave a real mount and the earlier cloned phase.
/// Only the wrapper can unmount the managed copy and release its registration.
#[test]
fn a_clone_mounted_before_the_add_can_record_its_receipt_can_be_removed() {
    if !guest() {
        return;
    }
    let mut fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name = "late-mount-receipt";
    fixture.clear_the_slot(name);
    let mut command = fixture.add_command(name, Some("mount"));
    let child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    assert_eq!(
        output_of_the_started_child(child).status.signal(),
        Some(libc::SIGKILL)
    );
    fixture.select_recovery_program();
    let slot = fixture.slot(name);
    assert!(fixture.mounted_at(&slot));
    assert!(slot.join(".git").is_dir());
    let record = fixture
        .binding(name)
        .expect("a mounted clone before its phase is written");
    assert_eq!(record.phase, Phase::Cloned);
    let registration = record
        .registration_path()
        .expect("the add registered a worktree");
    assert!(registration.join("locked").is_file());
    let file = git_policy_cli::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name(name);
    std::fs::remove_file(fixture.home().join(file)).expect("model a missing mount digest");
    let draft = slot.join("draft.txt");
    let original = b"save before removal\n";
    std::fs::write(&draft, original).expect("save a draft");
    let main = fixture.run_wrapper_at_without_handler(&fixture.root, &["status", "--porcelain"]);
    assert!(
        main.status.success(),
        "{}",
        String::from_utf8_lossy(&main.stderr)
    );
    assert_eq!(
        std::fs::read(&draft).expect("the draft is protected"),
        original
    );
    let refused = fixture.run_wrapper_at_with_handler(
        &fixture.root,
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("the slot path"),
        ],
    );
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&refused.stdout),
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(
        !refused.status.success(),
        "an unforced removal lost the draft: {diagnostic}"
    );
    assert_eq!(
        std::fs::read(&draft).expect("the removal also protects the draft"),
        original
    );
    let saved = fixture.home_folder().join("saved-late-mount.txt");
    std::fs::copy(&draft, &saved).expect("keep the draft on a separate filesystem");
    assert_eq!(std::fs::read(saved).expect("the saved draft"), original);
    std::fs::remove_file(&draft).expect("the caller put the draft elsewhere");
    let mut removal = fixture.remove_command(name);
    let remove = spawn_owned(&mut removal).expect("the supported removal starts");
    fixture.serve_the_real_handler_until_end(&remove);
    let removed = output_of_the_started_child(remove);
    let out = String::from_utf8_lossy(&removed.stdout);
    let err = String::from_utf8_lossy(&removed.stderr);
    assert!(
        removed.status.success(),
        "the wrapper owns this removal: {out}{err}"
    );
    assert!(!fixture.mounted_at(&slot), "{out}{err}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{out}{err}"
    );
    assert!(!registration.exists(), "{out}{err}");
    assert!(fixture.binding(name).is_none(), "{out}{err}");
    fixture.clear_the_slot(name);
}

/// What:
///  A refused proof can stop after the unmount but before the dataset goes away.
/// Why:
///  Issue 7191 reached ordinary folder cleanup through the indexless registration.
///  The first call must leave a usable route for an explicit,
///  verified removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unmount(afterProofRefusal);
/// expectOrdinaryRemovalToPreserveBothPointers();
/// expectManagedRemovalToFinish();
/// ```
#[test]
fn an_unmounted_settling_clone_keeps_its_registration_until_explicit_removal() {
    if !guest() {
        return;
    }
    let mut fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("unmounted-settle"));
    fixture.prepare_the_real_handler();
    let name = "unmounted-settle";
    let _refusal = fixture.leave_a_half_filled_worktree(name);
    fixture.select_recovery_program();
    fixture.write_the_cache_pin();
    let slot = fixture.slot(name);
    let dataset = fixture.clone(name);
    let binding = fixture.binding(name).expect("the settling record");
    let registration = binding.registration_path().expect("the registered slot");
    // An hourly snapshot keeps the head from being destroyed by the add. Let the handler do
    // the unmount so its slot identity, staging evidence and receipt follow the real protocol.
    let snapshot = format!("{dataset}@sanoid-hourly");
    let saved = fixture.zfs(&["snapshot", &snapshot]);
    assert!(
        saved.status.success(),
        "{}",
        String::from_utf8_lossy(&saved.stderr)
    );
    // This clone was refused before anything was written into it, so the add destroys its snapshots with it.
    // A hold is what keeps one, and with it the clone.
    fixture.zfs_ok(&["hold", "keep", snapshot.as_str()]);
    let resumed = fixture.run_add_with_the_real_handler(name);
    let report = String::from_utf8_lossy(&resumed.stderr);
    assert!(
        !resumed.status.success(),
        "the snapshot must interrupt the destroy: {report}"
    );
    assert!(report.contains("was not destroyed"), "{report}");
    assert!(!fixture.mounted_at(&slot), "{report}");
    assert_eq!(
        fixture.binding(name).expect("the interrupted add").phase,
        Phase::Settling
    );
    assert!(fixture.intent_value(&dataset).ends_with(":unmount"));
    let pointer = std::fs::read(slot.join(".git")).expect("the original pointer");
    let registered = std::fs::read(registration.join("gitdir")).expect("back pointer");
    let refused = fixture.run_wrapper_at_with_handler(
        &fixture.root,
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("the slot path"),
        ],
    );
    let diagnostic = String::from_utf8_lossy(&refused.stderr);
    assert!(
        !refused.status.success(),
        "an ordinary removal lost the registration: {diagnostic}"
    );
    assert!(
        diagnostic.contains("is unmounted from its slot"),
        "{diagnostic}"
    );
    assert_eq!(
        std::fs::read(slot.join(".git")).expect("the slot pointer"),
        pointer
    );
    assert_eq!(
        std::fs::read(registration.join("gitdir")).expect("the registration"),
        registered
    );
    assert!(fixture.dataset_stands(&dataset));
    fixture.zfs_ok(&["release", "keep", snapshot.as_str()]);
    let mut removal = fixture.remove_command(name);
    let child = spawn_owned(&mut removal).expect("the managed removal starts");
    fixture.serve_the_real_handler_until_end(&child);
    let removed = output_of_the_started_child(child);
    assert!(
        removed.status.success(),
        "the managed removal must finish: {}{}",
        String::from_utf8_lossy(&removed.stdout),
        String::from_utf8_lossy(&removed.stderr)
    );
    assert!(!fixture.dataset_stands(&dataset));
    assert!(!fixture.snapshot_stands(&snapshot));
    assert!(!slot.exists());
    assert!(!registration.exists());
    assert!(fixture.binding(name).is_none());
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
}

/// The kinds of draft a person can leave in an interrupted clone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DraftKind {
    /// A path the tree did not carry before.
    NewFile,
    /// An edit of one tracked file.
    EditTracked,
    /// A rewrite keeping the file's length and old modification time.
    SameSizeOldTime,
    /// A file inside a folder the add moved to its trash.
    TrashFile,
}

/// Name one draft kind for the arm's slot name.
fn draft_kind_name(kind: DraftKind) -> &'static str {
    return match kind {
        DraftKind::NewFile => "new",
        DraftKind::EditTracked => "tracked",
        DraftKind::SameSizeOldTime => "same-size",
        DraftKind::TrashFile => "trash",
    };
}

/// Find the trash entry directory the add moved folder `d0` to.
fn the_first_trash_entry(slot: &Path) -> PathBuf {
    let parent: PathBuf = slot.join(".claude").join("cli-git-trash");
    let entries = std::fs::read_dir(parent.as_path()).unwrap_or_else(|error| {
        panic!(
            "the clone's trash parent {} cannot be listed: {error}",
            parent.display()
        )
    });
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            let candidate: PathBuf = path.join("d0");
            if candidate.is_dir() {
                return candidate;
            }
        }
    }
    panic!("the clone has no trash entry d0 under {}", parent.display());
}

/// Write one draft of the chosen kind into the mounted slot and answer its path and bytes.
fn write_the_draft(
    slot: &Path,
    kind: DraftKind,
) -> (PathBuf, Vec<u8>) {
    return match kind {
        DraftKind::NewFile => {
            let path: PathBuf = slot.join("draft.txt");
            let bytes: &[u8] = b"a person's draft\n";
            std::fs::write(path.as_path(), bytes).expect("the new-file draft");
            (path, bytes.to_vec())
        }
        DraftKind::EditTracked => {
            let path: PathBuf = slot.join("second.txt");
            let bytes: &[u8] = b"edited by a person\n";
            std::fs::write(path.as_path(), bytes).expect("the tracked-file edit");
            (path, bytes.to_vec())
        }
        DraftKind::SameSizeOldTime => {
            let path: PathBuf = slot.join("plain.txt");
            let old: Vec<u8> = std::fs::read(path.as_path()).expect("the tracked file");
            let old_time = std::fs::metadata(path.as_path())
                .expect("the tracked file's metadata")
                .modified()
                .expect("its modification time");
            let mut changed: Vec<u8> = old.clone();
            for byte in changed.iter_mut() {
                if *byte != b'\n' && *byte != b'\r' {
                    *byte = b'x';
                }
            }
            if changed == old {
                changed[0] = b'y';
            }
            std::fs::write(path.as_path(), changed.as_slice()).expect("the same-size rewrite");
            let file = std::fs::OpenOptions::new()
                .write(true)
                .open(path.as_path())
                .expect("the rewritten file opens");
            file.set_modified(old_time)
                .expect("the old time is put back");
            (path, changed)
        }
        DraftKind::TrashFile => {
            let entry: PathBuf = the_first_trash_entry(slot);
            let path: PathBuf = entry.join("draft-in-trash.txt");
            let bytes: &[u8] = b"a draft in a trashed directory\n";
            std::fs::write(path.as_path(), bytes).expect("the trash-folder draft");
            (path, bytes.to_vec())
        }
    };
}

/// Give the main checkout one untracked file,
/// one edited tracked file and one ignored folder the add leaves out.
fn write_the_dirty_source(fixture: &Fixture) -> (Vec<u8>, Option<Vec<u8>>) {
    let plain: PathBuf = fixture.root.join("plain.txt");
    let original_plain: Vec<u8> = std::fs::read(plain.as_path()).expect("the source tracked file");
    std::fs::write(plain.as_path(), b"edited in the source\n").expect("the source edit");
    std::fs::write(
        fixture.root.join("notes-from-source.txt"),
        b"from the source\n",
    )
    .expect("the source untracked file");
    let sub: PathBuf = fixture.root.join("sub");
    std::fs::create_dir_all(sub.join(".cache").as_path()).expect("the source ignored folder");
    std::fs::write(sub.join("note.txt"), b"a note\n").expect("the untracked file beside the cache");
    std::fs::write(
        sub.join(".cache").join("state.txt"),
        b"ignored cache state\n",
    )
    .expect("the source ignored state");
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    let original_exclude: Option<Vec<u8>> = std::fs::read(exclude.as_path()).ok();
    std::fs::create_dir_all(exclude.parent().expect("exclude parent")).expect("git info folder");
    let mut text: Vec<u8> = original_exclude.clone().unwrap_or_default();
    text.extend_from_slice(b"sub/.cache/\n");
    std::fs::write(exclude.as_path(), text.as_slice()).expect("the source ignore rule");
    return (original_plain, original_exclude);
}

/// Put the shared source checkout back the way the other arms find it.
fn restore_the_dirty_source(
    fixture: &Fixture,
    original_plain: &[u8],
    original_exclude: Option<&[u8]>,
) {
    let _ = std::fs::write(fixture.root.join("plain.txt"), original_plain);
    let _ = std::fs::remove_file(fixture.root.join("notes-from-source.txt"));
    let _ = std::fs::remove_dir_all(fixture.root.join("sub"));
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    match original_exclude {
        Some(bytes) => {
            let _ = std::fs::write(exclude.as_path(), bytes);
        }
        None => {
            let _ = std::fs::remove_file(exclude.as_path());
        }
    }
}

/// Assert that no recovery slot folder or handler slot record remains.
fn assert_no_recovery_slot_or_handler_record(fixture: &Fixture) {
    let worktrees: PathBuf = fixture.root.join(".claude").join("worktrees");
    if let Ok(entries) = std::fs::read_dir(worktrees.as_path()) {
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("cli-git-recovery-"),
                "a recovery slot folder remains: {name}"
            );
        }
    }
    let store: &Path = Path::new(SLOT_IDENTITY_STORE_PATH);
    if let Ok(entries) = std::fs::read_dir(store) {
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("cli-git-recovery-"),
                "a handler recovery slot record remains: {name}"
            );
        }
    }
}

/// What:
///  An add interrupted at each phase after the mount is compared with a fresh clone of its origin snapshot,
///  from a dirty source and with drafts of different kinds.
/// Why:
///  No normal add walks the tree to record it now:
///  an untouched clone must still roll back,
///  a clone after the add's leave-outs or restore must roll back when its own records explain every difference,
///  and any draft must keep the tree and survive.
///  The source carries an untracked file,
///  an edited tracked file and an ignored folder the leave-outs move,
///  so the comparison reads real left-out and restore records.
///  Draft pairs are chosen for distinct failing paths rather than repeated at every phase:
///  mount with a new file and a same-size old-time rewrite covers an extra path and a changed fact before any record;
///  proof with a tracked edit covers a changed fact before leave-outs;
///  leave-outs with a file in the moved trash entry covers the manifest's mapped path;
///  index with a tracked edit covers a fact the left-out record does not explain;
///  restore with a new file covers an unexplained extra path beside a restore record;
///  restore with a same-size old-time rewrite covers the restore record's stat check on a written path;
///  and the three exchange phases with new,
///  trash and tracked drafts must keep them through finishing the exchange.
#[test]
fn each_interrupted_phase_compares_with_the_origin_with_and_without_a_draft() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let _restore = fixture.shared_restore(Some("origin-clean-mount"));
    let (original_plain, original_exclude) = write_the_dirty_source(&fixture);
    let clean_phases: [(&str, bool); 8] = [
        ("mount", false),
        ("proof", false),
        ("leave-outs", false),
        ("index", false),
        ("restore", false),
        ("trash-entry", true),
        ("publish", true),
        ("exchange", true),
    ];
    for (phase, ends_whole) in clean_phases {
        let name: String = format!("origin-clean-{phase}");
        _restore.watch(name.as_str());
        fixture.clear_the_slot(name.as_str());
        let mut command: Command = fixture.add_command(name.as_str(), Some(phase));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the switch killed the add at {phase}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        fixture.select_recovery_program();
        let slot: PathBuf = fixture.slot(name.as_str());
        let next: Output = fixture.run_the_next_command();
        let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
        assert!(
            next.status.success(),
            "the next command succeeds at {phase}: {said}"
        );
        if ends_whole {
            assert!(
                said.contains(&format!(
                    "finished the exchange for the unfinished ZFS add at `{name}`"
                )),
                "the next command finishes the exchange at {phase}: {said}"
            );
            assert!(
                fixture.mounted_at(slot.as_path()),
                "the clone stays mounted at {phase}"
            );
        } else {
            assert!(
                said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
                "the untouched add rolls back at {phase}: {said}"
            );
            assert!(!fixture.dataset_stands(fixture.clone(name.as_str()).as_str()));
            assert!(!fixture.mounted_at(slot.as_path()));
            assert!(
                !fixture
                    .common()
                    .join("worktrees")
                    .join(name.as_str())
                    .exists(),
                "the registration is gone at {phase}"
            );
        }
        fixture.clear_the_slot(name.as_str());
    }
    let draft_pairs: [(&str, DraftKind, bool); 10] = [
        ("mount", DraftKind::NewFile, false),
        ("mount", DraftKind::SameSizeOldTime, false),
        ("proof", DraftKind::EditTracked, false),
        ("leave-outs", DraftKind::TrashFile, false),
        ("index", DraftKind::EditTracked, false),
        ("restore", DraftKind::NewFile, false),
        ("restore", DraftKind::SameSizeOldTime, false),
        ("trash-entry", DraftKind::NewFile, true),
        ("publish", DraftKind::TrashFile, true),
        ("exchange", DraftKind::EditTracked, true),
    ];
    for (phase, kind, ends_whole) in draft_pairs {
        let name: String = format!("origin-{}-{phase}", draft_kind_name(kind));
        _restore.watch(name.as_str());
        fixture.clear_the_slot(name.as_str());
        let mut command: Command = fixture.add_command(name.as_str(), Some(phase));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the switch killed the add at {phase}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        fixture.select_recovery_program();
        let slot: PathBuf = fixture.slot(name.as_str());
        let (draft_path, draft_bytes) = write_the_draft(slot.as_path(), kind);
        let next: Output = fixture.run_the_next_command();
        let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
        assert!(
            next.status.success(),
            "the next command succeeds at {phase} with {}: {said}",
            draft_kind_name(kind)
        );
        if ends_whole {
            assert!(
                said.contains(&format!(
                    "finished the exchange for the unfinished ZFS add at `{name}`"
                )),
                "the next command finishes the exchange at {phase}: {said}"
            );
            assert!(
                fixture.mounted_at(slot.as_path()),
                "the clone stays mounted at {phase}"
            );
        } else {
            assert!(
                said.contains("cannot prove that the worktree") && said.contains("are kept"),
                "the {} draft keeps the tree at {phase}: {said}",
                draft_kind_name(kind)
            );
            assert!(fixture.dataset_stands(fixture.clone(name.as_str()).as_str()));
            assert!(fixture.mounted_at(slot.as_path()));
        }
        assert_eq!(
            std::fs::read(draft_path.as_path()).expect("the draft stays"),
            draft_bytes,
            "the {} draft survives at {phase}",
            draft_kind_name(kind)
        );
        fixture.clear_the_slot(name.as_str());
    }
    restore_the_dirty_source(
        &fixture,
        original_plain.as_slice(),
        original_exclude.as_deref(),
    );
    _restore.forget();
}

/// What:
///  An add killed after its restore has a person's file written in the mounted clone and is then unmounted,
///  as a power cut or restart leaves it;
///  the next command proves it from the pool and the tree,
///  rolling a clean clone back and keeping one with a draft.
/// Why:
///  Before this change an unmounted clone was destroyed without any look into its tree.
///  The pool answers written space without a mount,
///  and written space mounts the clone for the same proof a mounted one gets.
#[test]
fn a_draft_in_an_unmounted_clone_survives_the_next_command() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    for with_draft in [false, true] {
        let name: &str = if with_draft {
            "unmounted-draft"
        } else {
            "unmounted-clean"
        };
        fixture.clear_the_slot(name);
        let mut command: Command = fixture.add_command(name, Some("restore"));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the switch killed the add at restore: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        fixture.select_recovery_program();
        let slot: PathBuf = fixture.slot(name);
        let draft: PathBuf = slot.join("draft.txt");
        let draft_bytes: &[u8] = b"a draft before the power cut\n";
        if with_draft {
            std::fs::write(draft.as_path(), draft_bytes).expect("the draft is written");
        }
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(slot.as_path());
        let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
            .expect("the fixture unmounts the interrupted clone");
        assert!(
            unmounted.status.success(),
            "the fixture unmounts the slot: {}",
            String::from_utf8_lossy(unmounted.stderr.as_slice())
        );
        assert!(
            !fixture.mounted_at(slot.as_path()),
            "the clone is unmounted before the next command"
        );
        let next: Output = fixture.run_the_next_command();
        let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
        assert!(next.status.success(), "the next command succeeds: {said}");
        if with_draft {
            assert!(
                said.contains("cannot prove that the worktree") && said.contains("are kept"),
                "the unmounted draft keeps the tree: {said}"
            );
            assert!(
                fixture.mounted_at(slot.as_path()),
                "the clone is mounted to prove it"
            );
            assert_eq!(
                std::fs::read(draft.as_path()).expect("the draft stays"),
                draft_bytes
            );
            assert!(fixture.dataset_stands(fixture.clone(name).as_str()));
        } else {
            assert!(
                said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
                "the untouched unmounted clone rolls back: {said}"
            );
            assert!(!fixture.dataset_stands(fixture.clone(name).as_str()));
            assert!(!fixture.mounted_at(slot.as_path()));
        }
        fixture.clear_the_slot(name);
    }
}

/// What:
///  Two recoveries of one slot in a row leave neither a recovery slot folder nor a handler slot record.
/// Why:
///  The handler ends its slot record after an unmount it served,
///  and the recovery removes the folder only by the held identity and only when it holds nothing but its pointer.
///  Two clean recoveries of the same slot create and remove a comparison clone twice.
#[test]
fn two_recoveries_of_one_slot_leave_no_recovery_slot_or_handler_record() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "recovery-twice";
    for round in 0..2 {
        fixture.clear_the_slot(name);
        let mut command: Command = fixture.add_command(name, Some("restore"));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "round {round} killed the add at restore: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        fixture.select_recovery_program();
        let next: Output = fixture.run_the_next_command();
        let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
        assert!(
            next.status.success()
                && said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
            "round {round} rolled the add back: {said}"
        );
        assert_no_recovery_slot_or_handler_record(&fixture);
    }
}

/// What:
///  A kept tree meets two plain `git status` commands and the second makes no second clone.
/// Why:
///  Each forwarded command runs recovery for a kept tree.
///  The shortcut looks at the one path that kept the tree and keeps it without a sync,
///  a clone or a walk.
///  A dataset placed at the comparison clone's deterministic name makes any second clone attempt fail and name it.
#[test]
fn a_second_status_after_a_kept_tree_makes_no_second_clone() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "kept-shortcut";
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("restore"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at restore: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    fixture.select_recovery_program();
    let slot: PathBuf = fixture.slot(name);
    let draft: PathBuf = slot.join("draft.txt");
    let draft_bytes: &[u8] = b"a draft that keeps the tree\n";
    std::fs::write(draft.as_path(), draft_bytes).expect("the draft is written");
    let first: Output = fixture.run_the_next_command();
    let first_said: String = String::from_utf8_lossy(first.stderr.as_slice()).into_owned();
    assert!(
        first.status.success()
            && first_said.contains("cannot prove that the worktree")
            && first_said.contains("are kept"),
        "the first status keeps the draft's tree: {first_said}"
    );
    let digest = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(name.as_bytes());
    let mut hex: String = String::new();
    for byte in &digest[..8] {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    let temp_slot: String = format!("cli-git-recovery-{hex}");
    let blocking_clone: String = format!("{}/{temp_slot}", fixture.container());
    fixture.zfs_ok(&["create", blocking_clone.as_str()]);
    let second: Output = fixture.run_the_next_command();
    let second_said: String = String::from_utf8_lossy(second.stderr.as_slice()).into_owned();
    assert!(
        second.status.success()
            && second_said.contains(&format!("the unfinished ZFS add at `{name}` stays")),
        "the second command names the kept add: {second_said}"
    );
    let report: String = fixture.doctor_report();
    assert!(
        report.contains("cannot prove that the worktree") && report.contains("are kept"),
        "doctor says why the tree is kept: {report}"
    );
    assert!(
        !second_said.contains(blocking_clone.as_str()),
        "the second status made no second clone attempt: {second_said}"
    );
    assert_eq!(
        std::fs::read(draft.as_path()).expect("the draft stays"),
        draft_bytes
    );
    let _destroyed: Output = fixture.zfs(&["destroy", blocking_clone.as_str()]);
    assert_no_recovery_slot_or_handler_record(&fixture);
    fixture.clear_the_slot(name);
}

/// What:
///  A file saved after its entry was compared and before the clone was unmounted keeps the tree.
/// Why:
///  The comparison has already passed the entry when the person saves the file,
///  and the clone stays mounted while the comparison clone is removed and the clone is unmounted.
///  The recovery is held at the seam after the comparison;
///  the saved file is written,
///  and the post-unmount watch must keep the tree,
///  mount it again at its slot and name the path.
#[test]
fn a_file_saved_after_its_entry_was_compared_and_before_the_unmount_keeps_the_tree() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "late-write-after-comparison";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("restore"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at restore: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let release: PathBuf = PathBuf::from(KEPT_FOLDER).join(name);
    std::fs::create_dir_all(KEPT_FOLDER).expect("guest control folder");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let asked: Output =
        fixture.a_command_that_wakes_the_service("recovery-comparison", release.as_path());
    assert!(
        asked.status.success(),
        "the command succeeds: {}",
        String::from_utf8_lossy(asked.stderr.as_slice())
    );
    fixture.serve_the_real_handler_until("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    let saved: PathBuf = slot.join("saved-after-comparison.txt");
    let saved_bytes: &[u8] = b"saved after the comparison began\n";
    std::fs::write(saved.as_path(), saved_bytes).expect("the person saves the file");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the recovery");
    fixture.serve_the_real_handler_until("the end of the try", &|| {
        return fixture.the_try_of(name).contains("state=stays");
    });
    let output: Output = fixture.run_wrapper_at_with_handler(fixture.root.as_path(), NEXT_COMMAND);
    let named: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success()
            && named.contains(&format!("the unfinished ZFS add at `{name}` stays")),
        "the next command names the kept add: {named}"
    );
    let said: String = fixture.doctor_report();
    assert!(
        said.contains("cannot prove that the worktree"),
        "the late save keeps the tree: {said}"
    );
    assert!(
        said.contains("are kept"),
        "the kept sentence is printed: {said}"
    );
    assert!(
        said.contains("saved-after-comparison.txt"),
        "the changed path is named: {said}"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone dataset stays"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted again at its slot"
    );
    assert_eq!(
        std::fs::read(saved.as_path()).expect("the saved file stays"),
        saved_bytes
    );
    assert_no_recovery_slot_or_handler_record(&fixture);
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  Measure only:
///  a normal uninterrupted add is held between its mount and its restore,
///  a new untracked file and an edit of a tracked file are saved in the new worktree,
///  and the add goes on and reports what became of both.
/// Why:
///  `restore_dirty` runs `git clean --force -d` and `git read-tree --reset -u` in the clone while it is already visible at its slot.
///  This arm asserts neither outcome and prints both,
///  so the report can propose the smallest change that would keep such files.
#[test]
fn what_happens_to_a_persons_files_written_before_the_restore() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "restore-observation";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-restore-observation-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "proof")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    // The proof hold stands after the mount, so the handler must serve the mount request while the arm waits.
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let slot: PathBuf = fixture.slot(name);
    let new_file: PathBuf = slot.join("observation-new.txt");
    let tracked: PathBuf = slot.join("plain.txt");
    let new_bytes: &[u8] = b"written during the add\n";
    let edited_bytes: &[u8] = b"edited during the add\n";
    std::fs::write(new_file.as_path(), new_bytes).expect("the new file is saved");
    std::fs::write(tracked.as_path(), edited_bytes).expect("the tracked edit is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let new_after: Option<Vec<u8>> = std::fs::read(new_file.as_path()).ok();
    let tracked_after: Option<Vec<u8>> = std::fs::read(tracked.as_path()).ok();
    println!(
        "RESTORE_OBSERVATION add_success={} new_file_exists={} new_file_bytes={:?} tracked_file_bytes={:?} stderr_tail={:?}",
        output.status.success(),
        new_file.exists(),
        new_after
            .as_ref()
            .map(|bytes| return String::from_utf8_lossy(bytes).into_owned()),
        tracked_after
            .as_ref()
            .map(|bytes| return String::from_utf8_lossy(bytes).into_owned()),
        String::from_utf8_lossy(output.stderr.as_slice())
            .lines()
            .rev()
            .take(5)
            .collect::<Vec<&str>>()
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    _restore.forget();
}

//region The live checkout changes between the snapshot and the proof

/// The tracked file the snapshot-facts arms edit in the live checkout while the add is held.
const SNAPSHOT_FACTS_FILE: &str = "plain.txt";

/// What:
///  What another session does to the live main checkout while the add is held between its snapshot and its proof.
/// Why:
///  The four writes of the brief each stopped a proof when the capture was read from the live checkout;
///  with the capture read from the snapshot none of them refuses anything.
#[derive(Clone, Copy)]
enum LiveChange {
    /// Another session commits a saved tracked file.
    Commit,
    /// Another session stages a saved tracked file.
    Add,
    /// Another session runs a `git status` that refreshes the index's cached times.
    Status,
    /// Another session edits a tracked file without staging it.
    Edit,
}

impl LiveChange {
    fn word(self) -> &'static str {
        return match self {
            LiveChange::Commit => "commit",
            LiveChange::Add => "add",
            LiveChange::Status => "status",
            LiveChange::Edit => "edit",
        };
    }
}

impl Fixture {
    /// What:
    ///  Make one live-checkout change of the four while the add stands held at its capture.
    /// Why:
    ///  The hold is after the snapshot and the snapshot's mount and before the proof,
    ///  which is the window the new order closes.
    fn make_the_live_change(
        &self,
        change: LiveChange,
    ) {
        let path: PathBuf = self.root.join(SNAPSHOT_FACTS_FILE);
        match change {
            LiveChange::Commit => {
                std::fs::write(path.as_path(), b"committed by another session\n")
                    .expect("the other session's save");
                self.git(&["add", "--", SNAPSHOT_FACTS_FILE]);
                self.git(&[
                    "-c",
                    "user.name=Other",
                    "-c",
                    "user.email=other@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "another session's commit",
                ]);
            }
            LiveChange::Add => {
                std::fs::write(path.as_path(), b"staged by another session\n")
                    .expect("the other session's save");
                self.git(&["add", "--", SNAPSHOT_FACTS_FILE]);
            }
            LiveChange::Status => {
                // A later tick's touch makes the cached stat times stale, so `git status` rewrites the index.
                std::thread::sleep(std::time::Duration::from_secs(1));
                let touched: Output = output_of_within_bound(
                    Command::new("/usr/bin/touch").arg(path.as_path()),
                    COMMAND_CEILING,
                )
                .expect("touch answers within the arm's ceiling");
                assert!(touched.status.success(), "the tracked file is touched");
                self.git(&["status", "--porcelain"]);
            }
            LiveChange::Edit => {
                std::fs::write(path.as_path(), b"edited by another session\n")
                    .expect("the other session's edit");
            }
        }
    }

    /// What:
    ///  The add's own timing record of one slot,
    ///  as the JSON line it wrote.
    /// Why:
    ///  The brief asks which step times name the new steps,
    ///  and the last line naming this slot is this add's own.
    fn timing_record_line(
        &self,
        slot: &str,
    ) -> String {
        let path: PathBuf = self
            .common()
            .join("monochromatic-git-policy-cli-worktree-add-timing.jsonl");
        let text: String = std::fs::read_to_string(path.as_path()).unwrap_or_default();
        let _ = slot;
        return text.lines().next_back().unwrap_or("").to_string();
    }

    /// One add held between its snapshot and its proof,
    /// one live change made in the window,
    /// and the worktree the add makes from the snapshot's facts.
    fn one_snapshot_facts_arm(
        &self,
        change: LiveChange,
    ) {
        let name: String = format!("snapshot-facts-{}", change.word());
        let _restore = self.shared_restore(Some(name.as_str()));
        self.prepare_the_real_handler();
        let release: PathBuf = PathBuf::from(format!(
            "/root/zfs-snapshot-facts-{}-release",
            change.word()
        ));
        let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
        let _stale_waiting: std::io::Result<()> =
            std::fs::remove_file(release.with_extension("waiting"));
        self.prepare_repeated_capture(name.as_str());
        let mut command: Command = self.add_command(name.as_str(), None);
        command
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
            .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        let _held: String =
            wait_for_the_capture_hold_serving_the_handler(self, &child, release.as_path());
        self.make_the_live_change(change);
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
        self.serve_the_real_handler_until_end(&child);
        let output: Output = output_of_the_started_child(child);
        let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            output.status.success(),
            "the add with a {} in the window after its snapshot failed: {said}",
            change.word()
        );
        assert!(
            !said.contains("the frozen proof refused"),
            "the snapshot facts refuse nothing, so this add had no proof refusal: {said}"
        );
        assert!(
            said.contains("made the worktree as a ZFS clone"),
            "the add makes the worktree as a ZFS clone on its first attempt: {said}"
        );
        let timing: String = self.timing_record_line(name.as_str());
        assert!(
            timing.contains("zfsCaptureFromSnapshot"),
            "the timing record names the capture read from the snapshot: {timing}"
        );
        assert!(
            !timing.contains("zfsOriginSnapshotFallback"),
            "the add with the installed root half never fell back to today's order: {timing}"
        );
        let record: BindingRecord = self.binding(name.as_str()).expect("the add's binding");
        assert_eq!(record.phase, Phase::Filled, "the add filled its clone");
        assert_eq!(
            self.porcelain(name.as_str()),
            "",
            "the filled worktree is clean"
        );
        assert_eq!(
            std::fs::read_to_string(self.slot(name.as_str()).join(SNAPSHOT_FACTS_FILE))
                .expect("the worktree's tracked file"),
            "plain\n",
            "the worktree holds the commit the add asked for, not what the live checkout holds now"
        );
        // What: the add's own unmount request is awaited by the add, so no mount stands when it ends.
        // Why:  an extra sweep here hid that the add returned before the handler answered its unmount request.
        let table: String =
            std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
        let prefix: String = format!("{ORIGIN_SNAPSHOT_MOUNTS_FOLDER}/{}/", record.nonce.as_str());
        let left: Vec<&str> = table
            .lines()
            .filter(|line| {
                return line
                    .split(' ')
                    .nth(4)
                    .is_some_and(|point| return point.starts_with(prefix.as_str()));
            })
            .collect();
        assert!(
            left.is_empty(),
            "the add awaited its own unmount request and no origin snapshot mount stands: {left:?}"
        );
        let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
        self.clear_the_slot(name.as_str());
    }
}

/// What:
///  Another session commits to the live checkout while the add stands between its snapshot and its proof.
/// Why:
///  With today's order the live capture predates the commit and the proof refuses the clone;
///  with the snapshot's own facts nothing is refused and the worktree is still made at the snapshot.
#[test]
fn a_commit_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.one_snapshot_facts_arm(LiveChange::Commit);
}

/// What:
///  Another session stages a change with `git add` while the add stands between its snapshot and its proof.
#[test]
fn a_staged_change_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.one_snapshot_facts_arm(LiveChange::Add);
}

/// What:
///  A `git status` that refreshes the index's times runs in the live checkout while the add stands
///  between its snapshot and its proof.
#[test]
fn a_status_that_refreshes_times_between_the_snapshot_and_the_proof_refuses_nothing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.one_snapshot_facts_arm(LiveChange::Status);
}

/// What:
///  Another session edits a tracked file of the live checkout while the add stands between its snapshot and its proof.
#[test]
fn an_edit_of_a_tracked_file_between_the_snapshot_and_the_proof_refuses_nothing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.one_snapshot_facts_arm(LiveChange::Edit);
}

//endregion The live checkout changes between the snapshot and the proof

/// The ignored package folders one control writes into the main checkout.
/// Why:
///  The controls of the fallback path need `node_modules` at the root and in a package,
///  and the shared checkout must be left as it was for the next arm.
pub(super) struct ControlNodeModules {
    root: PathBuf,
    exclude: PathBuf,
    before: Option<Vec<u8>>,
}

impl Drop for ControlNodeModules {
    fn drop(&mut self) {
        let _restored: std::io::Result<()> = match self.before.as_ref() {
            Some(bytes) => std::fs::write(self.exclude.as_path(), bytes.as_slice()),
            None => std::fs::remove_file(self.exclude.as_path()),
        };
        let _root_gone: std::io::Result<()> =
            std::fs::remove_dir_all(self.root.join("node_modules").as_path());
        let _package_gone: std::io::Result<()> = std::fs::remove_dir_all(
            self.root
                .join("packages")
                .join("one")
                .join("node_modules")
                .as_path(),
        );
        let _one_gone: std::io::Result<()> =
            std::fs::remove_dir_all(self.root.join("packages").join("one").as_path());
        let _packages_gone: std::io::Result<()> =
            std::fs::remove_dir_all(self.root.join("packages").as_path());
    }
}

/// Write ignored `node_modules` folders at the root and in one package,
/// each with an executable program,
/// and restore the checkout when dropped.
pub(super) fn write_ignored_node_modules(fixture: &Fixture) -> ControlNodeModules {
    let root: PathBuf = fixture.root.clone();
    let exclude: PathBuf = root.join(".git").join("info").join("exclude");
    if let Some(parent) = exclude.parent() {
        std::fs::create_dir_all(parent).expect("the git exclude folder");
    }
    let before: Option<Vec<u8>> = std::fs::read(exclude.as_path()).ok();
    let mut text: Vec<u8> = before.clone().unwrap_or_default();
    if !String::from_utf8_lossy(text.as_slice()).contains("node_modules/") {
        text.extend_from_slice(b"node_modules/\n");
    }
    std::fs::write(exclude.as_path(), text.as_slice()).expect("the git exclude rule");
    for (folder, marker) in [
        (root.join("node_modules").join("usable"), "root-usable\n"),
        (
            root.join("packages")
                .join("one")
                .join("node_modules")
                .join("usable"),
            "package-usable\n",
        ),
    ] {
        std::fs::create_dir_all(folder.as_path()).expect("the ignored node_modules folder");
        let program: PathBuf = folder.join("print.sh");
        std::fs::write(
            program.as_path(),
            format!("#!/bin/sh\necho {}", marker.trim_end()).as_bytes(),
        )
        .expect("the program in node_modules");
        std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("the program's mode");
    }
    return ControlNodeModules {
        root,
        exclude,
        before,
    };
}

/// Run the programs in both copied `node_modules` folders and require their answers.
pub(super) fn assert_ignored_node_modules_usable(
    fixture: &Fixture,
    name: &str,
    said: &str,
) {
    let slot: PathBuf = fixture.slot(name);
    for (relative, wanted) in [
        ("node_modules/usable/print.sh", "root-usable"),
        (
            "packages/one/node_modules/usable/print.sh",
            "package-usable",
        ),
    ] {
        let program: PathBuf = slot.join(relative);
        assert!(
            program.is_file(),
            "the ignored file {relative} was copied into the worktree at {}; the add printed: {said}",
            slot.display()
        );
        let mut command: Command = Command::new(program.as_path());
        command.current_dir(slot.as_path());
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the copied program runs within the arm's ceiling");
        assert!(
            output.status.success(),
            "the copied program {relative} runs: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        assert_eq!(
            String::from_utf8_lossy(output.stdout.as_slice()).trim(),
            wanted,
            "the copied program {relative} answers from the new worktree"
        );
    }
}

/// The last line of the add names what the worktree has and what still comes.
pub(super) fn assert_last_line_says_what_the_worktree_has(said: &str) {
    let last: String = said
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .next_back()
        .unwrap_or("")
        .to_string();
    assert!(
        last.contains("ignored files")
            && last.contains("`node_modules` at the root and in every package"),
        "the last line says what the worktree has: {last}"
    );
    assert!(
        last.contains("commit service") || last.contains("nothing more is needed"),
        "the last line says what still comes: {last}"
    );
}

/// The AppArmor profile the working-under-fdinfo-denial test loads in its guest only.
const FDINFO_DENYING_PROFILE_NAME: &str = "monochromatic-git-fdinfo-denied";
/// The file the test writes under the guest's AppArmor profile folder.
const FDINFO_DENYING_PROFILE_PATH: &str = "/etc/apparmor.d/monochromatic-git-fdinfo-denied";
/// A profile that allows every operation and denies reading every process's `fdinfo`.
const FDINFO_DENYING_PROFILE_TEXT: &str = "#include <tunables/global>\n\nprofile monochromatic-git-fdinfo-denied flags=(attach_disconnected) {\n  include <abstractions/base>\n  capability,\n  network,\n  mount,\n  umount,\n  pivot_root,\n  signal,\n  ptrace,\n  unix,\n  dbus,\n  /** rwklm,\n  /** mrix,\n  deny /proc/*/fdinfo/** r,\n}\n";

/// The guest program that enters an AppArmor profile before starting a command.
fn aa_exec_program() -> PathBuf {
    let path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    if let Some(search_path) = path {
        for folder in std::env::split_paths(&search_path) {
            let candidate: PathBuf = folder.join("aa-exec");
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    panic!(
        "aa-exec is not installed in the guest, so the profile cannot confine the test's commands"
    );
}

/// The loaded profile,
/// removed again when the test ends.
struct LoadedFdinfoDenyingProfile;

impl Drop for LoadedFdinfoDenyingProfile {
    fn drop(&mut self) {
        let mut remove: Command = Command::new("apparmor_parser");
        remove
            .args(["--remove", "--skip-cache"])
            .arg(FDINFO_DENYING_PROFILE_PATH);
        let _removed: Result<Output, std::io::Error> =
            output_of_within_bound(&mut remove, COMMAND_CEILING);
        let _gone: std::io::Result<()> = std::fs::remove_file(FDINFO_DENYING_PROFILE_PATH);
    }
}

/// Write and load the test's profile in the guest.
fn load_the_fdinfo_denying_profile() -> LoadedFdinfoDenyingProfile {
    std::fs::write(FDINFO_DENYING_PROFILE_PATH, FDINFO_DENYING_PROFILE_TEXT)
        .expect("the test profile is written in the guest");
    let mut parse: Command = Command::new("apparmor_parser");
    parse
        .args(["--replace", "--skip-cache"])
        .arg(FDINFO_DENYING_PROFILE_PATH);
    let parsed: Output = output_of_within_bound(&mut parse, COMMAND_CEILING)
        .expect("apparmor_parser answers within the arm's ceiling");
    assert!(
        parsed.status.success(),
        "the test profile loads in enforce mode: {}",
        String::from_utf8_lossy(parsed.stderr.as_slice())
    );
    let profiles: String = std::fs::read_to_string("/sys/kernel/security/apparmor/profiles")
        .expect("the guest lists its loaded AppArmor profiles");
    let expected: String = format!("{FDINFO_DENYING_PROFILE_NAME} (enforce)");
    assert!(
        profiles
            .lines()
            .any(|line| return line == expected.as_str()),
        "the test profile is enforced in the guest: {profiles}"
    );
    return LoadedFdinfoDenyingProfile;
}

/// What:
///  A Git command in a ZFS worktree clone under an AppArmor profile that denies reading every
///  process's `fdinfo` answers `status` and makes a commit.
/// Why:
///  GitHub CLI starts the wrapper under an AppArmor profile that denies `fdinfo`,
///  so the wrapper's first mount reading fails although the clone is mounted.
///  The test first proves the denial is real,
///  then checks the wrapper still answers there.
#[test]
fn an_apparmor_profile_denying_fdinfo_still_runs_status_and_commit_in_a_zfs_worktree_clone() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "apparmor-fdinfo";
    let restore: SharedFixtureRestore = fixture.shared_restore(Some(name));
    fixture.clear_the_slot(name);
    let added: Output = fixture.run_add(name);
    let add_said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
    assert!(
        added.status.success(),
        "the wrapper makes the worktree clone: {add_said}"
    );
    assert!(
        add_said.contains("made the worktree as a ZFS clone"),
        "the worktree is a ZFS clone: {add_said}"
    );
    let slot: PathBuf = fixture.slot(name);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted at its slot"
    );
    let _profile: LoadedFdinfoDenyingProfile = load_the_fdinfo_denying_profile();
    let mut read: Command = Command::new(aa_exec_program());
    read.args([
        "--profile",
        FDINFO_DENYING_PROFILE_NAME,
        "--",
        "/usr/bin/head",
        "--bytes=1",
        "/proc/self/fdinfo/0",
    ])
    .env_clear()
    .env("PATH", "/usr/bin:/bin")
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    let denied: Output = output_of_within_bound(&mut read, COMMAND_CEILING)
        .expect("the denial probe runs within the arm's ceiling");
    let denied_said: String = String::from_utf8_lossy(denied.stderr.as_slice()).into_owned();
    assert!(
        !denied.status.success() && denied_said.contains("Permission denied"),
        "the loaded profile really denies reading fdinfo: {denied_said}"
    );
    let mut status_command: Command = fixture.wrapper_under_profile_at(
        slot.as_path(),
        FDINFO_DENYING_PROFILE_NAME,
        &["status", "--porcelain"],
    );
    let status: Output = output_of_within_bound(&mut status_command, COMMAND_CEILING)
        .expect("the status under the profile answers within the arm's ceiling");
    let status_said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    assert!(
        status.status.success(),
        "status in the mounted clone under the profile succeeds: {status_said}"
    );
    assert_eq!(
        String::from_utf8_lossy(status.stdout.as_slice()).trim(),
        "",
        "the clone is clean before the commit"
    );
    let before: String = fixture
        .git(&[
            "-C",
            slot.to_str().expect("the slot path is text"),
            "rev-parse",
            "HEAD",
        ])
        .trim()
        .to_string();
    std::fs::write(slot.join("plain.txt"), b"changed under the profile\n")
        .expect("the tracked file is edited in the clone");
    let mut commit: Command = fixture.wrapper_under_profile_at(
        slot.as_path(),
        FDINFO_DENYING_PROFILE_NAME,
        &[
            "commit",
            "--quiet",
            "--message=under the fdinfo denial",
            "--",
            "plain.txt",
        ],
    );
    let committed: Output = output_of_within_bound(&mut commit, COMMAND_CEILING)
        .expect("the commit under the profile answers within the arm's ceiling");
    let commit_said: String = String::from_utf8_lossy(committed.stderr.as_slice()).into_owned();
    assert!(
        committed.status.success(),
        "commit in the mounted clone under the profile succeeds: {commit_said}"
    );
    let after: String = fixture
        .git(&[
            "-C",
            slot.to_str().expect("the slot path is text"),
            "rev-parse",
            "HEAD",
        ])
        .trim()
        .to_string();
    assert_ne!(
        after, before,
        "the commit landed under the profile: {commit_said}"
    );
    assert_eq!(
        fixture
            .git(&[
                "-C",
                slot.to_str().expect("the slot path is text"),
                "log",
                "-1",
                "--format=%s",
            ])
            .trim(),
        "under the fdinfo denial",
        "the commit under the profile is the newest commit"
    );
    fixture.retire_the_services_of_this_guest();
    fixture.clear_the_slot(name);
    restore.forget();
}

//region How many write rounds of the pool one add waits for

/// The folder under the guest's root where this arm keeps the syscall trace of one add.
/// Why:
///  `--output-separately` writes one file per traced process or thread,
///  so one tracee's line can never be split across two lines by another tracee's syscall;
///  the folder lies outside the fixture's own pool,
///  so writing it moves no transaction group the arm counts.
const WRITE_ROUNDS_TRACE_PATH: &str = "/root/zfs-write-rounds-trace";

/// How many committed transaction groups the waiting requests of one ordinary add count.
/// Why:
///  the snapshot,
///  the clone and each of the three property requests wait for one group,
///  and an ordinary add sends no pool sync,
///  which would wait for the open group and `TXG_DEFER_SIZE` after it (`module/zfs/txg.c:724` at tag `zfs-2.4.5`):
///  nine before the clone's written space was read without that sync and the slot shared the origin mount request.
const ADD_WRITE_ROUNDS: usize = 5;

/// How many `ZFS_IOC_SET_PROP` requests one ordinary add makes.
/// Why:
///  the add writes the slot property and the origin snapshot mount request in one request
///  (`add_route_origin_snapshot_mount.rs:137`),
///  the clone mount intent (`add_route_steps.rs:106`) and,
///  beside the repair,
///  the origin snapshot unmount request (`add_route_origin_snapshot_mount.rs:285`).
const SET_PROP_REQUESTS: usize = 3;

/// One traced syscall of the add,
/// with the wall-clock seconds it started and returned.
struct TracedSyscall {
    /// The syscall name strace printed.
    /// It is `ioctl`,
    /// `fsync`,
    /// `fdatasync`,
    /// `syncfs` or `sync`.
    name: String,
    /// The raw ioctl request number for an `ioctl`,
    /// and nothing for another syscall.
    ioctl_code: Option<u64>,
    /// When the syscall entered,
    /// in seconds since the Unix epoch.
    start: f64,
    /// When the syscall returned,
    /// in seconds since the Unix epoch.
    end: f64,
}

/// `CLOCK_MONOTONIC_RAW` in nanoseconds,
/// the clock OpenZFS `gethrtime()` reads.
/// What:
///  `CLOCK_MONOTONIC_RAW` is the guest's unadjusted monotonic clock;
///  OpenZFS's `gethrtime()` calls `ktime_get_raw_ts64` (`include/os/linux/spl/sys/time.h:94` at `zfs-2.4.5`),
///  so txg `birth` values are readings of this same clock.
/// Why:
///  the test converts each txg's birth and durations to the wall clock strace stamps its calls with,
///  and reading the same clock takes the clock skew out of that conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ns = process.hrtime.bigint();
/// ```
fn monotonic_raw_nanoseconds() -> i128 {
    let mut read: libc::timespec = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `read` is a valid pointer for the one `timespec` the call writes, and the clock number is a constant.
    let answer: libc::c_int =
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC_RAW, &raw mut read) };
    assert_eq!(
        answer, 0,
        "clock_gettime(CLOCK_MONOTONIC_RAW) must answer the guest's raw monotonic clock"
    );
    return i128::from(read.tv_sec) * 1_000_000_000 + i128::from(read.tv_nsec);
}

/// Seconds since the Unix epoch at the raw monotonic clock's zero.
/// What:
///  subtracting `CLOCK_MONOTONIC_RAW` from the wall clock gives the epoch second OpenZFS's ns-since-boot
///  `birth` starts at.
/// Why:
///  each committed txg row of `/proc/spl/kstat/zfs/<pool>/txgs` can then be placed in a traced request's interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offset = Date.now() / 1000 - Number(process.hrtime.bigint()) / 1e9;
/// ```
fn boot_offset_seconds() -> f64 {
    let wall: std::time::Duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the guest clock is after 1970");
    let wall_nanos: i128 = i128::try_from(wall.as_nanos()).expect("the wall clock fits in i128");
    return (wall_nanos - monotonic_raw_nanoseconds()) as f64 / 1_000_000_000.0;
}

/// Every committed transaction group the pool's `txgs` file holds,
/// keyed by its number,
/// with the wall-clock second it finished.
/// What:
///  `/proc/spl/kstat/zfs/<pool>/txgs` has one row per transaction group,
///  and a row's `birth` plus its `otime`,
///  `qtime`,
///  `wtime` and `stime` is the moment its write cycle ended
///  (the columns of the earlier watch of `/proc/spl/kstat/zfs/zpcachyos/txgs`).
/// Why:
///  comparing the file before and after the add names every write round the add's requests caused,
///  and each row's finish time assigns it to the request whose syscall enclosed that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function committedTxgs(pool: string): Map<bigint, number> {
///   const offset = bootOffsetSeconds();
///   return new Map(txgsText(pool).split('\n').filter(isCommitted).map((row) => [row.txg, offset + row.endNs / 1e9]));
/// }
/// ```
fn committed_txgs(pool: &str) -> BTreeMap<u64, f64> {
    let path: String = format!("/proc/spl/kstat/zfs/{pool}/txgs");
    let text: String = std::fs::read_to_string(path.as_str())
        .unwrap_or_else(|error| panic!("{path} must be readable in the guest: {error}"));
    let offset: f64 = boot_offset_seconds();
    let mut rows: BTreeMap<u64, f64> = BTreeMap::new();
    for row in text.lines() {
        let fields: Vec<&str> = row.split_whitespace().collect();
        if fields.len() != 12 || fields[2] != "C" {
            continue;
        }
        let Ok(txg) = fields[0].parse::<u64>() else {
            continue;
        };
        let birth: i128 = fields[1]
            .parse::<i128>()
            .expect("a txg birth is nanoseconds");
        let otime: i128 = fields[8]
            .parse::<i128>()
            .expect("a txg otime is nanoseconds");
        let qtime: i128 = fields[9]
            .parse::<i128>()
            .expect("a txg qtime is nanoseconds");
        let wtime: i128 = fields[10]
            .parse::<i128>()
            .expect("a txg wtime is nanoseconds");
        let stime: i128 = fields[11]
            .parse::<i128>()
            .expect("a txg stime is nanoseconds");
        let finished_ns: i128 = birth + otime + qtime + wtime + stime;
        rows.insert(txg, offset + (finished_ns as f64) / 1_000_000_000.0);
    }
    return rows;
}

/// Every completed traced syscall in the files strace wrote for the add.
/// What:
///  strace runs with `--follow-forks`,
///  `--output-separately`,
///  `--absolute-timestamps=unix,us`,
///  `--syscall-times` and `--raw=ioctl`;
///  each tracee has its own file,
///  so a line holds the epoch start (after the pid when the line has one),
///  the syscall,
///  and its duration in `<...>`.
/// Why:
///  the syscall interval tells which round belongs to each ZFS request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tracedSyscalls(folder: string): TracedSyscall[] {
///   return readdirSync(folder).flatMap((name) => readFileSync(join(folder, name), 'utf8').split('\n').flatMap(parseCompletedTraceLine));
/// }
/// ```
fn traced_syscalls(folder: &Path) -> Vec<TracedSyscall> {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} cannot be listed: {error}", folder.display()));
    let mut calls: Vec<TracedSyscall> = Vec::new();
    for listed in entries {
        let entry = listed.unwrap_or_else(|error| panic!("a trace file cannot be listed: {error}"));
        let text: String = std::fs::read_to_string(entry.path())
            .unwrap_or_else(|error| panic!("{} cannot be read: {error}", entry.path().display()));
        for row in text.lines() {
            let fields: Vec<&str> = row.split_whitespace().collect();
            let stamp_index: usize = if fields
                .first()
                .and_then(|word| return word.parse::<f64>().ok())
                .is_some()
            {
                0
            } else {
                1
            };
            if fields.len() < stamp_index + 4 {
                continue;
            }
            let Ok(start) = fields[stamp_index].parse::<f64>() else {
                continue;
            };
            let invocation: &str = fields[stamp_index + 1];
            let Some(open) = invocation.find('(') else {
                continue;
            };
            let name: &str = &invocation[..open];
            if !matches!(name, "ioctl" | "fsync" | "fdatasync" | "syncfs" | "sync") {
                continue;
            }
            let Some(last) = fields.last() else {
                continue;
            };
            let Some(duration_text) = last
                .strip_prefix('<')
                .and_then(|rest| return rest.strip_suffix('>'))
            else {
                continue;
            };
            let Ok(duration) = duration_text.parse::<f64>() else {
                continue;
            };
            let ioctl_code: Option<u64> = if name == "ioctl" {
                let marker: &str = "ioctl(";
                let after_open: &str =
                    &row[row.find(marker).expect("an ioctl line names ioctl(") + marker.len()..];
                let comma: usize = after_open
                    .find(',')
                    .expect("an ioctl call has a descriptor before its request");
                let after_comma: &str = after_open[comma + 1..].trim_start();
                let end: usize = after_comma
                    .find(|character: char| return character == ',' || character.is_whitespace())
                    .expect("an ioctl request number ends before its pointer");
                let word: &str = &after_comma[..end];
                let hex: &str = word.trim_start_matches("0x").trim_start_matches("0X");
                u64::from_str_radix(hex, 16).ok()
            } else {
                None
            };
            calls.push(TracedSyscall {
                name: name.to_string(),
                ioctl_code,
                start,
                end: start + duration,
            });
        }
    }
    return calls;
}

/// How many committed transaction groups finished inside each call of one ioctl request number.
/// What:
///  every traced `ioctl` with `code`,
///  each with the count of newly committed txg rows whose finish time lies between its entry and its return.
/// Why:
///  a request that returns only when the pool has finished a write round shows at least the round it waited for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function txgsInsideIoctl(calls, txgs, code): number[] {
///   return calls.filter(c => c.name === 'ioctl' && c.ioctlCode === code)
///     .map(c => [...txgs.values()].filter(t => t >= c.start && t <= c.end).length);
/// }
/// ```
fn txgs_inside_ioctl(
    calls: &[TracedSyscall],
    txgs: &BTreeMap<u64, f64>,
    code: u64,
) -> Vec<usize> {
    let mut counts: Vec<usize> = Vec::new();
    for call in calls {
        if call.name != "ioctl" || call.ioctl_code != Some(code) {
            continue;
        }
        let mut inside: usize = 0;
        for finished in txgs.values() {
            if *finished >= call.start && *finished <= call.end {
                inside += 1;
            }
        }
        counts.push(inside);
    }
    return counts;
}

/// How many committed transaction groups finished inside each call of one named syscall.
/// What:
///  every traced `fsync`,
///  `syncfs` or `sync` call,
///  each with the count of newly committed txg rows whose finish time lies between its entry and its return.
/// Why:
///  the add's flushes are checked for whether the pool finished a write round during them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function txgsInsideSyscall(calls, txgs, name): number[] {
///   return calls.filter(c => c.name === name)
///     .map(c => [...txgs.values()].filter(t => t >= c.start && t <= c.end).length);
/// }
/// ```
fn txgs_inside_syscall(
    calls: &[TracedSyscall],
    txgs: &BTreeMap<u64, f64>,
    name: &str,
) -> Vec<usize> {
    let mut counts: Vec<usize> = Vec::new();
    for call in calls {
        if call.name != name {
            continue;
        }
        let mut inside: usize = 0;
        for finished in txgs.values() {
            if *finished >= call.start && *finished <= call.end {
                inside += 1;
            }
        }
        counts.push(inside);
    }
    return counts;
}

/// Print one line of the write-round table the page quotes.
/// What:
///  the label,
///  how many calls the trace has,
///  the txg count of each call and their total.
/// Why:
///  a reader of the guest log gets every number without reopening the trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`WRITE_ROUNDS ${label} calls=${counts.length} txgs_each=${JSON.stringify(counts)} txgs_total=${sum(counts)}`);
/// ```
fn print_write_rounds(
    label: &str,
    counts: &[usize],
) {
    let total: usize = counts.iter().sum();
    println!(
        "WRITE_ROUNDS {label} calls={} txgs_each={counts:?} txgs_total={total}",
        counts.len()
    );
}

/// Count the committed transaction groups each ZFS request of one ordinary add waited for.
/// What:
///  runs one whole add in the throwaway guest under strace,
///  reads `/proc/spl/kstat/zfs/<pool>/txgs` before and after it,
///  counts the requests that each return only after a write round of their own,
///  and prints the new committed rows inside each traced request's interval.
/// Why:
///  the answer is a count of requests,
///  not a wall time host load changes:
///  the snapshot,
///  the clone and the three property requests each return only after a txg finished.
///  `--suite-only how_many_write_rounds` selects this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = committedTxgs(pool);
/// const trace = runAddUnderStrace();
/// const after = committedTxgs(pool);
/// assertSnapshotCloneSyncAndPropsWaited(trace, after, before);
/// ```
#[test]
fn how_many_write_rounds_one_add_waits_for() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "write-rounds";
    fixture.clear_the_slot(name);
    let trace: PathBuf = PathBuf::from(WRITE_ROUNDS_TRACE_PATH);
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(trace.as_path());
    std::fs::create_dir_all(trace.as_path()).expect("the trace folder is made");
    let before: BTreeMap<u64, f64> = committed_txgs(fixture.pool.as_str());
    let add: Command = fixture.add_command(name, None);
    let strace: PathBuf =
        super::strace::strace_program().expect("strace is installed in the guest");
    let mut traced: Command = Command::new(strace);
    traced
        .arg("--follow-forks")
        .arg("--output-separately")
        .arg("--absolute-timestamps=unix,us")
        .arg("--syscall-times")
        .arg("--trace=ioctl,fsync,fdatasync,syncfs,sync")
        .arg("--raw=ioctl")
        .arg(format!("--output={}/trace", trace.display()))
        .arg(add.get_program())
        .args(add.get_args());
    traced.env_clear();
    for (key, setting) in add.get_envs() {
        if let Some(value) = setting {
            traced.env(key, value);
        }
    }
    if let Some(directory) = add.get_current_dir() {
        traced.current_dir(directory);
    }
    traced.stdout(Stdio::piped()).stderr(Stdio::piped());
    let child: Child = spawn_owned(&mut traced).expect("the traced add starts");
    fixture.mount_when_the_clone_appears(name, &child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the traced add must finish before its write rounds are counted: {said}"
    );
    let after: BTreeMap<u64, f64> = committed_txgs(fixture.pool.as_str());
    let before_max: Option<u64> = before.keys().max().copied();
    let after_max: Option<u64> = after.keys().max().copied();
    let mut finished_during_add: BTreeMap<u64, f64> = BTreeMap::new();
    for (txg, when) in &after {
        if !before.contains_key(txg) {
            finished_during_add.insert(*txg, *when);
        }
    }
    let calls: Vec<TracedSyscall> = traced_syscalls(trace.as_path());
    let snapshot_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::Snapshot.code();
    let clone_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::Clone.code();
    let pool_sync_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::PoolSync.code();
    let set_prop_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::SetProp.code();
    let snapshot: Vec<usize> = txgs_inside_ioctl(&calls, &finished_during_add, snapshot_code);
    let clone: Vec<usize> = txgs_inside_ioctl(&calls, &finished_during_add, clone_code);
    let pool_sync: Vec<usize> = txgs_inside_ioctl(&calls, &finished_during_add, pool_sync_code);
    let set_prop: Vec<usize> = txgs_inside_ioctl(&calls, &finished_during_add, set_prop_code);
    print_write_rounds("ioctl SNAPSHOT", snapshot.as_slice());
    print_write_rounds("ioctl CLONE", clone.as_slice());
    print_write_rounds("ioctl POOL_SYNC", pool_sync.as_slice());
    print_write_rounds("ioctl SET_PROP", set_prop.as_slice());
    assert_eq!(snapshot.len(), 1, "an ordinary add asks for one snapshot");
    assert_eq!(clone.len(), 1, "an ordinary add asks for one clone");
    assert!(
        pool_sync.is_empty(),
        "an ordinary add sends no pool sync: {pool_sync:?}"
    );
    assert_eq!(
        set_prop.len(),
        SET_PROP_REQUESTS,
        "an ordinary add makes three property requests: the slot and origin mount request together, the mount intent and the origin unmount request"
    );
    // Each of these requests returns only after one write round of its own,
    // so their number is the answer.
    // The pool writes a round's row a moment after it wakes the request,
    // and the row can then lie outside the request's interval:
    // the rows are printed for the reader and judge nothing.
    let waiting_requests: usize = snapshot.len() + clone.len() + set_prop.len();
    assert_eq!(
        waiting_requests, ADD_WRITE_ROUNDS,
        "an ordinary add sends five requests that each wait for a write round: {snapshot:?} {clone:?} {set_prop:?}"
    );
    assert!(
        !finished_during_add.is_empty(),
        "the pool finished write rounds while the add ran, and its rows must show them"
    );
    let destroy_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::Destroy.code();
    let destroy_snaps_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::DestroySnaps.code();
    let channel_program_code: u64 =
        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::ChannelProgram.code();
    for (label, code) in [
        ("DESTROY", destroy_code),
        ("DESTROY_SNAPS", destroy_snaps_code),
        ("CHANNEL_PROGRAM", channel_program_code),
    ] {
        let counts: Vec<usize> = txgs_inside_ioctl(&calls, &finished_during_add, code);
        assert!(
            counts.is_empty(),
            "an ordinary successful add sends no {label} request: {counts:?}"
        );
    }
    let fsync: Vec<usize> = txgs_inside_syscall(&calls, &finished_during_add, "fsync");
    print_write_rounds("fsync", fsync.as_slice());
    assert!(
        !fsync.is_empty(),
        "the add flushes its records with fsync, and the trace must show them"
    );
    let syncfs: Vec<usize> = txgs_inside_syscall(&calls, &finished_during_add, "syncfs");
    print_write_rounds("syncfs", syncfs.as_slice());
    assert!(
        syncfs.is_empty(),
        "an ordinary successful add calls no syncfs: {syncfs:?}"
    );
    let sync: Vec<usize> = txgs_inside_syscall(&calls, &finished_during_add, "sync");
    print_write_rounds("sync", sync.as_slice());
    assert!(
        sync.is_empty(),
        "an ordinary successful add calls no sync: {sync:?}"
    );
    println!(
        "WRITE_ROUNDS summary committed_during_add={} before_max={before_max:?} after_max={after_max:?}",
        finished_during_add.len()
    );
    let _gone: std::io::Result<()> = std::fs::remove_dir_all(trace.as_path());
    fixture.retire_the_services_of_this_guest();
    fixture.clear_the_slot(name);
}

//endregion How many write rounds of the pool one add waits for

/// Guest controls for files somebody writes into the new worktree while the add runs.
#[path = "binary_zfs_add_kept_writers_guest_tests.rs"]
mod kept_writers;

/// Guest controls of the changes a person makes before a fill and of a whole clone recorded as cloned.
#[path = "binary_zfs_add_claims_and_kept_guest_tests.rs"]
mod claims_and_kept;

/// The root half's origin snapshot mount arm runs inside the add suite.
#[path = "binary_zfs_origin_snapshot_mount_guest_tests.rs"]
mod origin_snapshot_mount;

/// The old root halves,
/// the given-up attempt's own objects and the new order's kills run inside the add suite.
#[path = "binary_zfs_add_old_roots_and_kills_guest_tests.rs"]
mod old_roots_and_kills;

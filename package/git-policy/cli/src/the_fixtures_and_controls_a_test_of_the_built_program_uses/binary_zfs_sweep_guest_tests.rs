//! What:
//!  Plan step 8's arms in the throwaway guest:
//!  the built handler's own sweep against the design's layout,
//!  a clone of the checkout dataset's snapshot carrying a mount request,
//!  the same sweep again with the clone left attached,
//!  the pool's key unloaded and loaded,
//!  the handler's refusals,
//!  the descriptor unmount a rollback makes,
//!  the child bound the listing takes,
//!  three changes made under a sweep over 1,024 mounted clones,
//!  the four shapes that name no checkout,
//!  with a second pool holding the design's leaf name,
//!  and the `snapdir` the route's own dataset-stats request carries.
//! Why:
//!  The sweep mounts a real clone as root,
//!  writes the store under `/var/lib` and files receipts under `/run`,
//!  so no control on a person's machine may run it:
//!  these arms run only where `CLI_GIT_ZFS_SWEEP_GUEST` names a disposable guest
//!  (`package/git-policy/cli/e2e/mount-git-worktree-clone-datasets-guest.ts`,
//!  on OpenZFS 2.4.4 in an `mvm` Ubuntu guest),
//!  and they print `SKIP` everywhere else,
//!  which is why the arm carries no `#[ignore]`:
//! a harness that skips an ignored test would run it nowhere,
//!  so the gate says what it did not run
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 8,
//!  "Acceptance tests" and "VM measurements").
//!  The arm drives the built executable rather than a module,
//!  because the sweep's order and its receipts are what an operator and a waiting caller read.
//!  The fixture is the design's own layout:
//!  a checkout dataset mounted at the configured path,
//!  a sibling container,
//!  and a clone of the checkout's `git-worktree-clone-origin-` snapshot,
//!  which is what the add route makes
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dataset and path layout").
//!  The configuration names only the checkout,
//!  so the run reads the two dataset names through the design's fallback,
//!  and the checkout's own mount is made shared because the route requires it,
//!  as the boot unit does.
//!  Four further shapes name no checkout at all,
//!  one of them no file,
//!  and each has to attach the designed clone on its own run
//!  (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  "With no configuration file").
//!  Item 1 and item 5 are repeated through the handler,
//!  and the key arm runs both halves:
//!  the refusal while the key is unloaded,
//!  and the attach after the load,
//!  so a run that skipped the unloaded half fails instead of reporting a green suite.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await sweep('one');                  // item 1, the design's origin
//! await sweep('one');                  // the same clone left attached
//! await unloadKey(encrypted); await sweep('two'); await loadKey(encrypted); await sweep('two'); // item 5
//! ```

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
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::{
    group_of,
    spawn_owned,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_fingerprint::{
    FingerprintPaths,
    ProbeFingerprint,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_record::{
    ABSENT,
    RECORD_KIND,
    RECORD_VERSION,
};
use git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::mount_id_of;
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    HoldCloneSlotRequest,
    PARENT_RECORD_NAME,
    SlotIdentityStore,
    attach_the_clone,
    observe_the_clone_slot_under_root_control,
    publish_parent_identity_under_root_control,
    unmount_through_descriptor,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    PropertyValue,
    value_of,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ZfsDatasetReader,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweeps_folder::SWEEPS_FOLDER;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::{wait_for_answer};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_request_a_clone_receipt_answers::{MountRequest};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    ExpectedMount,
    MountAnswer,
    verify_the_mount_answer,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::handler_mode_dispatch::EXIT_REFUSED;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;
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
pub(super) const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_GUEST";

/// The pool the driver prepared.
pub(super) const POOL_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_POOL";

/// The OpenZFS userspace the guest's commands need.
pub(super) const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_SBIN";

/// The checkout the sweep walks.
pub(super) const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_CHECKOUT";

/// The passphrase the encrypted fixture's key is loaded with.
pub(super) const PASSPHRASE_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_PASSPHRASE";

/// The checkout dataset's leaf name the design gives it.
pub(super) const CHECKOUT_LEAF: &str = "monochromatic-git-checkout";

/// The container's leaf name the design gives it.
pub(super) const CONTAINER_LEAF: &str = "monochromatic-git-worktree-clone-datasets";

/// The first slot,
/// which the design's clone attaches at.
pub(super) const SLOT: &str = "one";

/// The second slot the key arm uses.
pub(super) const SLOT_TWO: &str = "two";

/// The prefix the add route gives its origin snapshots.
pub(super) const ORIGIN_PREFIX: &str = "git-worktree-clone-origin-";

/// The nonce the first arm's request carries.
pub(super) const NONCE: &str = "00112233445566778899aabbccddeeff";

/// The slot whose folder holds a person's notes before any record exists for it.
const SLOT_WITH_NOTES: &str = "notes";

/// The slot whose record is published before a person's notes stand in its folder.
const SLOT_RECORDED_NOTES: &str = "recorded-notes";

/// The request nonce of the unrecorded slot's clone.
const SLOT_NOTES_NONCE: &str = "00112233445566778899aabbccddee0a";

/// The request nonce of the recorded slot's clone when its clean mount is made.
const SLOT_RECORDED_NONCE: &str = "00112233445566778899aabbccddee0b";

/// The request nonce of the second request on the recorded slot's clone,
/// made while the notes stand in its folder.
const SLOT_RECORDED_SECOND_NONCE: &str = "00112233445566778899aabbccddee0c";

/// The file that stands in the unrecorded slot folder.
const SLOT_NOTES_FILE: &str = "person-notes.txt";

/// The file that stands in the recorded slot folder.
const SLOT_RECORDED_FILE: &str = "framed-notes.txt";

/// The bytes the unrecorded slot's file carries.
const SLOT_NOTES_BYTES: &[u8] = b"notes that stand in the slot\n";

/// The bytes the recorded slot's file carries.
const SLOT_RECORDED_BYTES: &[u8] = b"framed notes that stand in the slot\n";

/// The passphrase when the driver names none,
/// which the guest's throwaway pool accepts and no other machine ever sees.
pub(super) const DEFAULT_PASSPHRASE: &str = "zfs-step-8-sweep";

/// The handler configuration the sweep reads inside the guest.
pub(super) const CONFIGURATION: &str =
    "/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc";

/// The start probe's record directory inside the guest.
pub(super) const PROBE_RECORD_DIRECTORY: &str = "/run/git-worktree-clone-mount-probe";

/// The first attach's record,
/// beside the probe's.
pub(super) const FIRST_ATTACH: &str = "/run/git-worktree-clone-mount-probe/first-attach";

/// The desired-state property.
pub(super) const DESIRED_STATE: &str = "org.monochromatic:git-worktree-clone-mount-desired-state";

/// The store the sweep records into.
pub(super) const STORE: &str =
    "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities";

/// Whether this run is inside the guest,
/// or a skip line on every other machine.
pub(super) fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_mount_handler::sweep_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// One required fixture variable,
/// or a panic naming it.
pub(super) fn required(variable: &str) -> String {
    return std::env::var(variable).unwrap_or_else(|_error| {
        panic!("{variable} is unset inside the guest, so this arm has no fixture to run against")
    });
}

/// Run one `zfs` or `zpool` command as root,
/// returning its status and both streams.
pub(super) fn zfs(
    sbin: &str,
    program: &str,
    arguments: &[&str],
    stdin: Option<&str>,
) -> (bool, String, String) {
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    // What: the `zfs` or `zpool` command, built as the description `spawn_owned` starts.
    // Why:  `spawn_owned` fills in the group and the death signal on the description, so the caller
    //  owns the command before it starts.
    let mut command: Command = Command::new(program);
    command
        .args(arguments)
        .env("PATH", path)
        .env(
            "LD_LIBRARY_PATH",
            format!("{}/lib", sbin.trim_end_matches("/sbin")),
        )
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What: `spawn_owned` starts the command in a group of its own, which dies with this test thread however
    //  the arm ends; a start that failed is the panic this helper already raised for it.
    // Why:  a `zfs` the arm never waited for would keep a dataset busy past the guest run that made it.
    let mut child: Child = spawn_owned(&mut command)
        .unwrap_or_else(|error| panic!("{program} {arguments:?} could not start: {error}"));
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(text.as_bytes())
            .expect("the passphrase reaches the key command");
    }
    let group: libc::pid_t = group_of(&child);
    let output: Output = output_of_the_started_child(child, group);
    return (
        output.status.success(),
        String::from_utf8_lossy(output.stdout.as_slice()).to_string(),
        String::from_utf8_lossy(output.stderr.as_slice()).to_string(),
    );
}

/// Run one `zfs` command and require it succeeded.
pub(super) fn zfs_ok(
    sbin: &str,
    arguments: &[&str],
) {
    let (ok, _out, error): (bool, String, String) = zfs(sbin, "zfs", arguments, None);
    assert!(ok, "zfs {arguments:?} was refused: {error}");
}

/// Run one `zfs` command whose failure this arm expects.
pub(super) fn zfs_ignored(
    sbin: &str,
    arguments: &[&str],
) {
    let (_ok, _out, _error): (bool, String, String) = zfs(sbin, "zfs", arguments, None);
}

/// Run one program and require it succeeded.
pub(super) fn command_ok(
    program: &str,
    arguments: &[&str],
) {
    // What: one program of the guest, built as the command the bounded wait takes.
    // Why:  `Command::status` waits with no end, and a `mount` the kernel holds answering would hold the guest run.
    let mut command: Command = Command::new(program);
    command.args(arguments);
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .unwrap_or_else(|error| panic!("{program} {arguments:?} could not run: {error}"));
    assert!(
        output.status.success(),
        "{program} {arguments:?} was refused: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Whether any mount claims the dataset as its source.
pub(super) fn mounted(dataset: &str) -> bool {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    return table
        .lines()
        .any(|line| return line.contains(&format!(" - zfs {dataset} ")));
}

/// The mount's own row for one folder,
/// or nothing when no mount stands there.
pub(super) fn mount_row(folder: &Path) -> Option<String> {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    let wanted: String = folder.display().to_string();
    return table
        .lines()
        .find(|line| return line.split(' ').nth(4) == Some(wanted.as_str()))
        .map(|line| return String::from(line));
}

/// Every row of this process's mount table whose source is `dataset`,
/// which is how the arm counts the mounts of one dataset.
pub(super) fn rows_naming(dataset: &str) -> Vec<String> {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    let needle: String = format!(" - zfs {dataset} ");
    return table
        .lines()
        .filter(|line| return line.contains(needle.as_str()))
        .map(|line| return String::from(line))
        .collect();
}

/// Take one mount down by its path where the arm cannot be sure it stands,
/// which is cleanup of a fixture rather than a proof.
fn unmount_if_it_stands(folder: &Path) {
    // What: the cleanup's own `umount`, built as a command so the bounded wait can take it.
    // Why:  a mount the kernel will not let go answers at once, and the arm's ceiling is what would end one that
    //  does not.
    let mut command: Command = Command::new("umount");
    command.arg(folder);
    let _ignored: std::io::Result<Output> = output_of_within_bound(&mut command, COMMAND_CEILING);
}

/// How long a mount the arm is cleaning up may take to let go.
const UNMOUNT_WAIT: Duration = Duration::from_secs(10);

/// How often the cleanup looks at a mount that would not go.
const POLL: Duration = Duration::from_millis(100);

/// What:
///  `COMMAND_CEILING` is how long one program this file starts may take before the arm ends it.
/// Why:
///  every wait of this file has a bound of its own,
///  and the handler of a full pool or a mount the kernel will not release would otherwise hold a whole guest run;
///  the value is the crate's own wall clock for one command the harness runs,
///  `supervisor_limits::SHARED.backstop` (`binary_supervisor_limits.rs`,
///  ten minutes),
///  which is the same figure `TIME_BOUND_SECONDS` and `NATIVE_GIT_BOUND_SECONDS` carry
///  and the same clock the supervisor's own `timeout` line gives a wrapped command.
///  What this bound gives up is the supervisor's progress window:
///  these commands are started without the shared `timeout` line,
///  so a program that is alive and making no progress spends the whole clock before the arm fails,
///  which is a failure at a named ceiling and never a hang.
///  `UNMOUNT_WAIT` above stays the smaller bound for a cleanup that is the arm's own and not the route's:
///  an unmount of one folder is not the handler's whole walk,
///  so it keeps the window its own comment sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_CEILING = supervisorLimits.SHARED.backstop; // 600_000 ms
/// ```
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// What:
///  `fn output_of_the_started_child(child: Child) -> Output` waits for a child this file started itself and answers
///  its status and both streams.
/// Why:
///  three arms of this file change the guest's mounts while the handler walks,
///  and two of its commands are fed a passphrase on standard input,
///  so neither of them can be handed to a helper that starts the command itself;
///  this wait drains both pipes on threads of its own,
///  bounds the wait by `COMMAND_CEILING`,
///  and at the bound ends the child and says so rather than waiting for ever.
///  `group` is the process group `spawn_owned` made the child lead,
///  which is the child's own process number,
///  so a command that reaches the ceiling ends with everything it started.
///  `refuse_a_second_ending` is the crate's own reading of the answer,
///  so an arm that reached the ceiling fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = waitUnderBound(child, group, { kept: COMMAND_CEILING, stated: null }, new Uint8Array());
/// answer.refuseASecondEnding(); return answer.output;
/// ```
fn output_of_the_started_child(
    child: Child,
    group: libc::pid_t,
) -> Output {
    let answer: Answer = wait_under_bound(
        child,
        Some(group),
        LineBound {
            kept: COMMAND_CEILING,
            stated: None,
        },
        // What: no input, because the two commands this file feeds are given it before the wait.
        // Why:  an empty slice leaves the child's standard input as the caller wrote it.
        b"",
    );
    answer.refuse_a_second_ending("a command this arm started", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// What:
///  Take one mount down by its path,
///  which is this arm's own cleanup and never the route's unmount.
/// Why:
///  A file an arm's own tool closed a moment ago can still hold the mount,
///  and a cleanup that gave up on the first refusal fails the arm,
///  for a busy of milliseconds.
///  The bound is the cleanup's own,
///  and a mount still held after it is the arm's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = now() + 10_000; while (!unmount(folder)) { if (now() > deadline) throw new Error('cleanup could not unmount'); sleep(100); }
/// ```
pub(super) fn unmount_at(folder: &Path) {
    let started: Instant = Instant::now();
    loop {
        // What: one cleanup `umount`, built inside the loop so each attempt is its own command.
        // Why:  a busy mount answers at once and the loop tries again; a `umount` that never answers is ended by
        //  the arm's own ceiling instead of holding the guest run.
        let mut command: Command = Command::new("umount");
        command.arg(folder);
        let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("the cleanup unmount runs and answers within the arm's ceiling");
        if output.status.success() {
            return;
        }
        assert!(
            started.elapsed() < UNMOUNT_WAIT,
            "the control's own cleanup could not unmount {} in {UNMOUNT_WAIT:?}",
            folder.display()
        );
        std::thread::sleep(POLL);
    }
}

/// What one sweep run answered.
pub(super) struct Run {
    /// The status the handler exited with.
    pub(super) status: Option<i32>,
    /// Its standard output and error,
    /// joined.
    pub(super) said: String,
    /// How long it took.
    pub(super) elapsed: Duration,
}

/// What:
///  Mount a clone at its slot again where only this mount namespace sees it,
///  and leave the checkout's mount private.
/// Why:
///  The releases that moved a clone onto its staging folder kept the checkout private,
///  so no service of the machine ever had a copy of the clone.
///  A clone the handler attaches under the shared checkout has a copy in each service's namespace,
///  and a move or an unmount under a private one leaves those copies standing.
///  The first unmount here still reaches them,
///  because the checkout is shared until after it.
///  The caller makes the checkout shared again once the clone is moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run('umount', [slot]); run('mount', ['--make-private', checkout]); run('mount', ['-t', 'zfs', clone, slot]);
/// ```
pub(super) fn mount_the_clone_where_no_service_has_a_copy(
    checkout: &Path,
    slot: &Path,
    clone: &str,
) {
    let checkout_text: String = checkout.display().to_string();
    let slot_text: String = slot.display().to_string();
    command_ok("umount", &[slot_text.as_str()]);
    command_ok("mount", &["--make-private", checkout_text.as_str()]);
    command_ok("mount", &["-t", "zfs", clone, slot_text.as_str()]);
}

/// What:
///  Forget how long the sweeps of this minute have run.
/// Why:
///  The handler holds a sweep back once the sweeps of one window have used their time,
///  and these arms run far more sweeps than a machine does,
///  each to see what one whole sweep answers.
///  The limit has controls of its own (`pass_budget_tests.rs`).
///  A window file that is not there is a window nothing has used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(join(SWEEPS_FOLDER, 'pass-budget'), { force: true });
/// ```
pub(super) fn forget_the_sweep_window() {
    let _gone: std::io::Result<()> =
        std::fs::remove_file(Path::new(SWEEPS_FOLDER).join("pass-budget"));
}

/// Run the built handler's default invocation,
/// which is the sweep,
/// in a window no other sweep has used.
pub(super) fn sweep() -> Run {
    forget_the_sweep_window();
    let binary: PathBuf = crate::support_installed_name::installed_name("sweep");
    let started: Instant = Instant::now();
    // What: the handler's default invocation, built as the command the bounded wait takes.
    // Why:  the walk of every clone of the guest is the call this arm is about, so a walk that never answers must fail
    //  at the ceiling rather than hold the guest run.
    let mut command: Command = crate::support_installed_name::handler_command(binary.as_path());
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the sweep runs and answers within the arm's ceiling");
    return Run {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        ),
        elapsed: started.elapsed(),
    };
}

/// Run the built handler's `start-probe` mode,
/// which writes this boot's record.
fn start_probe() -> Run {
    let binary: PathBuf = crate::support_installed_name::installed_name("sweep");
    let started: Instant = Instant::now();
    // What: the probe mode of the same handler, built as the command the bounded wait takes.
    // Why:  the probe reads the guest's kernel and its pool, so an answer that never comes is ended by the ceiling.
    let mut command: Command = crate::support_installed_name::handler_command(binary.as_path());
    command
        .args(crate::support_installed_name::root_mode_words())
        .arg("start-probe");
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the probe mode runs and answers within the arm's ceiling");
    return Run {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        ),
        elapsed: started.elapsed(),
    };
}

/// The probe's record for this boot,
/// as the file it publishes holds it.
fn probe_record() -> String {
    return std::fs::read_to_string(Path::new(PROBE_RECORD_DIRECTORY).join("result"))
        .expect("the probe wrote its record");
}

/// One line of the probe's record,
/// or nothing when it holds none.
fn record_line<'a>(
    record: &'a str,
    key: &str,
) -> Option<&'a str> {
    let prefix: String = format!("{key} ");
    return record
        .lines()
        .find(|line| return line.starts_with(prefix.as_str()))
        .map(|line| return &line[prefix.len()..]);
}

/// The words a sweep's report begins its line about one clone with,
/// which are the words `CloneOutcome::line` prints before the dataset.
pub(super) const ANSWER_WORDS: &[&str] = &[
    "attached",
    "unmounted",
    "reattached",
    "refused",
    "nothing",
    "failed",
    "held",
];

/// Whether one printed line is the sweep's line about this dataset,
/// which the line names as a field of its own.
/// The dataset is the line's second field,
/// so a longer dataset holding this one as its prefix is another line's clone,
/// and a refusal whose message names this dataset is still a line about another clone.
pub(super) fn printed_line_about(
    line: &str,
    dataset: &str,
) -> bool {
    let mut fields = line.split(' ');
    let Some(word) = fields.next() else {
        return false;
    };
    return ANSWER_WORDS.contains(&word) && fields.next() == Some(dataset);
}

/// The line the sweep printed about one dataset,
/// or nothing when it printed none.
pub(super) fn line_about<'a>(
    said: &'a str,
    dataset: &str,
) -> Option<&'a str> {
    return said
        .lines()
        .find(|line| return printed_line_about(line, dataset));
}

/// What:
///  The lookup of one clone's line in what a sweep printed,
///  over the two shapes that fooled it in the guest:
///  a slot whose name is a prefix of a longer slot's,
///  and a refusal whose message names another clone.
/// Why:
///  The guest run of 2026-11-25 asked about `.../c64` and was answered with the line about `.../c643`,
///  because the name was matched as a substring of the longer one.
///  The printed line puts the dataset in a field of its own,
///  so a lookup that matches that field cannot confuse the two.
#[test]
fn a_clones_line_is_found_by_its_whole_name_and_never_by_a_longer_name_that_holds_it() {
    let base: &str = "git-policy-cli-store/step8-stale/monochromatic-git-worktree-clone-datasets";
    let asked: String = format!("{base}/c64");
    let longer: String = format!("{base}/c643");
    // The guest's own two lines, in the order the failing run printed them.
    let said: String = format!(
        "attached {longer} slot=c643 mount=525 at=/root/sweep-stale-checkout/.claude/worktrees/c643\nrefused {asked} slot=c64 step=flags: the mount's enforced flags changed\n"
    );
    let found: &str = line_about(said.as_str(), asked.as_str())
        .expect("the lookup finds the line about the clone it was asked about");
    assert!(
        found.starts_with("refused "),
        "the lookup answers with the line about {asked} rather than {longer}'s: {found}"
    );
    // The positive control: the lookup does find a line, so the assertion beside it is not satisfied by a lookup that finds nothing.
    let other: &str = line_about(said.as_str(), longer.as_str())
        .expect("the lookup finds the longer name's own line");
    assert!(
        other.starts_with("attached "),
        "the lookup answers with the line about {longer}: {other}"
    );
    // A refusal's message may name another clone, and a line about one clone is not a line about the clone its message names.
    let named_in_the_message: String = format!(
        "refused {base}/c640 slot=c640 step=clone-origin: the clone's origin is {asked}\nrefused {asked} slot=c64 step=flags: the mount's enforced flags changed\n"
    );
    let answered: &str = line_about(named_in_the_message.as_str(), asked.as_str())
        .expect("the lookup finds the line about the clone it was asked about");
    assert!(
        answered.contains(" slot=c64 "),
        "the lookup answers with the line whose own name field is {asked}: {answered}"
    );
}

/// Write the handler configuration the sweep reads.
/// A name this arm does not give is left out,
/// which is the file the design's fallback reads.
pub(super) fn write_configuration(
    checkout: &Path,
    parent: Option<&str>,
    checkout_dataset: Option<&str>,
) {
    let directory: &Path = Path::new(CONFIGURATION)
        .parent()
        .expect("the configuration has a folder");
    std::fs::create_dir_all(directory).expect("the configuration folder is made");
    let mut members: Vec<String> = vec![format!(r#""checkout": "{}""#, checkout.display())];
    if let Some(container) = parent {
        members.push(format!(r#""parent": "{container}""#));
    }
    if let Some(dataset) = checkout_dataset {
        members.push(format!(r#""checkoutDataset": "{dataset}""#));
    }
    let text: String = format!(
        r#"{{
  // written by plan step 8's guest arm
  "cloneMounts": {{ {} }}
}}
"#,
        members.join(", ")
    );
    std::fs::write(CONFIGURATION, text).expect("the configuration is written");
    std::fs::set_permissions(CONFIGURATION, std::fs::Permissions::from_mode(0o644))
        .expect("the configuration holds its mode");
}

/// What:
///  Write one whole configuration document the sweep reads.
/// Why:
///  The four shapes that name no checkout are documents of their own,
///  and a shape with no file is written by removing it.
fn write_document(text: &str) {
    let directory: &Path = Path::new(CONFIGURATION)
        .parent()
        .expect("the configuration has a folder");
    std::fs::create_dir_all(directory).expect("the configuration folder is made");
    std::fs::write(CONFIGURATION, text).expect("the configuration is written");
    std::fs::set_permissions(CONFIGURATION, std::fs::Permissions::from_mode(0o644))
        .expect("the configuration holds its mode");
}

/// Remove the handler configuration,
/// which is the shape the project's answer of 2026-11-22 is about.
fn remove_configuration() {
    let _removed: std::io::Result<()> = std::fs::remove_file(CONFIGURATION);
}

/// The dataset the design gives the checkout,
/// under the pool this guest made.
fn checkout_dataset_in(pool: &str) -> String {
    return format!("{pool}/step8/{CHECKOUT_LEAF}");
}

/// The container the design places beside it,
/// under the same pool.
fn container_in(pool: &str) -> String {
    return format!("{pool}/step8/{CONTAINER_LEAF}");
}

/// What:
///  Write the start probe's record for this boot as a passed one,
///  in the mode's own shape and with the live fingerprint.
/// Why:
///  The sweep compares the record's boot and its four fingerprint lines with the running machine,
///  so a hand-written record that named no kernel or module would be stale and
///  the arm would prove nothing about the sweep.
pub(super) fn write_passing_probe_record() {
    let live: ProbeFingerprint =
        ProbeFingerprint::read(&FingerprintPaths::live()).expect("the guest's fingerprint reads");
    std::fs::create_dir_all(PROBE_RECORD_DIRECTORY).expect("the probe record's folder is made");
    let text: String = format!(
        "{RECORD_VERSION}\nkind {RECORD_KIND}\nstate finished\nboot {}\nkernel {}\nmodule {}\nsrcversion {}\nbuild-id {}\nhandler {}\ntime 2026-11-22T00:00:00+00:00\nverdict passed\nverdict-step none\nskip-reason none\n",
        live.boot_id,
        live.kernel_release,
        live.module_version.as_deref().unwrap_or(ABSENT),
        live.module_srcversion.as_deref().unwrap_or(ABSENT),
        live.module_build_id.as_deref().unwrap_or(ABSENT),
        live.handler.as_deref().unwrap_or(ABSENT)
    );
    let record: PathBuf = Path::new(PROBE_RECORD_DIRECTORY).join("result");
    std::fs::write(record.as_path(), text).expect("the probe record is written");
    std::fs::set_permissions(record.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the probe record holds its mode");
    let _cleared: std::io::Result<()> = std::fs::remove_file(FIRST_ATTACH);
}

/// What:
///  Publish the parent record the setup run would have written,
///  and clear every slot record so one arm does not inherit another's.
/// Why:
///  Plan step 19 owns the setup run,
///  and this arm is the sweep's:
///  the parent record is its input,
///  and a slot record left by an earlier arm would refuse the clone this arm creates.
pub(super) fn prepare_the_store(checkout: &Path) {
    let _cleared: std::io::Result<()> = std::fs::remove_dir_all(STORE);
    std::fs::create_dir_all(STORE).expect("the store folder is made");
    std::fs::set_permissions(STORE, std::fs::Permissions::from_mode(0o755))
        .expect("the store folder is root's and readable");
    publish_the_parent_identity(checkout);
}

/// What:
///  Replace the store's parent record with one checkout's parent identity,
///  keeping every slot record.
/// Why:
///  The sweep compares the configured checkout's parent folder with the record,
///  and that record is published only where it is absent.
///  So an arm that runs against a checkout of its own takes the record away,
///  publishes that checkout's identity for its own runs,
///  and does the same again for the design checkout afterwards,
///  which leaves the slot records of the other arms in place.
fn publish_the_parent_identity(checkout: &Path) {
    let parent: PathBuf = checkout.join(".claude").join("worktrees");
    let identity: CloneFolderIdentity = CloneFolderIdentity::capture(
        &std::fs::File::open(parent.as_path()).expect("the parent folder opens"),
    )
    .expect("the parent identity reads");
    let _replaced: std::io::Result<()> =
        std::fs::remove_file(Path::new(STORE).join(PARENT_RECORD_NAME));
    publish_parent_identity_under_root_control(Path::new(STORE), &identity, &identity)
        .expect("the parent record is published");
}

/// What:
///  A slot folder Git registered,
///  holding the pointer this checkout's registration gives it.
/// Why:
///  The first observation reads the slot's `.git` and refuses a slot that holds no registration of this checkout,
///  so an empty folder is not a fixture the sweep mounts.
pub(super) fn make_the_slot(
    checkout: &Path,
    slot: &str,
) {
    let folder: PathBuf = checkout.join(".claude").join("worktrees").join(slot);
    std::fs::create_dir_all(folder.as_path()).expect("the slot folder is made");
    std::fs::set_permissions(folder.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the slot folder holds its mode");
    let pointer: String = format!(
        "gitdir: {}\n",
        checkout.join(".git").join("worktrees").join(slot).display()
    );
    std::fs::write(folder.join(".git"), pointer).expect("the slot's Git pointer is written");
}

/// What:
///  The design's layout in this guest:
///  a checkout dataset mounted at the configured path,
///  its shared propagation,
///  and a sibling container.
/// Why:
///  The origin rule is the checkout dataset's snapshot,
///  and the fallback finds the container beside the checkout dataset,
///  so the fixture is the design's layout rather than a folder on the guest's root.
pub(super) fn make_the_designs_layout(
    sbin: &str,
    pool: &str,
    checkout: &Path,
) -> (String, String) {
    let base: String = format!("{pool}/step8");
    return make_a_layout_under(sbin, base.as_str(), checkout);
}

/// What:
///  The design's checkout and container datasets below one base dataset the caller names.
/// Why:
///  The slot-contents case owns a base of its own,
///  so its checkout and container never stand in the main arm's way whichever order the two tests run in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { checkoutDataset, container } = makeALayoutUnder(sbin, `${pool}/step8-slot-files`, checkout);
/// ```
fn make_a_layout_under(
    sbin: &str,
    base: &str,
    checkout: &Path,
) -> (String, String) {
    // What: the checkout dataset's and container's full names below the base.
    // Why:  both are created now and returned to the test that clones from them.
    let checkout_dataset: String = format!("{base}/{CHECKOUT_LEAF}");
    let container: String = format!("{base}/{CONTAINER_LEAF}");
    zfs_ignored(sbin, &["destroy", "-r", "-f", base]);
    // The parent is made without the mountpoint, because `zfs create -p -o` applies its options to every parent it makes
    // and a second mount at the same path would hide the checkout.
    zfs_ok(sbin, &["create", "-p", "-o", "mountpoint=none", base]);
    // What: the `mountpoint` property value naming the checkout path the test mounts at.
    // Why:  the sweep's path checks open the checkout at this exact path, so the dataset mounts there.
    let mountpoint: String = format!("mountpoint={}", checkout.display());
    zfs_ok(
        sbin,
        &[
            "create",
            "-o",
            mountpoint.as_str(),
            checkout_dataset.as_str(),
        ],
    );
    // The route's boot unit leaves the checkout shared so an unmount at a slot reaches the copies other mount
    // namespaces hold; this arm sets it for the checkout alone.
    command_ok(
        "mount",
        &["--make-shared", checkout.display().to_string().as_str()],
    );
    zfs_ok(
        sbin,
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "setuid=off",
            "-o",
            "devices=off",
            container.as_str(),
        ],
    );
    std::fs::create_dir_all(checkout.join(".claude").join("worktrees").as_path())
        .expect("the checkout chain is made");
    // What: the two dataset names as one tuple, returned to the test that clones from them.
    // Why:  the checkout is the clone origin and the container is the clone parent the sweep scans.
    return (checkout_dataset, container);
}

/// What:
///  One clone of the checkout dataset's fresh snapshot at the slot,
///  asking for its mount,
///  which is the shape the design's add route makes.
/// Why:
///  The origin must be a snapshot of the checkout dataset under the add route's prefix,
///  so the fixture is that snapshot and this is the clone of it.
pub(super) fn clone_the_checkouts_snapshot(
    sbin: &str,
    checkout_dataset: &str,
    container: &str,
    slot: &str,
    snapshot_suffix: &str,
    intent: Option<&str>,
) -> String {
    let snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{snapshot_suffix}");
    zfs_ok(sbin, &["snapshot", snapshot.as_str()]);
    let clone: String = format!("{container}/{slot}");
    zfs_ok(sbin, &["clone", snapshot.as_str(), clone.as_str()]);
    if let Some(value) = intent {
        zfs_ok(
            sbin,
            &[
                "set",
                format!("{DESIRED_STATE}={value}").as_str(),
                clone.as_str(),
            ],
        );
    }
    return clone;
}

/// The mount request one clone carries.
pub(super) fn mount_request(nonce: &str) -> String {
    return format!("v1:{nonce}:mount");
}

/// What:
///  Every arm of plan step 8 in one run of the built handler:
///  the design's clone attached and its `done` receipt kept across a second sweep with the mount standing,
///  the pool's key unloaded and loaded,
///  the handler's refusals,
///  the descriptor unmount a rollback makes,
///  and the child bound the listing takes.
/// Why:
///  Each arm changes the guest's datasets,
///  so one arm owns them for the whole run and the driver's markers say which arm ran.
#[test]
fn the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch() {
    if !guest() {
        return;
    }
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
    let passphrase: String = std::env::var(PASSPHRASE_VARIABLE)
        .unwrap_or_else(|_error| return String::from(DEFAULT_PASSPHRASE));
    let (checkout_dataset, container): (String, String) =
        make_the_designs_layout(sbin.as_str(), pool.as_str(), checkout.as_path());
    make_the_slot(checkout.as_path(), SLOT);
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    let _device = ZfsDevice::open().expect("the guest permits the device");

    // The configuration names only the checkout, so the two dataset names come from the design's fallback.
    write_configuration(checkout.as_path(), None, None);
    let nonce: &str = NONCE;
    let clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        SLOT,
        nonce,
        Some(mount_request(nonce).as_str()),
    );
    let slot_folder: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);

    // Item 1 and H1: a clone of the checkout's snapshot, at the design's layout, is attached by one sweep run.
    let first: Run = sweep();
    assert_eq!(
        first.status,
        Some(0),
        "a sweep that reached the end exits successfully: {}",
        first.said
    );
    let attached: &str = line_about(first.said.as_str(), clone.as_str())
        .unwrap_or_else(|| panic!("the sweep printed no line about {clone}: {}", first.said));
    assert!(
        attached.starts_with("attached "),
        "item 1's designed clone is attached: {attached}"
    );
    println!("MEASUREMENT sweep-attach-ms={}", first.elapsed.as_millis());
    println!(
        "SWEEP attached item=1 slot={SLOT} origin=checkout-snapshot mount-row={}",
        mount_row(slot_folder.as_path()).unwrap_or_default()
    );
    let row: String =
        mount_row(slot_folder.as_path()).expect("the slot is a mount point after the attach");
    assert!(row.contains("nosuid"), "the mount carries nosuid: {row}");
    assert!(row.contains("nodev"), "the mount carries nodev: {row}");
    assert!(
        row.contains(&format!(" - zfs {clone} ")),
        "the mount's source is the clone: {row}"
    );
    let store: SlotIdentityStore =
        SlotIdentityStore::open_under_root_control(Path::new(STORE)).expect("the store opens");
    let recorded: CloneFolderIdentity = store
        .slot(SLOT)
        .expect("the sweep recorded the slot's first observation");
    let mounted_root: CloneFolderIdentity = CloneFolderIdentity::capture(
        &std::fs::File::open(slot_folder.as_path()).expect("the slot opens"),
    )
    .expect("the slot's identity reads");
    assert_ne!(
        recorded, mounted_root,
        "the record is the underlay the sweep observed before the attach"
    );
    let guid: String = zfs(
        sbin.as_str(),
        "zfs",
        &["get", "-H", "-o", "value", "guid", clone.as_str()],
        None,
    )
    .1
    .trim()
    .to_string();
    let receipt_path: String = format!("/run/git-worktree-clone-mount-results/{guid}");
    let receipt: String = std::fs::read_to_string(receipt_path.as_str())
        .expect("the sweep filed a receipt under the clone's GUID");
    assert!(
        receipt.contains("outcome done"),
        "the receipt says the mount was observed: {receipt}"
    );
    assert!(
        receipt.contains(nonce),
        "the receipt carries the request's nonce: {receipt}"
    );
    // The first attach's record: this boot's verified mount and the flags read back.
    let first_attach: String =
        std::fs::read_to_string(FIRST_ATTACH).expect("this boot's first attach is recorded");
    assert!(
        first_attach.contains("kind operation-outcome"),
        "{first_attach}"
    );
    assert!(
        first_attach.contains("outcome attached"),
        "the first attach records the mount: {first_attach}"
    );
    assert!(first_attach.contains(&format!("mount ")), "{first_attach}");
    assert!(
        first_attach.contains("flags rw"),
        "the first attach records the flags read back: {first_attach}"
    );
    assert!(
        first_attach.contains(&format!("slot {SLOT}")),
        "{first_attach}"
    );
    assert!(
        first_attach.contains(&format!("clone {clone}")),
        "{first_attach}"
    );
    assert!(
        first_attach.contains(&format!("guid {guid}")),
        "{first_attach}"
    );
    println!("SWEEP first-attach outcome=attached slot={SLOT}");

    // H2: the second sweep with the mount standing answers attached and keeps the done receipt.
    let before: String = std::fs::read_to_string(receipt_path.as_str()).expect("the receipt reads");
    let second: Run = sweep();
    let again: &str = line_about(second.said.as_str(), clone.as_str())
        .unwrap_or_else(|| panic!("the sweep printed no line about {clone}: {}", second.said));
    assert!(
        again.starts_with("attached "),
        "a clone that stays attached is still attached: {again}"
    );
    assert!(
        mount_row(slot_folder.as_path()).is_some(),
        "the sweep left the standing mount where it was"
    );
    let after: String = std::fs::read_to_string(receipt_path.as_str()).expect("the receipt reads");
    assert!(
        after.contains("outcome done"),
        "the done receipt is kept rather than replaced by a refusal: {after}"
    );
    assert!(
        after.contains(nonce),
        "the kept receipt carries the same nonce: {after}"
    );
    assert!(
        after.contains("mount-id"),
        "the kept receipt still names the mount: {after}"
    );
    assert!(
        before.contains("outcome done"),
        "the first receipt was a done one: {before}"
    );
    println!("SWEEP attached twice=1 slot={SLOT} standing=true");
    println!("SWEEP twice-swept receipt=done nonce={nonce}");

    // H3: a second mount request under a fresh nonce, written by the cancel command's own writer, is answered done from
    // the mount that stands, one mount is in the table, and the command's own wait and verification read that answer.
    let second_digits: &str = "ffeeddccbbaa99887766554433221100";
    let second_nonce: RequestNonce = RequestNonce::parse(second_digits).expect("a canonical nonce");
    let writer: CloneIntentWriter = CloneIntentWriter::open(&LiveGate, clone.as_str())
        .expect("the guest's module passes the compatibility gate");
    writer
        .request(&MountIntent { operation: MountOperation::Mount, nonce: second_nonce.clone() })
        .expect("a fresh mount request is written on a mounted clone, which is the case a cancellation writes");
    let row_before: String = mount_row(slot_folder.as_path())
        .expect("the clone's mount stands at its slot before the request");
    let third: Run = sweep();
    assert_eq!(
        third.status,
        Some(0),
        "the sweep answering a second request reaches the end: {}",
        third.said
    );
    let answered: &str = line_about(third.said.as_str(), clone.as_str())
        .unwrap_or_else(|| panic!("the sweep printed no line about {clone}: {}", third.said));
    assert!(
        answered.starts_with("attached "),
        "a second mount request for a clone at its slot is answered attached: {answered}"
    );
    let row_after: String =
        mount_row(slot_folder.as_path()).expect("the clone's mount still stands at its slot");
    assert_eq!(
        row_after, row_before,
        "no second mount replaced the one at the slot"
    );
    assert_eq!(
        rows_naming(clone.as_str()).len(),
        1,
        "the mount table shows one mount of the clone, not a second one beside it"
    );
    let command_folder: ReceiptsFolder = ReceiptsFolder::live();
    let carried: String = std::fs::read_to_string(BOOT_ID_PATH)
        .expect("the guest's boot identifier reads")
        .trim()
        .to_string();
    let request: MountRequest = MountRequest {
        dataset: DatasetGuid::parse(guid.as_str()).expect("the clone's GUID is canonical"),
        operation: MountOperation::Mount,
        nonce: second_nonce.clone(),
        boot: carried,
    };
    let answered_receipt: CloneMountReceipt = run_on_runtime(wait_for_answer(
        &command_folder,
        &request,
        Duration::from_secs(5),
    ))
    .expect("the command's wait runs")
    .expect("the second request's answer is filed");
    assert_eq!(
        answered_receipt.outcome,
        ReceiptOutcome::Done,
        "the second request is answered done"
    );
    assert_eq!(
        answered_receipt.nonce, second_nonce,
        "the answer carries the second request's nonce"
    );
    let expected: ExpectedMount = ExpectedMount {
        clone_guid: request.dataset,
        clone_dataset: clone.clone(),
        slot_path: slot_folder.clone(),
        nonce: second_nonce.clone(),
    };
    let proof = verify_the_mount_answer(&MountAnswer::of_receipt(&answered_receipt), &expected)
        .expect("the cancel command's own verification accepts the answer");
    assert_eq!(
        Some(proof.mount.mount_id),
        mount_id_of(&std::fs::File::open(slot_folder.as_path()).expect("the slot opens")).ok(),
        "the verified answer names the mount the kernel shows at the slot"
    );
    println!(
        "SWEEP second-request answered=done mounts=1 nonce={second_digits} mount={}",
        proof.mount.mount_id
    );

    unmount_at(slot_folder.as_path());
    assert!(
        !mounted(clone.as_str()),
        "the control's cleanup took the mount down"
    );
    // The clone keeps its request after the arm, so it is taken off before the later arms sweep this container.
    zfs_ok(sbin.as_str(), &["inherit", DESIRED_STATE, clone.as_str()]);
    let _slot_record_cleared: std::io::Result<()> =
        std::fs::remove_file(Path::new(STORE).join(SLOT));

    // The project's answer of 2026-11-22: a file that names no checkout still lets the sweep find the mounted checkout
    // dataset, the container beside it and the checkout path from that row. Each of the four shapes attaches the
    // designed clone on its own run.
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(nonce)).as_str(),
            clone.as_str(),
        ],
    );
    let shapes: [(&str, Option<String>); 4] = [
        ("no-file", None),
        ("empty-object", Some(String::from("{}"))),
        (
            "only-start-probe",
            Some(format!(
                r#"{{ "startProbe": {{ "dataset": "{pool}/nosnap/git-worktree-probe", "checkout": "{}" }} }}"#,
                checkout.display()
            )),
        ),
        (
            "dataset-names",
            Some(format!(
                r#"{{ "cloneMounts": {{ "parent": "{}", "checkoutDataset": "{}" }} }}"#,
                container_in(pool.as_str()),
                checkout_dataset_in(pool.as_str())
            )),
        ),
    ];
    for (shape, document) in shapes {
        match document {
            Some(text) => write_document(text.as_str()),
            None => remove_configuration(),
        }
        let shaped: Run = sweep();
        assert_eq!(
            shaped.status,
            Some(0),
            "the shape {shape} reached the end of a sweep: {}",
            shaped.said
        );
        let found: &str = line_about(shaped.said.as_str(), clone.as_str()).unwrap_or_else(|| {
            panic!(
                "the shape {shape} printed no line about {clone}: {}",
                shaped.said
            )
        });
        assert!(
            found.starts_with("attached "),
            "the shape {shape} attaches the designed clone: {found}"
        );
        assert!(
            mount_row(slot_folder.as_path()).is_some(),
            "the shape {shape} left the mount standing: {}",
            shaped.said
        );
        println!("SWEEP no-configuration shape={shape} attached slot={SLOT}");
        unmount_at(slot_folder.as_path());
        let _cleared: std::io::Result<()> = std::fs::remove_file(Path::new(STORE).join(SLOT));
    }
    zfs_ok(sbin.as_str(), &["inherit", DESIRED_STATE, clone.as_str()]);

    // The "several" that no account needs root for: a second pool that holds a dataset of the design's own leaf name.
    // The sweep refuses, names both instances, and attaches nothing.
    let second_pool: &str = "git-policy-cli-second";
    let second_image: &str = "/var/lib/git-policy-cli-second-pool.img";
    let second_path: &str = "/var/lib/second-checkout";
    command_ok("truncate", &["--size", "256M", second_image]);
    let created: (bool, String, String) = zfs(
        sbin.as_str(),
        "zpool",
        &[
            "create",
            "-f",
            "-O",
            "mountpoint=none",
            second_pool,
            second_image,
        ],
        None,
    );
    assert!(created.0, "the second pool is created: {}", created.2);
    let second_dataset: String = format!("{second_pool}/{CHECKOUT_LEAF}");
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            format!("mountpoint={second_path}").as_str(),
            second_dataset.as_str(),
        ],
    );
    remove_configuration();
    let several: Run = sweep();
    assert_eq!(
        several.status,
        Some(2),
        "two instances of the leaf name are a refusal: {}",
        several.said
    );
    for named in [checkout_dataset.as_str(), second_dataset.as_str()] {
        assert!(
            several.said.contains(named),
            "the refusal lists {named}: {}",
            several.said
        );
    }
    assert!(
        several.said.contains("will not choose between them"),
        "the refusal says it chose nothing: {}",
        several.said
    );
    assert!(
        several.said.contains(CHECKOUT_LEAF),
        "the refusal names the leaf it looked for: {}",
        several.said
    );
    assert!(
        mount_row(slot_folder.as_path()).is_none(),
        "a refusal attaches nothing: {}",
        several.said
    );
    assert!(
        !mounted(clone.as_str()),
        "a refusal mounts nothing: {}",
        several.said
    );
    println!("SWEEP no-configuration several=two-pools refused slot={SLOT} mounted=false");
    let removed: (bool, String, String) = zfs(
        sbin.as_str(),
        "zpool",
        &["destroy", "-f", second_pool],
        None,
    );
    assert!(removed.0, "the second pool is destroyed: {}", removed.2);
    let _image_removed: std::io::Result<()> = std::fs::remove_file(second_image);

    // Item 5: a checkout whose key is unloaded refuses at plan step 19's private-propagation step, and the same sweep
    // attaches the design's clone once the key is loaded and the checkout stands at its path again.
    //
    // The checkout dataset is encrypted, which is the shape a machine with an encrypted home really has, and a mounted
    // encrypted dataset's key cannot be unloaded (`zfs unload-key` answers "is busy"), so the state this arm builds is
    // the one such a machine is in before `zfs load-key`: the dataset stands, its key does not, and nothing is mounted
    // at the path. The propagation step admits a run only where the configured checkout dataset is mounted at the
    // configured path (`SPEC.md`, "The private-propagation step"), so nothing is admitted here and the run's first line
    // is the refusal.
    // The clone's key cannot be the unloaded one while the checkout's is loaded: a clone always takes its origin's
    // encryption root and ZFS refuses `zfs change-key` on a clone ("Keys cannot be changed on clones"), so the key
    // check is unreachable from this order of the shipped run and no fixture can reach it
    // (`doc/zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md`).
    let encrypted_base: String = format!("{pool}/step8-encrypted");
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", encrypted_base.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=none",
            encrypted_base.as_str(),
        ],
    );
    let encrypted_checkout_dataset: String = format!("{encrypted_base}/{CHECKOUT_LEAF}");
    let encrypted_checkout: PathBuf = PathBuf::from("/root/sweep-encrypted-checkout");
    std::fs::create_dir_all(encrypted_checkout.as_path())
        .expect("the encrypted checkout's path is made");
    let encrypted_mountpoint: String = format!("mountpoint={}", encrypted_checkout.display());
    // Two prompts answer the passphrase, one for it and one to confirm it, and the dataset mounts as it is made.
    let encrypted_created: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &[
            "create",
            "-o",
            encrypted_mountpoint.as_str(),
            "-o",
            "encryption=on",
            "-o",
            "keyformat=passphrase",
            "-o",
            "keylocation=prompt",
            encrypted_checkout_dataset.as_str(),
        ],
        Some(format!("{passphrase}\n{passphrase}\n").as_str()),
    );
    assert!(
        encrypted_created.0,
        "the encrypted checkout is created with its key loaded: {}",
        encrypted_created.2
    );
    // The checkout starts private, so this arm also covers the sweep's own first step, which makes it shared.
    command_ok(
        "mount",
        &[
            "--make-private",
            encrypted_checkout.display().to_string().as_str(),
        ],
    );
    let encrypted_container: String = format!("{encrypted_base}/{CONTAINER_LEAF}");
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "setuid=off",
            "-o",
            "devices=off",
            encrypted_container.as_str(),
        ],
    );
    std::fs::create_dir_all(
        encrypted_checkout
            .join(".claude")
            .join("worktrees")
            .as_path(),
    )
    .expect("the encrypted checkout's chain is made");
    make_the_slot(encrypted_checkout.as_path(), SLOT_TWO);
    let encrypted_nonce: &str = "00112233445566778899aabbccddee01";
    let encrypted_clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        encrypted_checkout_dataset.as_str(),
        encrypted_container.as_str(),
        SLOT_TWO,
        encrypted_nonce,
        Some(mount_request(encrypted_nonce).as_str()),
    );
    publish_the_parent_identity(encrypted_checkout.as_path());
    write_configuration(
        encrypted_checkout.as_path(),
        Some(encrypted_container.as_str()),
        Some(encrypted_checkout_dataset.as_str()),
    );
    // The key's own state, before anything is asked of the run: the dataset is not mounted, its key is unloaded, and a
    // mount of it is what the key refuses.
    zfs_ok(
        sbin.as_str(),
        &["unmount", encrypted_checkout_dataset.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &["unload-key", encrypted_checkout_dataset.as_str()],
    );
    let unloaded_key: String = zfs(
        sbin.as_str(),
        "zfs",
        &[
            "get",
            "-H",
            "-o",
            "value",
            "keystatus",
            encrypted_checkout_dataset.as_str(),
        ],
        None,
    )
    .1
    .trim()
    .to_string();
    assert_eq!(
        unloaded_key, "unavailable",
        "the checkout's key is the unloaded one"
    );
    let mount_without_the_key: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["mount", encrypted_checkout_dataset.as_str()],
        None,
    );
    assert!(
        !mount_without_the_key.0,
        "a dataset whose key is unloaded cannot stand at its path: {}",
        mount_without_the_key.2
    );
    let unloaded: Run = sweep();
    let refused: &str = unloaded
        .said
        .lines()
        .find(|line| return line.contains("checkout propagation: "))
        .unwrap_or_else(|| {
            panic!(
                "an unloaded key is refused at the propagation step: {}",
                unloaded.said
            )
        });
    assert!(
        refused.contains(" refused: ")
            && refused.contains(encrypted_checkout.display().to_string().as_str())
            && refused.contains("changed nothing under the checkout"),
        "the propagation refusal names the checkout it refused: {refused}"
    );
    assert_eq!(
        unloaded.status,
        Some(EXIT_REFUSED),
        "the run says it refused: {}",
        unloaded.said
    );
    assert!(
        line_about(unloaded.said.as_str(), encrypted_clone.as_str()).is_none(),
        "nothing was admitted, so the clone has no line: {}",
        unloaded.said
    );
    assert!(
        !mounted(encrypted_clone.as_str()),
        "an unloaded key attaches nothing: {}",
        unloaded.said
    );
    println!("SWEEP refusal item=5 step=checkout-propagation key=unloaded");
    // The key loads and the checkout stands again, and the same run attaches the clone: the clone draws its key from
    // the checkout, so the refusal above was the checkout's state and not the clone's own.
    let loaded_again: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["load-key", encrypted_checkout_dataset.as_str()],
        Some(format!("{passphrase}\n").as_str()),
    );
    assert!(loaded_again.0, "the key loads again: {}", loaded_again.2);
    zfs_ok(
        sbin.as_str(),
        &["mount", encrypted_checkout_dataset.as_str()],
    );
    command_ok(
        "mount",
        &[
            "--make-private",
            encrypted_checkout.display().to_string().as_str(),
        ],
    );
    let second_key: Run = sweep();
    let attached_again: &str = line_about(second_key.said.as_str(), encrypted_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {encrypted_clone}: {}",
                second_key.said
            )
        });
    assert!(
        attached_again.starts_with("attached "),
        "item 5's clone is attached after the key load: {attached_again}"
    );
    println!(
        "SWEEP attached item=5 slot={SLOT_TWO} mount-row={}",
        mount_row(
            encrypted_checkout
                .join(".claude")
                .join("worktrees")
                .join(SLOT_TWO)
                .as_path()
        )
        .unwrap_or_default()
    );
    unmount_at(
        encrypted_checkout
            .join(".claude")
            .join("worktrees")
            .join(SLOT_TWO)
            .as_path(),
    );
    assert!(!mounted(encrypted_clone.as_str()));
    // Item 5's own layout goes, and the design's checkout is the one the arms after this one run against.
    zfs_ok(
        sbin.as_str(),
        &["unmount", encrypted_checkout_dataset.as_str()],
    );
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", encrypted_base.as_str()],
    );
    std::fs::remove_dir_all(encrypted_checkout.as_path())
        .expect("item 5's own checkout path is removed");
    // The slot record of item 5's own clone goes with it below; the records of the arms before it stay.
    publish_the_parent_identity(checkout.as_path());
    let _second_record_cleared: std::io::Result<()> =
        std::fs::remove_file(Path::new(STORE).join(SLOT_TWO));

    // The handler's own refusals, on clones of the design's checkout snapshot in the plain container: a malformed
    // intent and an inherited one each authorize nothing.
    write_configuration(checkout.as_path(), None, None);
    let refusing_nonce: &str = "00112233445566778899aabbccddee03";
    let refusing_slot: &str = "six";
    make_the_slot(checkout.as_path(), refusing_slot);
    let refusing_clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        refusing_slot,
        refusing_nonce,
        None,
    );
    let malformed: String = String::from("v1:nothex:mount");
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={malformed}").as_str(),
            refusing_clone.as_str(),
        ],
    );
    let malformed_run: Run = sweep();
    let refused_malformed: &str = line_about(malformed_run.said.as_str(), refusing_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {refusing_clone}: {}",
                malformed_run.said
            )
        });
    assert!(
        refused_malformed.starts_with("refused ") && refused_malformed.contains("step=intent"),
        "a malformed intent is refused before any work: {refused_malformed}"
    );
    assert!(
        !mounted(refusing_clone.as_str()),
        "a malformed intent mounts nothing"
    );
    println!("SWEEP refusal item=2 step=intent");
    zfs_ok(
        sbin.as_str(),
        &["inherit", DESIRED_STATE, refusing_clone.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(refusing_nonce)).as_str(),
            container.as_str(),
        ],
    );
    let inherited_run: Run = sweep();
    let nothing: &str = line_about(inherited_run.said.as_str(), refusing_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {refusing_clone}: {}",
                inherited_run.said
            )
        });
    assert!(
        nothing.starts_with("nothing ") && nothing.contains("inherited"),
        "an inherited intent authorizes nothing: {nothing}"
    );
    println!("SWEEP nothing inherited=true");
    zfs_ok(
        sbin.as_str(),
        &["inherit", DESIRED_STATE, container.as_str()],
    );

    // A clone of the container's own snapshot is the shape H1 refused every designed clone as; it is not the add
    // route's origin, so it is refused as one.
    let nested_slot: &str = "three";
    make_the_slot(checkout.as_path(), nested_slot);
    zfs_ok(sbin.as_str(), &["snapshot", &format!("{container}@origin")]);
    let nested: String = format!("{container}/{nested_slot}");
    zfs_ok(
        sbin.as_str(),
        &["clone", &format!("{container}@origin"), nested.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(nonce)).as_str(),
            nested.as_str(),
        ],
    );
    let nested_run: Run = sweep();
    let refused_nested: &str = line_about(nested_run.said.as_str(), nested.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {nested}: {}",
                nested_run.said
            )
        });
    assert!(
        refused_nested.starts_with("refused ") && refused_nested.contains("step=clone-origin"),
        "a clone of the container's snapshot is refused: {refused_nested}"
    );
    assert!(
        !mounted(nested.as_str()),
        "a clone of the container's snapshot mounts nothing"
    );
    println!("SWEEP refusal item=2 step=clone-origin");

    // A clone of another checkout dataset's snapshot is another lineage.
    let foreign_checkout: String = format!("{pool}/step8-foreign/{CHECKOUT_LEAF}");
    zfs_ignored(
        sbin.as_str(),
        &[
            "destroy",
            "-r",
            "-f",
            format!("{pool}/step8-foreign").as_str(),
        ],
    );
    // The foreign checkout is a fixture and never mounted: a mounted dataset of the checkout's leaf name would be a
    // second instance for the arms after this one.
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=none",
            foreign_checkout.as_str(),
        ],
    );
    zfs_ignored(sbin.as_str(), &["unmount", foreign_checkout.as_str()]);
    let foreign_slot: &str = "four";
    make_the_slot(checkout.as_path(), foreign_slot);
    zfs_ok(
        sbin.as_str(),
        &[
            "snapshot",
            &format!("{foreign_checkout}@{ORIGIN_PREFIX}{nonce}"),
        ],
    );
    let foreign: String = format!("{container}/{foreign_slot}");
    zfs_ok(
        sbin.as_str(),
        &[
            "clone",
            &format!("{foreign_checkout}@{ORIGIN_PREFIX}{nonce}"),
            foreign.as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(nonce)).as_str(),
            foreign.as_str(),
        ],
    );
    let foreign_run: Run = sweep();
    let refused_foreign: &str = line_about(foreign_run.said.as_str(), foreign.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {foreign}: {}",
                foreign_run.said
            )
        });
    assert!(
        refused_foreign.starts_with("refused ") && refused_foreign.contains("step=clone-origin"),
        "a clone of another checkout dataset is refused: {refused_foreign}"
    );
    println!("SWEEP refusal item=2 step=clone-origin-foreign");

    // The pass's stoppage: root's file names another container and leaves out the checkout entries, the account makes its
    // clone inside that container and asks for its mount, and the route mounts it. The next sweep and the probe pass,
    // because a row inside the container this run uses is no instance of the checkout
    // (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`, "Four further answers on the look-up with no configuration
    // file", the first answer).
    // The probe needs its own dataset and its empty `ready` snapshot, which plan step 19's setup creates.
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", format!("{pool}/nosnap").as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            format!("{pool}/nosnap").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "com.sun:auto-snapshot=false",
            format!("{pool}/nosnap/git-worktree-probe").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "snapshot",
            format!("{pool}/nosnap/git-worktree-probe@ready").as_str(),
        ],
    );
    let named_container: String = format!("{pool}/account-clones");
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", named_container.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "setuid=off",
            "-o",
            "devices=off",
            named_container.as_str(),
        ],
    );
    // The design's own grants, as "Scoped delegation" names them: snapshot local to the checkout, clone/destroy/mount on
    // its descendants, create and mount on the container, destroy and userprop on its descendants.
    zfs_ok(
        sbin.as_str(),
        &[
            "allow",
            "-l",
            "-u",
            "ubuntu",
            "snapshot",
            checkout_dataset.as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "allow",
            "-d",
            "-u",
            "ubuntu",
            "clone,destroy,mount",
            checkout_dataset.as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "allow",
            "-l",
            "-u",
            "ubuntu",
            "create,mount",
            named_container.as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "allow",
            "-d",
            "-u",
            "ubuntu",
            "destroy,userprop",
            named_container.as_str(),
        ],
    );
    let as_account = |arguments: &[&str]| -> (bool, String, String) {
        let mut prefixed: Vec<String> = vec![
            String::from("-u"),
            String::from("ubuntu"),
            String::from("--"),
            format!("{sbin}/zfs"),
        ];
        prefixed.extend(arguments.iter().map(|one| return String::from(*one)));
        let borrowed: Vec<&str> = prefixed.iter().map(|one| return one.as_str()).collect();
        return zfs(sbin.as_str(), "runuser", borrowed.as_slice(), None);
    };
    let in_use_nonce: &str = "00112233445566778899aabbccddee04";
    let account_snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{in_use_nonce}");
    let snapshot_allowed: (bool, String, String) =
        as_account(&["snapshot", account_snapshot.as_str()]);
    assert!(
        snapshot_allowed.0,
        "the account may snapshot the checkout under the route's own origin prefix: {}",
        snapshot_allowed.2
    );
    let account_clone: String = format!("{named_container}/{CHECKOUT_LEAF}");
    let clone_allowed: (bool, String, String) =
        as_account(&["clone", account_snapshot.as_str(), account_clone.as_str()]);
    assert!(
        clone_allowed.0,
        "the account may clone into the container root's file names: {}",
        clone_allowed.2
    );
    let intent_written: (bool, String, String) = as_account(&[
        "set",
        format!("{DESIRED_STATE}={}", mount_request(in_use_nonce)).as_str(),
        account_clone.as_str(),
    ]);
    assert!(
        intent_written.0,
        "the account may write the mount request on its own clone: {}",
        intent_written.2
    );
    make_the_slot(checkout.as_path(), CHECKOUT_LEAF);
    write_document(&format!(
        r#"{{ "cloneMounts": {{ "parent": "{named_container}" }} }}"#
    ));
    let attached_account: Run = sweep();
    assert_eq!(
        attached_account.status,
        Some(0),
        "the sweep reaches its end with the account's clone in the named container: {}",
        attached_account.said
    );
    let account_line: &str = line_about(attached_account.said.as_str(), account_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {account_clone}: {}",
                attached_account.said
            )
        });
    assert!(
        account_line.starts_with("attached "),
        "the route mounts the clone the account asked for: {account_line}"
    );
    println!("STOPPAGE account-clone attached slot={CHECKOUT_LEAF} container={named_container}");
    let after_attach = mount_row(
        checkout
            .join(".claude")
            .join("worktrees")
            .join(CHECKOUT_LEAF)
            .as_path(),
    );
    assert!(
        after_attach.is_some(),
        "the account's clone stands at its slot: {}",
        attached_account.said
    );

    // The probe, with that row standing: it reads the same container key, so the clone is no second instance and the
    // record passes. This is the pass's B1 and B2 stopped.
    let probe_with_the_rule: Run = start_probe();
    let record: String = probe_record();
    assert_eq!(
        record_line(record.as_str(), "verdict"),
        Some("passed"),
        "the probe passes with the account's clone mounted: {}\n{}",
        record,
        probe_with_the_rule.said
    );
    assert_eq!(
        probe_with_the_rule.status,
        Some(0),
        "a probe that records a verdict exits successfully: {}",
        probe_with_the_rule.said
    );
    println!("STOPPAGE probe passed container={named_container}");

    // Without the key, the same table is several for the probe, and it prints every row it found with its path (the
    // project's second answer of 2026-11-22).
    remove_configuration();
    let probe_without_the_key: Run = start_probe();
    let several_record: String = probe_record();
    assert_eq!(
        record_line(several_record.as_str(), "verdict"),
        Some("blocked"),
        "the probe blocks on several without the key: {several_record}"
    );
    // The word sits on the checkout-root step's line; the record's own source-refusal field names the source step, which
    // fails for want of a checkout to take the pool from.
    assert!(
        several_record.lines().any(|line| return line
            .starts_with("step checkout-root not-exercised")
            && line.contains("reason several-mounted-checkouts")),
        "the probe's checkout-root step names several: {several_record}"
    );
    for named in [checkout_dataset.as_str(), account_clone.as_str()] {
        assert!(
            probe_without_the_key.said.contains(named),
            "the printed listing names {named} with its path: {}",
            probe_without_the_key.said
        );
    }
    println!("PROBE listing several names-every-row=true container={named_container}");

    // With nothing mounted under the leaf name, the probe prints the none listing.
    unmount_at(
        checkout
            .join(".claude")
            .join("worktrees")
            .join(CHECKOUT_LEAF)
            .as_path(),
    );
    zfs_ok(sbin.as_str(), &["unmount", checkout_dataset.as_str()]);
    let probe_with_nothing: Run = start_probe();
    let none_record: String = probe_record();
    assert_eq!(
        record_line(none_record.as_str(), "verdict"),
        Some("blocked"),
        "the probe blocks when nothing carries the leaf name: {none_record}"
    );
    assert!(
        none_record.lines().any(
            |line| return line.starts_with("step checkout-root not-exercised")
                && line.contains("reason no-mounted-checkout")
        ),
        "the probe's checkout-root step names none: {none_record}"
    );
    assert!(
        probe_with_nothing
            .said
            .contains("no row's source carried it")
            || probe_with_nothing
                .said
                .contains("is an instance of the checkout dataset"),
        "the printed listing says what the table held: {}",
        probe_with_nothing.said
    );
    println!("PROBE listing none names-what-was-found=true");
    let remounted: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["mount", checkout_dataset.as_str()],
        None,
    );
    assert!(
        remounted.0,
        "the checkout dataset is mounted again for the arms after this one: {}",
        remounted.2
    );
    // The route refuses a checkout whose mount is not shared, and the arms after this one read a slot before any sweep
    // could share it.
    command_ok(
        "mount",
        &["--make-shared", checkout.display().to_string().as_str()],
    );

    // The account's clone, its snapshot and the container go away, so no later arm meets a second leaf row.
    unmount_if_it_stands(
        checkout
            .join(".claude")
            .join("worktrees")
            .join(CHECKOUT_LEAF)
            .as_path(),
    );
    zfs_ok(
        sbin.as_str(),
        &["destroy", "-r", "-f", named_container.as_str()],
    );
    let _snapshot_gone: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["destroy", account_snapshot.as_str()],
        None,
    );
    let _in_use_record_cleared: std::io::Result<()> =
        std::fs::remove_file(Path::new(STORE).join(CHECKOUT_LEAF));
    let _in_use_slot_cleared: std::io::Result<()> = std::fs::remove_dir_all(
        checkout
            .join(".claude")
            .join("worktrees")
            .join(CHECKOUT_LEAF),
    );
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", format!("{pool}/nosnap").as_str()],
    );
    // This arm's probes wrote their own verdicts, the last of them `blocked`; the arms after this one need the passing
    // record the earlier arms handed in.
    write_passing_probe_record();
    println!("STOPPAGE cleanup done container={named_container}");

    // The descriptor unmount a rollback makes: the mount a held descriptor placed stands at the moved path while a
    // holder remains, the unmount answers EBUSY and takes nothing down, and the same call succeeds after the holder
    // leaves.
    let held_slot: &str = "five";
    make_the_slot(checkout.as_path(), held_slot);
    let rollback_clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        held_slot,
        "00112233445566778899aabbccddee02",
        None,
    );
    let store_handle: SlotIdentityStore =
        SlotIdentityStore::open_under_root_control(Path::new(STORE)).expect("the store opens");
    let _ = store_handle;
    let walk_request: HoldCloneSlotRequest<'_> = HoldCloneSlotRequest {
        checkout: checkout.as_path(),
        slot: held_slot,
        store: Path::new(STORE),
    };
    let held = observe_the_clone_slot_under_root_control(&walk_request)
        .expect("the fixture slot is held by descriptor");
    let worktrees_parent: PathBuf = checkout.join(".claude");
    let moved_parent: PathBuf = checkout.join(".claude-moved-by-probe");
    std::fs::rename(worktrees_parent.as_path(), moved_parent.as_path())
        .expect("the walk's parent is renamed under the held descriptors");
    let attached_mount = attach_the_clone(rollback_clone.as_str(), &held.target)
        .expect("the clone attaches through the held descriptor");
    let moved_slot: PathBuf = moved_parent.join("worktrees").join(held_slot);
    let canonical_slot: PathBuf = worktrees_parent.join("worktrees").join(held_slot);
    assert!(
        mount_row(moved_slot.as_path()).is_some(),
        "the mount landed at the moved path the descriptor names"
    );
    assert!(
        mount_row(canonical_slot.as_path()).is_none(),
        "no mount stands at the canonical slot"
    );
    // The shell replaces itself with the sleeper, so killing the holder kills the process whose working directory is
    // the mount; a shell that kept a sleeping child would leave that child holding the mount busy.
    // What: the holder, started in a group of its own and ended with this test thread however the arm ends.
    // Why:  a holder the arm's own signal never reached would keep the moved mount busy past the round that made it.
    let mut holder_command: Command = Command::new("sh");
    holder_command
        .arg("-c")
        .arg(format!("cd {} && exec sleep 60", moved_slot.display()));
    let mut holder: Child = spawn_owned(&mut holder_command).expect("the holder starts");
    std::thread::sleep(Duration::from_millis(250));
    let busy = unmount_through_descriptor(&held.target)
        .expect_err("a mount a holder stands in answers EBUSY");
    assert_eq!(
        busy.errno,
        libc::EBUSY,
        "the unmount answered the kernel's EBUSY: {busy:?}"
    );
    assert!(
        mount_row(moved_slot.as_path()).is_some(),
        "the busy unmount took nothing down"
    );
    println!(
        "SWEEP rollback unmount=EBUSY mount={} standing=true",
        attached_mount.mount_id
    );
    let _ = holder.kill();
    // What: `wait_within` reaps the holder this arm killed, and hands a holder the signal could not end to the crate's
    //  own reaper once the ceiling has passed.
    // Why:  `Child::wait` waits with no end, and the guest's own ZFS keeps a reference a lost holder's clone leaves.
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(holder, COMMAND_CEILING);
    std::thread::sleep(Duration::from_millis(250));
    unmount_through_descriptor(&held.target).expect("the same call succeeds after the holder left");
    assert!(
        mount_row(moved_slot.as_path()).is_none(),
        "the mount left the kernel"
    );
    println!(
        "SWEEP rollback unmount=ok mount={} standing=false",
        attached_mount.mount_id
    );
    std::fs::rename(moved_parent.as_path(), worktrees_parent.as_path())
        .expect("the parent folder is restored");

    // The child bound the listing takes: one sweep over more children than it visits stops at the bound and says so,
    // and the time it took is the number beside the constant.
    let bound_parent: String = format!("{pool}/step8-bound/clones");
    zfs_ignored(
        sbin.as_str(),
        &[
            "destroy",
            "-r",
            "-f",
            format!("{pool}/step8-bound").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            bound_parent.as_str(),
        ],
    );
    let children: usize =
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::MAXIMUM_CHILDREN + 1;
    let children_created: (bool, String, String) = zfs(
        sbin.as_str(),
        "sh",
        &["-c", format!("i=0; while [ $i -lt {children} ]; do zfs create {bound_parent}/c$i || exit 1; i=$((i+1)); done").as_str()],
        None,
    );
    assert!(
        children_created.0,
        "the bound's children are created: {}",
        children_created.2
    );
    write_configuration(
        checkout.as_path(),
        Some(bound_parent.as_str()),
        Some(checkout_dataset.as_str()),
    );
    let bounded: Run = sweep();
    assert_eq!(
        bounded.status,
        Some(0),
        "a listing that stopped is still a run that reached its end: {}",
        bounded.said
    );
    assert!(
        bounded.said.contains("The listing stopped:"),
        "the run says the listing stopped: {}",
        bounded.said
    );
    assert!(
        bounded.said.contains(&format!(
            "more than the {} children",
            git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::MAXIMUM_CHILDREN
        )),
        "the stop names the bound: {}",
        bounded.said
    );
    println!(
        "MEASUREMENT child-bound-listing-ms={} children={} bound={}",
        bounded.elapsed.as_millis(),
        children,
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::MAXIMUM_CHILDREN
    );
    println!("SWEEP bound stopped=true children={children}");

    // Two changes made while a sweep runs, at 1,024 mounted clones: a sweep is started, the last child's mount is changed
    // 400 ms later, and the line about that clone must be a refusal rather than an attached answer read from a table that
    // was copied before the change. The first change clears the mount's two enforced flags in place; the second replaces
    // the mount with another filesystem, which may take the old mount's number, and the third swaps the dataset under the
    // mount by renaming a mounted legacy dataset away and another clone into its name.
    let stale_count: usize = 1_024;
    let stale_base: String = format!("{pool}/step8-stale");
    zfs_ignored(sbin.as_str(), &["destroy", "-r", "-f", stale_base.as_str()]);
    zfs_ok(
        sbin.as_str(),
        &["create", "-p", "-o", "mountpoint=none", stale_base.as_str()],
    );
    let stale_checkout_dataset: String = format!("{stale_base}/{CHECKOUT_LEAF}");
    let stale_checkout: PathBuf = PathBuf::from("/root/sweep-stale-checkout");
    std::fs::create_dir_all(stale_checkout.as_path()).expect("the stale checkout path is made");
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            format!("mountpoint={}", stale_checkout.display()).as_str(),
            stale_checkout_dataset.as_str(),
        ],
    );
    command_ok(
        "mount",
        &[
            "--make-private",
            stale_checkout.display().to_string().as_str(),
        ],
    );
    let stale_container: String = format!("{stale_base}/{CONTAINER_LEAF}");
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "setuid=off",
            "-o",
            "devices=off",
            stale_container.as_str(),
        ],
    );
    std::fs::create_dir_all(stale_checkout.join(".claude").join("worktrees").as_path())
        .expect("the stale checkout chain is made");
    write_passing_probe_record();
    prepare_the_store(stale_checkout.as_path());
    let stale_nonce: &str = "00112233445566778899aabbccddee99";
    for index in 0..stale_count {
        let slot: String = format!("c{index}");
        make_the_slot(stale_checkout.as_path(), slot.as_str());
        let stale_suffix: String = format!("{stale_nonce}{index:04}");
        clone_the_checkouts_snapshot(
            sbin.as_str(),
            stale_checkout_dataset.as_str(),
            stale_container.as_str(),
            slot.as_str(),
            stale_suffix.as_str(),
            Some(mount_request(stale_nonce).as_str()),
        );
    }
    write_configuration(
        stale_checkout.as_path(),
        Some(stale_container.as_str()),
        Some(stale_checkout_dataset.as_str()),
    );
    let stale_cold: Run = sweep();
    assert_eq!(
        stale_cold.status,
        Some(0),
        "the stale arm's cold sweep exits successfully: {}",
        stale_cold.said
    );
    assert!(
        stale_cold
            .said
            .contains(&format!(": {stale_count} attached,")),
        "the stale arm's cold sweep attached every clone: {}",
        stale_cold.said
    );
    let stale_order: Run = sweep();
    let stale_last: &str = stale_order
        .said
        .lines()
        .filter(|line| return line.starts_with("attached "))
        .next_back()
        .expect("the steady sweep listed an attached clone");
    let stale_fields: Vec<&str> = stale_last.split(' ').collect();
    let stale_clone: String = String::from(stale_fields[1]);
    let stale_slot: String = String::from(stale_fields[2].trim_start_matches("slot="));
    let stale_slot_folder: PathBuf = stale_checkout
        .join(".claude")
        .join("worktrees")
        .join(stale_slot.as_str());
    let binary: PathBuf = crate::support_installed_name::installed_name("sweep");

    // The flags removed in place: the mount keeps its number, so only a fresh read sees the cleared flags.
    // What: the sweep under the change, started in a group of its own and ended with this test thread.
    // Why:  a sweep an arm's failed assertion never reached would walk the guest's pool past the run that made it.
    let mut running_command: Command =
        crate::support_installed_name::handler_command(binary.as_path());
    running_command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    forget_the_sweep_window();
    let running: Child = spawn_owned(&mut running_command).expect("the stale sweep starts");
    std::thread::sleep(Duration::from_millis(400));
    command_ok(
        "mount",
        &[
            "-o",
            "remount,bind,suid,dev",
            stale_slot_folder.display().to_string().as_str(),
        ],
    );
    let running_group: libc::pid_t = group_of(&running);
    let flags_output: Output = output_of_the_started_child(running, running_group);
    let flags_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(flags_output.stdout.as_slice()),
        String::from_utf8_lossy(flags_output.stderr.as_slice())
    );
    let flags_row: String = mount_row(stale_slot_folder.as_path()).unwrap_or_default();
    println!(
        "SWEEP stale-diag order-ms={} row-after-change=[{flags_row}]",
        stale_order.elapsed.as_millis()
    );
    let flags_line: &str = line_about(flags_said.as_str(), stale_clone.as_str())
        .unwrap_or("the sweep printed no line about the changed clone");
    assert!(
        flags_line.starts_with("refused "),
        "the flags removed in place are refused: {flags_line}"
    );
    println!("SWEEP stale flags-changed=refused slot={stale_slot}");
    command_ok(
        "mount",
        &[
            "-o",
            "remount,bind,nosuid,nodev",
            stale_slot_folder.display().to_string().as_str(),
        ],
    );

    // The mount replaced: the replacement may take the old mount's number, so a table keyed by that number would answer
    // with the mount that held it before. The kernel hands a freed number to the next mount most of the time but not
    // always, and a replacement under another number is no mount any earlier read described, so an attempt that is not
    // given the old number proves nothing and is tried again.
    let mut reused: bool = false;
    for attempt in 1..=5 {
        // This clone's mount stands at the slot before each attempt, because the attempt before may have had to take it down.
        let restored: Run = sweep();
        let restored_line: &str = line_about(restored.said.as_str(), stale_clone.as_str())
            .unwrap_or("the sweep printed no line about the clone");
        assert!(
            restored_line.starts_with("attached "),
            "attempt {attempt} starts from this clone's mount standing at the slot: {restored_line}"
        );
        let old_mount_id: String = mount_row(stale_slot_folder.as_path())
            .unwrap_or_default()
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_string();
        let mut replaced_command: Command =
            crate::support_installed_name::handler_command(binary.as_path());
        replaced_command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        forget_the_sweep_window();
        let replaced_running: Child =
            spawn_owned(&mut replaced_command).expect("the stale sweep starts");
        std::thread::sleep(Duration::from_millis(400));
        unmount_at(stale_slot_folder.as_path());
        command_ok(
            "mount",
            &[
                "-t",
                "tmpfs",
                "stale-bystander",
                stale_slot_folder.display().to_string().as_str(),
            ],
        );
        let new_mount_id: String = mount_row(stale_slot_folder.as_path())
            .unwrap_or_default()
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_string();
        let replaced_group: libc::pid_t = group_of(&replaced_running);
        let replaced_output: Output = output_of_the_started_child(replaced_running, replaced_group);
        let replaced_said: String = format!(
            "{}{}",
            String::from_utf8_lossy(replaced_output.stdout.as_slice()),
            String::from_utf8_lossy(replaced_output.stderr.as_slice())
        );
        let replaced_line: &str = line_about(replaced_said.as_str(), stale_clone.as_str())
            .unwrap_or("the sweep printed no line about the replaced clone");
        assert!(
            replaced_line.starts_with("refused "),
            "the mount replaced at attempt {attempt} is refused: {replaced_line}"
        );
        println!(
            "SWEEP stale replaced=refused slot={stale_slot} reused={} attempt={attempt}",
            old_mount_id == new_mount_id
        );
        // The replacement comes down whether or not it took the old number: the next attempt, and the swap arm after this
        // one, both start from this clone's own mount standing at the slot.
        unmount_at(stale_slot_folder.as_path());
        if old_mount_id == new_mount_id {
            reused = true;
            break;
        }
    }
    assert!(
        reused,
        "the kernel gave the replacement the old mount's number within five tries, which is the case this arm exists for"
    );

    // The dataset swapped under the mount: root renames a mounted legacy dataset away and another clone into its name, the
    // sequence of OpenZFS's own Example 1, which raises no mount event at all. The slot then holds the mount of the dataset
    // that was renamed away, and the source the kernel prints has moved. The replaced-mount attempt took the slot's mount
    // down, so a sweep first puts this clone's mount back: the swap is only a case while a mount stands there.
    let restored: Run = sweep();
    let restored_line: &str = line_about(restored.said.as_str(), stale_clone.as_str())
        .unwrap_or("the sweep printed no line about the clone");
    assert!(
        restored_line.starts_with("attached "),
        "the swap arm starts from this clone's mount standing at the slot: {restored_line}"
    );
    let mut swapped_command: Command =
        crate::support_installed_name::handler_command(binary.as_path());
    swapped_command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    forget_the_sweep_window();
    let swapped_running: Child = spawn_owned(&mut swapped_command).expect("the stale sweep starts");
    std::thread::sleep(Duration::from_millis(400));
    let moved_dataset: String = format!("{stale_container}/{stale_slot}-moved-away");
    let in_its_place: String = format!("{stale_container}/{stale_slot}-in-its-place");
    zfs_ok(
        sbin.as_str(),
        &["rename", stale_clone.as_str(), moved_dataset.as_str()],
    );
    let swap_suffix: String = format!("{stale_nonce}swap");
    let replacement: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        stale_checkout_dataset.as_str(),
        stale_container.as_str(),
        format!("{stale_slot}-in-its-place").as_str(),
        swap_suffix.as_str(),
        Some(mount_request(stale_nonce).as_str()),
    );
    zfs_ok(
        sbin.as_str(),
        &["rename", replacement.as_str(), stale_clone.as_str()],
    );
    let swapped_group: libc::pid_t = group_of(&swapped_running);
    let swapped_output: Output = output_of_the_started_child(swapped_running, swapped_group);
    let swapped_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(swapped_output.stdout.as_slice()),
        String::from_utf8_lossy(swapped_output.stderr.as_slice())
    );
    let swapped_line: &str = line_about(swapped_said.as_str(), stale_clone.as_str())
        .unwrap_or("the sweep printed no line about the swapped clone");
    assert!(
        swapped_line.starts_with("refused "),
        "the dataset swapped under the mount is refused: {swapped_line}"
    );
    let moved_row: String = mount_row(stale_slot_folder.as_path()).unwrap_or_default();
    assert!(
        moved_row.contains(moved_dataset.as_str()),
        "the slot still mounts the dataset that was renamed away: {moved_row}"
    );
    println!("SWEEP stale swapped=refused slot={stale_slot} source={moved_dataset}");
    // The clone's name now belongs to a dataset that is not mounted at the slot, so the clean-up renames the two datasets
    // back into the names they came with; the mount at the slot goes with the dataset the slot still mounts.
    unmount_at(stale_slot_folder.as_path());
    let _renamed_back: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["rename", stale_clone.as_str(), in_its_place.as_str()],
        None,
    );
    let _mounted_away_back: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["rename", moved_dataset.as_str(), stale_clone.as_str()],
        None,
    );
    // This layout's checkout is a second mounted instance of the checkout's leaf name, and the arms after this one, and
    // this arm on a later run, need exactly one: the foreign-origin fixture is kept unmounted for the same reason, so the
    // whole stale layout goes once the three changes it made have been read.
    zfs_ignored(sbin.as_str(), &["destroy", "-r", "-f", stale_base.as_str()]);
    assert!(
        !mounted(stale_checkout_dataset.as_str()),
        "the stale arm takes its own checkout down"
    );

    // What the route's own dataset-stats request says about `snapdir`, which the documents once said it could not
    // report (the second pass's finding B1). Three states: a value set locally, a value inherited from the parent, and
    // the default nobody set.
    let snapdir_parent: String = format!("{pool}/step8-snapdir");
    zfs_ignored(
        sbin.as_str(),
        &["destroy", "-r", "-f", snapdir_parent.as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "snapdir=disabled",
            snapdir_parent.as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            format!("{snapdir_parent}/local-visible").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            "snapdir=visible",
            format!("{snapdir_parent}/local-visible").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            format!("{snapdir_parent}/inherited-disabled").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "create",
            "-p",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            format!("{pool}/step8-snapdir-default").as_str(),
        ],
    );
    let reader: ZfsDatasetReader = ZfsDatasetReader::open().expect("the guest permits the device");
    let read = |dataset: &str| -> PropertyValue {
        let identity = reader
            .identity(dataset)
            .unwrap_or_else(|failure| panic!("the reader answers for {dataset}: {}", failure.said));
        return value_of(&identity.properties, "snapdir");
    };
    let locally_set: PropertyValue = read(format!("{snapdir_parent}/local-visible").as_str());
    let inherited: PropertyValue = read(format!("{snapdir_parent}/inherited-disabled").as_str());
    let default: PropertyValue = read(format!("{pool}/step8-snapdir-default").as_str());
    assert_eq!(
        locally_set,
        PropertyValue::Number(1),
        "a locally set snapdir is carried as its number: {locally_set:?}"
    );
    assert_eq!(
        inherited,
        PropertyValue::Number(2),
        "an inherited snapdir is carried as its number: {inherited:?}"
    );
    assert_eq!(
        default,
        PropertyValue::Absent,
        "the default is the one state the reply leaves out: {default:?}"
    );
    println!("SNAPDIR-REPLY local-visible=1 inherited-disabled=2 default=absent");
    println!("SWEEP done pool={pool} layout=design slot={SLOT}");
}

/// What:
///  A slot folder holding a person's file is refused on a real pool,
///  with and without a slot record,
///  and the sweep mounts neither the clone nor anything else over that file.
/// Why:
///  The branch accepts only an empty slot folder or the one expected `.git` pointer,
///  so a clone is never mounted over what a person wrote there;
///  a refused request files its receipt with the `slot-entries` step,
///  and the file stays exactly as it was.
///  The recorded slot first attaches on a clean folder as the positive control,
///  so the refusal is the file and not a broken clone or request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(slot, 'person-notes.txt'), bytes);
/// assert(sweep().refuses(clone, 'slot-entries'));
/// assert(!mounted(clone) && readFile(join(slot, 'person-notes.txt')) === bytes);
/// ```
#[test]
fn a_slot_folder_holding_files_is_refused_and_left_uncovered() {
    if !guest() {
        return;
    }
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    // What: this case's checkout path, separate from the main arm's `/root/sweep-checkout`.
    // Why:  both tests drive one guest's configuration and store, and separate paths let either run first.
    let checkout: PathBuf = PathBuf::from("/root/sweep-slot-files-checkout");
    let base: String = format!("{pool}/step8-slot-files");
    let _stale_checkout_removed: std::io::Result<()> = std::fs::remove_dir_all(checkout.as_path());
    let (checkout_dataset, container): (String, String) =
        make_a_layout_under(sbin.as_str(), base.as_str(), checkout.as_path());
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    write_configuration(
        checkout.as_path(),
        Some(container.as_str()),
        Some(checkout_dataset.as_str()),
    );

    // The unrecorded slot: the folder holds the expected pointer and a person's file, and the first observation
    // must refuse before anything is recorded or mounted.
    make_the_slot(checkout.as_path(), SLOT_WITH_NOTES);
    // What: the folder and the file that stands in it.
    // Why:  the walk lists this folder and the assertion reads the same two paths after the sweep.
    let notes_folder: PathBuf = checkout
        .join(".claude")
        .join("worktrees")
        .join(SLOT_WITH_NOTES);
    let notes_entry: PathBuf = notes_folder.join(SLOT_NOTES_FILE);
    std::fs::write(notes_entry.as_path(), SLOT_NOTES_BYTES)
        .expect("the person's notes stand in the slot folder");
    let notes_clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        SLOT_WITH_NOTES,
        SLOT_NOTES_NONCE,
        Some(mount_request(SLOT_NOTES_NONCE).as_str()),
    );
    let refused_notes: Run = sweep();
    assert_eq!(
        refused_notes.status,
        Some(0),
        "a sweep that refused one slot still reaches its end: {}",
        refused_notes.said
    );
    let notes_line: &str = line_about(refused_notes.said.as_str(), notes_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {notes_clone}: {}",
                refused_notes.said
            )
        });
    assert!(
        notes_line.starts_with("refused ")
            && notes_line.contains(&format!("slot={SLOT_WITH_NOTES}")),
        "the unrecorded slot's clone is refused under its own slot: {notes_line}"
    );
    assert!(
        notes_line.contains("step=slot-entries"),
        "the refusal names the slot-entries step: {notes_line}"
    );
    assert!(
        notes_line.contains(SLOT_NOTES_FILE) && notes_line.contains("Ways forward"),
        "the refusal names the person's entry and the way forward: {notes_line}"
    );
    assert!(
        mount_row(notes_folder.as_path()).is_none(),
        "no mount covers the unrecorded slot folder: {}",
        refused_notes.said
    );
    assert!(
        !mounted(notes_clone.as_str()),
        "the unrecorded slot's clone is not mounted: {}",
        refused_notes.said
    );
    assert_eq!(
        std::fs::read(notes_entry.as_path()).expect("the person's notes read after the sweep"),
        SLOT_NOTES_BYTES,
        "the file in the unrecorded slot stays exactly as it was written"
    );
    let notes_guid: String = zfs(
        sbin.as_str(),
        "zfs",
        &["get", "-H", "-o", "value", "guid", notes_clone.as_str()],
        None,
    )
    .1
    .trim()
    .to_string();
    let notes_receipt_path: String = format!("/run/git-worktree-clone-mount-results/{notes_guid}");
    let notes_receipt: String = std::fs::read_to_string(notes_receipt_path.as_str())
        .expect("the refused slot files its receipt");
    assert!(
        notes_receipt.contains("outcome refused")
            && notes_receipt.contains(&format!("nonce {SLOT_NOTES_NONCE}"))
            && notes_receipt.contains("failed-step slot-entries")
            && notes_receipt.contains(SLOT_NOTES_FILE),
        "the receipt answers the request as refused at slot-entries and names the entry: {notes_receipt}"
    );
    println!(
        "SWEEP slot-files refused slot={SLOT_WITH_NOTES} recorded=false mounted=false entry={SLOT_NOTES_FILE}"
    );

    // The recorded slot: the same clone attaches on the clean folder, so the record exists and the feature is not
    // cold; then its mount leaves, a person's file stands in the folder, and a fresh request is refused over it.
    make_the_slot(checkout.as_path(), SLOT_RECORDED_NOTES);
    let recorded_folder: PathBuf = checkout
        .join(".claude")
        .join("worktrees")
        .join(SLOT_RECORDED_NOTES);
    let recorded_clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        SLOT_RECORDED_NOTES,
        SLOT_RECORDED_NONCE,
        Some(mount_request(SLOT_RECORDED_NONCE).as_str()),
    );
    let first_attached: Run = sweep();
    assert_eq!(
        first_attached.status,
        Some(0),
        "the positive control's clean slot attaches and reaches the end: {}",
        first_attached.said
    );
    let attached_line: &str = line_about(first_attached.said.as_str(), recorded_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {recorded_clone}: {}",
                first_attached.said
            )
        });
    assert!(
        attached_line.starts_with("attached "),
        "the clean recorded slot attaches its clone: {attached_line}"
    );
    assert!(
        mount_row(recorded_folder.as_path()).is_some(),
        "the clean recorded slot stands as a mount after the attach: {}",
        first_attached.said
    );
    let store: SlotIdentityStore =
        SlotIdentityStore::open_under_root_control(Path::new(STORE)).expect("the store opens");
    store
        .slot(SLOT_RECORDED_NOTES)
        .expect("the clean attach published the slot's record");
    unmount_at(recorded_folder.as_path());
    assert!(
        !mounted(recorded_clone.as_str()),
        "the positive control's mount left before the notes stand"
    );
    // What: the file that stands in the recorded slot folder.
    // Why:  the second request must be refused without this file being mounted over or changed.
    let recorded_entry: PathBuf = recorded_folder.join(SLOT_RECORDED_FILE);
    std::fs::write(recorded_entry.as_path(), SLOT_RECORDED_BYTES)
        .expect("the person's notes stand in the recorded slot folder");
    zfs_ok(
        sbin.as_str(),
        &[
            "set",
            format!(
                "{DESIRED_STATE}={}",
                mount_request(SLOT_RECORDED_SECOND_NONCE)
            )
            .as_str(),
            recorded_clone.as_str(),
        ],
    );
    let refused_recorded: Run = sweep();
    assert_eq!(
        refused_recorded.status,
        Some(0),
        "the recorded slot's refusal still reaches the end of the sweep: {}",
        refused_recorded.said
    );
    let recorded_line: &str = line_about(refused_recorded.said.as_str(), recorded_clone.as_str())
        .unwrap_or_else(|| {
            panic!(
                "the sweep printed no line about {recorded_clone}: {}",
                refused_recorded.said
            )
        });
    assert!(
        recorded_line.starts_with("refused ")
            && recorded_line.contains(&format!("slot={SLOT_RECORDED_NOTES}")),
        "the recorded slot's clone is refused under its own slot: {recorded_line}"
    );
    assert!(
        recorded_line.contains("step=slot-entries"),
        "the recorded slot's refusal names the slot-entries step: {recorded_line}"
    );
    assert!(
        recorded_line.contains(SLOT_RECORDED_FILE) && recorded_line.contains("Ways forward"),
        "the recorded slot's refusal names the person's entry and the way forward: {recorded_line}"
    );
    assert!(
        mount_row(recorded_folder.as_path()).is_none(),
        "no mount covers the recorded slot folder: {}",
        refused_recorded.said
    );
    assert!(
        !mounted(recorded_clone.as_str()),
        "the recorded slot's clone is not mounted a second time: {}",
        refused_recorded.said
    );
    assert_eq!(
        std::fs::read(recorded_entry.as_path()).expect("the person's notes read after the sweep"),
        SLOT_RECORDED_BYTES,
        "the file in the recorded slot stays exactly as it was written"
    );
    let recorded_guid: String = zfs(
        sbin.as_str(),
        "zfs",
        &["get", "-H", "-o", "value", "guid", recorded_clone.as_str()],
        None,
    )
    .1
    .trim()
    .to_string();
    let recorded_receipt_path: String =
        format!("/run/git-worktree-clone-mount-results/{recorded_guid}");
    let recorded_receipt: String = std::fs::read_to_string(recorded_receipt_path.as_str())
        .expect("the refused recorded slot files its receipt");
    assert!(
        recorded_receipt.contains("outcome refused")
            && recorded_receipt.contains(&format!("nonce {SLOT_RECORDED_SECOND_NONCE}"))
            && recorded_receipt.contains("failed-step slot-entries")
            && recorded_receipt.contains(SLOT_RECORDED_FILE),
        "the receipt answers the second request as refused at slot-entries and names the entry: {recorded_receipt}"
    );
    println!(
        "SWEEP slot-files refused slot={SLOT_RECORDED_NOTES} recorded=true mounted=false entry={SLOT_RECORDED_FILE}"
    );

    // The case's own layout and checkout path go, so a later run in the same guest starts from nothing.
    unmount_if_it_stands(notes_folder.as_path());
    unmount_if_it_stands(recorded_folder.as_path());
    zfs_ignored(sbin.as_str(), &["unmount", checkout_dataset.as_str()]);
    zfs_ignored(sbin.as_str(), &["destroy", "-r", "-f", base.as_str()]);
    let _checkout_removed: std::io::Result<()> = std::fs::remove_dir_all(checkout.as_path());
    remove_configuration();
}

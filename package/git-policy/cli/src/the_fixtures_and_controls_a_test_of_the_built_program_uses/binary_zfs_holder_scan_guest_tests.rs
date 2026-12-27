//! What:
//!  Plan step 9's holder-scan arms in the throwaway guest:
//!  the built handler's scan of a clone the built sweep attached,
//!  a second mount namespace holding the clone,
//!  a confined consumer holding a bind of it,
//!  task churn while the scan runs,
//!  a pinned namespace with no live member,
//!  a task with a divergent process root,
//!  and how one scan's cost grows with the number of live tasks.
//! Why:
//!  The scan reads every task's mount namespace and reports holders,
//!  so no control on a person's machine may run it against that machine's processes:
//!  these arms run only where `CLI_GIT_ZFS_SCAN_GUEST` names a disposable guest
//!  (`package/git-policy/cli/e2e/mount-git-worktree-clone-datasets-guest.ts`,
//!  on OpenZFS 2.4.4 in an `mvm` Ubuntu guest),
//!  and they print `SKIP` everywhere else,
//!  which is why the arm carries no `#[ignore]`:
//!  a harness that skips an ignored test would run it nowhere,
//!  so a run that did nothing says so.
//!  The fixture is the design's own layout and the clone is attached by the built sweep,
//!  because the scan's question is about real mounts
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dataset and path layout",
//!  "Mounts held by other namespaces";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 9,
//!  "VM measurements").
//!  Task churn and the processes that hold the clone run inside this guest only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await sweep(); const scan = await holderScan(clone);
//! await unshareHolder(clone); expect(scan.holderNamespaces).toBe(1);
//! ```

use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::{
    HolderScan,
    HolderScanRequest,
    parse_holder_scan,
    scan_holders,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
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
use git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    publish_parent_identity_under_root_control,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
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
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_GUEST";

/// The pool the driver prepared.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_POOL";

/// The OpenZFS userspace the guest's commands need.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_SBIN";

/// The checkout the sweep walks.
const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_CHECKOUT";

/// The folder the detached-mount arm mounts its own clone at before it detaches it.
const DETACHED_FOLDER: &str = "/srv/holder-scan-detached";

/// The clone the detached-mount arm may destroy,
/// which is not the one the other arms read.
const DETACHED_SLOT: &str = "detached";

/// The checkout dataset's leaf name the design gives it.
const CHECKOUT_LEAF: &str = "monochromatic-git-checkout";

/// The container's leaf name the design gives it.
const CONTAINER_LEAF: &str = "monochromatic-git-worktree-clone-datasets";

/// The slot the clone attaches at.
const SLOT: &str = "one";

/// The prefix the add route gives its origin snapshots.
const ORIGIN_PREFIX: &str = "git-worktree-clone-origin-";

/// The nonce the arm's mount request carries.
const NONCE: &str = "00112233445566778899aabbccddeeff";

/// The handler configuration the sweep and the scan read.
const CONFIGURATION: &str = "/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc";

/// The start probe's record directory inside the guest.
const PROBE_RECORD_DIRECTORY: &str = "/run/git-worktree-clone-mount-probe";

/// The first attach's record,
/// which the sweep writes and this arm clears.
const FIRST_ATTACH: &str = "/run/git-worktree-clone-mount-probe/first-attach";

/// The desired-state property.
const DESIRED_STATE: &str = "org.monochromatic:git-worktree-clone-mount-desired-state";

/// The store the sweep records into.
const STORE: &str = "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities";

/// The folder a holder's own mount namespace attaches the clone at.
const HOLDER_FOLDER: &str = "/mnt/holder-scan-holder";

/// The folder a confined consumer binds the clone's root at.
const CONFINED_FOLDER: &str = "/mnt/holder-scan-confined";

/// How many live tasks the large half of the timing arm adds.
const CHURN_TASKS: usize = 200;

/// How many scans the churn arm runs.
const CHURN_SCANS: usize = 20;

/// How long one child that holds the clone stays alive,
/// which outlives every arm here.
const HOLDER_SECONDS: u64 = 900;

/// What:
///  `COMMAND_CEILING` is how long one program this file starts may take before the arm ends it.
/// Why:
///  every wait of this file has a bound of its own,
///  and the scan of a guest with two hundred live tasks,
///  or a `zfs` a busy dataset holds answering,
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_CEILING = supervisorLimits.SHARED.backstop; // 600_000 ms
/// ```
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// Whether this run is inside the guest,
/// or a skip line on every other machine.
fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP clone_holder_scan::holder_scan_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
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
fn required(variable: &str) -> String {
    return std::env::var(variable).unwrap_or_else(|_error| {
        panic!("{variable} is unset inside the guest, so this arm has no fixture to run against")
    });
}

/// Run one `zfs` or `zpool` command as root,
/// returning its status and both streams.
fn zfs(
    sbin: &str,
    program: &str,
    arguments: &[&str],
) -> (bool, String, String) {
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    // What: one pool command of the guest, built as the command the bounded wait takes.
    // Why:  a dataset a holder keeps busy can make `zfs` wait in the kernel, and the arm's ceiling is what ends it.
    let mut command: Command = Command::new(program);
    command.args(arguments).env("PATH", path).env(
        "LD_LIBRARY_PATH",
        format!("{}/lib", sbin.trim_end_matches("/sbin")),
    );
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .unwrap_or_else(|error| panic!("{program} {arguments:?} could not run: {error}"));
    return (
        output.status.success(),
        String::from_utf8_lossy(output.stdout.as_slice()).to_string(),
        String::from_utf8_lossy(output.stderr.as_slice()).to_string(),
    );
}

/// One `zfs` command the arm requires to succeed.
fn zfs_ok(
    sbin: &str,
    arguments: &[&str],
) {
    let (ok, _out, error): (bool, String, String) = zfs(sbin, "zfs", arguments);
    assert!(ok, "zfs {arguments:?} was refused: {error}");
}

/// One `zfs` command whose failure the arm expects.
fn zfs_ignored(
    sbin: &str,
    arguments: &[&str],
) {
    let (_ok, _out, _error): (bool, String, String) = zfs(sbin, "zfs", arguments);
}

/// Run one program and require it succeeded.
fn command_ok(
    program: &str,
    arguments: &[&str],
) {
    // What: one program of the guest, built as the command the bounded wait takes.
    // Why:  `Command::status` waits with no end, and a `mount` or `kill` that never answers would hold the guest run.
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

/// The mount's own row for one folder,
/// or nothing when no mount stands there.
fn mount_row(folder: &Path) -> Option<String> {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    let wanted: String = folder.display().to_string();
    return table
        .lines()
        .find(|line| return line.split(' ').nth(4) == Some(wanted.as_str()))
        .map(|line| return String::from(line));
}

/// Take one mount down by its path,
/// which is this arm's own cleanup and never the route's unmount.
fn unmount_at(folder: &Path) {
    // What: the cleanup's own `umount`, built as the command the bounded wait takes.
    // Why:  a `umount` the kernel holds answering would hold the guest run, and the arm's ceiling ends it.
    let mut command: Command = Command::new("umount");
    command.arg(folder);
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the cleanup unmount runs and answers within the arm's ceiling");
    assert!(
        output.status.success(),
        "the control's own cleanup could not unmount {}: {}",
        folder.display(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Whether any mount in this process's table names the dataset as its source.
fn mounted(dataset: &str) -> bool {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    return table
        .lines()
        .any(|line| return line.contains(&format!(" - zfs {dataset} ")));
}

/// Write the handler configuration the sweep reads.
fn write_configuration(checkout: &Path) {
    let directory: &Path = Path::new(CONFIGURATION)
        .parent()
        .expect("the configuration has a folder");
    std::fs::create_dir_all(directory).expect("the configuration folder is made");
    let text: String = format!(
        "{{\n  // written by plan step 9's holder-scan arm\n  \"cloneMounts\": {{ \"checkout\": \"{}\" }}\n}}\n",
        checkout.display()
    );
    std::fs::write(CONFIGURATION, text).expect("the configuration is written");
    std::fs::set_permissions(CONFIGURATION, std::fs::Permissions::from_mode(0o644))
        .expect("the configuration holds its mode");
}

/// Write the start probe's record for this boot as a passed one,
/// in the mode's own shape and with the live fingerprint.
fn write_passing_probe_record() {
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

/// Publish the parent record the setup run would have written,
/// and clear every slot record so this arm starts from no record.
fn prepare_the_store(checkout: &Path) {
    let _cleared: std::io::Result<()> = std::fs::remove_dir_all(STORE);
    std::fs::create_dir_all(STORE).expect("the store folder is made");
    std::fs::set_permissions(STORE, std::fs::Permissions::from_mode(0o755))
        .expect("the store folder is root's and readable");
    let parent: PathBuf = checkout.join(".claude").join("worktrees");
    let identity: CloneFolderIdentity = CloneFolderIdentity::capture(
        &std::fs::File::open(parent.as_path()).expect("the parent folder opens"),
    )
    .expect("the parent identity reads");
    publish_parent_identity_under_root_control(Path::new(STORE), &identity, &identity)
        .expect("the parent record is published");
}

/// A slot folder Git registered,
/// holding the pointer this checkout's registration gives it.
fn make_the_slot(checkout: &Path) {
    let folder: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);
    std::fs::create_dir_all(folder.as_path()).expect("the slot folder is made");
    std::fs::set_permissions(folder.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the slot folder holds its mode");
    let pointer: String = format!(
        "gitdir: {}\n",
        checkout.join(".git").join("worktrees").join(SLOT).display()
    );
    std::fs::write(folder.join(".git"), pointer).expect("the slot's Git pointer is written");
}

/// The design's layout in this guest:
/// a checkout dataset mounted at the configured path,
/// its private propagation,
/// and a sibling container.
fn make_the_designs_layout(
    sbin: &str,
    pool: &str,
    checkout: &Path,
) -> (String, String) {
    let base: String = format!("{pool}/step9");
    let checkout_dataset: String = format!("{base}/{CHECKOUT_LEAF}");
    let container: String = format!("{base}/{CONTAINER_LEAF}");
    zfs_ignored(sbin, &["destroy", "-r", "-f", base.as_str()]);
    zfs_ok(
        sbin,
        &["create", "-p", "-o", "mountpoint=none", base.as_str()],
    );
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
    command_ok(
        "mount",
        &["--make-private", checkout.display().to_string().as_str()],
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
    return (checkout_dataset, container);
}

/// One clone of the checkout dataset's fresh snapshot at the slot,
/// asking for its mount,
/// which is the shape the design's add route makes.
fn clone_the_checkouts_snapshot(
    sbin: &str,
    checkout_dataset: &str,
    container: &str,
    slot: &str,
) -> String {
    let snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{NONCE}");
    zfs_ok(sbin, &["snapshot", snapshot.as_str()]);
    let clone: String = format!("{container}/{slot}");
    zfs_ok(sbin, &["clone", snapshot.as_str(), clone.as_str()]);
    zfs_ok(
        sbin,
        &[
            "set",
            format!("{DESIRED_STATE}=v1:{NONCE}:mount").as_str(),
            clone.as_str(),
        ],
    );
    return clone;
}

/// The status and both streams of one handler run.
struct Run {
    /// The status the handler exited with.
    status: Option<i32>,
    /// What it wrote on both streams.
    said: String,
}

/// Run the built handler once with the given words.
fn handler(arguments: &[&str]) -> Run {
    let binary: PathBuf = crate::support_installed_name::installed_name("holder-scan");
    // No argument at all is the sweep, which the installed name starts and the words refuse, so the two shapes are
    // built here rather than by every caller.
    let words: Vec<&str> = if arguments.is_empty() {
        Vec::new()
    } else {
        crate::support_installed_name::root_mode_words().to_vec()
    };
    let mut command: Command = crate::support_installed_name::handler_command(binary.as_path());
    command.args(words).args(arguments);
    // What: the built handler's one run, given to the bounded wait.
    // Why:  the scan reads every task of the guest, and a scan that never answers must fail this arm at the ceiling
    //  rather than hold the guest run.
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the mode runs and answers within the arm's ceiling");
    return Run {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        ),
    };
}

/// The result's own lines of one answer,
/// which are every line but the summary the mode adds.
fn result_text(said: &str) -> Option<String> {
    let lines: Vec<&str> = said.lines().collect();
    let start: usize = lines.iter().position(|line| return *line == "v1")?;
    let end_of_time: usize = lines
        .iter()
        .rposition(|line| return line.starts_with("time "))?;
    return Some(format!("{}\n", lines[start..=end_of_time].join("\n")));
}

/// One scan of the dataset the mode answers about,
/// under the caller's nonce when one is named,
/// read back from the result's own lines.
fn scan_of(
    clone: &str,
    nonce: Option<&str>,
) -> (Run, Option<HolderScan>) {
    let run: Run = match nonce {
        Some(digits) => handler(&["holder-scan", "--dataset", clone, "--nonce", digits]),
        None => handler(&["holder-scan", "--dataset", clone]),
    };
    let read: Option<HolderScan> = result_text(run.said.as_str())
        .and_then(|text| return parse_holder_scan(text.as_str()).ok());
    return (run, read);
}

/// One scan every control reads,
/// which must parse,
/// under the caller's nonce when one is named.
fn scan_that_parses(
    clone: &str,
    nonce: Option<&str>,
    what: &str,
) -> HolderScan {
    let (run, read): (Run, Option<HolderScan>) = scan_of(clone, nonce);
    assert_eq!(run.status, Some(0), "the mode answers {what}: {}", run.said);
    return read.unwrap_or_else(|| {
        panic!(
            "the mode's answer {what} holds a result this build parses: {}",
            run.said
        )
    });
}

/// Set the clone's durable intent to one operation under the arm's nonce.
fn set_intent(
    sbin: &str,
    clone: &str,
    operation: &str,
) {
    zfs_ok(
        sbin,
        &[
            "set",
            format!("{DESIRED_STATE}=v1:{NONCE}:{operation}").as_str(),
            clone,
        ],
    );
}

/// The number of live tasks the kernel lists,
/// which is what one scan groups.
fn live_tasks() -> usize {
    let entries: std::fs::ReadDir = std::fs::read_dir("/proc").expect("the arm lists /proc");
    return entries
        .filter_map(|entry| return entry.ok())
        .filter(|entry| {
            return entry
                .file_name()
                .to_string_lossy()
                .bytes()
                .all(|byte| return byte.is_ascii_digit());
        })
        .count();
}

/// What:
///  One task the arm started in a mount namespace of its own.
/// Why:
///  `unshare` forks the task and waits for it,
///  so the launcher's pid is in the host's namespace and killing it leaves the task that keeps the namespace alive.
///  The task writes its own pid into a file and then execs into its work,
///  so the arm signals the task itself and a namespace ends when the arm means it to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Task = { launcher: ChildProcess; pid: number; namespace: string };
/// ```
struct Task {
    /// The launcher,
    /// which waits for the task and exits with it.
    /// `Some` until `end` has reaped it,
    /// so the bounded wait can take it by value.
    launcher: Option<Child>,
    /// The task's own pid,
    /// which is in the namespace the launcher made.
    pid: u32,
    /// The task's mount namespace identity,
    /// read while the task is alive.
    namespace: String,
}

/// Start one task in its own mount namespace,
/// bounded:
/// it writes its pid first,
/// and the arm reads that pid and the namespace it is in.
fn start_task(
    script: &str,
    pid_file: &str,
    sbin: &str,
    unshare_arguments: &[&str],
) -> Option<Task> {
    let _removed: std::io::Result<()> = std::fs::remove_file(pid_file);
    let written: String = format!("echo $$ > {pid_file}; {script}");
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    let mut words: Vec<&str> = unshare_arguments.to_vec();
    words.extend(["--mount", "sh", "-c", written.as_str()]);
    // What:
    //  `let mut launcher_command: Command = Command::new("unshare")` builds the command that starts one task, and
    //  `monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned` starts it as a child of the test thread that owns it.
    // Why:
    //  The arm ends its own task with `end` on the path it keeps, and a run that dies inside the arm ends nothing:
    //  on 2026-11-27 a panic orphaned a holder (`sleep 900` in its own mount namespace), the clone's dataset stayed
    //  busy, and the guest's ZFS kept a reference that no process, mount row or `zpool destroy -f` could name, so only
    //  a fresh guest cleared it (issue 6615). `spawn_owned` puts the launcher in a process group of its own, which the
    //  thread's fixtures kill however the thread ends, and asks the kernel for the parent-death signal besides.
    // Gotcha:
    //  This is ownership, not a second ending on the path the arm keeps: `end` still signals the task first, and the
    //  group kill then finds what it left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launcherCommand = command('unshare', words).env({ PATH: path });
    // const launcher = spawnOwned(launcherCommand); // its group dies with the test thread's fixtures
    // ```
    let mut launcher_command: Command = Command::new("unshare");
    launcher_command
        .args(words.as_slice())
        .env("PATH", path)
        .env(
            "LD_LIBRARY_PATH",
            format!("{}/lib", sbin.trim_end_matches("/sbin")),
        )
        // What:
        //  `.stderr(Stdio::inherit())` leaves this child's standard error on the run's own, and `.stdout(Stdio::null())`
        //  closes its standard output; the two are written in this order because
        //  `checking_the_source_tree_against_the_rules/no_test_service_is_handed_the_runs_streams_tests.rs` excuses this file's line as it stands.
        // Why:
        //  The launcher's refusals are the only account of a namespace a guest could not make, and a guest run's log
        //  is where they are read, so the stream is the run's on purpose; the task's own output nothing reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // launcherCommand.stderr = 'inherit';
        // launcherCommand.stdout = 'null';
        // ```
        .stderr(Stdio::inherit())
        .stdout(Stdio::null());
    // What:
    //  `spawn_owned(&mut launcher_command)` starts the launcher and hands the returned `Child` to this test thread's
    //  fixtures; `unwrap_or_else` turns a start that failed into the panic the arm already raised for it.
    // Why:
    //  A start that failed is a fixture this arm cannot run without, and a start that succeeded is a child nobody must
    //  leave behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launcher = spawnOwned(launcherCommand) ?? throw new Error("the task's unshare could not start");
    // ```
    let launcher: Child = spawn_owned(&mut launcher_command)
        .unwrap_or_else(|error| panic!("the task's unshare could not start: {error}"));
    // What: `Some(launcher)` puts the started child in the task, which `end` takes out again to reap it bounded.
    // Why:  the field is an `Option` so the bounded wait can take the child by value at the arm's end.
    let mut task: Task = Task {
        launcher: Some(launcher),
        pid: 0,
        namespace: String::new(),
    };
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let found: Option<(u32, std::path::PathBuf)> = std::fs::read_to_string(pid_file)
            .ok()
            .and_then(|text| return text.trim().parse::<u32>().ok())
            .and_then(|pid| {
                return std::fs::read_link(format!("/proc/{pid}/ns/mnt"))
                    .ok()
                    .map(|link| return (pid, link));
            });
        if let Some((pid, link)) = found {
            task.pid = pid;
            task.namespace = link.to_string_lossy().into_owned();
            return Some(task);
        }
        // What: `?` hands the caller `None` when the task's launcher has already been taken, and otherwise the
        //  launcher the poll asks about.
        // Why:  one binding rather than a second `launcher` shadowing the one above, and clippy's own rewrite of
        //  a `let ... else` that only returns `None`.
        let waiting_launcher: &mut Child = task.launcher.as_mut()?;
        if let Ok(Some(_status)) = waiting_launcher.try_wait() {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return None;
}

/// Wait,
/// bounded,
/// for a task's own mount table to mention one folder,
/// which is how an arm knows the task it started has made its own mount and
/// that the scan is not racing that mount.
fn wait_for_the_task_table_to_mention(
    task: &Task,
    needle: &str,
) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let mentions: bool = std::fs::read_to_string(format!("/proc/{}/mountinfo", task.pid))
            .is_ok_and(|text| return text.contains(needle));
        if mentions {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// End one task the arm started,
/// and reap the launcher that waited for it.
fn end(task: &mut Task) {
    // What: the `kill` that ends the task, built as the command the bounded wait takes.
    // Why:  `Command::status` waits with no end, and a signal call that never answers would hold the guest run.
    let mut signal: Command = Command::new("sh");
    signal.args(["-c", format!("kill -TERM {}", task.pid).as_str()]);
    let _signalled: Output = output_of_within_bound(&mut signal, COMMAND_CEILING)
        .expect("the signal runs and answers within the arm's ceiling");
    let _ended: bool = wait_for_the_end(task.pid);
    // What: the launcher is taken out of the task and handed to `wait_within` by value, so the wait that reaps it is
    //  the bounded one; `None` here means `end` was called twice, which no arm does.
    // Why:  `Child::wait` waits with no end, and the launcher is the child of this thread that nothing else reaps.
    if let Some(launcher) = task.launcher.take() {
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(launcher, COMMAND_CEILING);
    }
}

/// Wait,
/// bounded,
/// for a task to be gone,
/// which is how the arm knows the namespace it was in has no live member left.
fn wait_for_the_end(pid: u32) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if !Path::new(format!("/proc/{pid}").as_str()).exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// The task number of one launcher,
/// which is a pid in this namespace and never the pid of a task it started.
fn pid_of(child: &Child) -> u32 {
    return child.id();
}

/// Stop one child this arm started,
/// and wait for it.
fn stop(mut child: Child) {
    let _killed = child.kill();
    // What: `wait_within` reaps the child this arm killed, and hands one the signal could not end to the crate's own
    //  reaper once the ceiling has passed.
    // Why:  `Child::wait` waits with no end, and a holder left unreaped keeps the clone's dataset busy.
    let _waited: std::io::Result<std::process::ExitStatus> = wait_within(child, COMMAND_CEILING);
}

/// What:
///  Every holder arm of plan step 9 in one run of the built programs:
///  the clone attached by the built sweep,
///  every holder the design names and the integration pass found,
///  the scan under both intents,
///  a scan that may not read a link,
///  two scans of one removal,
///  a pinned namespace with no live task,
///  and the cost of one scan at two task counts.
/// Why:
///  The arms change the guest's mounts and datasets,
///  so one arm owns them for the whole run and the driver's markers say which arm ran.
#[test]
fn the_holder_scan_finds_each_holder_the_guest_can_make() {
    if !guest() {
        return;
    }
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
    let (checkout_dataset, container): (String, String) =
        make_the_designs_layout(sbin.as_str(), pool.as_str(), checkout.as_path());
    make_the_slot(checkout.as_path());
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    write_configuration(checkout.as_path());
    let clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        SLOT,
    );
    let slot_folder: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);

    // The clone is attached by the built sweep, which is where the scan's question starts.
    let sweep: Run = handler(&[]);
    assert_eq!(
        sweep.status,
        Some(0),
        "the built sweep attached the design's clone: {}",
        sweep.said
    );
    assert!(
        mounted(clone.as_str()),
        "the clone is mounted in the handler's own namespace: {}",
        sweep.said
    );
    assert!(
        mount_row(slot_folder.as_path()).is_some(),
        "the slot is the mount point"
    );

    // Arm 1: the handler's own namespace is not a foreign holder, and the scan answers under the clone's GUID.
    let baseline_scan: HolderScan = scan_that_parses(clone.as_str(), None, "on the baseline");
    assert_eq!(
        baseline_scan.own_mounts.len(),
        1,
        "the clone is in the handler's own namespace"
    );
    assert_eq!(
        baseline_scan.holder_namespaces(),
        0,
        "no other namespace holds it yet"
    );
    let unknown: Vec<&git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::IncompleteRead> = baseline_scan
        .incomplete
        .iter()
        .filter(|read| {
            return !matches!(
                read,
                git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::IncompleteRead::TaskEnded { .. }
            );
        })
        .collect();
    assert!(
        unknown.is_empty(),
        "no table was left unread in the baseline: {unknown:?}"
    );
    let guid: String = zfs(
        sbin.as_str(),
        "zfs",
        &["get", "-H", "-o", "value", "guid", clone.as_str()],
    )
    .1
    .trim()
    .to_string();
    assert_eq!(
        baseline_scan.dataset.file_name(),
        guid,
        "the result is bound to the clone's live GUID"
    );
    println!(
        "SCAN baseline own={} holders={} incomplete={} guid={guid}",
        baseline_scan.own_mounts.len(),
        baseline_scan.holder_namespaces(),
        baseline_scan.incomplete_reads()
    );

    // Arm 2: a second mount namespace holding the clone is found, under its own namespace identity.
    std::fs::create_dir_all(HOLDER_FOLDER).expect("the holder's folder is made");
    let holder_script: String =
        format!("mount -t zfs {clone} {HOLDER_FOLDER} && exec sleep {HOLDER_SECONDS}");
    let mut holder: Task = start_task(holder_script.as_str(), "/root/holder-scan-holder.pid", sbin.as_str(), &[])
        .unwrap_or_else(|| panic!("the holder's mount namespace could not be made; see the arm's log for the mount's own refusal"));
    assert!(
        wait_for_the_task_table_to_mention(&holder, HOLDER_FOLDER),
        "the holder's own table shows its mount at {HOLDER_FOLDER}"
    );
    let held_scan: HolderScan = scan_that_parses(clone.as_str(), None, "with a holder");
    let named_holder: Option<&git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::NamespaceHolder> = held_scan
        .holders
        .iter()
        .find(|found| return found.namespace() == holder.namespace);
    let foreign: &git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::NamespaceHolder =
        named_holder.unwrap_or_else(|| {
            panic!(
                "the holder's own namespace {} is a holder: {:?}",
                holder.namespace, held_scan.holders
            )
        });
    assert_ne!(
        foreign.namespace(),
        held_scan.own_namespace.as_deref().unwrap_or_default(),
        "the holder is not the handler's own namespace"
    );
    println!(
        "SCAN HOLDER other-namespace={} namespace={} mount={}",
        held_scan.holder_namespaces(),
        foreign.namespace(),
        foreign.mounts[0].mount_point.display()
    );

    // Arm 3 (H1): the same holders are named under both intents,
    // and the inherited copy at the slot is one of them.
    // A mount namespace made after the attach inherits the clone at the slot, so a scan that sets anything aside at the
    // slot would hide exactly the copy the design's holders are.
    let mut inherited: Task = start_task(
        format!("exec sleep {HOLDER_SECONDS}").as_str(),
        "/root/holder-scan-inherited.pid",
        sbin.as_str(),
        &[],
    )
    .unwrap_or_else(|| panic!("the inheriting namespace could not be made"));
    assert!(
        wait_for_the_task_table_to_mention(&inherited, slot_folder.display().to_string().as_str()),
        "the inheriting task's table shows the clone at the slot"
    );
    let mut holders_by_intent: Vec<usize> = Vec::new();
    for operation in ["mount", "unmount"] {
        set_intent(sbin.as_str(), clone.as_str(), operation);
        let scan: HolderScan = scan_that_parses(
            clone.as_str(),
            None,
            format!("under intent {operation}").as_str(),
        );
        let at_the_slot: usize = scan
            .holders
            .iter()
            .flat_map(|found| return found.mounts.iter())
            .filter(|mount| return mount.mount_point == slot_folder && mount.root == Path::new("/"))
            .count();
        assert!(
            scan.holders
                .iter()
                .any(|found| return found.namespace() == inherited.namespace),
            "the inheriting namespace {operation}: {:?}",
            scan.holders
        );
        assert!(
            at_the_slot >= 1,
            "a copy at the slot is named under intent {operation}: {:?}",
            scan.holders
        );
        holders_by_intent.push(scan.holder_namespaces());
        println!(
            "SCAN H1 intent={operation} holders={} at-the-slot={at_the_slot} own={} clear={}",
            scan.holder_namespaces(),
            scan.own_mounts.len(),
            scan.is_clear()
        );
    }
    assert_eq!(
        holders_by_intent[0], holders_by_intent[1],
        "the intent changes no holder the scan names"
    );
    // The inheriting namespace ends here, so the later arms read only the holders they make.
    end(&mut inherited);

    // Arm 4 (M2): two scans of one removal answer under two nonces,
    // and a caller's nonce is the one the answer carries.
    let first_nonce: HolderScan = scan_that_parses(clone.as_str(), None, "under a fresh nonce");
    let second_nonce: HolderScan =
        scan_that_parses(clone.as_str(), None, "under another fresh nonce");
    assert_ne!(
        first_nonce.nonce.as_str(),
        second_nonce.nonce.as_str(),
        "each scan answers under its own nonce"
    );
    assert_ne!(
        first_nonce.nonce.as_str(),
        NONCE,
        "and never under the clone's request nonce"
    );
    let named: &str = "fedcba9876543210fedcba9876543210";
    let named_scan: HolderScan =
        scan_that_parses(clone.as_str(), Some(named), "under the caller's nonce");
    assert_eq!(
        named_scan.nonce.as_str(),
        named,
        "the caller's nonce is the one the answer carries"
    );
    let expectation: git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::ScanExpectation<'_> =
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::ScanExpectation {
            dataset: named_scan.dataset,
            nonce: &named_scan.nonce,
        };
    assert!(
        first_nonce.accept(&expectation).is_err(),
        "an earlier scan's answer is refused at a later request"
    );
    assert!(named_scan.accept(&expectation).is_ok());
    println!(
        "SCAN nonces differ=true first={} second={} named={named}",
        first_nonce.nonce.as_str(),
        second_nonce.nonce.as_str()
    );

    // Arm 5 (M1): a handler that may not read another task's namespace link reports it and is not clear.
    match reduced_capability_scan(clone.as_str(), sbin.as_str()) {
        Some(scan) => {
            let links: Vec<&git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::IncompleteRead> = scan
                .incomplete
                .iter()
                .filter(|read| return matches!(read, git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::IncompleteRead::NamespaceLinkUnreadable { .. }))
                .collect();
            assert!(
                !links.is_empty(),
                "a handler without CAP_SYS_PTRACE reports every link it could not read: {:?}",
                scan.incomplete
            );
            assert!(!scan.is_clear(), "and is never clear");
            println!(
                "SCAN unreadable-link incomplete={} holders={} clear={}",
                links.len(),
                scan.holder_namespaces(),
                scan.is_clear()
            );
        }
        None => println!("SCAN unreadable-link=unavailable reason=this-guest-has-no-setpriv"),
    }

    // Arm 6 (M3): a thread with a mount namespace of its own is found.
    match python_task(
        THREAD_NAMESPACE_SCRIPT,
        "/root/holder-scan-thread.pid",
        sbin.as_str(),
        clone.as_str(),
        THREAD_FOLDER,
    ) {
        Some(mut threaded) => {
            let holding: Option<(String, String)> =
                wait_for_a_thread_holding(threaded.pid, THREAD_FOLDER);
            let (thread_path, thread_namespace): (String, String) =
                holding.unwrap_or_else(|| panic!("the thread's own table shows its mount at {THREAD_FOLDER}; see the arm's log for the mount's own refusal"));
            let scan: HolderScan =
                scan_that_parses(clone.as_str(), None, "with a thread's own namespace");
            assert!(
                scan.holders
                    .iter()
                    .any(|found| return found.namespace() == thread_namespace),
                "a thread's own namespace {thread_namespace} is a holder: {:?}",
                scan.holders
            );
            println!(
                "SCAN thread-namespace found=true namespace={thread_namespace} thread={thread_path}"
            );
            end(&mut threaded);
        }
        None => {
            println!("SCAN thread-namespace found=false reason=the-python-thread-could-not-unshare")
        }
    }

    // Arm 7 (M3): a task whose leader ended is read through the thread that lives.
    match python_task(
        LEADER_ENDED_SCRIPT,
        "/root/holder-scan-leader.pid",
        sbin.as_str(),
        clone.as_str(),
        THREAD_FOLDER,
    ) {
        Some(mut leaderless) => {
            let slot_text: String = slot_folder.display().to_string();
            let holding: Option<(String, String)> =
                wait_for_a_thread_holding(leaderless.pid, slot_text.as_str());
            let (_thread_path, thread_namespace): (String, String) =
                holding.unwrap_or_else(|| panic!("the live thread's table shows the clone at {slot_text}, and its leader's link answers nothing"));
            // The leader's own link is what the old grouping read, and a kernel that answers nothing for it is the
            // case the pass found; this guest's kernel may keep it readable, and the arm says which it saw.
            let unreadable: bool = wait_for_an_unreadable_leader(leaderless.pid);
            let scan: HolderScan =
                scan_that_parses(clone.as_str(), None, "with a task whose leader ended");
            assert!(
                scan.holders
                    .iter()
                    .any(|found| return found.namespace() == thread_namespace),
                "the namespace of a task whose leader ended is a holder: {:?}",
                scan.holders
            );
            println!(
                "SCAN leader-ended found=true namespace={thread_namespace} leader-link={} leader-state={}",
                if unreadable { "unreadable" } else { "readable" },
                process_state(leaderless.pid).as_deref().unwrap_or("gone")
            );
            end(&mut leaderless);
        }
        None => println!("SCAN leader-ended found=false reason=the-python-task-could-not-start"),
    }

    // Arm 8 (M3): a namespace whose lowest task is chrooted is read at its own root.
    match python_task(
        CHROOTED_LOWEST_SCRIPT,
        "/root/holder-scan-chrooted.pid",
        sbin.as_str(),
        clone.as_str(),
        CHROOT_MOUNT_FOLDER,
    ) {
        Some(mut chrooted) => {
            let child: u32 = wait_for_a_pid_file("/root/holder-scan-chrooted-child.pid")
                .unwrap_or_else(|| panic!("the chrooted task's child wrote its pid; see the arm's log for the mount's own refusal"));
            assert!(
                wait_for_a_process_table_to_mention(child, CHROOT_MOUNT_FOLDER),
                "the child's table shows its mount at {CHROOT_MOUNT_FOLDER}"
            );
            let lowest_table: String =
                std::fs::read_to_string(format!("/proc/{}/mountinfo", chrooted.pid))
                    .unwrap_or_default();
            assert!(
                !lowest_table.contains(CHROOT_MOUNT_FOLDER),
                "the lowest task's table omits the mount, as a chrooted task's does"
            );
            let thread_namespace: String = std::fs::read_link(format!("/proc/{child}/ns/mnt"))
                .expect("the child's namespace link reads")
                .to_string_lossy()
                .into_owned();
            let scan: HolderScan =
                scan_that_parses(clone.as_str(), None, "with a chrooted lowest task");
            let found: bool = scan
                .holders
                .iter()
                .any(|found| return found.namespace() == thread_namespace);
            assert!(
                found,
                "a namespace whose lowest task is chrooted is read through a task at its root: {:?}",
                scan.holders
            );
            println!(
                "SCAN chrooted-lowest found=true namespace={thread_namespace} lowest-pid={} lowest-omits-mount=true",
                chrooted.pid
            );
            // What: the `kill` that ends the arm's python task, built as the command the bounded wait takes.
            // Why:  `Command::status` waits with no end, and a `kill` that never answers would hold the guest run.
            let mut signal: Command = Command::new("kill");
            signal.args(["-9", child.to_string().as_str()]);
            let _ended: bool = output_of_within_bound(&mut signal, COMMAND_CEILING)
                .is_ok_and(|answer| return answer.status.success());
            end(&mut chrooted);
        }
        None => println!("SCAN chrooted-lowest found=false reason=the-python-task-could-not-start"),
    }

    // Arm 9: a confined consumer holding a bind of the clone,
    // or a line saying this guest could not make one.
    let confined: Option<Task> =
        confined_consumer(clone.as_str(), checkout.as_path(), sbin.as_str());
    match confined {
        Some(mut consumer) => {
            assert!(
                wait_for_the_task_table_to_mention(&consumer, CONFINED_FOLDER),
                "the confined consumer's own table shows its bind at {CONFINED_FOLDER}"
            );
            let after_scan: HolderScan =
                scan_that_parses(clone.as_str(), None, "with a confined consumer");
            let found: Option<&git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::NamespaceHolder> = after_scan
                .holders
                .iter()
                .find(|found| return found.namespace() == consumer.namespace);
            assert!(
                found.is_some(),
                "the confined consumer's own namespace {} is a holder: {:?}",
                consumer.namespace,
                after_scan.holders
            );
            println!(
                "SCAN confined-consumer=held holders={} namespace={}",
                after_scan.holder_namespaces(),
                consumer.namespace
            );
            end(&mut consumer);
        }
        None => {
            println!(
                "SCAN confined-consumer=unavailable this guest refused an unprivileged user namespace"
            );
        }
    };

    // Arm 10: task churn while the scan runs never hides a holder the scan already saw.
    let churn: Child = start_churn();
    let mut churned_holder_seen: usize = 0;
    let mut churned_incomplete: usize = 0;
    for _scan in 0..CHURN_SCANS {
        let (run, scanned): (Run, Option<HolderScan>) = scan_of(clone.as_str(), None);
        let scanned_scan: HolderScan = scanned.unwrap_or_else(|| {
            panic!(
                "every answer under churn holds a result this build parses: {}",
                run.said
            )
        });
        assert_eq!(
            scanned_scan.own_mounts.len(),
            1,
            "the clone stays in the handler's own namespace under churn"
        );
        if scanned_scan.holder_namespaces() >= 1 {
            churned_holder_seen += 1;
        }
        churned_incomplete += scanned_scan
            .incomplete
            .iter()
            .filter(|read| {
                return matches!(
                    read,
                    git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::IncompleteRead::TaskEnded { .. }
                );
            })
            .count();
    }
    stop(churn);
    assert_eq!(
        churned_holder_seen, CHURN_SCANS,
        "churn never hid a holder the scan had already found"
    );
    println!(
        "SCAN churn scans={CHURN_SCANS} holder-kept={churned_holder_seen} task-ended-named={churned_incomplete}"
    );

    // Arm 11: how one scan's cost grows with the number of live tasks.
    let small_tasks: usize = live_tasks();
    let small: Duration = time_a_scan(clone.as_str(), 5);
    let mut many: Vec<Child> = Vec::with_capacity(CHURN_TASKS);
    for _task in 0..CHURN_TASKS {
        // What: one live task of the large count, started in a group of its own and ended with this test thread.
        // Why:  a task a failed assertion never reached the end of would stay in the guest's own task table.
        let mut task_command: Command = Command::new("sleep");
        task_command
            .arg(HOLDER_SECONDS.to_string().as_str())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        many.push(spawn_owned(&mut task_command).expect("a task starts"));
    }
    let large_tasks: usize = live_tasks();
    let large: Duration = time_a_scan(clone.as_str(), 5);
    for child in many {
        stop(child);
    }
    println!(
        "MEASUREMENT holder-scan-ms=small={} large={} tasks-small={small_tasks} tasks-large={large_tasks}",
        small.as_millis(),
        large.as_millis()
    );

    // Arm 12 (M3): a mount detached while a working directory pins it is in no table,
    // so the scan names no holder for it and the dataset stays busy.
    // This is the limit the design chose when it matched the source rather than a working directory.
    detached_pin_arm(sbin.as_str(), checkout_dataset.as_str(), container.as_str());

    // Arm 13: a namespace pinned by a handle and no task is invisible,
    // which is the residual the destroy-anyway decision accepts rather than hides.
    let held_pid: u32 = holder.pid;
    let held_namespace: String = holder.namespace.clone();
    let pinned: Child = pin_the_namespace(held_pid);
    assert!(
        wait_for_the_namespace_handle(pid_of(&pinned), held_namespace.as_str()),
        "the pinning task holds the namespace's handle"
    );
    end(&mut holder);
    assert!(wait_for_the_end(held_pid), "the holder's task has ended");
    let pinned_result: HolderScan =
        scan_that_parses(clone.as_str(), None, "with a pinned namespace");
    assert_eq!(
        pinned_result.holder_namespaces(),
        0,
        "a namespace with no live task is in no file the scan reads: {:?}",
        pinned_result.holders
    );
    println!(
        "SCAN pinned-namespace invisible=true holders={} incomplete={} note=the-scan-cannot-see-a-namespace-no-task-holds",
        pinned_result.holder_namespaces(),
        pinned_result.incomplete_reads()
    );
    stop(pinned);

    // Cleanup this arm owns: its own holders are gone, and the clone is left for the guest's own destruction.
    if mounted(clone.as_str()) {
        unmount_at(slot_folder.as_path());
    }
    println!("SCAN done");
}

/// The folder a task's own thread attaches the clone at,
/// which only that thread's namespace holds.
const THREAD_FOLDER: &str = "/srv/holder-scan-thread";

/// The folder the chrooted lowest task is taken to inside its own namespace.
const CHROOT_AWAY_FOLDER: &str = "/srv/holder-scan-chrooted-away";

/// The folder the chrooted lowest task's child mounts the clone at,
/// inside the namespace they share.
const CHROOT_MOUNT_FOLDER: &str = "/srv/holder-scan-chrooted-clone";

/// A python task that gives one thread a mount namespace of its own and mounts the clone in it,
/// which is a holder no read of `/proc/<pid>/ns/mnt` alone can see.
const THREAD_NAMESPACE_SCRIPT: &str = r#"
import os, subprocess, sys, threading, time
clone, folder, mount_zfs = sys.argv[1], sys.argv[2], sys.argv[4]
def worker():
    os.unshare(os.CLONE_NEWNS)
    os.makedirs(folder, exist_ok=True)
    subprocess.run([mount_zfs, clone, folder], check=True)
    time.sleep(600)
threading.Thread(target=worker, daemon=True).start()
time.sleep(600)
"#;

/// A python task whose main thread ends while a worker lives,
/// so `/proc/<pid>/ns/mnt` answers nothing and the live thread holds the namespace the task's launcher made.
const LEADER_ENDED_SCRIPT: &str = r#"
import ctypes, threading, time
threading.Thread(target=lambda: time.sleep(600), daemon=False).start()
time.sleep(0.2)
ctypes.CDLL(None).pthread_exit(None)
"#;

/// A python task whose lowest task chroots away from the clone while its child mounts the clone in the same namespace.
const CHROOTED_LOWEST_SCRIPT: &str = r#"
import os, subprocess, sys, time
clone, folder, away, mount_zfs = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
os.unshare(os.CLONE_NEWNS)
pid = os.fork()
if pid == 0:
    open("/root/holder-scan-chrooted-child.pid", "w").write(str(os.getpid()))
    os.makedirs(folder, exist_ok=True)
    subprocess.run([mount_zfs, clone, folder], check=True)
    time.sleep(600)
else:
    os.makedirs(away, exist_ok=True)
    os.chroot(away)
    os.chdir("/")
    time.sleep(600)
"#;

/// Write one python script into the guest,
/// start it in a mount namespace of its own with the clone and the folders its arm needs,
/// and answer the task it is.
fn python_task(
    script: &str,
    pid_file: &str,
    sbin: &str,
    clone: &str,
    folder: &str,
) -> Option<Task> {
    let outline: String = pid_file.replace(".pid", ".py");
    std::fs::write(outline.as_str(), script).expect("the arm's python script is written");
    // The OpenZFS userspace this guest's driver names may sit beside the system's own, and the helper is the one the
    // kernel runs for `mount -t zfs`, so the system's is used when the named folder has none.
    let named: String = format!("{sbin}/mount.zfs");
    let helper: String = if Path::new(named.as_str()).exists() {
        named
    } else {
        String::from("/sbin/mount.zfs")
    };
    let command: String =
        format!("exec python3 -I {outline} {clone} {folder} {CHROOT_AWAY_FOLDER} {helper}");
    return start_task(command.as_str(), pid_file, sbin, &[]);
}

/// Wait,
/// bounded,
/// for a task to write its own pid into a file,
/// which is how an arm learns a forked child it did not start.
fn wait_for_a_pid_file(path: &str) -> Option<u32> {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let written: Option<u32> = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| return text.trim().parse::<u32>().ok());
        if let Some(pid) = written {
            return Some(pid);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return None;
}

/// Wait,
/// bounded,
/// for one process's own mount table to mention a folder.
fn wait_for_a_process_table_to_mention(
    pid: u32,
    needle: &str,
) -> bool {
    let table: String = format!("/proc/{pid}/mountinfo");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if std::fs::read_to_string(table.as_str()).is_ok_and(|text| return text.contains(needle)) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// Wait,
/// bounded,
/// for a task's own namespace link to answer nothing,
/// which is what a kernel does for a leader whose thread has ended.
fn wait_for_an_unreadable_leader(pid: u32) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if std::fs::read_link(format!("/proc/{pid}/ns/mnt")).is_err() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// One task's state letter from the kernel's own statistics file,
/// which is `Z` for a thread that has ended and waits to be reaped.
fn process_state(pid: u32) -> Option<String> {
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The state is the first field after the task's own name, which is in parentheses and may hold one of its own.
    let after_the_name: &str = text.rsplit(')').next()?;
    let state: Option<&str> = after_the_name
        .split(' ')
        .find(|field| return !field.is_empty());
    return state.map(|found| return String::from(found));
}

/// Wait,
/// bounded,
/// for one thread of one task to show a folder in its own mount table,
/// and answer that thread's path and its namespace.
/// Why:
///  A thread's own mount namespace is not the leader's,
///  so the leader's `/proc/<pid>/mountinfo` never shows the mount and only the thread's own table does.
///  The same is true of a task whose leader has ended:
///  its table cannot be read at all.
fn wait_for_a_thread_holding(
    pid: u32,
    needle: &str,
) -> Option<(String, String)> {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let threads: std::fs::ReadDir = match std::fs::read_dir(format!("/proc/{pid}/task")) {
            Ok(iter) => iter,
            Err(_gone) => return None,
        };
        for entry in threads.filter_map(|entry| return entry.ok()) {
            let thread: std::path::PathBuf = entry.path();
            let mentions: bool = std::fs::read_to_string(thread.join("mountinfo"))
                .is_ok_and(|text| return text.contains(needle));
            if !mentions {
                continue;
            }
            if let Ok(link) = std::fs::read_link(thread.join("ns/mnt")) {
                return Some((
                    thread.display().to_string(),
                    link.to_string_lossy().into_owned(),
                ));
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    return None;
}

/// Run one holder scan through a handler whose capability bounding set lacks `CAP_SYS_PTRACE`,
/// which is how a hardened unit would start it,
/// and answer what it said.
fn reduced_capability_scan(
    clone: &str,
    sbin: &str,
) -> Option<HolderScan> {
    // What: the probe that asks whether this guest has `setpriv`, built as the command the bounded wait takes.
    // Why:  `Command::status` waits with no end, and the arm's ceiling is what would end a `setpriv` that never
    //  answered; its two streams go to `/dev/null` because only the status is read.
    let mut probe: Command = Command::new("setpriv");
    probe
        .arg("--help")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let available: bool = output_of_within_bound(&mut probe, COMMAND_CEILING)
        .is_ok_and(|answer| return answer.status.success());
    if !available {
        return None;
    }
    let binary: PathBuf = crate::support_installed_name::installed_name("holder-scan");
    let handler_words: Vec<String> = crate::support_installed_name::handler_words(binary.as_path());
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    // What: the reduced-capability handler, built as the command the bounded wait takes.
    // Why:  the scan reads every task of the guest under a bounding set that lacks `CAP_SYS_PTRACE`, and a scan that
    //  never answers must fail this arm at the ceiling.
    let mut command: Command = Command::new("setpriv");
    command
        .arg("--bounding-set=-sys_ptrace")
        .args(handler_words.iter())
        .args(crate::support_installed_name::root_mode_words())
        .args(["holder-scan", "--dataset", clone])
        .env("PATH", path)
        .env(
            "LD_LIBRARY_PATH",
            format!("{}/lib", sbin.trim_end_matches("/sbin")),
        );
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the reduced handler runs and answers within the arm's ceiling");
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let text: Option<String> = result_text(said.as_str());
    return text.and_then(|result| return parse_holder_scan(result.as_str()).ok());
}

/// What:
///  The detached-mount arm:
///  one clone is mounted,
///  a task keeps a working directory on it,
///  the mount is detached from that task's namespace,
///  and the scan is asked.
/// Why:
///  A mount detached while a working directory pins it is in no namespace's table,
///  so the scan names no holder for it while the dataset stays busy.
///  This is the limit the design chose when it matched the source rather than a working directory,
///  and the arm shows it rather than claiming a scan that cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = await detachAndPin(clone2); const scan = await holderScan(clone2); expect(scan.holders).toEqual([]);
/// ```
fn detached_pin_arm(
    sbin: &str,
    checkout_dataset: &str,
    container: &str,
) {
    let detached: String = format!("{container}/{DETACHED_SLOT}");
    let snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{NONCE}");
    zfs_ok(sbin, &["clone", snapshot.as_str(), detached.as_str()]);
    std::fs::create_dir_all(DETACHED_FOLDER).expect("the detached mount's folder is made");
    let script: String = format!(
        "mount -t zfs {detached} {DETACHED_FOLDER} && cd {DETACHED_FOLDER} && umount --lazy {DETACHED_FOLDER} && exec sleep {HOLDER_SECONDS}"
    );
    let mut pinning: Task =
        start_task(script.as_str(), "/root/holder-scan-detached.pid", sbin, &[])
            .unwrap_or_else(|| panic!("the detached mount's task could not be made"));
    let pulled: String = DETACHED_FOLDER.to_string();
    assert!(
        wait_for_the_task_table_to_leave(&pinning, pulled.as_str()),
        "the mount is detached from the task's table"
    );
    let (run, read): (Run, Option<HolderScan>) = scan_of(detached.as_str(), None);
    let scan: HolderScan = read.unwrap_or_else(|| {
        panic!(
            "the mode's answer holds a result this build parses: {}",
            run.said
        )
    });
    assert!(
        scan.holders.is_empty(),
        "a detached mount is in no namespace's table: {:?}",
        scan.holders
    );
    assert_eq!(
        scan.own_mounts.len(),
        0,
        "and in none of the handler's own mounts"
    );
    let (busy_ok, _busy_out, busy_error): (bool, String, String) =
        zfs(sbin, "zfs", &["destroy", "-f", detached.as_str()]);
    let busy: bool = busy_error.contains("dataset is busy");
    println!(
        "SCAN detached-mount invisible={} holders={} destroy-refused={busy} refused-while-pinned={}",
        scan.holders.is_empty(),
        scan.holder_namespaces(),
        !busy_ok
    );
    end(&mut pinning);
    let _released: bool = wait_for_the_end(pinning.pid);
    let (after_ok, _after_out, _after_error): (bool, String, String) =
        zfs(sbin, "zfs", &["destroy", "-f", detached.as_str()]);
    if after_ok {
        println!("SCAN detached-mount after-release=destroyed");
    } else {
        println!("SCAN detached-mount after-release=refused");
    }
}

/// Wait,
/// bounded,
/// for a task's own mount table to stop mentioning one folder.
fn wait_for_the_task_table_to_leave(
    task: &Task,
    needle: &str,
) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let mentions: bool = std::fs::read_to_string(format!("/proc/{}/mountinfo", task.pid))
            .is_ok_and(|text| return text.contains(needle));
        if !mentions {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// The duration of one scan of the dataset,
/// averaged over a few runs.
fn time_a_scan(
    clone: &str,
    rounds: usize,
) -> Duration {
    let nonce: RequestNonce = RequestNonce::parse(NONCE).expect("the fixture nonce is one");
    let dataset: DatasetGuid = DatasetGuid::parse("42").expect("a GUID that only times the scan");
    let started: Instant = Instant::now();
    for _round in 0..rounds {
        let scan: HolderScan = scan_holders(&HolderScanRequest {
            proc_root: Path::new("/proc"),
            source: clone,
            own_namespace: None,
            readers_root: None,
            dataset,
            nonce: &nonce,
            time: now_iso(),
        });
        assert!(!scan.source.is_empty(), "each timed scan answers a result");
    }
    return started.elapsed() / u32::try_from(rounds).unwrap_or(1);
}

/// A confined consumer:
/// an unprivileged user namespace whose own mount namespace binds the clone's root somewhere else,
/// which is a holder this route cannot end without --force.
fn confined_consumer(
    clone: &str,
    checkout: &Path,
    sbin: &str,
) -> Option<Task> {
    let _unused_clone = clone;
    let slot: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);
    let _made: std::io::Result<()> = std::fs::create_dir_all(CONFINED_FOLDER);
    let script: String = format!(
        "mount --bind {} {CONFINED_FOLDER} && exec sleep {HOLDER_SECONDS}",
        slot.display()
    );
    return start_task(
        script.as_str(),
        "/root/holder-scan-confined.pid",
        sbin,
        &["--user", "--map-root-user"],
    );
}

/// A task churn:
/// short-lived processes arriving and leaving while the scan runs.
fn start_churn() -> Child {
    // What: the churn's shell loop, started in a group of its own and ended with this test thread.
    // Why:  a loop a failed assertion never reached the end of would fork in the guest past the run that made it.
    let mut command: Command = Command::new("sh");
    command
        .args(["-c", "while : ; do /bin/true; done"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return spawn_owned(&mut command).expect("the churn's shell starts");
}

/// A task that holds another task's mount namespace open by a handle,
/// so the namespace outlives its last task.
fn pin_the_namespace(held_pid: u32) -> Child {
    let script: String = format!("exec 3</proc/{held_pid}/ns/mnt; exec sleep {HOLDER_SECONDS}");
    // What: the pinning task, started in a group of its own and ended with this test thread.
    // Why:  a holder a failed assertion never reached the end of would keep the namespace's handle open past the arm.
    let mut command: Command = Command::new("sh");
    command
        .args(["-c", script.as_str()])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return spawn_owned(&mut command).expect("the pinning task starts");
}

/// Wait,
/// bounded,
/// for the pinning task to hold the namespace's handle.
fn wait_for_the_namespace_handle(
    pinning_pid: u32,
    namespace: &str,
) -> bool {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let folder: String = format!("/proc/{pinning_pid}/fd");
        if let Ok(entries) = std::fs::read_dir(folder.as_str()) {
            for entry in entries.filter_map(|entry| return entry.ok()) {
                let holds: bool = std::fs::read_link(entry.path())
                    .is_ok_and(|target| return target.to_string_lossy() == namespace);
                if holds {
                    return true;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

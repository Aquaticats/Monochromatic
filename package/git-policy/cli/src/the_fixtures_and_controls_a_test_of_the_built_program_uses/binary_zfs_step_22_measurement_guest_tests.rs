//! What:
//!  Plan step 22's guest measurements in one throwaway guest:
//!  the add against ordinary Git under the same workload with an interleaved control and its stages apart,
//!  the mount request's wait and the unmount's,
//!  the sweep's own cost and the lost-event behaviour,
//!  the sweep's cost past 64 clones,
//!  what expiration and removal free,
//!  what a snapshot pins of incompressible output,
//!  the forced arm's three waits,
//!  and the largest snapshot-destroy request the binding sends.
//! Why:
//!  The plan hands every one of those to step 22
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 22:
//! The measurements that size waits and retention"),
//!  and each shipped limit must cite a measurement beside its value.
//!  The arms build a real pool,
//!  clone datasets and mounts as root,
//!  so no control on a person's machine may run them:
//!  they run only where `CLI_GIT_ZFS_STEP22_GUEST` names a disposable guest,
//!  on a file-backed pool,
//!  and they print `SKIP` everywhere else,
//!  which is why a run that proves nothing says so.
//!  The checkout is the dataset the step 19 design describes,
//!  made here rather than migrated,
//!  because the owner's migration has not run:
//!  every number is the guest's semantics on a file-backed pool and never this host's storage.
//!  The control for the add is ordinary Git under the same tracked tree,
//!  interleaved round by round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! prepare(); for (let n = 0; n < ROUNDS; n += 1) { gitAdd(n); wrapperAdd(n); } sweeps(); waits(); retention(); budget();
//! ```

#![cfg(target_os = "linux")]

use super::zfs_sweep_guest::{
    clone_the_checkouts_snapshot,
    make_the_slot,
    prepare_the_store,
    required,
    sweep,
    write_configuration,
    write_passing_probe_record,
    zfs,
    zfs_ok,
};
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
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    ReadinessRecord,
    ReadyState,
    SweepState,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::ReadinessFile;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    NvList,
    Request,
    ZfsDevice,
    destroy_snaps,
};
use std::os::unix::fs::PermissionsExt as _;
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

/// The variable the guest driver sets,
/// so a host run skips instead of touching a pool.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_GUEST";

/// The pool the driver made.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_POOL";

/// The OpenZFS userspace the arm's own reads use.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_SBIN";

/// The checkout root the arm mounts the design's dataset at.
const ROOT_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_ROOT";

/// The tracked tree the workload is copied from,
/// which the driver pushed.
const WORKLOAD_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_WORKLOAD";

/// The checkout dataset's leaf name the step 19 design fixes.
const CHECKOUT_LEAF: &str = "monochromatic-git-checkout";

/// The container's leaf name the design fixes beside it.
const CONTAINER_LEAF: &str = "monochromatic-git-worktree-clone-datasets";

/// The desired-state property the add writes its mount request under.
const DESIRED_STATE: &str = "org.monochromatic:git-worktree-clone-mount-desired-state";

/// The real Git the control arm runs,
/// never the wrapper's link.
const REAL_GIT: &str = "/usr/bin/git";

/// How many interleaved rounds each arm runs.
/// Why:
///  An odd count gives each arm a median and leaves neither warmed by the other at the end,
/// while keeping the guest's whole arm inside its bound.
const ROUNDS: usize = 5;

/// The tracked files `git ls-files | wc -l` counted on 2026-12-30.
const TRACKED_FILES: usize = 60_496;

/// The folders holding tracked files `git ls-files | awk -F/ 'NF>1 {sub(/\/[^\/]*$/, ""); print}' | sort -u | wc -l` counted on 2026-12-30.
const TRACKED_FOLDERS: usize = 7_557;

/// How often a poller looks at a dataset,
/// a record or a mount.
const POLL: Duration = Duration::from_millis(20);

/// How long one add may take before the arm gives up on it.
const ADD_WAIT: Duration = Duration::from_secs(120);

/// How long the lost-event window watches for a mount no trigger can make.
const LOST_EVENT_WINDOW: Duration = Duration::from_secs(5);

/// How long a transient unit may take to leave its cgroup.
const STOP_WAIT_BOUND: Duration = Duration::from_secs(30);

/// What:
///  `COMMAND_CEILING` is how long one program this file starts may take before the arm ends it.
/// Why:
///  every wait of this file has a bound of its own,
///  and the add it times,
///  or a `systemctl` the guest's manager holds answering,
///  would otherwise hold a whole guest run and give the measurement no verdict;
///  the value is the crate's own wall clock for one command the harness runs,
///  `supervisor_limits::SHARED.backstop` (`binary_supervisor_limits.rs`,
///  ten minutes),
///  which is the same figure `TIME_BOUND_SECONDS` and `NATIVE_GIT_BOUND_SECONDS` carry
///  and the same clock the supervisor's own `timeout` line gives a wrapped command.
///  What this bound gives up is the supervisor's progress window:
///  these commands are started without the shared `timeout` line,
///  so a program that is alive and making no progress spends the whole clock before the arm fails,
///  which is a failure at a named ceiling and never a hang.
///  `ADD_WAIT` above stays the arm's own window for one add round,
///  and `STOP_WAIT_BOUND` the measure of one unit's stop:
///  both are what the arm measures or watches,
///  so neither is the command's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_CEILING = supervisorLimits.SHARED.backstop; // 600_000 ms
/// ```
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// What:
///  `fn the_child_has_ended_without_reaping(child: &Child) -> bool` answers whether the add this arm started has
///  ended,
///  read from the process's own record so the child stays unreaped for the wait that follows.
/// Why:
///  the arm watches the add's own binding record and mounts its clone while the add runs,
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
///  `fn output_of_the_started_child(child: Child, group: libc::pid_t) -> Output` waits for a child this file started
///  itself and answers its status and both streams.
/// Why:
///  the add is watched while it runs,
///  so its wait cannot be the one `output_of_within_bound` makes;
///  this wait drains both pipes on threads of its own,
///  bounds the wait by `COMMAND_CEILING`,
///  and at the bound ends the child and says so rather than waiting for ever.
///  `group` is the process group `spawn_owned` made the add lead,
///  which is the add's own process number,
///  so a round that reaches the ceiling ends with what the add started.
///  `refuse_a_second_ending` is the crate's own reading of the answer,
///  so a round that reached the ceiling is a named failure instead of a measurement.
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
        // What: no input, because the add is given its words on its own command line.
        // Why:  an empty slice leaves the child's standard input as the caller set it.
        b"",
    );
    answer.refuse_a_second_ending("the add this arm timed", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// How many build-like mebibytes the retention arm writes into an ignored folder.
const BUILD_OUTPUT_MIB: usize = 12;

/// The snapshot-destroy request sizes the budget arm sends,
/// in names.
/// Why:
///  The design's budget is bytes of encoded input,
///  and one name is the same flag pair at every count,
///  so three counts read the same rule at three scales.
const REQUEST_NAMES: &[usize] = &[64, 512, 2048];

/// The account this arm runs as,
/// whose delegation the route's preflight reads.
const ACCOUNT: &str = "0";

/// The binding record's phases in the order the add writes them.
const PHASES: &[&str] = &[
    "claimed",
    "slot",
    "registered",
    "snapshotted",
    "cloned",
    "mounted",
    "filled",
];

/// Whether this run is inside the guest,
/// or a skip line on every other machine.
fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP binary_zfs_step_22_measurement: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// A nonce of the designed width,
/// from a short seed that names the arm.
fn nonce(seed: &str) -> String {
    let mut text: String = String::new();
    while text.len() < 32 {
        text.push_str(seed);
    }
    text.truncate(32);
    return text;
}

/// The fixture the arm drives:
/// the design's layout,
/// a repository,
/// and the wrapper's own link.
pub(super) struct Fixture {
    /// The checkout root.
    pub(super) root: PathBuf,
    /// The pool's name.
    pub(super) pool: String,
    /// The OpenZFS userspace.
    pub(super) sbin: String,
    /// The checkout dataset the layout made.
    pub(super) checkout: String,
    /// The clone container the layout made.
    pub(super) container: String,
}

/// What one add round measured.
struct AddRound {
    /// The wall time from the command's start to its end.
    elapsed: Duration,
    /// The status the command exited with.
    status: Option<i32>,
    /// Each binding phase's first sighting,
    /// in milliseconds from the start.
    phases: Vec<(&'static str, u128)>,
    /// What the command printed.
    said: String,
}

impl Fixture {
    /// Make the design's layout,
    /// the repository and the wrapper's link.
    fn prepare() -> Fixture {
        let root: PathBuf = PathBuf::from(required(ROOT_VARIABLE));
        let pool: String = required(POOL_VARIABLE);
        let sbin: String = required(SBIN_VARIABLE);
        let (checkout, container): (String, String) =
            make_the_designs_layout(&sbin, &pool, root.as_path());
        let fixture: Fixture = Fixture {
            root,
            pool,
            sbin,
            checkout,
            container,
        };
        fixture.copy_the_workload();
        fixture.make_the_repository();
        fixture.make_the_worktrees_folder();
        fixture.publish_the_readiness();
        write_passing_probe_record();
        prepare_the_store(fixture.root.as_path());
        write_configuration(fixture.root.as_path(), None, None);
        fixture.make_the_wrapper_link();
        return fixture;
    }

    /// The workload's own folder inside the guest,
    /// which the driver pushed.
    fn workload(&self) -> PathBuf {
        return PathBuf::from(required(WORKLOAD_VARIABLE));
    }

    /// The folder Git's common directory is.
    fn common(&self) -> PathBuf {
        return self.root.join(".git");
    }

    /// The records' home folder.
    fn home(&self) -> PathBuf {
        return self.common().join("monochromatic-git-policy-cli");
    }

    /// One slot's folder,
    /// which the design keeps under the checkout.
    pub(super) fn slot(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.root.join(".claude").join("worktrees").join(name);
    }

    /// One slot's clone dataset.
    pub(super) fn clone(
        &self,
        name: &str,
    ) -> String {
        return format!("{}/{}", self.container, name);
    }

    /// The wrapper started as `git`,
    /// in a folder of its own.
    fn wrapper_git(&self) -> PathBuf {
        return PathBuf::from("/root/step22-bin").join("git");
    }

    /// The home folder each arm runs with,
    /// outside the checkout so the source stays clean.
    fn home_folder(&self) -> PathBuf {
        return PathBuf::from("/root/step22-home");
    }

    /// The session's runtime folder,
    /// which the companion reads.
    fn runtime_folder(&self) -> PathBuf {
        return PathBuf::from("/root/step22-runtime");
    }

    /// Copy the tracked workload into the checkout.
    /// Why:
    ///  Both arms must fill the same tracked tree,
    ///  and this measurement builds a tree of about sixty thousand tracked files
    ///  in as many folders as this repository's tracked paths stand in.
    fn copy_the_workload(&self) {
        let to: PathBuf = self.root.join("src");
        std::fs::create_dir_all(to.as_path()).expect("the workload root");
        let folder_files: usize = TRACKED_FILES - 2;
        let per_folder: usize = folder_files / TRACKED_FOLDERS;
        let extra: usize = folder_files % TRACKED_FOLDERS;
        for folder in 0..TRACKED_FOLDERS {
            let parent: PathBuf = to.join(format!("d{folder:04}"));
            std::fs::create_dir_all(parent.as_path()).expect("the tracked folder");
            let count: usize = per_folder + usize::from(folder < extra);
            for file in 0..count {
                std::fs::write(parent.join(format!("f{file:02}.txt")), b"x\n")
                    .expect("the tracked file");
            }
        }
        std::fs::write(self.root.join(".gitignore"), b".claude/\n").expect("the ignore rule");
        std::fs::write(self.root.join("README.md"), b"step 22's workload\n").expect("the readme");
    }

    /// A repository with the workload committed,
    /// and the trash place ignored.
    fn make_the_repository(&self) {
        if self.common().is_dir() {
            return;
        }
        // A file written in the same second as the index is a racy entry, which
        // the route's clean check refuses to vouch for.
        std::thread::sleep(Duration::from_secs(1));
        self.git(&["init", "--quiet", "--initial-branch=main"]);
        self.git(&["add", "."]);
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "--no-verify",
            "-m",
            "one",
        ]);
    }

    /// The folder the route's slots live in,
    /// at the mode the design's unit sets.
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

    /// The link every arm starts as `git`,
    /// outside the checkout.
    fn make_the_wrapper_link(&self) {
        let bin: PathBuf = PathBuf::from("/root/step22-bin");
        std::fs::create_dir_all(bin.as_path()).expect("the bin folder");
        std::fs::create_dir_all(self.home_folder().as_path()).expect("the home folder");
        std::fs::create_dir_all(self.runtime_folder().as_path()).expect("the runtime folder");
        std::fs::set_permissions(
            self.runtime_folder().as_path(),
            std::fs::Permissions::from_mode(0o700),
        )
        .expect("the runtime folder's mode");
        let link: PathBuf = self.wrapper_git();
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        std::os::unix::fs::symlink(
            crate::support_program_names_and_time_bound::built_wrapper(),
            link.as_path(),
        )
        .expect("the wrapper's link");
    }

    /// The environment every command runs with,
    /// so no host variable reaches it.
    fn environment(
        &self,
        program_folder: &Path,
    ) -> Vec<(String, String)> {
        return vec![
            (
                String::from("PATH"),
                format!("{}:/usr/bin:/bin", program_folder.display()),
            ),
            (
                String::from("HOME"),
                self.home_folder().display().to_string(),
            ),
            (
                String::from("XDG_RUNTIME_DIR"),
                self.runtime_folder().display().to_string(),
            ),
            (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
            (
                String::from("GIT_CONFIG_GLOBAL"),
                String::from(crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG),
            ),
            (String::from("GIT_AUTHOR_NAME"), String::from("Fixture")),
            (
                String::from("GIT_AUTHOR_EMAIL"),
                String::from("fixture@example.invalid"),
            ),
            (String::from("GIT_COMMITTER_NAME"), String::from("Fixture")),
            (
                String::from("GIT_COMMITTER_EMAIL"),
                String::from("fixture@example.invalid"),
            ),
        ];
    }

    /// One real Git command in the checkout,
    /// which must succeed.
    fn git(
        &self,
        arguments: &[&str],
    ) -> Output {
        let output: Output = command(
            REAL_GIT,
            arguments,
            self.root.as_path(),
            &self.environment(Path::new("/usr/bin")),
        );
        assert!(
            output.status.success(),
            "git {arguments:?} was refused: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return output;
    }

    /// One `zfs` command as root,
    /// with its status,
    /// output and error.
    pub(super) fn zfs(
        &self,
        arguments: &[&str],
    ) -> (bool, String, String) {
        return zfs(self.sbin.as_str(), "zfs", arguments, None);
    }

    /// One `zfs` command that must succeed.
    pub(super) fn zfs_ok(
        &self,
        arguments: &[&str],
    ) {
        zfs_ok(self.sbin.as_str(), arguments);
    }

    /// One dataset's property,
    /// in bytes,
    /// where the property is a number.
    pub(super) fn bytes(
        &self,
        property: &str,
        dataset: &str,
    ) -> u64 {
        let (_ok, said, _error): (bool, String, String) =
            self.zfs(&["get", "-H", "-p", "-o", "value", property, dataset]);
        return said.trim().parse().unwrap_or(0);
    }

    /// One slot's binding record,
    /// or nothing when no phase wrote it.
    fn record(
        &self,
        name: &str,
    ) -> Option<String> {
        return std::fs::read_to_string(
            self.home()
                .join("worktree-clones")
                .join("v1")
                .join(format!("{name}.binding")),
        )
        .ok();
    }

    /// The origin snapshot the add recorded,
    /// or nothing.
    fn origin_of(
        &self,
        name: &str,
    ) -> Option<String> {
        let record: String = self.record(name)?;
        return record
            .lines()
            .find_map(|line| return line.strip_prefix("originSnapshot="))
            .map(String::from);
    }

    /// Run ordinary Git's own `git worktree add`,
    /// the control arm.
    fn git_add(
        &self,
        name: &str,
    ) -> AddRound {
        let slot: PathBuf = self.slot(name);
        let started: Instant = Instant::now();
        let output: Output = command(
            REAL_GIT,
            &["worktree", "add", slot.to_str().expect("a text path")],
            self.root.as_path(),
            &self.environment(Path::new("/usr/bin")),
        );
        return AddRound {
            elapsed: started.elapsed(),
            status: output.status.code(),
            phases: Vec::new(),
            said: String::from_utf8_lossy(output.stderr.as_slice()).to_string(),
        };
    }

    /// Run the wrapper's own add,
    /// which is the ZFS clone route,
    /// watching its binding record and mounting the clone when it asks.
    fn wrapper_add(
        &self,
        name: &str,
        by_sweep: bool,
        serial: bool,
    ) -> AddRound {
        let slot: PathBuf = self.slot(name);
        let clone: String = self.clone(name);
        let record: PathBuf = self
            .home()
            .join("worktree-clones")
            .join("v1")
            .join(format!("{name}.binding"));
        let started: Instant = Instant::now();
        let mut command_line: Command = Command::new(self.wrapper_git());
        command_line
            .args(["worktree", "add", slot.to_str().expect("a text path")])
            .current_dir(self.root.as_path())
            .env_clear();
        for (key, value) in self.environment(Path::new("/root/step22-bin")) {
            command_line.env(key, value);
        }
        if serial {
            command_line.env("CLI_GIT_TEST_ONLY_ZFS_WALK_SERIAL", "1");
        }
        command_line.stdout(Stdio::piped()).stderr(Stdio::piped());
        // What: the wrapper's add, started in a group of its own and ended with this test thread however the arm ends.
        // Why:  a round left running would keep cloning and mounting on the guest's pool while the next one measures.
        let child: Child = spawn_owned(&mut command_line).expect("the wrapper starts");
        let mut phases: Vec<(&'static str, u128)> = Vec::new();
        let mut attach_made: bool = false;
        while started.elapsed() < ADD_WAIT {
            for &word in PHASES {
                if phases.iter().any(|(already, _at)| return *already == word) {
                    continue;
                }
                if record_lines(record.as_path())
                    .iter()
                    .any(|line| return *line == format!("phase={word}"))
                {
                    phases.push((word, started.elapsed().as_millis()));
                }
            }
            // What: the poll asks whether the add ended, read without reaping it.
            // Why:  `Child::try_wait` would reap the add, and the bounded wait beside this poll reads the add's own
            //  start time from the process's record.
            if the_child_has_ended_without_reaping(&child) {
                break;
            }
            // The probe stops once the mount stands: a poll that kept asking
            // while the fill ran would slow the arm it is timing.
            if !attach_made
                && slot.is_dir()
                && dataset_stands(self.sbin.as_str(), clone.as_str())
                && intent_says_mount(self.sbin.as_str(), clone.as_str())
                && !mounted_at_path(slot.as_path())
            {
                let attach: Instant = Instant::now();
                if by_sweep {
                    let run: super::zfs_sweep_guest::Run = sweep();
                    assert_eq!(
                        run.status,
                        Some(0),
                        "the sweep that mounts the add's clone reached its end: {}",
                        run.said
                    );
                    println!(
                        "STEP22 add-attach=sweep slot={name} sweep-ms={}",
                        run.elapsed.as_millis()
                    );
                } else {
                    // What: the direct mount of the add's clone, built as the command the bounded wait takes.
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
                    let output: Output = output_of_within_bound(&mut mount, COMMAND_CEILING)
                        .expect("the mount runs and answers within the arm's ceiling");
                    assert!(
                        output.status.success(),
                        "the mount of {clone} at the slot was refused: {}",
                        String::from_utf8_lossy(output.stderr.as_slice())
                    );
                    println!(
                        "STEP22 add-attach=direct slot={name} mount-call-ms={}",
                        attach.elapsed().as_millis()
                    );
                }
                attach_made = true;
            }
            std::thread::sleep(POLL);
        }
        // What: the add's own status and streams, from the bounded wait for a child this arm started.
        // Why:  `Child::wait_with_output` waits with no end, and a round that hung would give the measurement no
        //  number at all; the group is the add's own number, which `spawn_owned` made it lead, so a round that reaches
        //  the ceiling ends with what the add started.
        let group: libc::pid_t =
            libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
        let output: Output = output_of_the_started_child(child, group);
        for &word in PHASES {
            if phases.iter().any(|(already, _at)| return *already == word) {
                continue;
            }
            if record_lines(record.as_path())
                .iter()
                .any(|line| return *line == format!("phase={word}"))
            {
                phases.push((word, started.elapsed().as_millis()));
            }
        }
        return AddRound {
            elapsed: started.elapsed(),
            status: output.status.code(),
            phases,
            said: format!(
                "{}{}",
                String::from_utf8_lossy(output.stdout.as_slice()),
                String::from_utf8_lossy(output.stderr.as_slice())
            ),
        };
    }

    /// Take a slot's clone,
    /// mount,
    /// folder,
    /// registration and record away,
    /// so the next round starts from nothing.
    fn clear(
        &self,
        name: &str,
    ) {
        let slot: PathBuf = self.slot(name);
        let clone: String = self.clone(name);
        unmount_quiet(slot.as_path());
        let origin: Option<String> = self.origin_of(name);
        let _destroyed: (bool, String, String) = self.zfs(&["destroy", "-r", "-f", clone.as_str()]);
        if let Some(snapshot) = origin {
            let _gone: (bool, String, String) = self.zfs(&["destroy", "-f", snapshot.as_str()]);
        }
        let _folder: std::io::Result<()> = std::fs::remove_dir_all(slot.as_path());
        let _records: std::io::Result<()> = std::fs::remove_dir_all(self.home().as_path());
        let output: Output = command(
            REAL_GIT,
            &["worktree", "prune"],
            self.root.as_path(),
            &self.environment(Path::new("/usr/bin")),
        );
        let _pruned: bool = output.status.success();
    }

    /// One clone of a fresh checkout snapshot,
    /// asking to be mounted at a slot Git registered.
    pub(super) fn make_a_clone_asking(
        &self,
        name: &str,
        seed: &str,
    ) {
        let intent: String = format!("v1:{}:mount", nonce(seed));
        let _clone: String = clone_the_checkouts_snapshot(
            self.sbin.as_str(),
            self.checkout.as_str(),
            self.container.as_str(),
            name,
            nonce(seed).as_str(),
            Some(intent.as_str()),
        );
        make_the_slot(self.root.as_path(), name);
    }

    /// What:
    ///  Take one of the arm's own clones away with the checkout snapshot it was cloned from,
    ///  and leave its slot folder standing.
    /// Why:
    ///  The sweep records a slot folder's identity the first time it attaches a clone there,
    ///  and refuses a folder whose inode has changed since,
    ///  so a parent that takes a clone away and later gives it one again has to keep the folder:
    ///  a first run of the past-64 arm removed the folder with `forget` and the sweep then refused every slot it gave a
    ///  clone back to.
    pub(super) fn drop_the_clone(
        &self,
        name: &str,
        seed: &str,
    ) {
        let clone: String = self.clone(name);
        let snapshot: String = format!(
            "{}@git-worktree-clone-origin-{}",
            self.checkout,
            nonce(seed)
        );
        let _destroyed: (bool, String, String) = self.zfs(&["destroy", "-r", "-f", clone.as_str()]);
        let _snapshot: (bool, String, String) = self.zfs(&["destroy", "-f", snapshot.as_str()]);
        let _inherited: (bool, String, String) =
            self.zfs(&["inherit", DESIRED_STATE, self.container.as_str()]);
    }

    /// Take one of the arm's own clones away,
    /// with the checkout snapshot it was cloned from,
    /// without touching a record the arm still reads.
    pub(super) fn forget(
        &self,
        name: &str,
        seed: &str,
    ) {
        let clone: String = self.clone(name);
        let snapshot: String = format!(
            "{}@git-worktree-clone-origin-{}",
            self.checkout,
            nonce(seed)
        );
        let _destroyed: (bool, String, String) = self.zfs(&["destroy", "-r", "-f", clone.as_str()]);
        let _snapshot: (bool, String, String) = self.zfs(&["destroy", "-f", snapshot.as_str()]);
        let _folder: std::io::Result<()> = std::fs::remove_dir_all(self.slot(name).as_path());
        let _inherited: (bool, String, String) =
            self.zfs(&["inherit", DESIRED_STATE, self.container.as_str()]);
        let output: Output = command(
            REAL_GIT,
            &["worktree", "prune"],
            self.root.as_path(),
            &self.environment(Path::new("/usr/bin")),
        );
        let _pruned: bool = output.status.success();
    }
}

/// What:
///  The design's dataset layout for the guest:
///  the pool's home dataset,
///  the checkout dataset below it with the leaf name step 19 fixes,
///  mounted at the configured path and private,
///  and the clone container beside it as a legacy dataset.
/// Why:
///  The plan's storage half has not run and the owner's migration has not either,
///  so the guest makes the checkout dataset the step 19 design describes rather
///  than finding one.
fn make_the_designs_layout(
    sbin: &str,
    pool: &str,
    checkout: &Path,
) -> (String, String) {
    let home: String = format!("{pool}/ROOT/cos/home");
    let checkout_dataset: String = format!("{home}/{CHECKOUT_LEAF}");
    let container: String = format!("{home}/{CONTAINER_LEAF}");
    let created: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["create", "-p", "-o", "mountpoint=none", home.as_str()],
        None,
    );
    assert!(created.0, "the home dataset is made: {}", created.2);
    // A killed arm leaves clones mounted under the checkout, and a checkout
    // snapshot with a dependent clone refuses its own destroy, so the previous
    // run's mounts and container go before the checkout dataset does.
    let _unmounted: (bool, String, String) = zfs(sbin, "zfs", &["unmount", "-a"], None);
    let _container: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["destroy", "-r", "-f", container.as_str()],
        None,
    );
    let _replaced: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["destroy", "-r", "-f", checkout_dataset.as_str()],
        None,
    );
    let mountpoint: String = format!("mountpoint={}", checkout.display());
    let made: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &[
            "create",
            "-o",
            mountpoint.as_str(),
            checkout_dataset.as_str(),
        ],
        None,
    );
    assert!(made.0, "the checkout dataset is made: {}", made.2);
    std::fs::create_dir_all(checkout).expect("the checkout's mount point");
    // What: the `mount --make-shared` of the checkout, built as the command the bounded wait takes.
    // Why:  the route refuses a checkout whose mount is not shared,
    //  and a `mount` the kernel holds answering would hold the guest run.
    let mut share: Command = Command::new("/usr/bin/mount");
    share.args(["--make-shared", checkout.to_str().expect("a text path")]);
    let shared: Output = output_of_within_bound(&mut share, COMMAND_CEILING)
        .expect("the shared mount runs and answers within the arm's ceiling");
    assert!(
        shared.status.success(),
        "the checkout's mount is made shared: {}",
        String::from_utf8_lossy(shared.stderr.as_slice())
    );
    let container_made: (bool, String, String) = zfs(
        sbin,
        "zfs",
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
        None,
    );
    assert!(
        container_made.0,
        "the clone container is made: {}",
        container_made.2
    );
    // The nine permissions the design scopes, handed to the account this arm
    // runs as, which is root: the route's preflight reads the caller's own
    // delegation and refuses without them.
    for arguments in [
        vec![
            "allow",
            "-l",
            "-u",
            ACCOUNT,
            "snapshot",
            checkout_dataset.as_str(),
        ],
        vec![
            "allow",
            "-d",
            "-u",
            ACCOUNT,
            "clone,mount,destroy",
            checkout_dataset.as_str(),
        ],
        vec![
            "allow",
            "-l",
            "-u",
            ACCOUNT,
            "create,mount",
            container.as_str(),
        ],
        vec![
            "allow",
            "-d",
            "-u",
            ACCOUNT,
            "mount,destroy,userprop",
            container.as_str(),
        ],
    ] {
        let granted: (bool, String, String) = zfs(sbin, "zfs", arguments.as_slice(), None);
        assert!(
            granted.0,
            "the decided delegation is granted: {}",
            granted.2
        );
    }
    return (checkout_dataset, container);
}

/// The lines one binding record holds,
/// or nothing while no phase wrote it.
fn record_lines(record: &Path) -> Vec<String> {
    return std::fs::read_to_string(record)
        .map(|text| return text.lines().map(String::from).collect())
        .unwrap_or_default();
}

/// Whether a dataset answers `zfs list`.
fn dataset_stands(
    sbin: &str,
    dataset: &str,
) -> bool {
    return zfs(sbin, "zfs", &["list", "-H", "-o", "name", dataset], None).0;
}

/// Whether one clone's durable intent asks for its mount.
fn intent_says_mount(
    sbin: &str,
    clone: &str,
) -> bool {
    let (_ok, said, _error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["get", "-H", "-o", "value", DESIRED_STATE, clone],
        None,
    );
    return said.contains(":mount");
}

/// Whether a mount stands at one path in this process's table.
pub(super) fn mounted_at_path(path: &Path) -> bool {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
    let wanted: String = path.display().to_string();
    return table
        .lines()
        .any(|line| return line.split(' ').nth(4) == Some(wanted.as_str()));
}

/// Take one mount down where it stands,
/// without insisting that it did.
pub(super) fn unmount_quiet(folder: &Path) {
    // What: the cleanup's own `umount`, built as the command the bounded wait takes.
    // Why:  a `umount` the kernel holds answering would hold the guest run.
    let mut command: Command = Command::new("/usr/bin/umount");
    command.arg(folder);
    let _unmounted: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the cleanup unmount runs and answers within the arm's ceiling");
}

/// Run one program with an environment of its own and no inherited variable.
fn command(
    program: &str,
    arguments: &[&str],
    directory: &Path,
    environment: &[(String, String)],
) -> Output {
    let mut started: Command = Command::new(program);
    started.args(arguments).current_dir(directory).env_clear();
    for (key, value) in environment {
        started.env(key, value);
    }
    // What: the command as this file's bounded wait takes it.
    // Why:  `Command::output` waits with no end, and a Git or a mount that never answered would hold the run.
    return output_of_within_bound(&mut started, COMMAND_CEILING)
        .unwrap_or_else(|error| panic!("{program} {arguments:?} could not run: {error}"));
}

/// What:
///  Copy one folder tree's files and folders,
///  leaving the `uses/` links out.
/// Why:
///  Every source folder in this crate holds a `uses/` folder of links to the folders its code uses,
///  and a copy that followed them walked the same subtree again and again:
///  the first run's workload read 133,102 files from 3,327,
///  filled a pool with 758 MiB,
///  and made the route's capture exceed its bound.
///  A link is not fill work,
///  so it is skipped rather than recreated,
///  and the workload is the tree's own files.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    std::fs::create_dir_all(to).expect("the copy's folder");
    for entry in std::fs::read_dir(from).expect("the tree reads").flatten() {
        let path: PathBuf = entry.path();
        let target: PathBuf = to.join(entry.file_name());
        let kind: std::fs::FileType = entry.file_type().expect("the entry's kind");
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(path.as_path(), target.as_path());
        } else {
            std::fs::copy(path.as_path(), target.as_path()).expect("the file copies");
        }
    }
}

/// The middle reading of a copy,
/// which is the median of an odd count.
pub(super) fn middle(values: &[u128]) -> u128 {
    let mut sorted: Vec<u128> = values.to_vec();
    sorted.sort_unstable();
    return sorted[sorted.len() / 2];
}

/// Count the files below one folder,
/// counting a symlink as one entry.
fn count_files(root: &Path) -> u64 {
    let mut count: u64 = 0;
    for entry in std::fs::read_dir(root).expect("the folder reads").flatten() {
        let kind: std::fs::FileType = entry.file_type().expect("the entry's kind");
        if kind.is_dir() {
            count += count_files(entry.path().as_path());
        } else {
            count += 1;
        }
    }
    return count;
}

/// The bytes the files below one folder hold,
/// where a symlink holds its own short target.
fn tree_bytes(root: &Path) -> u64 {
    let mut bytes: u64 = 0;
    for entry in std::fs::read_dir(root).expect("the folder reads").flatten() {
        let metadata: std::fs::Metadata =
            std::fs::symlink_metadata(entry.path()).expect("the entry's metadata");
        if metadata.is_dir() {
            bytes += tree_bytes(entry.path().as_path());
        } else {
            bytes += metadata.len();
        }
    }
    return bytes;
}

/// Print one arm's control,
/// treatment,
/// spread and ratio.
fn report_pairs(
    arm: &str,
    controls: &[Duration],
    treatments: &[Duration],
) {
    let control: Vec<u128> = controls
        .iter()
        .map(|value| return value.as_millis())
        .collect();
    let treatment: Vec<u128> = treatments
        .iter()
        .map(|value| return value.as_millis())
        .collect();
    let control_mid: u128 = middle(&control);
    let treatment_mid: u128 = middle(&treatment);
    println!(
        "STEP22 {arm} control-ms={control:?} control-mid={control_mid} treatment-ms={treatment:?} treatment-mid={treatment_mid} ratio-percent={:.1}",
        (treatment_mid as f64 / control_mid as f64) * 100.0
    );
}

/// What:
///  The add against ordinary Git,
///  interleaved round by round,
///  with the binding record's phases timed so the Git fill,
///  the snapshot,
///  the clone,
///  the mount wait and the fill's own work are separate.
/// Why:
///  The plan's acceptance text asks for exactly those stages apart under one workload with an interleaved control,
///  because a single total would hide which stage a step changes.
fn add_rounds(fixture: &Fixture) {
    let mut controls: Vec<Duration> = Vec::new();
    let mut treatments: Vec<Duration> = Vec::new();
    for round in 0..ROUNDS {
        let control_name: String = format!("git-{round}");
        let control: AddRound = fixture.git_add(control_name.as_str());
        assert_eq!(
            control.status,
            Some(0),
            "round {round}: Git's own add made the worktree: {}",
            control.said
        );
        println!(
            "STEP22 add arm=git round={round} ms={}",
            control.elapsed.as_millis()
        );
        if round == 0 {
            // The control's own registration is the same administration the
            // route copies and discards, so the discard is timed here once.
            discard_arm(fixture);
        }
        fixture.clear(control_name.as_str());

        let treatment_name: String = format!("clone-{round}");
        // Even rounds let the built sweep attach, which is what ZED's start
        // does; odd rounds mount at once, the smallest wait the route can see,
        // so the two shapes bracket what a handler adds to the wait.
        let by_sweep: bool = round % 2 == 0;
        let treatment: AddRound = fixture.wrapper_add(treatment_name.as_str(), by_sweep, false);
        assert_eq!(
            treatment.status,
            Some(0),
            "round {round}: the clone route made the worktree: {}",
            treatment.said
        );
        // A wrapper add that fell back to Git's own checkout would also exit
        // zero, so the record's last phase is what proves the route ran.
        assert!(
            treatment
                .phases
                .iter()
                .any(|(word, _at)| return *word == "filled"),
            "round {round}: the add reached the clone route's filled phase rather than the ladder's fallback: {}",
            treatment.said
        );
        let stages: String = treatment
            .phases
            .iter()
            .map(|(word, at)| return format!("{word}={at}"))
            .collect::<Vec<String>>()
            .join(",");
        println!(
            "STEP22 add arm=clone round={round} ms={} attached-by={} phases-ms={stages}",
            treatment.elapsed.as_millis(),
            match by_sweep {
                true => "sweep",
                false => "mount-call",
            }
        );
        controls.push(control.elapsed);
        treatments.push(treatment.elapsed);
        fixture.clear(treatment_name.as_str());
    }
    report_pairs("add-total", &controls, &treatments);
}

/// One step's milliseconds from the add's timing line.
fn step_ms(
    line: &str,
    name: &str,
) -> Option<f64> {
    let key: String = format!("\"{name}\":{{\"ms\":");
    let start: usize = line.find(key.as_str())? + key.len();
    let rest: &str = &line[start..];
    let end: usize = rest.find(|character: char| return character == ',' || character == '}')?;
    return rest[..end].parse().ok();
}

/// Measure the old serial walk and the new threaded walk in turns on one machine.
fn walk_rounds(fixture: &Fixture) {
    let mut round: usize = 0;
    for pair in 0..3usize {
        for (arm, serial) in [("old", true), ("new", false)] {
            let name: String = format!("walk-{round}");
            let treatment: AddRound = fixture.wrapper_add(name.as_str(), round % 2 == 0, serial);
            assert_eq!(
                treatment.status,
                Some(0),
                "pair {pair} round {round} arm {arm}: the clone route made the worktree: {}",
                treatment.said
            );
            assert!(
                treatment
                    .phases
                    .iter()
                    .any(|(word, _at)| return *word == "filled"),
                "pair {pair} round {round} arm {arm}: the add reached the filled phase: {}",
                treatment.said
            );
            let timing_path: PathBuf = fixture
                .common()
                .join("monochromatic-git-policy-cli-worktree-add-timing.jsonl");
            let timing_text: String =
                std::fs::read_to_string(timing_path.as_path()).unwrap_or_default();
            let line: &str = timing_text.lines().next_back().unwrap_or("");
            let capture: f64 = step_ms(line, "zfsCaptureFromSnapshot").unwrap_or(-1.0);
            let proof: f64 = step_ms(line, "zfsProof").unwrap_or(-1.0);
            println!(
                "MEASUREMENT walk pair={pair} round={round} arm={arm} capture-ms={capture:.3} proof-ms={proof:.3} sum-ms={:.3} line={line}",
                capture + proof
            );
            fixture.clear(name.as_str());
            round += 1;
        }
    }
}

/// What:
///  The discard the route's fill pays and the ordinary Git arm has no stage for:
///  deleting the copied Git administration,
///  at the bytes and file count the route's own copy holds.
/// Why:
///  The acceptance text asks for the disposal to be reported as a contribution against the control's total,
///  and the route leaves no trash behind to time,
///  so the arm deletes a copy of the same administration and times it.
fn discard_arm(fixture: &Fixture) {
    let mut times: Vec<u128> = Vec::new();
    let mut files: u64 = 0;
    let mut bytes: u64 = 0;
    for round in 0..ROUNDS {
        let from: PathBuf = fixture.common();
        let to: PathBuf = fixture.root.join(".claude").join("discard-measure");
        let _stale: std::io::Result<()> = std::fs::remove_dir_all(to.as_path());
        copy_tree(from.as_path(), to.as_path());
        files = count_files(to.as_path());
        bytes = tree_bytes(to.as_path());
        let started: Instant = Instant::now();
        std::fs::remove_dir_all(to.as_path()).expect("the copied administration goes");
        times.push(started.elapsed().as_millis());
        println!(
            "STEP22 discard round={round} files={files} bytes={bytes} ms={}",
            times[times.len() - 1]
        );
    }
    println!(
        "STEP22 discard files={files} bytes={bytes} ms={times:?} mid={}",
        middle(&times)
    );
}

/// What:
///  The sweep's own cost with one clone and with sixteen,
///  and what a lost event leaves:
///  a request no waiter and no handler sees stays unmounted until a trigger fires.
/// Why:
///  The design says a bound on how many sweeps may run in a period needs the sweep's measured cost first,
///  and the lost-event behaviour decides whether that bound is even the right shape.
fn sweep_cost_arm(fixture: &Fixture) {
    fixture.make_a_clone_asking("sweep-one", "aa");
    let one: super::zfs_sweep_guest::Run = sweep();
    assert_eq!(
        one.status,
        Some(0),
        "the one-clone sweep reached its end: {}",
        one.said
    );
    println!(
        "STEP22 sweep clones=1 ms={} attached={}",
        one.elapsed.as_millis(),
        mounted_at_path(fixture.slot("sweep-one").as_path())
    );
    unmount_quiet(fixture.slot("sweep-one").as_path());
    fixture.forget("sweep-one", "aa");

    // The sweep's cost against the number of clones it walks, at two sizes a
    // parent could hold, so the period a heartbeat could use has a curve rather
    // than one point.
    sweep_over(fixture, 16, "bb");
    sweep_over(fixture, 64, "bc");

    // The lost event: a request is written while no sweep runs and no caller
    // waits, and the arm watches a bounded window for a mount no trigger can
    // make.
    fixture.make_a_clone_asking("lost-event", "cc");
    let watched: Instant = Instant::now();
    let mut appeared: bool = false;
    while watched.elapsed() < LOST_EVENT_WINDOW {
        if mounted_at_path(fixture.slot("lost-event").as_path()) {
            appeared = true;
            break;
        }
        std::thread::sleep(POLL);
    }
    let after: super::zfs_sweep_guest::Run = sweep();
    println!(
        "STEP22 lost-event window-ms={} mounted-in-window={appeared} then-sweep-ms={} mounted-after-sweep={}",
        LOST_EVENT_WINDOW.as_millis(),
        after.elapsed.as_millis(),
        mounted_at_path(fixture.slot("lost-event").as_path())
    );
    unmount_quiet(fixture.slot("lost-event").as_path());
    fixture.forget("lost-event", "cc");
}

/// What:
///  One sweep's cost over `count` clones of the checkout's snapshot,
///  each asking for its mount,
///  and how many it attached.
/// Why:
///  The cost is what the sweep pays per run,
///  and a period a heartbeat uses must exceed it,
///  so the arm reads it at two sizes.
fn sweep_over(
    fixture: &Fixture,
    count: usize,
    seed: &str,
) {
    for index in 0..count {
        fixture.make_a_clone_asking(
            format!("sweep-{seed}-{index}").as_str(),
            format!("{seed}{index:02}").as_str(),
        );
    }
    let run: super::zfs_sweep_guest::Run = sweep();
    assert_eq!(
        run.status,
        Some(0),
        "the {count}-clone sweep reached its end: {}",
        run.said
    );
    let attached: usize = (0..count)
        .filter(|index| {
            return mounted_at_path(
                fixture
                    .slot(format!("sweep-{seed}-{index}").as_str())
                    .as_path(),
            );
        })
        .count();
    println!(
        "STEP22 sweep clones={count} ms={} attached={attached}",
        run.elapsed.as_millis()
    );
    assert_eq!(
        attached, count,
        "the sweep attached every clone it was given"
    );
    for index in 0..count {
        unmount_quiet(
            fixture
                .slot(format!("sweep-{seed}-{index}").as_str())
                .as_path(),
        );
        fixture.forget(
            format!("sweep-{seed}-{index}").as_str(),
            format!("{seed}{index:02}").as_str(),
        );
    }
}

/// What:
///  The unmount's own wait:
///  how long `umount` takes with no holder (the floor),
///  how long it refuses with a holder (the path a deadline must not paper over),
///  and how long the holder takes to leave after its signal,
///  which is the forced arm's `T_wait`.
/// Why:
///  Step 9's unmount deadline must cover the verified unmount,
///  and step 17's `T_wait` value is the time a holder really takes to leave.
fn unmount_arm(fixture: &Fixture) {
    let mut plain: Vec<u128> = Vec::new();
    let mut busy: Vec<u128> = Vec::new();
    let mut leaving: Vec<u128> = Vec::new();
    for round in 0..ROUNDS {
        let name: String = format!("unmount-{round}");
        fixture.make_a_clone_asking(name.as_str(), format!("dd{round:02}").as_str());
        let attached: super::zfs_sweep_guest::Run = sweep();
        assert_eq!(
            attached.status,
            Some(0),
            "round {round}: the sweep attached the clone: {}",
            attached.said
        );
        let slot: PathBuf = fixture.slot(name.as_str());
        assert!(
            mounted_at_path(slot.as_path()),
            "round {round}: the clone stood at its slot"
        );
        // The clone's dataset inherits the container's legacy mountpoint, so
        // the kernel's own unmount by path is the call the route makes, not
        // `zfs unmount`, which refuses a legacy dataset by name.
        let started: Instant = Instant::now();
        // What: the plain unmount the arm times, built as the command the bounded wait takes.
        // Why:  the time is the number this arm reads, and a `umount` that never answered would give it none.
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(slot.to_str().expect("a text path"));
        let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
            .expect("the plain unmount runs and answers within the arm's ceiling");
        plain.push(started.elapsed().as_millis());
        assert!(
            unmounted.status.success(),
            "round {round}: the plain unmount was accepted: {}",
            String::from_utf8_lossy(unmounted.stderr.as_slice())
        );
        assert!(
            !mounted_at_path(slot.as_path()),
            "round {round}: the plain unmount took the mount down"
        );
        fixture.forget(name.as_str(), format!("dd{round:02}").as_str());
    }
    for round in 0..ROUNDS {
        let name: String = format!("held-{round}");
        fixture.make_a_clone_asking(name.as_str(), format!("ab{round:02}").as_str());
        let attached: super::zfs_sweep_guest::Run = sweep();
        assert_eq!(
            attached.status,
            Some(0),
            "round {round}: the sweep attached the held clone: {}",
            attached.said
        );
        let slot: PathBuf = fixture.slot(name.as_str());
        assert!(
            mounted_at_path(slot.as_path()),
            "round {round}: the held clone stood at its slot"
        );
        // What: the holder, started in a group of its own and ended with this test thread however the arm ends.
        // Why:  a holder the arm's own signal never reached would keep the mount busy past the round that made it.
        let mut holder_command: Command = Command::new("/bin/sleep");
        holder_command
            .arg("600")
            .current_dir(slot.as_path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let holder: Child = spawn_owned(&mut holder_command).expect("the holder starts");
        std::thread::sleep(Duration::from_millis(200));
        let refused: Instant = Instant::now();
        // What: the unmount of a held mount, built as the command the bounded wait takes.
        // Why:  the refusal is the number this arm reads, and a `umount` that hung would give it none.
        let mut busy_unmount: Command = Command::new("/usr/bin/umount");
        busy_unmount.arg(slot.to_str().expect("a text path"));
        let while_held: Output = output_of_within_bound(&mut busy_unmount, COMMAND_CEILING)
            .expect("the busy unmount runs and answers within the arm's ceiling");
        busy.push(refused.elapsed().as_millis());
        assert!(
            !while_held.status.success(),
            "round {round}: a working directory inside the mount refuses the unmount"
        );
        let signalled: Instant = Instant::now();
        // What: the polite signal the arm times, built as the command the bounded wait takes.
        // Why:  a `kill` that never answered would give the arm no number.
        let mut signal: Command = Command::new("/usr/bin/kill");
        signal.args(["--signal", "TERM", holder.id().to_string().as_str()]);
        let _signal: Output = output_of_within_bound(&mut signal, COMMAND_CEILING)
            .expect("the signal runs and answers within the arm's ceiling");
        // What: `wait_within` reaps the holder this arm signalled, and hands one the signal could not end to the
        //  crate's own reaper once the ceiling has passed.
        // Why:  `Child::wait` waits with no end, and the wait is the number this arm calls `T_wait`.
        let waited: std::io::Result<std::process::ExitStatus> =
            wait_within(holder, COMMAND_CEILING);
        leaving.push(signalled.elapsed().as_millis());
        assert!(
            waited.is_ok(),
            "round {round}: the holder ended after its signal"
        );
        unmount_quiet(slot.as_path());
        assert!(
            !mounted_at_path(slot.as_path()),
            "round {round}: the unmount after the holder ended was accepted"
        );
        fixture.forget(name.as_str(), format!("ab{round:02}").as_str());
    }
    println!(
        "STEP22 unmount holder=none ms={plain:?} mid={}",
        middle(&plain)
    );
    println!(
        "STEP22 unmount holder=present refused-ms={busy:?} mid={}",
        middle(&busy)
    );
    println!(
        "STEP22 forced-arm t-wait-ms={leaving:?} mid={}",
        middle(&leaving)
    );

    // The holder that ignores the polite signal: the arm reads that a `SIGKILL`
    // is what ends it, which is why `T_wait` is a wait and not a promise.
    let name: &str = "unmount-stubborn";
    fixture.make_a_clone_asking(name, "ee");
    let attached: super::zfs_sweep_guest::Run = sweep();
    assert_eq!(
        attached.status,
        Some(0),
        "the stubborn arm's sweep attached the clone: {}",
        attached.said
    );
    let slot: PathBuf = fixture.slot(name);
    // What: the stubborn holder, started in a group of its own and ended with this test thread however the arm ends.
    // Why:  a holder no signal but `SIGKILL` ends must still go when the arm does.
    let mut stubborn_command: Command = Command::new("/bin/sh");
    stubborn_command
        .args(["-c", "trap '' TERM; exec sleep 600"])
        .current_dir(slot.as_path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut stubborn: Child =
        spawn_owned(&mut stubborn_command).expect("the stubborn holder starts");
    std::thread::sleep(Duration::from_millis(200));
    // What: the polite signal to the stubborn holder, built as the command the bounded wait takes.
    // Why:  a `kill` that never answered would hold the guest run.
    let mut polite: Command = Command::new("/usr/bin/kill");
    polite.args(["--signal", "TERM", stubborn.id().to_string().as_str()]);
    let _signal: Output = output_of_within_bound(&mut polite, COMMAND_CEILING)
        .expect("the signal runs and answers within the arm's ceiling");
    std::thread::sleep(Duration::from_millis(500));
    let still: Option<std::process::ExitStatus> = stubborn
        .try_wait()
        .expect("the stubborn holder is asked how it is");
    let killed: Instant = Instant::now();
    // What: the `SIGKILL` that ends the stubborn holder, built as the command the bounded wait takes.
    // Why:  the time it takes is the number this arm prints, and a `kill` that never answered would give it none.
    let mut kill: Command = Command::new("/usr/bin/kill");
    kill.args(["--signal", "KILL", stubborn.id().to_string().as_str()]);
    let _kill: Output = output_of_within_bound(&mut kill, COMMAND_CEILING)
        .expect("the kill runs and answers within the arm's ceiling");
    // What: `wait_within` reaps the holder this arm killed, within the same ceiling.
    // Why:  `Child::wait` waits with no end.
    let _ended: std::io::Result<std::process::ExitStatus> = wait_within(stubborn, COMMAND_CEILING);
    println!(
        "STEP22 forced-arm stubborn-alive-after-term={} kill-ms={}",
        still.is_none(),
        killed.elapsed().as_millis()
    );
    unmount_quiet(slot.as_path());
    fixture.forget(name, "ee");
}

/// What:
///  `T_stop`:
///  how long a transient unit takes to leave its cgroup after its manager is asked to stop it.
/// Why:
///  The forced arm gives a locked unit `T_stop` to leave before it names it,
///  and the design has no provisional value at all.
fn stop_wait_arm() {
    let mut stops: Vec<u128> = Vec::new();
    for round in 0..ROUNDS {
        // The test process's own number keeps a second run in the same guest
        // from meeting a transient unit the first run left behind.
        let unit: String = format!("step22-holder-{}-{round}", std::process::id());
        // What: the transient unit the arm starts, built as the command the bounded wait takes.
        // Why:  a manager that never answered would hold the guest run and give `T_stop` no number.
        let mut start_unit: Command = Command::new("/usr/bin/systemd-run");
        start_unit.args([
            "--unit",
            unit.as_str(),
            "--property",
            "Type=exec",
            "/bin/sleep",
            "600",
        ]);
        let started: Output = output_of_within_bound(&mut start_unit, COMMAND_CEILING)
            .expect("systemd-run runs and answers within the arm's ceiling");
        assert!(
            started.status.success(),
            "round {round}: the unit started: {}",
            String::from_utf8_lossy(started.stderr.as_slice())
        );
        std::thread::sleep(Duration::from_millis(200));
        let asked: Instant = Instant::now();
        // What: the manager's own stop of the unit, built as the command the bounded wait takes.
        // Why:  the time the unit takes to leave is what this arm measures, and a `systemctl` that never answered
        //  would give it none.
        let mut stop: Command = Command::new("/usr/bin/systemctl");
        stop.args(["stop", unit.as_str()]);
        let _stop: Output = output_of_within_bound(&mut stop, COMMAND_CEILING)
            .expect("the stop runs and answers within the arm's ceiling");
        let cgroup: PathBuf = PathBuf::from(format!("/sys/fs/cgroup/system.slice/{unit}.service"));
        while asked.elapsed() < STOP_WAIT_BOUND && cgroup.exists() {
            std::thread::sleep(POLL);
        }
        stops.push(asked.elapsed().as_millis());
        println!(
            "STEP22 forced-arm unit={unit} gone={} stop-ms={}",
            !cgroup.exists(),
            asked.elapsed().as_millis()
        );
        // What: the manager's own `reset-failed` for the unit, built as the command the bounded wait takes.
        // Why:  a `systemctl` that never answered would hold the guest run.
        let mut reset: Command = Command::new("/usr/bin/systemctl");
        reset.args(["reset-failed", unit.as_str()]);
        let _reset: Output = output_of_within_bound(&mut reset, COMMAND_CEILING)
            .expect("the reset runs and answers within the arm's ceiling");
    }
    println!(
        "STEP22 forced-arm t-stop-ms={stops:?} mid={}",
        middle(&stops)
    );
}

/// What:
///  What expiration,
///  removal and the guard's current scope free:
///  the checkout dataset's own bytes,
///  what its snapshot pins,
///  what the clone holds,
///  and what destroying first the clone and then the snapshot gives back.
/// Why:
///  The design asks what expiration,
///  removal and the current guard can free,
///  and the guard prunes only `<dataset>@autosnap_*` of its one configured dataset,
///  so a descendant's hourly and a clone's pinned origin are outside its reach
///  and their measured sizes say what that leaves.
fn retention_arm(fixture: &Fixture) {
    let name: &str = "retention";
    fixture.make_a_clone_asking(name, "ff");
    let attached: super::zfs_sweep_guest::Run = sweep();
    assert_eq!(
        attached.status,
        Some(0),
        "the retention arm's sweep attached the clone: {}",
        attached.said
    );
    let checkout: String = fixture.checkout.clone();
    let clone: String = fixture.clone(name);
    let used_before: u64 = fixture.bytes("used", checkout.as_str());
    println!(
        "STEP22 retention checkout-used={used_before} clone-used={}",
        fixture.bytes("used", clone.as_str())
    );

    // A build-like output the checkout does not track, which an hourly snapshot
    // would pin, written into an ignored folder.
    let output_folder: PathBuf = fixture.root.join(".claude").join("build-output");
    std::fs::create_dir_all(output_folder.as_path()).expect("the build output's folder");
    let block: Vec<u8> = vec![b'x'; 1024 * 1024];
    for index in 0..BUILD_OUTPUT_MIB {
        std::fs::write(
            output_folder.join(format!("block-{index}")),
            block.as_slice(),
        )
        .expect("one write of the build-like output");
    }
    std::thread::sleep(Duration::from_millis(500));
    let written: u64 = fixture.bytes("usedbydataset", checkout.as_str());
    let hourly: String = format!("{checkout}@autosnap_2026-11-25_00:00:00_hourly");
    fixture.zfs_ok(&["snapshot", hourly.as_str()]);
    let with_hourly: u64 = fixture.bytes("usedbysnapshots", checkout.as_str());
    println!(
        "STEP22 retention checkout-written={written} after-hourly-snapshot-pinned={with_hourly}"
    );

    // Removal frees the clone; expiry frees the hourly; the guard could free
    // only a snapshot named like this one on its own configured dataset.
    unmount_quiet(fixture.slot(name).as_path());
    fixture.zfs_ok(&["destroy", "-f", clone.as_str()]);
    let after_removal: u64 = fixture.bytes("used", checkout.as_str());
    fixture.zfs_ok(&["destroy", "-f", hourly.as_str()]);
    let after_expiry: u64 = fixture.bytes("used", checkout.as_str());
    std::fs::remove_dir_all(output_folder.as_path())
        .expect("the arm takes its own build output away");
    let after_output: u64 = fixture.bytes("used", checkout.as_str());
    println!(
        "STEP22 retention after-removal={after_removal} after-expiry={after_expiry} after-output-removed={after_output} freed-by-removal={} freed-by-expiry={}",
        used_before.saturating_sub(after_removal),
        with_hourly
    );
    fixture.forget(name, "ff");
}

/// What:
///  The largest snapshot-destroy request the binding sends,
///  in names and in bytes of encoded input,
///  at three sizes.
/// Why:
///  The design's split needs the largest encoded input one request may carry,
///  and this arm reads it as the request's own bytes rather than estimating it.
fn request_budget_arm(fixture: &Fixture) {
    let device: ZfsDevice = ZfsDevice::open().expect("the guest permits the device");
    let dataset: String = format!("{}/step22-batch", fixture.pool);
    let _destroyed: (bool, String, String) =
        fixture.zfs(&["destroy", "-r", "-f", dataset.as_str()]);
    fixture.zfs_ok(&["create", "-o", "mountpoint=none", dataset.as_str()]);
    for &count in REQUEST_NAMES {
        let names: Vec<String> = (0..count)
            .map(|index| return format!("{dataset}@step22-{index:05}"))
            .collect();
        for name in &names {
            fixture.zfs_ok(&["snapshot", name.as_str()]);
        }
        let borrowed: Vec<&str> = names.iter().map(|name| return name.as_str()).collect();
        let request: Request =
            destroy_snaps(fixture.pool.as_str(), borrowed.as_slice()).expect("the request encodes");
        let input_bytes: usize = request.input_bytes().len();
        let started: Instant = Instant::now();
        let answer: Result<Option<NvList>, DeviceError> =
            device.destroy_snaps(fixture.pool.as_str(), borrowed.as_slice());
        let elapsed: Duration = started.elapsed();
        let outcome: String = match &answer {
            Ok(_answer) => String::from("accepted"),
            Err(error) => format!("refused: {error}"),
        };
        let (_ok, remaining, _error): (bool, String, String) = fixture.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-t",
            "snapshot",
            "-r",
            dataset.as_str(),
        ]);
        println!(
            "STEP22 request-budget names={count} input-bytes={input_bytes} outcome={outcome} ms={} snapshots-left={}",
            elapsed.as_millis(),
            remaining
                .lines()
                .filter(|line| return !line.trim().is_empty())
                .count()
        );
    }
    let _cleaned: (bool, String, String) = fixture.zfs(&["destroy", "-r", "-f", dataset.as_str()]);
}

/// The arm's whole run,
/// in the order a reader reads the record.
#[test]
fn the_step_22_guest_measurements() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    println!(
        "STEP22 pool={} checkout={} container={}",
        fixture.pool, fixture.checkout, fixture.container
    );
    println!(
        "STEP22 workload files={} bytes={}",
        count_files(fixture.root.join("src").as_path()),
        tree_bytes(fixture.root.join("src").as_path())
    );
    walk_rounds(&fixture);
    if std::env::var(GUEST_VARIABLE).is_ok_and(|value: String| return !value.is_empty()) {
        return;
    }
    sweep_cost_arm(&fixture);
    super::zfs_step_22_large_parent::large_parent_sweep_arm(&fixture);
    unmount_arm(&fixture);
    stop_wait_arm();
    retention_arm(&fixture);
    super::zfs_step_22_pinned_output::pinned_output_arm(&fixture);
    request_budget_arm(&fixture);
    println!("STEP22 done");
}

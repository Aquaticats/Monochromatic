//! What:
//!  What one arm's pool and its handler answer,
//!  and the sweeper a forced removal waits beside.
//! Why:
//!  Every one of these reads the guest's own mount table and dataset list,
//!  so an arm judges the pool's answer rather than a command's words,
//!  and the sweeper is the one child an arm keeps beside the wrapper it drives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweeper = arm.startTheSweeper();
//! arm.stopTheSweeper(sweeper);
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    shown,
};
use super::zfs_sweep_guest::{
    command_ok,
    mounted,
    rows_naming,
    sweep,
    zfs,
    zfs_ok,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::{
    UserCachePin,
    write_pin,
};
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::Duration;

/// The folder the release's own pin record lives in,
/// which is `USER_CACHE_PIN_PATH`'s parent.
pub(super) const THE_PIN_FOLDER: &str = "/var/lib/monochromatic-git-policy-cli";

/// How long one Git query or one killed sweeper of this arm may take before its wait ends it:
/// the supervisor's own wall-clock backstop,
/// the value `TIME_BOUND_SECONDS` states
/// (`binary_supervisor_limits.rs`),
/// which only a command that is both not idle and not burning the processor reaches.
const COMMAND_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

impl Arm {
    /// What:
    ///  Mount this arm's cache dataset at the account's cache and pin it.
    /// Why:
    ///  The handler's unmount turn opens the account's cache and checks it against the pin before either `umount2`,
    ///  so every arm whose removal asks the handler for an unmount needs a
    ///  pinned cache and not only the arm about a staged clone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.pinTheCache();
    /// ```
    pub(super) fn pin_the_cache(&self) {
        let dataset: String = format!("{}/cache", self.pool);
        zfs_ok(
            self.sbin.as_str(),
            &["create", "-o", "mountpoint=legacy", dataset.as_str()],
        );
        let cache_path: PathBuf = PathBuf::from("/root/.cache");
        std::fs::create_dir_all(cache_path.as_path()).expect("the account's cache folder is there");
        command_ok(
            "mount",
            &["-t", "zfs", dataset.as_str(), shown(cache_path.as_path())],
        );
        let facts: std::fs::Metadata =
            std::fs::metadata(cache_path.as_path()).expect("the cache's own facts read");
        let pin: UserCachePin = UserCachePin {
            source: dataset,
            root_inode: facts.ino(),
            device: facts.dev(),
        };
        std::fs::create_dir_all(Path::new(THE_PIN_FOLDER)).expect("the pin's folder is made");
        let folder: std::fs::File =
            std::fs::File::open(Path::new(THE_PIN_FOLDER)).expect("the pin's folder opens");
        write_pin(&folder, &pin).expect("the pin is written");
    }

    /// What:
    ///  Run one arm's clone attached at its slot and leave the slot what a real add leaves there,
    ///  which is the state every removal that reaches a pool starts from.
    /// Why:
    ///  The handler is what unmounts a clone,
    ///  and its sweep publishes the slot's identity record on the first observation,
    ///  so an arm that never ran it would meet a handler that refuses the slot it was never told about.
    ///  The add exchanges the clone's copied Git administration for the saved pointer after the mount,
    ///  so the slot must hold that pointer before an arm reads an index or leaves a change:
    ///  with the copy still there a command at the slot writes the copy's index
    ///  and every reading about the slot's changes describes the copy
    ///  (issue 6674).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.attachAtTheSlot();
    /// ```
    pub(super) fn attach_at_the_slot(&self) {
        let attached: super::zfs_sweep_guest::Run = sweep();
        assert_eq!(
            attached.status,
            Some(0),
            "the handler's sweep attaches the clone: {}",
            attached.said
        );
        assert!(
            mounted(self.clone.as_str()),
            "the clone stands at its slot before the arm asks anything of the removal: {}",
            attached.said
        );
        self.exchange_the_administration();
    }

    /// What:
    ///  The index a command at the slot writes,
    ///  as Git itself resolves it there,
    ///  proved to be the registration's.
    /// Why:
    ///  An arm's claim about which index a staged add writes rests on Git's own
    ///  resolution at the slot rather than on a path this fixture computed,
    ///  and the two disagreeing is the defect the arm exists to catch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const index = arm.registrationIndexGitNames(); // <common>/worktrees/<slot>/index
    /// ```
    pub(super) fn registration_index_git_names(&self) -> PathBuf {
        let mut command: Command = Command::new("git");
        command.args([
            "-C",
            shown(self.place.slot.as_path()),
            "rev-parse",
            "--git-path",
            "index",
        ]);
        // What: `output_of_within_bound` runs the query under `COMMAND_CEILING`.
        // Why:  a Git that never answers fails this arm by name instead of holding the suite.
        let answered: std::process::Output = output_of_within_bound(&mut command, COMMAND_CEILING)
            .expect("Git's own answer about the slot's index reads");
        assert!(
            answered.status.success(),
            "Git names the slot's index: {}",
            String::from_utf8_lossy(answered.stderr.as_slice())
        );
        let named: String = String::from_utf8_lossy(answered.stdout.as_slice())
            .trim()
            .to_string();
        let resolved: PathBuf = std::fs::canonicalize(named.as_str())
            .expect("the index Git names at the slot resolves");
        let registration_index: PathBuf =
            std::fs::canonicalize(self.place.registration.join("index").as_path())
                .expect("the registration's index resolves");
        assert_eq!(
            resolved, registration_index,
            "the index Git names at the slot is the registration's, which is the one the cleanliness reading reads"
        );
        return resolved;
    }

    /// What:
    ///  Start the handler's sweep in a loop beside the wrapper,
    ///  so the removal's one `unmount` request is answered.
    /// Why:
    ///  The removal files one request and waits for its receipt,
    ///  and no single sweep can answer a request the wrapper has not filed yet.
    ///  The loop is the arm's own child (`spawn_owned`),
    ///  so it leads a process group of its own and the test thread's fixtures end it however this arm ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const sweeper = arm.startTheSweeper();
    /// arm.stopTheSweeper(sweeper);
    /// ```
    pub(super) fn start_the_sweeper(&self) -> Child {
        let binary: PathBuf = super::support_installed_name::installed_name("sweep");
        // The handler's own words are kept beside the arm's log, because a removal that waits for a receipt is a step
        // whose answer only the handler can give. Its debug lines are printed only where the verbose switch is on, so
        // the sweeper is given it: an arm that reports a receipt's outcome word alone cannot say which reader refused.
        let log: String = the_sweeper_log(self.pool.as_str());
        // The loop's shell starts the handler only when it can open the log: without the folder every round failed
        // unseen, and each removal waited in vain for its receipt.
        std::fs::create_dir_all(SWEEPER_LOG_FOLDER)
            .unwrap_or_else(|error| panic!("{SWEEPER_LOG_FOLDER} is made: {error}"));
        std::fs::File::create(log.as_str())
            .unwrap_or_else(|error| panic!("the sweeper's log {log} opens: {error}"));
        let words: Vec<String> = super::support_installed_name::handler_words(binary.as_path());
        let mut command: Command = Command::new("sh");
        command
            .args([
                "-c",
                "log=\"$1\"; shift; while :; do \"$@\" >> \"$log\" 2>&1; sleep 1; done",
                "sweeper",
                log.as_str(),
                words[0].as_str(),
            ])
            .args(words.iter().skip(1))
            .env("PATH", self.search_path())
            .env("MONOCHROMATIC_VERBOSE", "true")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        return spawn_owned(&mut command).expect("the sweeper starts under the installed name");
    }

    /// End the sweeper this arm started,
    /// and wait for it.
    pub(super) fn stop_the_sweeper(
        &self,
        mut sweeper: Child,
    ) {
        let _signalled: std::io::Result<()> = sweeper.kill();
        // What: `wait_within` reaps the sweeper this arm killed under `COMMAND_CEILING`.
        // Why:  a sweeper that does not go after `SIGKILL` fails here by name instead of holding the arm.
        let _waited: std::io::Result<std::process::ExitStatus> =
            wait_within(sweeper, COMMAND_CEILING);
    }
    /// Make one snapshot of this arm's clone,
    /// named below `OWN_SNAPSHOT_PREFIX`.
    pub(super) fn snapshot(
        &self,
        name: &str,
    ) {
        zfs_ok(
            self.sbin.as_str(),
            &["snapshot", format!("{}@{name}", self.clone).as_str()],
        );
    }

    /// What:
    ///  Every snapshot the pool lists under this arm's clone,
    ///  in the pool's own order and without the dataset's name,
    ///  and nothing when the pool no longer answers for the clone at all.
    /// Why:
    ///  The report a removal prints is compared with the pool's list and not with a list the arm wrote,
    ///  so the arm holds the answer the pool gave at that moment.
    ///  An arm that reads the list after its clone was destroyed asks about a dataset the pool does not hold,
    ///  and a dataset that is gone holds no snapshot:
    ///  the reading is the empty list and not a refusal of `zfs list`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.the_snapshots(); // ['arm-own-a', 'arm-own-b'], or [] once the clone is gone
    /// ```
    pub(super) fn the_snapshots(&self) -> Vec<String> {
        if !self.exists(self.clone.as_str()) {
            return Vec::new();
        }
        let (ok, listed, error): (bool, String, String) = zfs(
            self.sbin.as_str(),
            "zfs",
            &[
                "list",
                "-H",
                "-p",
                "-o",
                "name",
                "-t",
                "snapshot",
                "-r",
                self.clone.as_str(),
            ],
            None,
        );
        assert!(ok, "the clone's snapshots list: {listed}{error}");
        let mut names: Vec<String> = Vec::new();
        for line in listed.lines() {
            let trimmed: &str = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((_, snapshot)) = trimmed.split_once('@') else {
                continue;
            };
            names.push(String::from(snapshot));
        }
        return names;
    }

    /// Whether the pool answers for one dataset name.
    pub(super) fn exists(
        &self,
        dataset: &str,
    ) -> bool {
        let listed: (bool, String, String) = zfs(
            self.sbin.as_str(),
            "zfs",
            &["list", "-H", "-o", "name", dataset],
            None,
        );
        return listed.0;
    }

    /// The plan folder's entries,
    /// which a refusal never creates.
    pub(super) fn plan_entries(&self) -> usize {
        return std::fs::read_dir(plans_folder(self.place.common.as_path()))
            .map_or(0, |entries| return entries.count());
    }

    /// Every mount row naming this arm's clone,
    /// by the pool's own source name.
    pub(super) fn mounts_of_the_clone(&self) -> Vec<String> {
        return rows_naming(self.clone.as_str());
    }
}

/// The folder the sweeper logs stand in:
/// the shared folder of a guest that has one,
/// and an ordinary folder this file makes on a machine without it,
/// such as a GitHub runner.
const SWEEPER_LOG_FOLDER: &str = "/mnt/shared";

/// The file one arm's sweeper writes the handler's own lines into,
/// which the guest's shared folder keeps beside the arm's log.
pub(super) fn the_sweeper_log(pool: &str) -> String {
    return format!("{SWEEPER_LOG_FOLDER}/sweeps-{pool}.log");
}

/// How many bytes from the end of the sweeper's log a failed scene reads.
/// Value:
///  a fixed bound so a long arm's log cannot make a test's failure text unbounded.
const SWEEPER_LOG_TAIL_BYTES: u64 = 8192;

/// How many lines from that tail a failed scene prints.
/// Value:
///  a fixed bound so a person reads the last passes without the whole log.
const SWEEPER_LOG_TAIL_LINES: usize = 20;

/// What:
///  The last bounded lines of one arm's sweeper log,
///  or why they could not be read.
/// Why:
///  Every root pass writes its answer into the guest's shared folder,
///  which a run's artifact does not keep,
///  so a scene whose removal ended unexpectedly shows what root last said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tail = readLastLines(sweeperLog(pool), 8192).slice(-20).join('\n');
/// ```
pub(super) fn the_sweeper_log_tail(pool: &str) -> String {
    let path: String = the_sweeper_log(pool);
    let mut file: std::fs::File = match std::fs::File::open(path.as_str()) {
        Ok(opened) => opened,
        Err(error) => return format!("the sweeper log {path} could not be opened: {error}"),
    };
    let length: u64 = file.metadata().map(|facts| return facts.len()).unwrap_or(0);
    let start: u64 = length.saturating_sub(SWEEPER_LOG_TAIL_BYTES);
    // What: read only the last bounded bytes of the log, skipping earlier passes.
    // Why:  the sweeper runs for the whole removal, so an unbounded read would grow with the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stream.seek(Math.max(0, length - 8192)); const tail = stream.readAll();
    // ```
    if let Err(error) = file.seek(SeekFrom::Start(start)) {
        return format!("the sweeper log {path} could not seek to its last bytes: {error}");
    }
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = file.read_to_end(&mut bytes) {
        return format!("the sweeper log {path} could not be read: {error}");
    }
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
    let lines: Vec<&str> = text.lines().collect();
    let first: usize = lines.len().saturating_sub(SWEEPER_LOG_TAIL_LINES);
    return format!("last lines of {path}:\n{}", lines[first..].join("\n"));
}

//! What:
//!  The executable a fixture's resident service is started from,
//!  its words and its runtime directory,
//!  the two roads to this machine's journal it is kept off,
//!  the thread that starts it so the process's parent-death signal is the one meant,
//!  and the restart the user manager would make when a service has ended.
//! Why:
//!  A service is started for a worktree and restarted at the next connection in production;
//!  a fixture has no manager,
//!  so the words,
//!  the address form and the restart are the fixture's own to reproduce,
//!  and they describe how a service is started rather than the fixture's lifecycle,
//!  which keeps the lifecycle file inside the repository's per-file line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = spawn(serviceExecutable(), [...SERVICE_WORDS, '--journal', journal, '--path', socket]);
//! ```

use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_services_of_the_worktrees::start_fixture_service_in;
use crate::support_resource_limits::ServiceLaunch;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::os::fd::{
    AsRawFd as _,
    FromRawFd as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};

/// What:
///  The journal of the service a fixture starts for `git_dir`,
///  named as production names it:
///  `<fixture>/state/monochromatic-git-policy-cli/service/<instance>`.
/// Why:
///  Production gives each service its own journal,
///  so one service never reads or removes another's note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serviceJournal(fixture, gitDir) // journalOf(fixture.root + '/state/monochromatic-git-policy-cli', instanceOf(gitDir))
/// ```
pub(crate) fn journal_of_a_worktree(
    fixture: &Fixture,
    git_dir: &Path,
) -> PathBuf {
    let instance: String =
        git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            git_dir,
        );
    let wrapper_state: PathBuf = fixture.root.join("state").join(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT
            .current,
    );
    return git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of(
        wrapper_state.as_path(),
        instance.as_str(),
    );
}

/// What:
///  The command that starts the resident service of this build:
/// the one executable followed by the words of its service mode,
/// with no runtime directory and no session bus inherited from the process that runs the tests.
/// Why:
///   The service is a mode of the wrapper's executable (`service_main.rs`),
/// so every control that starts one names these words first and its own options after them.
/// A control must never reach the owner's real user manager:
/// a service that inherited a developer's `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` could make that manager start,
/// or stop,
///  a unit for a throwaway worktree,
/// and hundreds of units of deleted throwaway repositories were measured there on 2026-11-10
/// (`doc/troubleshooting/git-policy-cli-service-units-of-deleted-worktrees.md`).
/// A control that needs a bus or a runtime directory gives its own after this call,
/// so nothing a control starts can find one by inheritance.
///  The two roads to this machine's journal are closed here as well,
///  because a service that takes either writes into a record every session of this machine shares
///  (issue 6385;
///  `doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md`):
///  its standard error is a stream of its own,
///  so `$JOURNAL_STREAM` cannot make the run's stream the journal for it,
///  the trigger itself is taken away,
///  and the socket its own entries go to is a name nothing listens at,
///  so the native road reaches no journal either.
pub fn service_command() -> Command {
    let mut command: Command = Command::new(service_executable());
    command
        .args(git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS)
        // A fixture's service keeps its own Cargo environment: the test runner sets CARGO_BUILD_BUILD_DIR and CARGO_TARGET_DIR
        // for building the tests, and a service that inherited them would fill a worktree's prewarm record at those folders.
        .env_remove("CARGO_BUILD_BUILD_DIR")
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_HOME")
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove(git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE)
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            journal_nobody_listens_at(),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(the_stream_a_fixture_service_writes_to());
    return command;
}

/// The path of the executable that runs as the service when started with the service mode words.
pub fn service_executable() -> &'static str {
    return crate::support_program_names_and_time_bound::built_wrapper();
}

/// What:
///  The stream a fixture's service writes its standard error to,
///  which is a stream of the service's own and never the one the run was given.
/// Why:
///   A service's standard error decides two things at once
///  (`journald_native_the_sink.rs`):
///  whether its lines are written as plain text,
///  and whether it sends them as datagrams to the journal's native socket.
///  A child that inherits the run's stream inherits both,
///  and a run of the suite under a unit has the journal there:
///  on 2026-11-14 this machine's user journal held twelve lines of services saying their release at start,
///  written by debug builds in two agents' worktrees,
///  in those agents' transient scopes.
///  A disposable `HOME` and `XDG_RUNTIME_DIR` move neither,
///  so the stream itself is what a control's service may not be given.
///  The null device is the answer the crate's guide gives a child whose streams nothing reads
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "Own every child,
///  end it on every path").
pub fn the_stream_a_fixture_service_writes_to() -> Stdio {
    return Stdio::null();
}

/// What:
///  A service log that stands in memory,
///  read by its path in this process.
/// Why:
///  The line that ends a stop is given `WARNING_WRITE_CEILING` to be written and is lost after it,
///  so that no slow disk holds the end of a service,
///  and a control that asks for that line cannot read it from a file of a busy disk:
///  on 2026-12-26 a run of 1,838 tests beside each other lost it on a rented machine.
///  A person's service writes to the journal's socket,
///  which waits for no disk either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = new LogInMemory(); spawnService({ log: log.path() }); // log lives until the end of the control
/// ```
pub struct LogInMemory {
    /// The memory file,
    /// open as long as its path is read.
    kept: std::fs::File,
}

/// What:
///  Making a log in memory,
///  and the path another open of it takes.
/// Why:
///  A control opens its service's log by a path,
///  and `/proc/self/fd` gives the memory file one.
impl LogInMemory {
    /// An empty log.
    ///
    /// # Panics
    /// The kernel gives no memory file.
    pub fn new() -> LogInMemory {
        // SAFETY: the name is a literal with its end, and the call takes nothing else of this process.
        let raw: libc::c_int =
            unsafe { libc::memfd_create(c"service-log".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(
            raw >= 0,
            "a log in memory: {}",
            std::io::Error::last_os_error()
        );
        // SAFETY: `memfd_create` returned this descriptor, and nothing else owns it.
        let kept: std::fs::File = unsafe { std::fs::File::from_raw_fd(raw) };
        return LogInMemory {
            kept,
        };
    }

    /// The path that opens this log again,
    /// in this process alone.
    pub fn path(&self) -> PathBuf {
        return PathBuf::from(format!("/proc/self/fd/{}", self.kept.as_raw_fd()));
    }
}

/// What:
///  The journal socket a fixture's service is pointed at:
///  an abstract name of this test process that nothing listens at.
/// Why:
///   The service sends an entry of its own to the journal's native socket even when its standard error is not the journal
///  (`client_journal.rs`,
///  `record_entry_as`),
///  and that path is the machine's and not the fixture's.
///  An address nothing listens at makes the send fail,
///  which is the drop-and-count road the service already takes for a journal that is restarting,
///  so nothing of a control's report reaches a record every session shares.
///  The name carries this process's number,
///  so two runs of the suite at once cannot read each other's attempts.
pub fn journal_nobody_listens_at() -> String {
    return format!("@cli-git-test-journal-nobody-{}", std::process::id());
}

/// Numbers the runtime directories of one test process.
pub static RUNTIME_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///  Makes the runtime directory a fixture's services listen in;
/// no service runs until a worktree asks for one.
/// Why:
///  A socket path holds about a hundred bytes,
/// which the fixture tree's depth does not allow,
/// so the runtime directory is in the short agent scratch directory under the home.
/// A control of the address a long runtime directory takes gives its own instead
///  (`start_fixture_service_in`).
/// Each service gets the parent-death signal,
/// so a control that panics
///  or is killed leaves no service behind.
pub fn start_fixture_service(fixture: &Fixture) -> FixtureService {
    let mut service = fixture.service.lock().expect("the fixture's service lock");
    if let Some(held) = service.as_ref() {
        return held.clone();
    }
    let started: FixtureService = start_fixture_service_in(short_runtime_directory(fixture));
    *service = Some(started.clone());
    return started;
}

/// What:
///  The runtime directory of the fixture's services,
///  without starting a service for a worktree the launch leaves to the command.
/// Why:
///  A control names this directory on the commands it builds,
///  and the directory is the one service in the fixture already listens in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = serviceRuntimeOf(fixture);
/// ```
pub fn service_runtime_of(fixture: &Fixture) -> PathBuf {
    return start_fixture_service(fixture).runtime.clone();
}

/// What:
///  Stops the fixture's service
///  and leaves the fixture starting none for the commands that follow.
/// Why:
///  A control whose record must keep waiting needs the fixture not to start a service of its own
///  behind the runtime directory the command is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopTheService(fixture); // ServiceLaunch.the_command_starts_it = true
/// ```
pub fn stop_the_service(fixture: &Fixture) {
    fixture
        .service
        .lock()
        .expect("the fixture's service lock")
        .as_ref()
        .expect("the fixture's service")
        .stop_all();
    *fixture.service_launch.lock().expect("the service launch") = ServiceLaunch {
        the_command_starts_it: true,
        ..ServiceLaunch::default()
    };
}

/// What:
///  Starts the fixture's service again,
///  as the user manager does when a service has gone.
/// Why:
///  A control that shows the restarted service runs it through the fixture's own service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startTheService(fixture, gitDir);
/// ```
pub fn start_the_service(
    fixture: &Fixture,
    git_dir: &Path,
) {
    *fixture.service_launch.lock().expect("the service launch") = ServiceLaunch::default();
    fixture
        .service
        .lock()
        .expect("the fixture's service lock")
        .as_ref()
        .expect("the fixture's service")
        .serve(fixture, git_dir);
}

/// What:
///  A directory of this fixture's own,
///  short enough to hold a socket name.
/// Why:
///   A Unix socket's name must fit `SUN_LEN`,
/// which is 108 bytes,
/// and a fixture root under a deep checkout does not.
/// A control that bound its socket beside the fixture failed with "path must be shorter than SUN_LEN"
///  on a long checkout and passed on a short one (2026-11-08),
///  so a test depended on how deep the repository sat;
/// and it then depended on the length of the home directory as well (2026-11-15),
///  so the folder now comes from `socket_folder`,
/// which asks every place this account offers and names them when none is short enough.
/// The service's own socket already lives in such a directory,
/// and this is the one place that makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = shortRuntimeDirectory(fixture); // `${HOME}/temp/agent/rt3f9a1c/rt-0`
/// ```
pub fn short_runtime_directory(fixture: &Fixture) -> PathBuf {
    let number: usize = RUNTIME_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let name: String = format!("rt-{number}");
    // The runtime directory is one socket path less its name and the socket's own suffix, and every instance of this
    //  package is `INSTANCE_LENGTH` hexadecimal digits, so the suffix is the same whatever the worktree is.
    let instance: String = "0".repeat(
        git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::INSTANCE_LENGTH,
    );
    let longest_folder: usize =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory(instance.as_str())
            .saturating_sub(1 + name.len());
    let folder: PathBuf = fixture
        .socket_folders
        .lock()
        .expect("the fixture's socket folders")
        .folder("rt", longest_folder);
    let runtime: PathBuf = folder.join(name.as_str());
    std::fs::create_dir_all(runtime.join("monochromatic-git-policy-cli"))
        .expect("runtime directory");
    return runtime;
}

/// What:
///  Starts `command` with `spawn_owned`,
///  from a thread that lives as long as this test process,
/// and returns the child.
/// Why:
///   `PR_SET_PDEATHSIG` is sent when the thread that spawned the child ends,
/// not when the process does.
/// Controls start their services from whichever of their threads gets there first (two worktrees committing at once),
/// so a child spawned there died when that thread's closure returned,
/// and the other thread's commit found its work claimed by a dead service
///  (`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md`).
/// This thread ends only with the process,
/// which is the moment the signal is meant for.
///  The fixture's resident service comes through here,
///  and so does every service a control holds across its own threads,
///  so no control's worker thread is ever such a service's parent;
///  `spawn_owned` gives that service a group of its own as well,
///  which is what reaches the programs the service started
///  (`kill_with_everything_it_started`).
///  A service a control starts and ends by itself goes through `spawn_owned` on that control's own thread instead,
///  because that service is meant to end with the thread.
///  The group is written into this thread's list of owned groups and no other thread's,
///  because a list that ended at a worker thread's end would kill a service that thread was only asked to start.
pub fn spawn_for_the_process_lifetime(command: Command) -> std::io::Result<Child> {
    type Job = (Command, std::sync::mpsc::Sender<std::io::Result<Child>>);
    static SPAWNER: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Job>>> =
        std::sync::OnceLock::new();
    let spawner = SPAWNER.get_or_init(|| {
        let (sender, receiver) = std::sync::mpsc::channel::<Job>();
        std::thread::spawn(move || {
            for (mut job, reply) in receiver {
                let _sent = reply.send(spawn_owned(&mut job));
            }
        });
        return std::sync::Mutex::new(sender);
    });
    let (reply, answer) = std::sync::mpsc::channel();
    spawner
        .lock()
        .expect("the spawner's sender")
        .send((command, reply))
        .expect("the spawner thread runs");
    return answer.recv().expect("the spawner thread answers");
}

/// What:
///  Does what the user manager does when a service has ended:
/// starts the worktree's service again,
/// as production runs it,
///  with no tracer and no fault.
/// Why:
///   The manager owns the socket and starts the service at the next connection.
/// A control that kills the service during a commit relies on that start for the client's resend,
/// so it calls this while the commit runs.
pub fn restart_ended_services(fixture: &Fixture) {
    let service = fixture.service.lock().expect("the fixture's service lock");
    let Some(services) = service.as_ref() else {
        return;
    };
    if services.forget_ended() {
        *fixture.service_launch.lock().expect("the service launch") = ServiceLaunch::default();
        services.serve_worktrees(fixture);
    }
}

/// The runtime directory of the fixture's services,
/// with a service running for every worktree of the fixture,
/// so a wrapped commit takes the route a person's commit takes:
/// the commit path has no other writer.
pub fn service_runtime(fixture: &Fixture) -> Option<PathBuf> {
    let started: FixtureService = start_fixture_service(fixture);
    started.serve_worktrees(fixture);
    return Some(started.runtime.clone());
}

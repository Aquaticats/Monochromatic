//! What:
//!  The services a fixture holds,
//!  one for each worktree under it as in production,
//!  and the acts that start one,
//!  stop them all and forget the ones that ended.
//! Why:
//!  A fixture has no user manager:
//!  in production that manager starts one instance per worktree at its first connection,
//!  so the acts that reproduce that work for a control describe how a service is started
//!  rather than the fixture's own lifecycle,
//!  and the lifecycle file stays inside the repository's per-file line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = startFixtureServiceIn(runtime); service.serve(fixture, gitDir); // one per worktree, on demand
//! ```

use crate::support_fixture_service::{
    Fixture,
    FixtureService,
    kill_with_everything_it_started,
};
use crate::support_fixture_service_readiness::{
    SERVICE_QUIET_WINDOW,
    SOCKET_RELEASE_PATIENCE,
    SignsOfWork,
    end_what_answers,
    service_is_serving,
    wait_until_nothing_listens_or_a_service_serves,
};
use crate::support_fixture_service_start::{
    service_executable,
    journal_nobody_listens_at,
    spawn_for_the_process_lifetime,
};
use crate::support_resource_limits::{
    ServiceLaunch,
    restrict_to_one_cpu,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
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
///  Makes the runtime directory `runtime` the one a fixture's services listen in.
/// Why:
///   A runtime directory too long for a socket path is the case this package's address form exists for,
///  and only a control that chooses the directory can make one that long.
///  The service is started at whatever address `socket_address_of` gives that directory,
///  which is the address the wrapper's own client computes.
pub fn start_fixture_service_in(runtime: PathBuf) -> FixtureService {
    // The socket file stands in a folder of its own, which a socket unit's `DirectoryMode=` makes in production.
    std::fs::create_dir_all(runtime.join("monochromatic-git-policy-cli"))
        .expect("the folder of the sockets");
    return FixtureService {
        children: std::sync::Mutex::new(std::collections::HashMap::new()),
        log_copies: std::sync::Mutex::new(Vec::new()),
        started_by_the_command: std::sync::Mutex::new(Vec::new()),
        patience_for_silence: SOCKET_RELEASE_PATIENCE,
        runtime,
    };
}

/// What:
///  The address the service of the worktree whose own Git directory is `key` listens at.
/// Why:
///  The fixture's stop names a worktree by the key it recorded that worktree under,
///  and the address is the one the wrapper's own client computes from that key.
fn address_of_a_worktree(
    runtime: &Path,
    key: &Path,
) -> Bind {
    let instance: String =
        git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(key);
    return git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(
        runtime,
        instance.as_str(),
    );
}

impl FixtureService {
    /// What:
    ///  Starts the service of the worktree whose own Git directory is `git_dir`,
    ///  and hands back once that service has answered a client with its greeting,
    ///  unless it already runs.
    /// Why:
    ///   In production the manager starts one instance per worktree on its first connection;
    /// the fixture has no manager,
    /// so it starts the instance itself and waits until it greets.
    ///  A listener is not a started service:
    ///  the kernel accepts a connection as soon as the socket is bound,
    ///  and every thread or process the service cannot serve without is started after that,
    ///  so a control that changed the service at the point the kernel accepted could end it at once with status 4
    ///  (`a_listener_that_accepts_a_connection_and_says_nothing_is_not_a_service_that_is_serving`).
    ///  The wait for a greeting is the order this start keeps,
    ///  and `the_fixture_hands_back_a_service_only_after_it_has_greeted` holds it to that order with a stand-in that
    ///  listens first and greets later.
    /// The address is the one `socket_address_of` gives this runtime directory,
    /// which is a socket file where a path fits one socket address and an abstract name where it does not,
    ///  and the service is given the one or the other on its command line.
    ///  A worktree whose service the command starts itself (the launch says so) is recorded here and started by
    ///  nothing,
    ///  so an address a command's own service holds is still one this fixture's stop ends.
    pub fn serve(
        &self,
        fixture: &Fixture,
        git_dir: &Path,
    ) {
        use std::os::unix::process::CommandExt;
        let key: PathBuf = std::fs::canonicalize(git_dir).unwrap_or_else(|_| {
            return git_dir.to_path_buf();
        });
        let mut children = self.children.lock().expect("the fixture's services");
        if children.contains_key(&key) {
            return;
        }
        let launch: ServiceLaunch = fixture
            .service_launch
            .lock()
            .expect("the service launch")
            .clone();
        // What: A worktree whose service the command starts itself is remembered here and started by nothing.
        // Why:  A control arms its fault on the process that writes its commit, and for such a worktree that process
        //       is the service the command starts; the stop below still ends whatever answers at that address.
        if launch.the_command_starts_it {
            self.remember_the_worktree_the_command_starts(key);
            return;
        }
        let instance: String =
            git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
                key.as_path(),
            );
        let address: Bind =
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(
                self.runtime.as_path(),
                instance.as_str(),
            );
        // A service ended a moment ago may still hold the socket; the new one would end with its address in use while the poll below
        //  connected to the old one and called the new one ready.
        // What: A service that still greets after the bound serves this worktree, as the user manager would find its
        //       socket served.
        // Why:  Every path of this program starts the service itself (issue 6386), so a command that met no service can
        //       start one before the manager's restart does; starting another beside it would fail on its address.
        if wait_until_nothing_listens_or_a_service_serves(&address, self.patience_for_silence) {
            self.remember_the_worktree_the_command_starts(key);
            return;
        }
        // What: the note beside the socket names this worktree, as provisioning writes it before production starts a
        //       service, and the service is given the runtime folder holding it.
        // Why:  the service reads the note to learn whose it is, so its start looks at this worktree's waiting records
        //       without any command having to wake it; a folder whose Git directory is gone has no worktree to serve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (exists(gitDir)) recordWorktree(runtime, instance, gitDir); service.env('XDG_RUNTIME_DIR', runtime);
        // ```
        if key.is_dir() {
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::record_worktree(
                self.runtime.as_path(),
                instance.as_str(),
                key.as_path(),
            )
            .expect("the note of the worktree this service serves");
        }
        // A helper that an older program started has the earlier command word in its unit file.
        let words: &[&str] = if launch.earlier_command_word {
            git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::EARLIER_SERVICE_WORDS
        } else {
            git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS
        };
        let mut command: Command = match launch.prefix.split_first() {
            Some((program, rest)) => {
                let mut prefixed: Command = Command::new(program);
                prefixed.args(rest).arg(service_executable()).args(words);
                prefixed
            }
            None => {
                let mut plain: Command = Command::new(service_executable());
                plain.args(words);
                plain
            }
        };
        command.args(["--journal"]).arg(
            crate::support_fixture_service_start::journal_of_a_worktree(fixture, key.as_path()),
        );
        match &address {
            Bind::Path(path) => {
                command.arg("--path").arg(path);
            }
            Bind::Abstract(name) => {
                command.arg("--abstract").arg(name);
            }
            Bind::Inherited => panic!("the fixture's service names the address it listens at"),
        }
        let (kept_log, when_the_copy_ends): (std::os::fd::OwnedFd, std::sync::mpsc::Receiver<()>) =
            crate::support_fixture_service_log::kept_stderr_pipe(fixture.root.as_path())
                .expect("a pipe for the service's log");
        command.stderr(Stdio::from(kept_log));
        self.log_copies
            .lock()
            .expect("the fixture's log copies")
            .push(when_the_copy_ends);
        command
            .arg("--instance")
            .arg(instance.as_str())
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", fixture.root.join("bin").display()),
            )
            .env("HOME", fixture.root.join("home"))
            // What: the runtime folder of this fixture's services, which holds the worktree note beside the socket.
            // Why:  the service reads its note from the runtime directory of the session it runs in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // process.env.XDG_RUNTIME_DIR = runtime;
            // ```
            .env("XDG_RUNTIME_DIR", self.runtime.as_path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG)
            // The identity the person's own configuration gives their Git, which a push that merges (a lost race) needs.
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            // The road of the service's own entries to the journal's native socket, which is this machine's path and
            //  not the fixture's: an address nothing listens at is where they go instead (issue 6385).
            .env(
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
                journal_nobody_listens_at(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        for (name, value) in fixture
            .service_environment
            .lock()
            .expect("the service environment")
            .iter()
        {
            command.env(name, value);
        }
        // What: no group and no parent-death signal are asked for here.
        // Why:  `spawn_for_the_process_lifetime` starts this child with `spawn_owned`, which sets both: a group of its
        //       own, so that `kill_with_everything_it_started` reaches a traced service and its children, and a
        //       parent-death signal whose parent is the thread that lives as long as this test process.
        if launch.single_cpu {
            // SAFETY: the closure runs in the child between fork and exec and calls only `sched_getaffinity` and `sched_setaffinity`.
            unsafe {
                command.pre_exec(restrict_to_one_cpu);
            }
        }
        for (kind, soft, hard) in launch.limits {
            // SAFETY: the closure runs in the child between fork and exec and calls only `setrlimit`, which is async-signal-safe.
            unsafe {
                command.pre_exec(move || {
                    return kind.apply(soft, hard);
                });
            }
        }
        let child: Child =
            spawn_for_the_process_lifetime(command).expect("the fixture's commit service starts");
        let service_pid: u32 = child.id();
        children.insert(key.clone(), child);
        let mut signs: SignsOfWork = SignsOfWork::of(service_pid);
        let began: std::time::Instant = std::time::Instant::now();
        let mut last_change: std::time::Instant = std::time::Instant::now();
        while !service_is_serving(&address) {
            // A service that has ended will never listen, so waiting out the patience for it only hides how it ended. A
            //  control whose fault may keep the service from starting (a disk that is full from its first write) goes on
            //  once the service has ended or a short wait has passed: what the client then says is the control's to check.
            let ended: Option<std::process::ExitStatus> =
                children.get_mut(&key).and_then(|started| {
                    return started.try_wait().ok().flatten();
                });
            if launch.may_fail_to_start {
                if ended.is_some() || began.elapsed() > std::time::Duration::from_secs(20) {
                    return;
                }
            } else if let Some(status) = ended {
                children.remove(&key);
                panic!(
                    "the fixture's commit service ended ({status}) before it listened at {}; what it wrote to its log is in this test's output",
                    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::address_text(&address)
                );
            }
            // A service that is starting on a loaded host is working: it reads its configuration, opens its log and binds
            //  its socket. The fixture ends the wait on the service's own silence, never on the clock, because six
            //  concurrent cases once reached a stated minute while every service was still starting (report
            //  kill-sweeps-reach-the-calls-they-name-1, 2026-11-09).
            if signs.changed(service_pid) {
                last_change = std::time::Instant::now();
            }
            assert!(
                last_change.elapsed() < SERVICE_QUIET_WINDOW,
                "the fixture's commit service at {} showed no sign of work for {:?} while it was starting",
                git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::address_text(&address),
                SERVICE_QUIET_WINDOW
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// The process IDs of the running services,
    /// for a control that changes a limit in place or signals one.
    pub fn process_ids(&self) -> Vec<u32> {
        let children = self.children.lock().expect("the fixture's services");
        return children.values().map(Child::id).collect();
    }

    /// What:
    ///  Ends every service that answers for a worktree of this fixture,
    ///  so the next wrapped command starts one by the launch the fixture holds then:
    ///  what the user manager does when a service has gone.
    /// Why:
    ///  The services this fixture started are killed,
    ///  and a service a command of this tree started itself answers under the fixture's own runtime directory too,
    ///  so it is asked to retire:
    ///  a stop that left it listening would keep the worktree served by a service the fixture did not start,
    ///  and would report the fixture's own service as still there after a minute.
    pub fn stop_all(&self) {
        let mut children = self.children.lock().expect("the fixture's services");
        let mut keys: Vec<PathBuf> = Vec::new();
        for (key, child) in children.iter_mut() {
            kill_with_everything_it_started(child);
            // Reaping the child is not the service's end when a tracer is the child: the socket answers until the service is gone.
            keys.push(key.clone());
        }
        // What: The worktrees whose service the command starts are this stop's too.
        // Why:  A service the command started answers at the same kind of address, and the fixture recorded those
        //       worktrees when it was told to leave their start to the command.
        let mut started_by_the_command = self
            .started_by_the_command
            .lock()
            .expect("the worktrees whose service the command starts");
        keys.append(&mut started_by_the_command);
        for key in &keys {
            end_what_answers(&address_of_a_worktree(
                self.runtime.as_path(),
                key.as_path(),
            ));
        }
        children.clear();
    }

    /// What:
    ///  Records a worktree whose service the command starts itself,
    ///  once,
    ///  so the fixture's stop reaches whatever answers at that worktree's address.
    /// Why:
    ///  Every wrapped command asks for the runtime directory again,
    ///  so the same worktree is offered many times.
    fn remember_the_worktree_the_command_starts(
        &self,
        key: PathBuf,
    ) {
        let mut started = self
            .started_by_the_command
            .lock()
            .expect("the worktrees whose service the command starts");
        if !started.contains(&key) {
            started.push(key);
        }
    }

    /// What:
    ///  Forgets the services that ended on their own,
    /// so that the next start of their worktree's service runs again.
    /// Why:
    ///   The fixture has no manager,
    /// and a service that is recorded as running is never started again,
    /// ended or not.
    ///
    /// Returns whether any service had ended.
    pub fn forget_ended(&self) -> bool {
        let mut children = self.children.lock().expect("the fixture's services");
        let ended: Vec<PathBuf> = children
            .iter_mut()
            .filter_map(|(key, child)| {
                return child.try_wait().ok().flatten().map(|_| {
                    return key.clone();
                });
            })
            .collect();
        for key in &ended {
            children.remove(key);
        }
        return !ended.is_empty();
    }

    /// Starts the service of every worktree under the fixture root that has none yet:
    /// the repositories and the linked worktrees a control made,
    /// found as Git finds them.
    pub fn serve_worktrees(
        &self,
        fixture: &Fixture,
    ) {
        for git_dir in worktree_git_dirs(fixture.root.as_path(), 4) {
            self.serve(fixture, git_dir.as_path());
        }
    }
}

/// The own Git directories of the worktrees under `directory`,
/// down to `depth` levels:
/// a `.git` directory is its worktree's Git directory,
/// and a `.git` file names a linked worktree's.
/// Bare repositories have no worktree and are not listed.
pub fn worktree_git_dirs(
    directory: &Path,
    depth: usize,
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let Ok(entries) = std::fs::read_dir(directory) else {
        return found;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let name = entry.file_name();
        if name == ".git" {
            if path.is_dir() {
                found.push(path);
            } else if let Ok(text) = std::fs::read_to_string(&path)
                && let Some(target) = text.lines().find_map(|line| {
                    return line.strip_prefix("gitdir: ");
                })
            {
                found.push(directory.join(target));
            }
        } else if depth > 0 && name != "node_modules" && path.is_dir() && !path.is_symlink() {
            found.extend(worktree_git_dirs(path.as_path(), depth - 1));
        }
    }
    return found;
}

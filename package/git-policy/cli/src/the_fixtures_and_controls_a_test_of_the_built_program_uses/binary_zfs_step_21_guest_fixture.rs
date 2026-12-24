//! What:
//!  The guest fixture plan step 21's arms add worktrees from:
//!  the repository the arms commit their state into,
//!  the environment every command runs with,
//!  and the one add the arms drive,
//!  which mounts the clone when the route's own intent asks for it.
//! Why:
//!  Each arm needs a clean checkout,
//!  a wrapper it starts as `git`,
//!  and an add whose mount the arm makes at the moment it chooses,
//!  so one struct owns those and the records a slot leaves behind.
//!  The layout it stands on,
//!  the guest variables and the readings of a mount are `binary_zfs_step_21_guest_layout.rs`'s,
//!  and the state an arm commits is `binary_zfs_step_21_guest_repository.rs`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = Fixture.prepare(); const added = fixture.add('pnpm-0'); fixture.clear('pnpm-0');
//! ```

#![cfg(target_os = "linux")]

use super::zfs_step_21_guest_layout::{
    ADD_WAIT,
    POLL,
    POOL_VARIABLE,
    REAL_GIT,
    ROOT_VARIABLE,
    SBIN_VARIABLE,
    dataset_stands,
    make_the_layout,
    the_intent_says_mount,
};
use super::zfs_sweep_guest::{
    prepare_the_store,
    required,
    unmount_at,
    write_configuration,
    write_passing_probe_record,
};
use crate::support_observation_bound::{
    exited_without_reaping,
    output_of_the_wait,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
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

/// How long one command this fixture starts may take before the wait ends it:
/// the supervisor's own wall-clock backstop,
/// the value `TIME_BOUND_SECONDS` states
/// (`binary_supervisor_limits.rs`),
/// which only a command that is both not idle and not burning the processor reaches.
const COMMAND_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

/// What one add came to.
pub(super) struct AddRound {
    /// The wall time from the command's start to its end.
    pub(super) elapsed: Duration,
    /// The status the command exited with.
    pub(super) status: Option<i32>,
    /// What the command printed on both streams.
    pub(super) said: String,
}

/// The fixture one run of the arms holds:
/// the design's layout,
/// a repository,
/// and the wrapper's own link.
pub(super) struct Fixture {
    /// The checkout root,
    /// which is the mount point of the checkout dataset.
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

impl Fixture {
    /// Make the design's layout,
    /// the repository and the wrapper's link.
    pub(super) fn prepare() -> Fixture {
        let root: PathBuf = PathBuf::from(required(ROOT_VARIABLE));
        let pool: String = required(POOL_VARIABLE);
        let sbin: String = required(SBIN_VARIABLE);
        let (checkout, container): (String, String) = make_the_layout(&sbin, &pool, root.as_path());
        let fixture: Fixture = Fixture {
            root,
            pool,
            sbin,
            checkout,
            container,
        };
        fixture.make_the_repository();
        fixture.make_the_worktrees_folder();
        // Every arm of this run but the queued half of the pair times a tool's own run, and an add hands that work to a
        // commit service wherever one can answer, so the fixture's session is where no service can be bound. The arm that
        // starts its own service opens the address for the rounds it measures.
        fixture.close_the_service_address();
        fixture.publish_the_readiness();
        write_passing_probe_record();
        prepare_the_store(fixture.root.as_path());
        write_configuration(fixture.root.as_path(), None, None);
        fixture.make_the_wrapper_link();
        return fixture;
    }

    /// The checkout root.
    pub(super) fn root(&self) -> &Path {
        return self.root.as_path();
    }

    /// The folder Git's common directory is.
    pub(super) fn common(&self) -> PathBuf {
        return self.root.join(".git");
    }

    /// The records' home folder.
    pub(super) fn home_records(&self) -> PathBuf {
        return self.common().join("monochromatic-git-policy-cli");
    }

    /// The folder each arm runs with as `HOME`,
    /// outside the checkout so the source stays clean and so every install of one round reads one store.
    pub(super) fn home_folder(&self) -> PathBuf {
        return PathBuf::from("/root/step21-home");
    }

    /// The session's runtime folder,
    /// short enough that the service's socket fits one address.
    pub(super) fn runtime_folder(&self) -> PathBuf {
        return PathBuf::from("/root/r");
    }

    /// The folder the wrapper's link sits in.
    pub(super) fn bin_folder(&self) -> PathBuf {
        return PathBuf::from("/root/step21-bin");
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

    /// The folder a control arm works in,
    /// on the checkout dataset,
    /// so a control and the clone's own preparation differ only by the filesystem the work happens on.
    pub(super) fn control(
        &self,
        arm: &str,
        round: usize,
    ) -> PathBuf {
        return self
            .root
            .join(".step21")
            .join(arm)
            .join(format!("round-{round}"));
    }

    /// The wrapper started as `git`,
    /// in a folder of its own.
    pub(super) fn wrapper_git(&self) -> PathBuf {
        return self.bin_folder().join("git");
    }

    /// The environment every command runs with,
    /// so no host variable reaches it and every arm searches the same path.
    pub(super) fn environment(
        &self,
        program_folder: &Path,
    ) -> Vec<(String, String)> {
        return vec![
            (
                String::from("PATH"),
                format!(
                    "{}:{}:/usr/local/bin:/root/.cargo/bin:/usr/bin:/bin",
                    program_folder.display(),
                    self.bin_folder().display()
                ),
            ),
            (
                String::from("HOME"),
                self.home_folder().display().to_string(),
            ),
            (
                String::from("XDG_RUNTIME_DIR"),
                self.runtime_folder().display().to_string(),
            ),
            // The toolchain the guest was prepared with lives under root's own folders, and the fixture's home is not root's.
            (String::from("CARGO_HOME"), String::from("/root/.cargo")),
            (String::from("RUSTUP_HOME"), String::from("/root/.rustup")),
            // The repair says which branch it took only in this log, and an arm reads branches as evidence.
            (String::from("MONOCHROMATIC_VERBOSE"), String::from("true")),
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

    /// The address a commit service of this repository would listen on,
    /// from the session folder and the instance its common directory names.
    /// Why:
    ///  An add hands the relinking of the copied package state to a service,
    ///  and this is where that service would sit,
    ///  so an arm that needs the work done in the add names this address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const address = socketPath(runtimeFolder, instanceOf(commonDir));
    /// ```
    pub(super) fn service_address(&self) -> PathBuf {
        let instance: String = instance_of(self.common().as_path());
        return socket_path(self.runtime_folder().as_path(), instance.as_str());
    }

    /// What:
    ///  Make no commit service able to answer this repository,
    ///  by putting a folder where the service's address would sit.
    /// Why:
    ///  The add hands the relinking over wherever a service can be started,
    ///  and the arm that times pnpm's own run needs the inline case,
    ///  which is what a service that cannot bind its address leaves the add.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rmSync(address, { force: true }); mkdirSync(address, { recursive: true });
    /// ```
    pub(super) fn close_the_service_address(&self) {
        let address: PathBuf = self.service_address();
        let _stale: std::io::Result<()> = std::fs::remove_file(address.as_path());
        std::fs::create_dir_all(address.as_path()).expect("the folder where the address would sit");
    }

    /// The address back and no folder where it sits,
    /// so a service an arm starts itself can bind it.
    pub(super) fn open_the_service_address(&self) {
        let address: PathBuf = self.service_address();
        let _gone: std::io::Result<()> = std::fs::remove_dir_all(address.as_path());
    }

    /// One command in the fixture's environment,
    /// which must succeed.
    pub(super) fn run(
        &self,
        program: &Path,
        arguments: &[&str],
        directory: &Path,
    ) -> Output {
        let mut command_line: Command = Command::new(program);
        command_line
            .args(arguments)
            .current_dir(directory)
            .env_clear();
        for (key, value) in self.environment(Path::new("/usr/bin")) {
            command_line.env(key, value);
        }
        let output: Output = output_of_within_bound(&mut command_line, COMMAND_CEILING)
            .unwrap_or_else(|error| panic!("{program:?} could not start: {error}"));
        assert!(
            output.status.success(),
            "{program:?} {arguments:?} in {} was refused: {}",
            directory.display(),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return output;
    }

    /// One real Git command in the checkout,
    /// which must succeed.
    pub(super) fn git(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.run(Path::new(REAL_GIT), arguments, self.root.as_path());
    }

    /// Run the wrapper's own add,
    /// which is the ZFS clone route,
    /// mounting the clone when its intent appears and calling `before` first
    /// when the arm asks.
    pub(super) fn add(
        &self,
        name: &str,
        before_the_mount: Option<&mut dyn FnMut(&Path)>,
    ) -> AddRound {
        let slot: PathBuf = self.slot(name);
        let clone: String = self.clone(name);
        let mut hook: Option<&mut dyn FnMut(&Path)> = before_the_mount;
        let started: Instant = Instant::now();
        let mut command_line: Command = Command::new(self.wrapper_git());
        command_line
            .args(["worktree", "add", slot.to_str().expect("a text path")])
            .current_dir(self.root.as_path())
            .env_clear();
        for (key, value) in self.environment(Path::new("/usr/bin")) {
            command_line.env(key, value);
        }
        command_line.stdout(Stdio::piped()).stderr(Stdio::piped());
        // What: the wrapper's add, started in a group of its own and ended with this test thread however the arm ends.
        // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next one.
        let child: Child = spawn_owned(&mut command_line).expect("the wrapper starts");
        let pid: libc::pid_t =
            libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
        let mut attach_made: bool = false;
        while started.elapsed() < ADD_WAIT {
            // What: `exited_without_reaping` answers whether the add ended and leaves it unreaped.
            // Why:  `wait_under_bound` below reaps it under `ADD_WAIT`, and a `try_wait` here would reap it first.
            if exited_without_reaping(pid) {
                break;
            }
            if !attach_made
                && slot.is_dir()
                && dataset_stands(self.sbin.as_str(), clone.as_str())
                && the_intent_says_mount(self.sbin.as_str(), clone.as_str())
            {
                if let Some(call) = hook.take() {
                    call(slot.as_path());
                }
                let mut mount: Command = Command::new("/usr/bin/mount");
                mount.args([
                    "-t",
                    "zfs",
                    "-o",
                    "nosuid,nodev",
                    clone.as_str(),
                    slot.to_str().expect("a text path"),
                ]);
                // What: `output_of_within_bound` runs the mount under `COMMAND_CEILING`.
                // Why:  a mount that never answers fails this arm by name instead of holding it.
                let output: Output =
                    output_of_within_bound(&mut mount, COMMAND_CEILING).expect("mount starts");
                assert!(
                    output.status.success(),
                    "the mount of {clone} at the slot was refused: {}",
                    String::from_utf8_lossy(output.stderr.as_slice())
                );
                attach_made = true;
            }
            std::thread::sleep(POLL);
        }
        // What: `output_of_the_wait` waits for the add under `ADD_WAIT` and drains both its pipes.
        // Why:  the add's output is what this arm reports, and `wait_with_output` waits with no bound of its own;
        //       the loop above only watches for the mount's moment, so the add is waited for here,
        //       and the group is the add's own number, which `spawn_owned` made it lead,
        //       so an add that reaches the bound ends with what it started.
        let output: Output = output_of_the_wait(child, pid, ADD_WAIT);
        return AddRound {
            elapsed: started.elapsed(),
            status: output.status.code(),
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
    /// registration and records away,
    /// so the next round starts from nothing.
    pub(super) fn clear(
        &self,
        name: &str,
    ) {
        let slot: PathBuf = self.slot(name);
        let clone: String = self.clone(name);
        unmount_at(slot.as_path());
        let origin: Option<String> = self.origin_of(name);
        self.zfs_ignored(&["destroy", "-r", "-f", clone.as_str()]);
        if let Some(snapshot) = origin {
            self.zfs_ignored(&["destroy", "-f", snapshot.as_str()]);
        }
        let _folder: std::io::Result<()> = std::fs::remove_dir_all(slot.as_path());
        let _records: std::io::Result<()> = std::fs::remove_dir_all(self.home_records().as_path());
        let _pruned: Output = self.run(
            Path::new(REAL_GIT),
            &["worktree", "prune"],
            self.root.as_path(),
        );
    }
}

//! What:
//! One disposable machine for the controls of a removed worktree's service and of the files an instance keeps:
//! a repository with linked worktrees' administrative directories,
//! a short runtime directory whose addresses are paths,
//! and a state directory with the journals an instance leaves there.
//! Why:
//! The controls of the survey,
//! of the files an instance keeps and of the ending of its service share the same world:
//! a checkout's Git directory with linked worktrees under it,
//! one address per instance,
//! and the journal folder the service is started with.
//!  The runtime directory is short on purpose:
//! a socket address carries 107 bytes of path (`service_instance.rs`),
//! so a runtime directory under the build folder makes every address an abstract name,
//! and an abstract name has no socket file,
//! no note beside it and no claim a takeover makes.
//!  No manager is recorded here:
//! the service of this release is a process the wrapper starts,
//! and its records are files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const machine = machine('units-survey'); // { root, runtime, state, folders() }
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::WATCH_DIRECTORY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    socket_path,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    track_for_this_thread,
};
use std::path::PathBuf;

/// The record the journal keeps of a landing that is in flight.
const LANDING_RECORD_DIRECTORY: &str = "busy";

/// What:
///  Makes every entry of a journal,
/// and the folder itself,
/// older than the longest a client of it can read it.
/// Why:
///   A journal whose records are younger is kept by the cleanup however long its worktree has been gone,
/// so a control that needs a journal the cleanup may remove ages it instead of waiting.
pub fn age_a_journal(journal: &std::path::Path) {
    // The age every entry and the folder are given: one second past the longest a client may still read a record.
    let past: std::time::Duration = A_FINISHED_RECORD_IS_READ + std::time::Duration::from_secs(1);
    if let Ok(listing) = std::fs::read_dir(journal) {
        for entry in listing.flatten() {
            age_by(entry.path().as_path(), past);
        }
    }
    age_by(journal, past);
}

/// What:
///  Move a path's times `older` into the past,
/// without following a symbolic link and without waiting for that age to pass.
/// Why:
///   The product decides from a file's own time,
/// so a control that needs an old one sets that time rather than sleeping;
/// the directory needs no write permission for this and a fixture may have none.
fn age_by(
    path: &std::path::Path,
    older: std::time::Duration,
) {
    // The instant the path is given, counted back from now.
    let when: std::time::SystemTime = std::time::SystemTime::now()
        .checked_sub(older)
        .expect("a fixture time after the epoch");
    std::fs::File::open(path)
        .expect("a fixture path to age")
        .set_modified(when)
        .expect("a fixture time to age");
}

/// What:
///  Writes one claim watch note into `journal` that names `git_dir`,
///  in the format `service_claim_watch.rs` writes.
/// Why:
///   The notes are what a look at the after-commit work lists,
/// and a control of a journal's cleanup needs a note that names a repository that is there
/// and one that names a repository that is gone,
/// without waiting for a service to write one.
pub fn write_a_claim_watch_note(
    journal: &std::path::Path,
    git_dir: &std::path::Path,
) {
    use std::os::unix::ffi::OsStrExt as _;
    // The folder the notes sit in.
    let folder: PathBuf = journal.join(WATCH_DIRECTORY);
    std::fs::create_dir_all(&folder).expect("claim watch folder");
    // The bytes of the Git directory, as the note spells them.
    let hex: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
        git_dir.as_os_str().as_bytes(),
    );
    std::fs::write(
        folder.join("0123456789abcdef-0.watch"),
        format!("claim-watch-1 {hex}\n"),
    )
    .expect("a note of the claim watch");
}

/// The count of the machines this process has made,
/// so two controls that ask for the same name never share a runtime directory.
static MACHINES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// One repository and one short runtime directory on disk:
/// a checkout's Git directory with linked worktrees' administrative directories under it.
pub struct Machine {
    /// The fixture root,
    /// which holds the repository and the state directory.
    pub root: PathBuf,
    /// The user's runtime directory,
    /// which holds the socket files,
    /// the notes and the claim files.
    pub runtime: PathBuf,
    /// The user's state directory,
    /// which holds the journals.
    pub state: PathBuf,
}

/// What:
///  A runtime directory short enough that every address of an instance name is a path,
///  made under the home directory's own scratch folder and removed when the control's thread ends.
/// Why:
///   A socket address carries 107 bytes of path (`service_instance.rs`),
/// and the fixture root under the build directory is longer than that for the instance names this program writes,
/// so every address there would be an abstract name,
/// which has no socket file,
///  no note beside it and no claim a takeover makes.
/// The folder is the one place a control may make a path short enough
/// (`service_instance_tests.rs` makes its longest name here too).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = aShortRuntimeDirectory(); // $HOME/temp/agent/s<pid>-<n>
/// ```
pub fn a_short_runtime_directory() -> PathBuf {
    // What: The home directory, which holds the scratch folder.
    // Why:  the short runtime directory must be outside the build folder, whose path is too long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = env.HOME;
    // ```
    let home: PathBuf = PathBuf::from(
        std::env::var_os("HOME").expect("a home directory for the runtime directory"),
    );
    // What: The directory's name: this process's number and this call's own count.
    // Why:  one directory per call, short enough that `socket_path` still fits an address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(home, 'temp/agent', `s${process.pid}-${MACHINES.fetch_add(1)}`);
    // ```
    let runtime: PathBuf = home.join("temp/agent").join(format!(
        "s{}-{}",
        std::process::id(),
        MACHINES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _stale = std::fs::remove_dir_all(&runtime);
    // What: The folder the instance's own files live in, made inside it.
    // Why:  a note and a claim are written into it, and a socket file is bound there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(runtime, SOCKET_DIRECTORY), { recursive: true });
    // ```
    std::fs::create_dir_all(runtime.join(SOCKET_DIRECTORY)).expect("runtime directory");
    // What: The longest runtime directory whose socket path still fits one address, for the instance names this
    //       program writes.
    // Why:  a longer one makes every address an abstract name, and a control of the note, the socket file or the
    //       claim would then test a state no machine of this shape makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(runtime.length <= longestRuntimeDirectory('0'.repeat(INSTANCE_LENGTH)));
    // ```
    assert!(
        runtime.as_os_str().len()
            <= crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory(
                "0".repeat(crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::INSTANCE_LENGTH)
                    .as_str()
            ),
        "the runtime directory {} is too long for a path address, so this machine would test an abstract name",
        runtime.display()
    );
    track_for_this_thread(runtime.as_path());
    return runtime;
}

/// What:
///  A machine in the agent scratch directory:
///  the root and the state directory of a control's own,
///  and a runtime directory short enough that every address is a path.
/// Why:
///   The runtime directory is the part a person chooses and the part an address must fit inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = machine('units-survey'); // { root, runtime, state, folders() }
/// ```
pub fn machine(name: &str) -> Machine {
    // The fixture root this control's repository and state directory sit in.
    let root: PathBuf = fixture(name);
    // The runtime directory, short enough that every address is a path.
    let runtime: PathBuf = a_short_runtime_directory();
    // The state directory the journals sit in.
    let state: PathBuf = root.join("state");
    std::fs::create_dir_all(&state).expect("state directory");
    return Machine {
        root,
        runtime,
        state,
    };
}

impl Machine {
    /// The folders the survey and the sweep read.
    pub fn folders(&self) -> UnitFolders<'_> {
        return UnitFolders {
            runtime_dir: self.runtime.as_path(),
            state_dir: Some(self.state.as_path()),
        };
    }

    /// The administrative directory a linked worktree named `name` has,
    /// made when `present` and otherwise only named.
    pub fn linked(
        &self,
        name: &str,
        present: bool,
    ) -> PathBuf {
        // The common directory a linked worktree's own directory sits under.
        let common: PathBuf = self.root.join("repository/.git");
        // The administrative directory of the linked worktree.
        let admin: PathBuf = common.join("worktrees").join(name);
        if present {
            std::fs::create_dir_all(&admin).expect("administrative directory");
        } else {
            std::fs::create_dir_all(&common).expect("common directory");
        }
        return admin;
    }

    /// The address the service of `instance` is asked at.
    pub fn address_of(
        &self,
        instance: &str,
    ) -> Bind {
        return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(
            self.runtime.as_path(),
            instance,
        );
    }

    /// What:
    ///  Binds the address of `instance` and answers the listener,
    ///  which is what a running service holds.
    /// Why:
    ///   A control of a live service needs an address the kernel answers for,
    /// and the address of a machine here is a path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.listeningOn(instance) // the listener a service of this instance holds
    /// ```
    pub fn listening_on(
        &self,
        instance: &str,
    ) -> std::os::unix::net::UnixListener {
        return bind_the_address(&self.address_of(instance));
    }

    /// What:
    ///  Writes a plain file where the socket of `instance` goes,
    ///  which is what a service killed at any instruction leaves.
    /// Why:
    ///   A socket file whose process is gone refuses a connection and is not removed by the kernel,
    /// and that is the file a sweep has to clear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.aKilledServicesSocketOf(instance); // a file nothing listens at
    /// ```
    pub fn a_killed_services_socket_of(
        &self,
        instance: &str,
    ) {
        std::fs::write(socket_path(self.runtime.as_path(), instance), b"listening")
            .expect("the socket file a killed service left");
    }

    /// The journal folder of an instance,
    /// made as the command that starts a service names it.
    pub fn journal_of(
        &self,
        instance: &str,
    ) -> PathBuf {
        // The wrapper's own folder inside the state directory.
        let wrapper_state: PathBuf = self.state.join(SERVICE_UNIT.current);
        // The journal folder of this instance.
        let journal: PathBuf = journal_of(wrapper_state.as_path(), instance);
        std::fs::create_dir_all(&journal).expect("journal folder");
        return journal;
    }

    /// A journal as a service of a worktree that committed leaves it:
    /// the finished batches it remembers,
    /// and the landing record that is empty once nothing is in flight.
    pub fn settled_journal_of(
        &self,
        instance: &str,
    ) -> PathBuf {
        // The journal folder of this instance.
        let journal: PathBuf = self.journal_of(instance);
        std::fs::write(journal.join(format!("1.{DONE_EXTENSION}")), b"seq=1\n")
            .expect("a finished batch");
        std::fs::write(journal.join(format!("2.{DONE_EXTENSION}")), b"seq=2\n")
            .expect("a finished batch");
        std::fs::create_dir_all(journal.join(LANDING_RECORD_DIRECTORY))
            .expect("the landing's record");
        return journal;
    }

    /// The same journal as one of a worktree that was removed long after its last commit:
    /// every record in it,
    /// and the folder itself,
    /// older than the longest a client of it can look.
    pub fn aged_settled_journal_of(
        &self,
        instance: &str,
    ) -> PathBuf {
        // The journal this call aged.
        let journal: PathBuf = self.settled_journal_of(instance);
        age_a_journal(journal.as_path());
        return journal;
    }
}

/// What:
///  Binds the address of one instance and answers the listener a service holds,
///  whichever form that address has.
/// Why:
///   A runtime directory short enough for a path makes a socket file,
/// and one that is too long makes an abstract name,
/// and a control of a service must hold the one its machine makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindTheAddress(socketAddressOf(runtimeDir, instance)) // the listener a service holds
/// ```
pub fn bind_the_address(address: &Bind) -> std::os::unix::net::UnixListener {
    return match address {
        Bind::Path(socket) => {
            std::os::unix::net::UnixListener::bind(socket).expect("a service binds the path")
        }
        Bind::Abstract(name) => bind_an_abstract_name(name.as_str()),
        Bind::Inherited => {
            panic!("an instance's address is never a descriptor another program passed in")
        }
    };
}

/// What:
///  Binds a Linux abstract name and answers the listener.
/// Why:
///   A machine whose runtime directory is too long for a path address is served at an abstract name,
/// and a control of the address must hold for both forms
/// (`service_address_of_a_worktree.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindAnAbstractName(name) // a listener on the kernel's abstract namespace
/// ```
#[cfg(target_os = "linux")]
fn bind_an_abstract_name(name: &str) -> std::os::unix::net::UnixListener {
    use std::os::linux::net::SocketAddrExt;
    // The kernel's address for that name.
    let named: std::os::unix::net::SocketAddr =
        std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
            .expect("an abstract name");
    return std::os::unix::net::UnixListener::bind_addr(&named).expect("a service binds the name");
}

/// The abstract namespace is Linux's,
/// and no other system has an address of that form.
#[cfg(not(target_os = "linux"))]
fn bind_an_abstract_name(_name: &str) -> std::os::unix::net::UnixListener {
    panic!("an abstract name is Linux's alone, and no machine here makes one")
}

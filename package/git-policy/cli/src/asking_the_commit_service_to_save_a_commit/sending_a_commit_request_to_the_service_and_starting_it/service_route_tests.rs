//! Controls for the route decision:
//! an address that exists without a program of this command's own is used as it is,
//! the wrapper's own executable means every route carries the start of the server itself,
//! and a session with a runtime directory and no program has no route.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::RUNTIME_DIRECTORY_SWITCH;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::process_resolution_inputs;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route_what_the_status_answers::StatusReport;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route_what_the_status_answers::service_status;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
/// What one command knows about a worktree's service,
/// which a route names where the wrapper starts the server itself.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::ffi::OsStr;

const GIT: &str = "/usr/bin/git";

/// What:
///  The variable one control of this file states the worktree's Git directory in,
///  whose siblings are the two switches `what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs` reads.
/// Why:
///  A child makes fixtures of its own,
///  so a control whose route must name the socket another process made hands that directory over
///  rather than letting the body compute one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_GIT_DIRECTORY_HANDED_IN = 'SESSION_PLACES_CONTROL_GIT_DIRECTORY';
/// ```
const THE_GIT_DIRECTORY_HANDED_IN: &str = "SESSION_PLACES_CONTROL_GIT_DIRECTORY";

struct Machine {
    root: PathBuf,
    /// The runtime directory a person's session would have:
    /// short enough to carry a socket path.
    runtime: PathBuf,
    wrapper: PathBuf,
    /// The worktree's own Git directory.
    git_dir: PathBuf,
}

/// What:
///  A runtime directory whose socket path fits one socket address.
/// Why:
///   The fixture root under the build directory is far too long to hold a socket name,
/// and a runtime directory a regular file can be written into but no socket can proves nothing about
///  the route a person's commit takes:
/// this directory is what an account's session has,
///  and the long one has its own control (`a_runtime_directory_too_long_for_a_socket_path_is_routed_at_its_abstract_name`).
/// A number names it rather than the test's own name,
///  because one of these must stay under the forty bytes a socket path leaves a session's runtime directory.
fn session_runtime_directory() -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let number: usize = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let runtime: PathBuf = PathBuf::from(std::env::var_os("HOME").expect("a home directory"))
        .join("temp/agent")
        .join(format!("ro{}-{number}", std::process::id()));
    std::fs::create_dir_all(&runtime).expect("the runtime directory");
    assert!(
        runtime.as_os_str().len()
            < crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory(
                "0123456789abcdef0123456789abcdef"
            ),
        "a session's runtime directory leaves room for a socket path: {} is {} bytes",
        runtime.display(),
        runtime.as_os_str().len()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(runtime.as_path());
    return runtime;
}

fn machine(name: &str) -> Machine {
    let root: PathBuf = fixture(name);
    let runtime: PathBuf = session_runtime_directory();
    let programs: PathBuf = root.join("programs");
    std::fs::create_dir_all(&programs).expect("programs");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(&git_dir).expect("git directory");
    return Machine {
        wrapper: programs.join("git"),
        runtime,
        root,
        git_dir,
    };
}

fn inputs<'a>(
    machine: &'a Machine,
    bus_address: Option<&'a str>,
) -> RouteInputs<'a> {
    return RouteInputs {
        runtime_dir: Some(machine.runtime.as_path()),
        named_runtime_dir: Some(machine.runtime.as_path()),
        bus_address,
        config_home: None,
        state_home: None,
        home: Some(machine.root.as_path()),
        own_executable: Some(machine.wrapper.as_path()),
        real_git: Path::new(GIT),
        git_dir: machine.git_dir.as_path(),
    };
}

fn add_bus(machine: &Machine) -> String {
    let bus: PathBuf = machine.runtime.join("bus");
    std::fs::write(&bus, b"").expect("bus stand-in");
    return format!("unix:path={}", bus.display());
}

fn add_program(machine: &Machine) -> PathBuf {
    // The service is a mode of the wrapper's own executable, so the wrapper is the program the unit names.
    std::fs::write(&machine.wrapper, b"program").expect("the wrapper's own executable");
    return machine.wrapper.clone();
}

/// What:
///  A runtime directory too long for a socket path is routed at the abstract name its service answers at,
///  and a route exists only once something listens there.
/// Why:
///   The address is what a commit connects to,
/// so the route has to name the one the service really listens at,
///  and a route handed back for nothing listening would spend the whole start ceiling on an address no
///  service will take.
/// The program's case is the other half:
///  with the wrapper's own program the start of the server itself is handed back whatever the address form is.
#[test]
#[cfg(target_os = "linux")]
fn a_runtime_directory_too_long_for_a_socket_path_is_routed_at_its_abstract_name() {
    use std::os::linux::net::SocketAddrExt;
    let parent: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory")).join("temp/agent");
    std::fs::create_dir_all(&parent).expect("the scratch directory");
    let runtime: PathBuf = parent.join(format!(
        "route-abstract-{}-{}",
        std::process::id(),
        "x".repeat(40)
    ));
    std::fs::create_dir_all(&runtime).expect("a runtime directory no socket path can name");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(runtime.as_path());
    let mut machine: Machine = machine("route-abstract");
    machine.runtime = runtime;
    let instance: String = instance_of(machine.git_dir.as_path());
    let Bind::Abstract(name) = socket_address_of(machine.runtime.as_path(), instance.as_str())
    else {
        panic!("a runtime directory this long is an abstract name")
    };
    assert_eq!(
        choose_route(&inputs(&machine, None)),
        None,
        "nothing listens, and no route is handed back for an address nobody holds"
    );
    let address =
        std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes()).expect("the name fits");
    let _listening = std::os::unix::net::UnixListener::bind_addr(&address)
        .expect("the socket the manager would have made");
    assert_eq!(
        choose_route(&inputs(&machine, None)),
        Some(Route {
            address: Bind::Abstract(name.clone()),
            host: None,
        }),
        "the service answers at the name, so the commit is routed to it"
    );
    let program: PathBuf = add_program(&machine);
    match choose_route(&inputs(&machine, None)) {
        Some(Route {
            address: routed,
            host: Some(host),
        }) => {
            assert_eq!(
                routed,
                Bind::Abstract(name),
                "a program does not change the address"
            );
            assert_eq!(host.service_binary, program, "the program the start runs");
        }
        other => panic!("the start of the server itself is handed back: {other:?}"),
    }
    remove(machine.root.as_path());
}

/// A socket that exists is used as it is,
/// with nothing to set up.
#[test]
fn an_existing_socket_is_used_as_it_is() {
    let machine: Machine = machine("route-socket");
    let socket: PathBuf = socket_for(machine.runtime.as_path(), machine.git_dir.as_path());
    std::fs::create_dir_all(socket.parent().expect("parent")).expect("directory");
    std::fs::write(&socket, b"").expect("socket stand-in");
    assert_eq!(
        choose_route(&inputs(&machine, None)),
        Some(Route {
            address: Bind::Path(socket),
            host: None,
        })
    );
    remove(machine.root.as_path());
}

/// An address that exists does not end the wrapper's care for the service behind it:
/// the address outlives an upgrade,
///  so with the program the start of the server itself is still handed back,
/// and a command that finds a service stopped inside itself replaces it.
#[test]
fn an_existing_address_still_hands_back_the_start_of_the_server() {
    let machine: Machine = machine("route-socket-check");
    let socket: PathBuf = socket_for(machine.runtime.as_path(), machine.git_dir.as_path());
    std::fs::create_dir_all(socket.parent().expect("parent")).expect("directory");
    std::fs::write(&socket, b"").expect("socket stand-in");
    let program: PathBuf = add_program(&machine);
    let route: Option<Route> = choose_route(&inputs(&machine, None));
    let Some(Route {
        address: bind,
        host: Some(host),
    }) = route
    else {
        panic!("the start of the server itself expected")
    };
    assert_eq!(bind, Bind::Path(socket));
    assert_eq!(host.service_binary, program);
    remove(machine.root.as_path());
}

/// The wrapper's own program means the wrapper starts the service itself,
/// from the facts it found.
#[test]
fn the_program_means_a_route_that_starts_the_server() {
    let machine: Machine = machine("route-start");
    let program: PathBuf = add_program(&machine);
    let route: Option<Route> = choose_route(&inputs(&machine, None));
    let Some(Route {
        address: bind,
        host: Some(host),
    }) = route
    else {
        panic!("the start of the server itself expected")
    };
    assert_eq!(
        bind,
        Bind::Path(socket_for(
            machine.runtime.as_path(),
            machine.git_dir.as_path()
        ))
    );
    assert_eq!(host.service_binary, program);
    assert_eq!(host.git, PathBuf::from(GIT));
    assert_eq!(host.runtime_dir, machine.runtime);
    assert_eq!(
        host.state_dir,
        machine.root.join(".local").join("state"),
        "the journal lives where the earlier releases' units put it"
    );
    assert_eq!(host.git_dir, machine.git_dir);
    assert_eq!(host.named_runtime_dir, Some(machine.runtime.clone()));
    remove(machine.root.as_path());
}

/// What:
///  A session without a program to start,
///  or without a runtime directory to put an address in,
///  and with no socket,
///  has no route;
///  and a session with a program and no bus has one,
///  which starts the server itself.
/// Why:
///   The two absences are the ones left after the round:
///  a place of the account's own and a program are all a start needs,
///  and a manager is an enhancement a session without one does without.
#[test]
fn only_a_place_and_a_program_are_needed_for_a_route() {
    let machine: Machine = machine("route-none");
    assert_eq!(
        choose_route(&inputs(&machine, None)),
        None,
        "no program, and nothing listening"
    );
    let address: String = add_bus(&machine);
    assert_eq!(
        choose_route(&inputs(&machine, Some(address.as_str()))),
        None,
        "a bus adds no program"
    );
    add_program(&machine);
    assert_eq!(
        choose_route(&RouteInputs {
            runtime_dir: None,
            ..inputs(&machine, Some(address.as_str()))
        }),
        None,
        "no runtime directory"
    );
    assert_eq!(
        choose_route(&RouteInputs {
            own_executable: None,
            ..inputs(&machine, Some(address.as_str()))
        }),
        None,
        "no executable to look beside"
    );
    let hosted: Option<Route> = choose_route(&inputs(&machine, Some(address.as_str())));
    assert!(
        matches!(
            &hosted,
            Some(Route {
                host: Some(_host),
                ..
            })
        ),
        "a program is a route that starts the server itself: {hosted:?}"
    );
    remove(machine.root.as_path());
}

/// Each worktree has its own socket and its own instance,
/// so two worktrees of one repository are never routed to one service,
///  and one worktree is routed to the same one however its commit is started.
#[test]
fn two_worktrees_are_routed_to_two_services() {
    let machine: Machine = machine("route-two-worktrees");
    let address: String = add_bus(&machine);
    add_program(&machine);
    let linked: PathBuf = machine.git_dir.join("worktrees/linked");
    std::fs::create_dir_all(&linked).expect("linked worktree's git directory");
    let first = choose_route(&inputs(&machine, Some(address.as_str())));
    let second = choose_route(&RouteInputs {
        git_dir: linked.as_path(),
        ..inputs(&machine, Some(address.as_str()))
    });
    let Some(Route {
        address: first_socket,
        host: Some(first_host),
    }) = first.clone()
    else {
        panic!("the start of the server itself expected")
    };
    let Some(Route {
        address: second_socket,
        host: Some(second_host),
    }) = second
    else {
        panic!("the start of the server itself expected")
    };
    assert_ne!(first_socket, second_socket, "two worktrees, two sockets");
    assert_ne!(
        first_host.instance, second_host.instance,
        "two worktrees, two service instances"
    );
    assert_eq!(
        first,
        choose_route(&inputs(&machine, Some(address.as_str()))),
        "one worktree, one route"
    );
    remove(machine.root.as_path());
}

/// The user unit directory is the configuration home's,
/// else the home's `.config`.
#[test]
fn the_user_unit_directory_follows_the_configuration_home() {
    assert_eq!(
        user_unit_dir(
            Some(Path::new("/cfg")),
            Some(Path::new(control_home("a", "")))
        ),
        Some(PathBuf::from("/cfg/systemd/user"))
    );
    assert_eq!(
        user_unit_dir(None, Some(Path::new(control_home("a", "")))),
        Some(PathBuf::from(control_home("a", ".config/systemd/user")))
    );
    assert_eq!(user_unit_dir(None, None), None);
}

/// A Git directory that cannot be resolved has no route even when the runtime directory,
/// the bus and the program are all there:
/// no socket path or unit instance is named for it,
/// and nothing is created under the runtime directory.
#[test]
fn an_unreachable_git_directory_has_no_route_and_names_nothing() {
    let machine: Machine = machine("route-unreachable");
    let address: String = add_bus(&machine);
    add_program(&machine);
    let link: PathBuf = machine.root.join("dangling");
    std::os::unix::fs::symlink(machine.root.join("no-such-target"), &link).expect("dangling link");
    let git_dir: PathBuf = link.join(".git");
    let before: Vec<PathBuf> = entries_of(machine.runtime.as_path());
    let mut route_inputs: RouteInputs<'_> = inputs(&machine, Some(address.as_str()));
    route_inputs.git_dir = git_dir.as_path();
    assert_eq!(choose_route(&route_inputs), None);
    assert_eq!(
        entries_of(machine.runtime.as_path()),
        before,
        "nothing was created"
    );
    remove(machine.root.as_path());
}

/// What:
///  The worktree's Git directory asked of Git is the bytes Git printed,
///  so the service instance has a name for a repository whose directory is not UTF-8.
/// Why:
///   The instance is named from that path,
///  and a spelling of it named a directory that does not exist,
///  so the commit was refused as "the Git directory cannot be resolved".
#[test]
fn the_worktree_git_directory_keeps_a_path_that_is_not_text() {
    if !in_a_fixture_root_taking_any_name(
        "asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::tests::the_worktree_git_directory_keeps_a_path_that_is_not_text",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("route-git-dir-not-utf8");
    let repo: PathBuf = root.join(std::ffi::OsString::from_vec(b"rep\xefo".to_vec()));
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    // Global options name the repository, so the in-process reader leaves the answer to Git.
    let context: GitContext = GitContext {
        real_git: PathBuf::from(GIT),
        overlay: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay(),
        global_prefix: vec![
            std::ffi::OsString::from("--git-dir"),
            repo.join(".git").into_os_string(),
        ],
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    assert_eq!(
        worktree_git_dir(&context, root.as_path()),
        Some(repo.join(".git")),
        "the Git directory keeps the bytes Git printed"
    );
    remove(root.as_path());
}

/// What:
///  The worktree's Git directory asked of Git keeps a trailing space or line feed that is part of the directory's name.
/// Why:
///   An answer that is a pathname loses only Git's one terminator,
///  so taking every ASCII whitespace byte after it read a directory named `metadata `,
///  or one whose name ends in a line feed,
///  as `metadata`,
///  the route then named a directory that does not exist,
/// and the commit had no instance to hand its work to.
#[test]
fn the_worktree_git_directory_keeps_a_trailing_space_or_line_feed() {
    let root: PathBuf = fixture("route-git-dir-trailing-whitespace");
    for (label, name) in [("space", "metadata "), ("line-feed", "metadata\n")] {
        let worktree: PathBuf = root.join(format!("worktree-{label}"));
        std::fs::create_dir(worktree.as_path()).expect("worktree directory");
        let metadata: PathBuf = root.join(name);
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            root.as_path(),
            &[
                "init",
                "--quiet",
                "--initial-branch=main",
                "--separate-git-dir",
                metadata.to_str().expect("UTF-8 fixture name"),
                worktree.to_str().expect("UTF-8 fixture path"),
            ],
        );
        let context: GitContext = GitContext {
            real_git: PathBuf::from(GIT),
            overlay: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay(),
            global_prefix: vec![
                std::ffi::OsString::from("--git-dir"),
                metadata.clone().into_os_string(),
            ],
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        };
        // Git answers the real path of a directory that `--separate-git-dir` named.
        assert_eq!(
            worktree_git_dir(&context, root.as_path()),
            Some(std::fs::canonicalize(metadata.as_path()).expect("the directory Git made")),
            "{label}: the Git directory keeps every byte of its name"
        );
    }
    remove(root.as_path());
}

/// The status of a worktree whose Git directory cannot be resolved says the cause,
/// and does not connect to any socket.
#[test]
fn the_status_of_an_unreachable_git_directory_says_the_cause() {
    let machine: Machine = machine("route-status-unreachable");
    let git_dir: PathBuf = machine.root.join("absent/.git");
    let report: StatusReport =
        service_status(Some(machine.runtime.as_path()), Some(git_dir.as_path()));
    assert_eq!(report.code, 1);
    assert!(
        report.stderr.contains(git_dir.to_string_lossy().as_ref()),
        "{}",
        report.stderr
    );
    assert!(
        report.stderr.contains("cannot be resolved"),
        "{}",
        report.stderr
    );
    assert!(
        !report.stderr.contains("sets itself up"),
        "{}",
        report.stderr
    );
    remove(machine.root.as_path());
}

/// What:
///  A session that names a runtime directory and a program,
///  where nothing listens,
///  has a route whose start is the wrapper's own.
/// Why:
///   This is the state the round ends:
///  on `main` it was the absence of a route,
///  and the commit stopped with a sentence naming the account's manager.
///  Now the wrapper starts the server itself (`service_server_start_by_the_wrapper.rs`),
///  so the route names the program
///  and the folder and nothing else is needed,
///  and the machine without a manager is a machine where a commit lands.
///  The second arm is what makes the first one a measurement:
///  a session bus beside the same inputs names the same route,
///  so the manager is an enhancement of the start and never a second way to reach the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const route = chooseRoute(inputsAbout(aMachineWithNoBus)); // { host: { serviceBinary, instance } }
/// expect(chooseRoute(inputsWithABus)).toEqual(route)
/// ```
#[test]
fn a_session_with_nothing_listening_starts_the_server_itself() {
    let machine: Machine = machine("route-nothing-listening-starts-the-server");
    let program: PathBuf = add_program(&machine);
    let route: Route = choose_route(&inputs(&machine, None))
        .expect("a runtime directory, a program and nothing listening have a route, because the wrapper starts the server");
    let host: ServiceHost = route
        .host
        .clone()
        .expect("the route names what starting the server needs");
    assert_eq!(host.service_binary, program, "the start runs this program");
    assert_eq!(
        host.instance,
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            machine.git_dir.as_path()
        ),
        "and serves the instance of this worktree"
    );
    assert_eq!(
        host.git,
        PathBuf::from(GIT),
        "with the real Git this command resolved"
    );
    // What:     the same inputs with a session bus beside them answer the same address and the same program.
    // Why:      it is what makes the arm above a measurement of the state with no manager, and not of every state:
    //           a bus changes no address and no program,
    //           and the one thing it adds is which session's manager the start may ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chooseRoute(inputsWithABus).address).toEqual(route.address);
    // expect(chooseRoute(inputsWithABus).host.busAddress).toEqual(theBusTheSessionNames);
    // ```
    let address: String = add_bus(&machine);
    let with_a_manager: Route = choose_route(&inputs(&machine, Some(address.as_str())))
        .expect("with a bus this session has a route");
    assert_eq!(
        with_a_manager.address, route.address,
        "a session bus names no other address"
    );
    let with_bus: ServiceHost = with_a_manager
        .host
        .expect("a bus does not take the start away");
    assert_eq!(with_bus.service_binary, program, "nor another program");
    assert_eq!(
        with_bus.bus_address.as_deref(),
        Some(address.as_str()),
        "and it is the one fact the start may read: which session's manager it can ask"
    );
    remove(machine.root.as_path());
}

/// The sorted entries of a folder.
fn entries_of(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("folder")
        .flatten()
        .map(|entry| return entry.path())
        .collect();
    found.sort();
    return found;
}

/// What:
///  A runtime directory too long for a socket path,
/// with a note naming one instance of a worktree,
/// and a service standing at the address that instance takes.
/// Why:
///   The status command without a worktree counts the services of the account at the runtime directory it is given,
/// and under a long runtime directory a service has no socket file to be counted by:
/// its instance has to be learned from the note provisioning writes (`note_worktree`),
/// which is where the sweep and the stopped-instance files read the instances of an account from too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = runtimeDirectoryTooLongForAPath('route-status-abstract'); noteWorktree(runtime, instance, gitDir);
/// ```
#[cfg(target_os = "linux")]
fn a_runtime_directory_too_long_for_a_path(tag: &str) -> PathBuf {
    let base: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory")).join("temp/agent");
    std::fs::create_dir_all(&base).expect("the scratch directory");
    let holder: PathBuf = base.join(format!("{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&holder).expect("the holder of the runtime directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(holder.as_path());
    let longest: usize = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory(&instance_of(
        Path::new("/nonexistent/instance-vector"),
    ));
    let room: usize = (longest + 1).saturating_sub(holder.as_os_str().len() + 1);
    let runtime: PathBuf = holder.join("r".repeat(room.max(1)));
    std::fs::create_dir_all(&runtime).expect("the runtime directory");
    assert!(
        runtime.as_os_str().len() > longest,
        "the runtime directory is too long for a socket path: {} bytes",
        runtime.as_os_str().len()
    );
    return runtime;
}

/// What:
///  A stand-in at an abstract address that greets a connection and closes it.
/// Why:
///   The status command greets a service to tell one that runs from one that stopped inside itself,
/// so a listener that answers with its greeting is a service that runs,
/// and the name it stands at is the one the wrapper computes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = greetingAtAddress('monochromatic-git-policy-cli/1000/<digest>/<instance>');
/// ```
#[cfg(target_os = "linux")]
fn greeting_at_an_abstract_address(
    address: &Bind
) -> (
    std::os::unix::net::UnixListener,
    std::thread::JoinHandle<bool>,
) {
    use std::os::linux::net::SocketAddrExt;
    let Bind::Abstract(name) = address else {
        panic!("this control stands a service at an abstract name")
    };
    let socket_address = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
        .expect("the name fits an address");
    let listener: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind_addr(&socket_address)
            .expect("a listener at the abstract name");
    let stand_in: std::os::unix::net::UnixListener = listener
        .try_clone()
        .expect("a second handle for the control's own end");
    let thread: std::thread::JoinHandle<bool> = std::thread::spawn(move || {
        // The accept itself is bounded, so a control whose status never connects says so in its assertions instead of holding
        // the suite in a thread.
        let Ok(()) = listener.set_nonblocking(true) else {
            return false;
        };
        let began: std::time::Instant = std::time::Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _where)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_refused) => return false,
            }
            if began.elapsed() > Duration::from_secs(5) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let _back_to_blocking = stream.set_nonblocking(false);
        let _timeout = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let mut welcome: String =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                    version: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                    release: None,
                },
            );
        welcome.push('\n');
        return std::io::Write::write_all(&mut stream, welcome.as_bytes()).is_ok();
    });
    return (stand_in, thread);
}

/// What:
///  The status command without a worktree finds the account's service where it stands at an abstract name.
/// Why:
///   The status is what a failed commit's message sends a person to,
/// so "does not answer" while a service runs and answers contradicts the machine.
/// Under a long runtime directory the service has no socket file,
/// and its name cannot be guessed without the instance,
/// which the note provisioning writes names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceStatus(runtimeTooLongForAPath, undefined).code).toBe(0);
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_status_without_a_worktree_finds_a_service_at_an_abstract_name() {
    let runtime: PathBuf = a_runtime_directory_too_long_for_a_path("route-status-abstract");
    // The instance is the one of some worktree of the runtime directory; nothing of the worktree has to be there, because the
    // note of it is not what the status reads: the name the service holds is.
    let instance: String = instance_of(Path::new("/nonexistent/instance-vector"));
    let address: Bind = socket_address_of(runtime.as_path(), instance.as_str());
    assert!(
        matches!(address, Bind::Abstract(_)),
        "the runtime directory is served at an abstract name"
    );
    let (listener, stand_in) = greeting_at_an_abstract_address(&address);
    let report: StatusReport = service_status(Some(runtime.as_path()), None);
    let greeted: bool = stand_in.join().expect("the stand-in ends");
    drop(listener);
    assert!(
        greeted,
        "the status command greeted the service at the abstract name"
    );
    assert_eq!(
        report.code, 0,
        "the service answers, so the status says so: {}{}",
        report.stdout, report.stderr
    );
    remove(runtime.as_path());
}

/// What:
///  A test process offers the manager no program of its own,
///  even after a control of the same process resolved the real Git and after its own environment named a
///  runtime directory that holds a session bus.
/// Why:
///   The running executable of a test process is the test binary,
///  so a route that offered it had this account's own service manager run libtest for a fixture's service
///  (`error: Unrecognized option: 'journal'`) until that unit's start limit hit,
///  while the shared program link every worktree's service is started through named that binary
///  (issue 6586:
///  the user journal holds 100 such refused starts between 07:31:27 and 08:01:43 on 2026-11-27,
///  and issue 6582's round found the link pointed at the test binary).
///  The child this body runs in names a runtime directory of the fixture's own and no session bus,
///  and the fixture holds a stand-in bus,
///  so the remembered executable is the only fact left for the route to start a server from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(programStarted(routeFromEnvironment(git, gitDir))).toBeUndefined();
/// ```
#[test]
fn a_test_process_offers_the_manager_no_program_of_its_own() {
    // What:     the runtime directory the body inherits from its control, and the worktree whose Git directory
    //           names the service instance.
    // Why:      both are fixtures of this control, so no folder outside them is named by the route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = fixture('route-test-process-runtime'); const gitDir = fixture('route-test-process-worktree') + '/repo/.git';
    // ```
    let runtime: PathBuf = fixture("route-test-process-runtime");
    let root: PathBuf = fixture("route-test-process-worktree");
    let git_dir: PathBuf = root.join("repo").join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    // What:     a stand-in bus inside the runtime directory, which a start would read and which is a plain file so
    //           nothing is ever asked of it.
    // Why:      the route no longer answers a bus, so this file proves no more than that a bus beside a test build's
    //           own inputs changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(runtime, 'bus'), '');
    // ```
    std::fs::write(runtime.join("bus"), b"").expect("the stand-in bus");
    let named: [(&str, &OsStr); 1] = [("XDG_RUNTIME_DIR", runtime.as_os_str())];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_test_process_offers_the_manager_no_program_of_its_own",
        named.as_slice(),
        &["DBUS_SESSION_BUS_ADDRESS"],
        || {
            // What:     the remembering that a control resolving the real Git does to the whole process it runs
            //           in, which is how a wide run armed the route this issue is about.
            // Why:      the route offers a program only from this once-remembered path, so a body that resolved
            //           the real Git is the exact state the account's manager was asked from.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // processResolutionInputs([], startDirectoryAt(gitDir));
            // ```
            let start: StartDirectory = StartDirectory::at(git_dir.as_path());
            let _resolution =
                process_resolution_inputs(&[], &start).expect("the process's own facts");
            let route: Option<Route> = route_from_environment(Path::new(GIT), git_dir.as_path());
            let started: Option<PathBuf> = route
                .as_ref()
                .and_then(|answered| return answered.host.as_ref())
                .map(|host| return host.service_binary.clone());
            assert_eq!(started, None, "a test build starts no program of its own");
        },
    );
    remove(root.as_path());
    remove(runtime.as_path());
}

/// What:
///  The route reads the runtime directory the control handed in,
///  and not the one the body inherited,
///  so a control whose subject is a route can still have one.
/// Why:
///   A build made for tests takes the route's two facts from what a control stated
///  (issue 6586),
///  and this is the control that proves a hand-in reaches the route:
///  the folder it names holds a socket and a bus,
///  the folder the body inherited holds neither,
///  and the route answers with the socket of the first and no program offered to the manager.
///  The two facts the body needs are handed to it,
///  the runtime directory through the switch the
///  release code reads and the worktree's Git directory through a name of this control's own,
///  because a child makes its own fixtures and could not name the folder another process made
///  (`testing/process_wide_state_child_test_support.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theAddressIsThere(routeFromEnvironment(git, gitDir).address)).toBe(true);
/// expect(programStarted(routeFromEnvironment(git, gitDir))).toBeUndefined();
/// ```
#[test]
#[cfg(target_os = "linux")]
fn the_route_reads_the_runtime_directory_a_control_hands_in() {
    // What:     the runtime directory the control hands in, which is short enough for a socket path, and the one
    //           its body inherits, which is an ordinary fixture holding nothing.
    // Why:      the inherited one can answer neither a socket nor a bus, so a route answered at all is the
    //           hand-in's, and the handed-in one can carry the socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handedIn = sessionRuntimeDirectory(); const inherited = fixture('route-handed-in-inherited');
    // ```
    let handed_in: PathBuf = session_runtime_directory();
    let inherited: PathBuf = fixture("route-handed-in-inherited");
    let root: PathBuf = fixture("route-handed-in-worktree");
    let git_dir: PathBuf = root.join("repo").join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    std::fs::write(handed_in.join("bus"), b"").expect("the stand-in bus");
    let socket: PathBuf = socket_for(handed_in.as_path(), git_dir.as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket's folder"))
        .expect("the socket's folder");
    // What:     the socket file the route looks for, which is a stand-in and no program: nothing listens at it,
    //           because the route only asks whether the address is there.
    // Why:      `the_address_is_there` answers for a file at the address, as `an_existing_socket_is_used_as_it_is`
    //           shows, and nothing of this control ever connects to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(handedIn, 'monochromatic-git-policy-cli', `${instance}.sock`), '');
    // ```
    std::fs::write(socket.as_path(), b"").expect("the socket stand-in");
    let named: [(&str, &OsStr); 3] = [
        (RUNTIME_DIRECTORY_SWITCH, handed_in.as_os_str()),
        ("XDG_RUNTIME_DIR", inherited.as_os_str()),
        (THE_GIT_DIRECTORY_HANDED_IN, git_dir.as_os_str()),
    ];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "the_route_reads_the_runtime_directory_a_control_hands_in",
        named.as_slice(),
        &["DBUS_SESSION_BUS_ADDRESS"],
        || {
            // What:     the worktree's Git directory, which the control stated and this body reads, because a
            //           child makes fixtures of its own and the socket's name is that directory's hash.
            // Why:      the route names the instance from it, so the body cannot use another directory and still
            //           look at the socket the control made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gitDir = process.env[THE_GIT_DIRECTORY_HANDED_IN]!;
            // ```
            let stated: std::ffi::OsString = std::env::var_os(THE_GIT_DIRECTORY_HANDED_IN)
                .expect("the Git directory the control stated");
            let worktree_git_dir: PathBuf = PathBuf::from(stated);
            let start: StartDirectory = StartDirectory::at(worktree_git_dir.as_path());
            let _resolution =
                process_resolution_inputs(&[], &start).expect("the process's own facts");
            let route: Option<Route> =
                route_from_environment(Path::new(GIT), worktree_git_dir.as_path());
            let Some(answered) = route else {
                panic!(
                    "a route the control handed in is answered: the runtime directory it named holds a socket \
                     and a bus, and this body answered none"
                )
            };
            assert!(
                the_address_is_there(&answered.address),
                "the route is the socket the handed-in runtime directory holds, and this answer names {:?} \
                 where nothing is",
                answered.address
            );
            assert!(
                answered.host.is_none(),
                "and it starts no program of its own, because a test build has none to name"
            );
        },
    );
    remove(root.as_path());
    remove(inherited.as_path());
    remove(handed_in.as_path());
}

/// What:
///  A listener that takes every connection at `socket` and writes nothing,
///  as a service that has stopped inside itself does,
///  with the flag and the thread that end it.
/// Why:
///  The status reads a greeting within `HAND_OVER_GREETING_WAIT`
///  (`service_route_what_the_status_answers.rs`),
///  so the state this control is about needs an address something took and never greeted,
///  and the thread must be ended by the control that started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const silent = aSilentServiceAt(socket);   // ... silent.stop();
/// ```
struct SilentService {
    /// Whether the control has stopped serving.
    stopped: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The thread that takes a connection and writes nothing.
    taking: std::thread::JoinHandle<()>,
}

impl SilentService {
    /// What:
    ///  Take every connection at `socket` from now until `stop` is called,
    ///  and write nothing on any of them.
    /// Why:
    ///  The status connects once and waits for a greeting,
    ///  so the connection must be taken for the state to be "running and silent" rather than "nothing listens".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static at(socket) { const listener = listen(socket); listener.unref(); ... }
    /// ```
    fn at(socket: &Path) -> Self {
        // What: the listening socket itself, bound at a path this control's own folder holds.
        // Why:  a bound socket is the only thing that answers a connection, and the status asks by connecting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listener = createServer().listen(socket);
        // ```
        let listener: std::os::unix::net::UnixListener =
            std::os::unix::net::UnixListener::bind(socket).expect("the fixture's service socket");
        listener
            .set_nonblocking(true)
            .expect("a listener the control polls");
        // What: the flag the serving thread reads between two looks for a connection.
        // Why:  the control ends the thread it started, and a shared flag is how a thread in `accept` learns to stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stopped = { value: false };
        // ```
        let stopped: std::sync::Arc<std::sync::atomic::AtomicBool> =
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&stopped);
        // What: the thread that takes each connection and holds it open without writing a byte.
        // Why:  a service frozen inside itself takes the connection and says nothing, and the status reads exactly that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taking = spawn(() => { while (!seen.value) { const c = listener.accept(); } });
        // ```
        let taking: std::thread::JoinHandle<()> = std::thread::spawn(move || {
            let mut held: Vec<std::os::unix::net::UnixStream> = Vec::new();
            while !seen.load(std::sync::atomic::Ordering::SeqCst) {
                let Ok((stream, _address)) = listener.accept() else {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                };
                held.push(stream);
            }
        });
        return Self {
            stopped,
            taking,
        };
    }

    /// Stop taking connections and wait for the thread.
    fn stop(self) {
        self.stopped
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let _joined = self.taking.join();
    }
}

/// What:
///  The status of a service that took a connection and sent nothing names `service stop`,
///  and says that command ends nothing where the note it proves is missing,
///  with the three states where that happens.
/// Why:
///  This is the answer the second-pass read of `0.6.1-alpha.63`'s finding L8 names:
///  it gave one remedy,
///  and that remedy ends nothing for a note an earlier release wrote,
///  for a service at an abstract name,
///  and for a host whose boot identity cannot be read.
///  A person whose service is frozen is the person this answer is for,
///  so it has to say when the command it names leaves the process to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = serviceStatus(runtime, gitDir); expect(report.stderr).toContain('abstract address writes no note');
/// ```
#[test]
fn the_status_of_a_service_that_said_nothing_names_the_command_and_the_states_it_ends_nothing() {
    let machine: Machine = machine("route-status-said-nothing");
    let socket: PathBuf = socket_for(machine.runtime.as_path(), machine.git_dir.as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket's folder"))
        .expect("the folder of the runtime directory's sockets");
    let service: SilentService = SilentService::at(socket.as_path());
    let report: StatusReport = service_status(
        Some(machine.runtime.as_path()),
        Some(machine.git_dir.as_path()),
    );
    service.stop();
    assert_eq!(
        report.code, 1,
        "a service that greets nothing is a failure of the status: {}{}",
        report.stdout, report.stderr
    );
    assert!(
        report.stderr.contains("took a connection and sent nothing"),
        "the status names the state it found: {}",
        report.stderr
    );
    assert!(
        report
            .stderr
            .contains("End it with `git monochromatic-git-policy-cli service stop`"),
        "the status names the command that ends it: {}",
        report.stderr
    );
    for state in [
        "a note an earlier release wrote carries no boot identity this release matches",
        "a service at an abstract address writes no note at all",
        "a host that cannot read its own boot identity writes a note that holds none either",
        "asks you to end that process yourself",
    ] {
        assert!(
            report.stderr.contains(state),
            "the status says {state}: {}",
            report.stderr
        );
    }
    remove(machine.root.as_path());
}

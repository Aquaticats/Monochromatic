//! What:
//!  The controls of the wait for an ended service's address to fall silent:
//!  a service outside the fixture's list that answers while the manager restarts a worktree's service,
//!  and a dying service that still greets for a moment and is waited out.
//! Why:
//!  A traced service dies a moment after its tracer and its address answers in between,
//!  while a service a command started itself answers for its idle exit's hours;
//!  a wait for silence alone cannot tell them apart,
//!  and a wait that takes the first greeting as a service that stays would start no service for a dying one.

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
    ServiceEnd,
    kill_with_everything_it_started,
    wait_for_the_service_to_end,
};
use crate::support_fixture_service_readiness::{
    A_SERVING_SERVICE_IS_TAKEN_AFTER,
    service_is_serving,
};
use crate::support_fixture_service_start::{
    restart_ended_services,
    service_command,
    service_runtime,
    start_fixture_service,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::{
    instance_of,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Reached,
    reach,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::io::Write as _;
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a state it started,
/// far beyond what a healthy run needs.
const PATIENCE: Duration = Duration::from_secs(30);

/// The pause between two looks at a state a control waits for.
const LOOK_EVERY: Duration = Duration::from_millis(5);

/// The address of the worktree whose own Git directory is `git_dir` in `runtime`.
fn address_of(
    runtime: &Path,
    git_dir: &Path,
) -> Bind {
    let instance: String = instance_of(git_dir);
    return socket_address_of(runtime, instance.as_str());
}

/// What:
///  A service started outside the fixture's own list answers at the worktree's address while the stand-in manager
///  restarts the ended fixture service,
///  so the manager takes that service as serving the worktree and starts none,
///  and the fixture's stop asks it to retire.
/// Why:
///  The fault sweeps kill the fixture's traced service at a write;
///  the wrapped command then starts a service of its own (issue 6386),
///  and the manager's restart met that healthy service at the address and waited out its sixty seconds before panicking.
#[test]
fn a_service_the_fixture_did_not_start_answers_while_the_manager_restarts() {
    let held: Fixture = fixture("restart-at-a-service-outside");
    let repo: PathBuf = held.root.join("repo");
    let git_dir: PathBuf = repo.join(".git");
    std::fs::create_dir_all(&git_dir).expect("a Git directory to serve");
    let runtime: PathBuf = service_runtime(&held).expect("the fixture serves its worktree");
    let address: Bind = address_of(runtime.as_path(), git_dir.as_path());
    let shorter_than_a_minute: Duration = A_SERVING_SERVICE_IS_TAKEN_AFTER * 4;
    {
        let mut service = held.service.lock().expect("the fixture's service lock");
        let services = service.as_mut().expect("the fixture's services");
        services.patience_for_silence = shorter_than_a_minute;
        let mut children = services.children.lock().expect("the fixture's services");
        for child in children.values_mut() {
            kill_with_everything_it_started(child);
        }
    }
    let ended = wait_for_the_service_to_end(&held, repo.as_path(), PATIENCE);
    assert!(
        matches!(ended, ServiceEnd::Ended(_)),
        "the fixture's service ended before the command's service answers"
    );
    let serving: bool =
        crate::support_fixture_service_readiness::wait_until_nothing_listens_or_a_service_serves(
            &address,
            shorter_than_a_minute,
        );
    assert!(!serving, "the ended fixture service's address fell silent");
    let instance: String = instance_of(git_dir.as_path());
    let mut outsider_command: std::process::Command = service_command();
    outsider_command
        .arg("--journal")
        .arg(held.root.join("journal"))
        .env("HOME", held.root.join("home"));
    match &address {
        Bind::Path(path) => {
            outsider_command.arg("--path").arg(path);
        }
        Bind::Abstract(name) => {
            outsider_command.arg("--abstract").arg(name);
        }
        Bind::Inherited => panic!("the service names the address it listens at"),
    }
    outsider_command.arg("--instance").arg(instance.as_str());
    let mut outsider: Child =
        spawn_owned(&mut outsider_command).expect("the outside service starts");
    let began: Instant = Instant::now();
    while !service_is_serving(&address) {
        assert!(
            began.elapsed() < PATIENCE,
            "the outside service never greeted at its address"
        );
        std::thread::sleep(LOOK_EVERY);
    }
    restart_ended_services(&held);
    assert!(
        service_is_serving(&address),
        "the service the fixture did not start still answers after the manager's restart"
    );
    {
        let service = held.service.lock().expect("the fixture's service lock");
        let services = service.as_ref().expect("the fixture's services");
        assert!(
            services.process_ids().is_empty(),
            "the fixture started no service beside the one that already served the worktree"
        );
        services.stop_all();
    }
    assert!(
        matches!(reach(&address), Reached::Nothing),
        "the fixture's stop asked the outside service to retire and nothing answers there"
    );
    let asked_to_retire: Instant = Instant::now();
    while outsider
        .try_wait()
        .expect("the outside service's ending can be read")
        .is_none()
    {
        assert!(
            asked_to_retire.elapsed() < PATIENCE,
            "the outside service ended after it was asked to retire"
        );
        std::thread::sleep(LOOK_EVERY);
    }
    remove(&held);
}

/// What:
///  A service that greets for less than the bound and then goes away is waited out,
///  and the fixture starts its own service once the address is silent.
/// Why:
///  The bound that tells a serving service from a dying one must not take the first greeting:
///  a listener that greets and ends,
///  as a traced service answering in between does,
///  is still waited out.
#[test]
fn a_dying_service_that_greets_is_still_waited_out() {
    let held: Fixture = fixture("service-after-dying-greeter");
    let services: FixtureService = start_fixture_service(&held);
    let git_dir: PathBuf = held.root.join("repo").join(".git");
    std::fs::create_dir_all(&git_dir).expect("a Git directory to serve");
    let address: Bind = address_of(services.runtime.as_path(), git_dir.as_path());
    let Bind::Path(socket) = &address else {
        panic!("the fixture's short runtime directory gives the stand-in a socket file");
    };
    let listener: UnixListener = UnixListener::bind(socket).expect("the dying stand-in listens");
    listener
        .set_nonblocking(true)
        .expect("a listener the greeter looks at without waiting");
    let (ended, when_ended) = std::sync::mpsc::channel();
    let dying_for: Duration = A_SERVING_SERVICE_IS_TAKEN_AFTER / 2;
    let greeter = std::thread::spawn(move || {
        let until: Instant = Instant::now() + dying_for;
        while Instant::now() < until {
            match listener.accept() {
                Ok((mut stream, _peer)) => {
                    let _written = stream.write_all(b"greeting\n");
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(LOOK_EVERY);
                }
                Err(_) => break,
            }
        }
        drop(listener);
        let _sent = ended.send(());
    });
    services.serve(&held, git_dir.as_path());
    when_ended
        .recv_timeout(PATIENCE)
        .expect("the dying stand-in ended");
    greeter.join().expect("the greeter thread ends");
    assert!(
        service_is_serving(&address),
        "the fixture started its own service once the dying one was gone"
    );
    assert!(
        !services.process_ids().is_empty(),
        "the fixture holds the service it started after the dying one"
    );
    services.stop_all();
    drop(services);
    remove(&held);
}

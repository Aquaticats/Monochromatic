//! What:
//!  The carry of a push's programs,
//! end to end in a real commit service:
//!  a stand-in `git-lfs` in a folder only the committing shell's `PATH` names is run by the service's own push,
//!  a push with no stand-in on that list is refused and the refusal names the shell's list,
//!  a push whose settings a restart took away stops and the command it prints lands the commit,
//!  and the five names the service's own environment held are unset for a push that carries a list.
//! Why:
//!   The unit controls prove the list reaches a child's environment;
//! only a real service,
//! a real Git and a push that carries an object prove that the service's push,
//!  which nothing of the committing command survives,
//! searches that list
//! (`push_record_waiting_for_its_programs`).
//! The stand-in is the instrument:
//! it writes whether the push's environment held the request marker,
//! the service marker
//! and the fake values,
//! as classifications only,
//! so the sweep for a written value cannot find it in the instrument itself.
//! A folder the stand-in lives in,
//! or the shell-only folder the refusal's words name,
//! is outside the fixture root for that
//! reason.
//!  Every list these controls hand a push names this fixture's own folders alone:
//! the last of them holds a link for each program the push needs,
//!  and never `/usr/bin` or `/bin`,
//! where a machine or an image installs the real `git-lfs`.
//! A real program is found before the stand-in,
//! or where the refusal proves no program is there,
//!  so a list that named one of those folders would find a program this control did not build,
//! and the control would prove another machine's program instead of its own.
//! Every carried value is plainly fake.

use super::commit::{
    keep_maintenance_in_the_foreground,
    remove_settled,
    wrapped_commit,
};
use super::support::{
    give_service_environment,
    path_of_a_folder_that_links_only,
};
/// The harness's own reading of the bound one command's line states.
use super::support_observation_bound::line_bound_of;
use crate::supervisor_registry::{
    IdleHold,
    hold_idle_judgment,
};
use crate::support_fixture_directories::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe_raw,
};
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    HELD,
    PENDING,
    state_directory,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::{
    AFTER_THE_VERDICT,
    FAULT_VARIABLE,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{
    SocketAddr,
    UnixDatagram,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

const PATIENCE: Duration = Duration::from_secs(120);
const FAKE_SSH_COMMAND: &str = "ssh -i /nowhere/FAKE_SSH_COMMAND_KEY_71c3";
const FAKE_PROXY: &str = "nc -x fakeuser:FAKE_PROXY_PASSWORD_2a6f proxy.invalid 1080";
const FAKE_GIT_SSH: &str = "/nowhere/FAKE_GIT_SSH_PROGRAM_c4f1";
const SHELL_FOLDER_NAME: &str = "FAKE_SHELL_ONLY_FOLDER_5e2a";
const EXEC_ALIAS_NAME: &str = "FAKE_EXEC_ALIAS_8b21";
const RED_FOLDER_NAME: &str = "FAKE_RED_ARM_FOLDER_9d41";

struct World {
    fixture: Fixture,
    repo: PathBuf,
    origin: PathBuf,
    /// The folder that links the programs a push's children need and nothing else,
    /// so no list these controls use reaches a folder this machine installs programs in.
    programs: PathBuf,
    shell_folder: PathBuf,
    exec_alias: PathBuf,
    red_folder: PathBuf,
    record: PathBuf,
    journal_name: String,
    journal: Arc<Mutex<Vec<u8>>>,
}

fn capture_journal(name: &str) -> Arc<Mutex<Vec<u8>>> {
    let address: SocketAddr =
        SocketAddr::from_abstract_name(name.as_bytes()).expect("an abstract name");
    let socket: UnixDatagram = UnixDatagram::bind_addr(&address).expect("the journal name binds");
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .expect("a read timeout");
    let received: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let sink: Arc<Mutex<Vec<u8>>> = Arc::clone(&received);
    std::thread::spawn(move || {
        let mut buffer: Vec<u8> = vec![0; 1 << 16];
        loop {
            match socket.recv(buffer.as_mut_slice()) {
                Ok(length) => sink
                    .lock()
                    .expect("the journal sink")
                    .extend_from_slice(&buffer[..length]),
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    if Arc::strong_count(&sink) == 1 {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
    });
    return received;
}

fn stand_in_source(record: &Path) -> String {
    return format!(
        "#!/bin/sh\n\
         {{\n\
         printf 'ran first=%s\\n' \"$1\"\n\
         printf 'request-mark=%s\\n' \"${{MONOCHROMATIC_PUSH_PROGRAMS_OF_THE_REQUEST:+set}}\"\n\
         printf 'service-mark=%s\\n' \"${{MONOCHROMATIC_PUSH_RUNS_IN_THE_COMMIT_SERVICE:+set}}\"\n\
         printf 'service-list-mark=%s\\n' \"${{MONOCHROMATIC_PUSH_PROGRAMS_OF_THE_SERVICE:+set}}\"\n\
         case \"$GIT_SSH_COMMAND\" in\n\
         '{FAKE_SSH_COMMAND}') printf 'ssh-command=the-fake\\n' ;;\n\
         '') printf 'ssh-command=unset\\n' ;;\n\
         *) printf 'ssh-command=another\\n' ;;\n\
         esac\n\
         case \"$GIT_PROXY_COMMAND\" in\n\
         '{FAKE_PROXY}') printf 'proxy-command=the-fake\\n' ;;\n\
         '') printf 'proxy-command=unset\\n' ;;\n\
         *) printf 'proxy-command=another\\n' ;;\n\
         esac\n\
         case \"$GIT_SSH\" in\n\
         '{FAKE_GIT_SSH}') printf 'git-ssh=the-fake\\n' ;;\n\
         '') printf 'git-ssh=unset\\n' ;;\n\
         *) printf 'git-ssh=another\\n' ;;\n\
         esac\n\
         case \":$PATH:\" in\n\
         *\":${{0%/*}}:\"*) printf 'path-has-the-shell-folder=yes\\n' ;;\n\
         *) printf 'path-has-the-shell-folder=no\\n' ;;\n\
         esac\n\
         }} >> '{record}'\n\
         exit 0\n",
        record = record.display(),
    );
}

/// What:
///  Every control's world:
/// a fixture whose service holds a list of its own that reaches the stand-in,
///  and variables of its own,
///  as `world_with` says.
fn world(name: &str) -> World {
    return world_with(name, false, &[]);
}

/// What:
///  A fixture,
///  its repository and bare origin,
///  and the folders the lists a push is handed name.
/// Why:
///   No list names `/usr/bin` or `/bin`,
/// where a machine and the gate image install the real `git-lfs`:
/// a real program found there would answer the push before the stand-in,
/// or take the place of the refusal whose words this control reads,
///  so the control would prove what the machine holds instead of what the wrapper does.
/// The folders are the stand-in's own,
/// a folder of links to the programs the push's children need,
/// and the shell-only or red-arm folder the words name.
fn world_with(
    name: &str,
    stand_in_on_the_services_path: bool,
    service_variables: &[(&str, &str)],
) -> World {
    let fixture: Fixture = fixture(name);
    // Outside the fixture root and the runtime directory: the stand-in's own text holds the fake values it classifies, so a
    //  sweep that reached it would find them there.
    let shell_folder: PathBuf = PathBuf::from(std::env::var_os("HOME").expect("a home directory"))
        .join("temp/agent/git-policy-push-programs-end-to-end-stand-in-git-lfs")
        .join(name)
        .join(SHELL_FOLDER_NAME);
    // The programs a push's own children need, linked in a folder of this fixture, which never holds a `git-lfs` any machine
    //  installed: a link of the real Git, never of the wrapper, because the wrapper passes over a path that leads back to itself.
    let programs: PathBuf = path_of_a_folder_that_links_only(
        &fixture,
        "programs-a-push-needs",
        &[("git", Path::new(REAL_GIT)), ("sh", Path::new("/bin/sh"))],
    )
    .into();
    // The service's own list is the same kind of list: a service whose memory holds no request's list searches this one, and a
    //  control that proves the stand-in answers there names the stand-in's folder first, by construction.
    let service_list: Vec<&Path> = if stand_in_on_the_services_path {
        vec![shell_folder.as_path(), programs.as_path()]
    } else {
        vec![programs.as_path()]
    };
    give_service_environment(
        &fixture,
        "PATH",
        std::env::join_paths(service_list)
            .expect("a PATH")
            .to_str()
            .expect("a list of paths that is text"),
    );
    for (variable, value) in service_variables {
        give_service_environment(&fixture, variable, value);
    }
    let journal_name: String = format!("end-to-end-journal-{name}-{}", std::process::id());
    let journal: Arc<Mutex<Vec<u8>>> = capture_journal(journal_name.as_str());
    give_service_environment(
        &fixture,
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
        format!("@{journal_name}").as_str(),
    );
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            origin.to_str().expect("text"),
        ],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    git(
        &fixture,
        &repo,
        &["remote", "add", "origin", origin.to_str().expect("text")],
    );
    git(
        &fixture,
        &repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    // The wrapper uploads before a push only for a repository whose own configuration holds an LFS key.
    git(
        &fixture,
        &repo,
        &["config", "lfs.repositoryformatversion", "0"],
    );
    let record: PathBuf = fixture.root.join("lfs-saw.txt");
    std::fs::create_dir_all(shell_folder.as_path()).expect("the shell-only folder");
    // A folder on the shell's list of the arm that has no stand-in: it holds no `git-lfs`, and its name is the marker a sweep
    //  looks for, so the list can be followed to every place a refusal that names it writes it.
    let red_folder: PathBuf = shell_folder
        .parent()
        .expect("the stand-in's parent")
        .join(RED_FOLDER_NAME);
    std::fs::create_dir_all(red_folder.as_path()).expect("the red arm's folder");
    executable(
        shell_folder.join("git-lfs").as_path(),
        stand_in_source(record.as_path()).as_bytes(),
    );
    let mut asking: Command = direct(&fixture);
    asking.arg("--exec-path");
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&asking).kept;
    let exec_path: String = String::from_utf8_lossy(
        output_of_within_bound(&mut asking, within)
            .expect("real Git answers")
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    let exec_alias: PathBuf = fixture.root.join(EXEC_ALIAS_NAME);
    std::os::unix::fs::symlink(exec_path.as_str(), exec_alias.as_path())
        .expect("the exec path alias");
    // The first wrapped command starts this fixture's own service, in the runtime directory it hands that command, and the
    //  controls that stop and start it act on that one (`the_service`).
    return World {
        fixture,
        repo,
        origin,
        programs,
        shell_folder,
        exec_alias,
        red_folder,
        record,
        journal_name,
        journal,
    };
}

/// What:
///  The fixture's own service,
///  which every wrapped command of this fixture reaches.
/// Why:
///   The request's list lives in the memory of the service the command spoke to,
/// so a control that takes it away has to stop that service.
/// A service a control starts itself sits in a runtime directory of its own,
/// which no command of this fixture is told about:
/// it holds no list,
/// and stopping it proves nothing (issue 6447).
fn the_service(fixture: &Fixture) -> std::sync::MutexGuard<'_, Option<FixtureService>> {
    return fixture.service.lock().expect("the fixture's service");
}

/// The runtime directory the fixture's service listens in,
/// which every wrapped command of this fixture is told.
fn service_runtime_of(fixture: &Fixture) -> PathBuf {
    let service: std::sync::MutexGuard<'_, Option<FixtureService>> = the_service(fixture);
    let started: &FixtureService = service
        .as_ref()
        .expect("a wrapped command started the fixture's service");
    return started.runtime.clone();
}

/// What the manager does when the worktree's service has gone:
/// ends it and everything it started,
/// and with the process its memory of the request's list.
fn stop_the_service(fixture: &Fixture) {
    let service: std::sync::MutexGuard<'_, Option<FixtureService>> = the_service(fixture);
    let started: &FixtureService = service
        .as_ref()
        .expect("a wrapped command started the fixture's service");
    started.stop_all();
}

/// What:
///  Starts the worktree's service again,
///  in the runtime directory the commands of this fixture already look in.
/// Why:
///   The manager starts one instance per worktree,
/// and the fixture has none,
/// so the control starts the new one where the last one listened and holds nothing of its memory.
fn serve_the_service(
    fixture: &Fixture,
    git_dir: &Path,
) {
    let service: std::sync::MutexGuard<'_, Option<FixtureService>> = the_service(fixture);
    let started: &FixtureService = service
        .as_ref()
        .expect("a wrapped command started the fixture's service");
    started.serve(fixture, git_dir);
}

fn git_dir(world: &World) -> PathBuf {
    return world.repo.join(".git");
}

/// The names of the records waiting in one state of a worktree's queue,
/// sorted,
/// and none when that state was never made.
fn names_in(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory)
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    names.sort();
    return names;
}

fn shell_path(
    world: &World,
    with_stand_in: bool,
) -> OsString {
    let mut path: OsString = world.fixture.root.join("bin").into_os_string();
    if with_stand_in {
        path.push(":");
        path.push(world.shell_folder.as_path());
    } else {
        path.push(":");
        path.push(world.red_folder.as_path());
    }
    path.push(":");
    path.push(world.programs.as_path());
    return path;
}

fn shell(
    world: &World,
    arguments: &[&str],
    with_stand_in: bool,
    transport: bool,
) -> Command {
    let mut command: Command = wrapped_commit(&world.fixture, world.repo.as_path(), arguments);
    command.env("PATH", shell_path(world, with_stand_in));
    command.env(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
        format!("@{}", world.journal_name),
    );
    command.env("GIT_EXEC_PATH", world.exec_alias.as_path());
    if transport {
        command.env("GIT_SSH_COMMAND", FAKE_SSH_COMMAND);
        command.env("GIT_PROXY_COMMAND", FAKE_PROXY);
        command.env("GIT_SSH", FAKE_GIT_SSH);
    }
    return command;
}

/// What:
///  The LFS pointer of `name` and the object its line names,
///  both where a push of that file finds them.
/// Why:
///  A push uploads only for a repository whose own configuration holds an LFS key and whose commits hold a pointer,
///  so the object and the pointer are what make a push run `git-lfs` at all,
///  and the stand-in is the instrument that says which list it was found on.
fn write_a_pointer(
    world: &World,
    name: &str,
) {
    let content: Vec<u8> = format!("{name} LFS content\n").into_bytes();
    let digest: [u8; 32] = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(content.as_slice());
    let oid: String =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(digest.as_slice());
    let pointer: String = format!(
        "version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize {}\n",
        content.len()
    );
    std::fs::write(world.repo.join(name), pointer.as_bytes()).expect("pointer file");
    let storage: PathBuf = world
        .repo
        .join(".git/lfs/objects")
        .join(&oid[..2])
        .join(&oid[2..4]);
    std::fs::create_dir_all(&storage).expect("LFS object directory");
    std::fs::write(storage.join(oid.as_str()), content.as_slice()).expect("LFS object");
}

fn commit_a_pointer(
    world: &World,
    name: &str,
    with_stand_in: bool,
    transport: bool,
    fault: Option<&str>,
) -> std::process::Output {
    write_a_pointer(world, name);
    let added: Observed = observe_raw(
        &mut shell(world, &["add", "--", name], with_stand_in, transport),
        b"",
    );
    assert_eq!(added.code, Some(0), "the add: {}", stderr_of(&added));
    let message: String = format!("--message={name}");
    let mut committing: Command = shell(
        world,
        &["commit", "--quiet", message.as_str(), "--", name],
        with_stand_in,
        transport,
    );
    if let Some(point) = fault {
        committing.env(FAULT_VARIABLE, point);
    }
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the commit where its line's `timeout` does.
    let within: Duration = line_bound_of(&committing).kept;
    return output_of_within_bound(&mut committing, within).expect("the wrapped commit runs");
}

fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn files_under(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            found.push((
                path.clone(),
                std::fs::read(path.as_path()).unwrap_or_default(),
            ));
        }
    }
    return found;
}

/// Every file under the fixture root and the runtime directory,
/// and the journal bytes,
/// holding `value`.
fn holding(
    world: &World,
    value: &str,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for root in [
        world.fixture.root.clone(),
        service_runtime_of(&world.fixture),
    ] {
        for (path, bytes) in files_under(root.as_path()) {
            if bytes.windows(value.len()).any(|window| {
                return window == value.as_bytes();
            }) {
                found.push(path.display().to_string());
            }
        }
    }
    if world
        .journal
        .lock()
        .expect("the journal")
        .windows(value.len())
        .any(|window| {
            return window == value.as_bytes();
        })
    {
        found.push(String::from(
            "<the journal the service and the commands sent>",
        ));
    }
    return found;
}

fn origin_main(world: &World) -> String {
    let mut asking: Command = direct(&world.fixture);
    asking.current_dir(world.origin.as_path()).args([
        "rev-parse",
        "--verify",
        "--quiet",
        "refs/heads/main",
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&asking).kept;
    let output: std::process::Output =
        output_of_within_bound(&mut asking, within).expect("real Git answers");
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

fn head_of(world: &World) -> String {
    return String::from_utf8_lossy(
        git(&world.fixture, world.repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
}

fn saw(world: &World) -> String {
    return std::fs::read_to_string(world.record.as_path()).unwrap_or_default();
}

/// What the stand-in wrote,
/// as runs:
/// one string per run,
/// its lines joined by a space.
fn runs(world: &World) -> Vec<String> {
    let mut runs: Vec<String> = Vec::new();
    for line in saw(world).lines() {
        if line.starts_with("ran first=") {
            runs.push(String::from(line));
        } else if let Some(run) = runs.last_mut() {
            run.push(' ');
            run.push_str(line);
        }
    }
    return runs;
}

/// Every value the committing shell set,
/// on any disk or in the journal.
fn assert_nothing_written(world: &World) {
    // The positive control first: the same search must find a value that is on a disk.
    let planted: PathBuf = world.fixture.root.join("planted-value.txt");
    std::fs::write(planted.as_path(), format!("{FAKE_SSH_COMMAND}\n")).expect("a planted value");
    assert_eq!(
        holding(world, FAKE_SSH_COMMAND),
        vec![planted.display().to_string()],
        "the search finds a value that is on the disk"
    );
    std::fs::remove_file(planted.as_path()).expect("the planted value goes");
    let planted_in_the_journal: bool = {
        let socket: UnixDatagram = UnixDatagram::unbound().expect("a datagram socket");
        let address: SocketAddr = SocketAddr::from_abstract_name(world.journal_name.as_bytes())
            .expect("the journal name");
        socket
            .send_to_addr(format!("PLANTED={FAKE_PROXY}\n").as_bytes(), &address)
            .expect("the plant is sent");
        wait_until("the planted journal line arrives", &|| {
            return holding(world, FAKE_PROXY).iter().any(|place| {
                return place.starts_with("<the journal");
            });
        });
        true
    };
    assert!(planted_in_the_journal);
    for (name, value) in [
        ("GIT_SSH_COMMAND", FAKE_SSH_COMMAND),
        ("GIT_SSH", FAKE_GIT_SSH),
        ("PATH (its shell-only folder)", SHELL_FOLDER_NAME),
        ("GIT_EXEC_PATH (its alias)", EXEC_ALIAS_NAME),
    ] {
        assert!(
            holding(world, value).is_empty(),
            "{name} reaches no file or journal line: {:?}",
            holding(world, value)
        );
    }
    // The proxy command is searched after the plant, whose journal line is the one place it may be.
    let proxy_places: Vec<String> = holding(world, FAKE_PROXY);
    assert_eq!(
        proxy_places,
        vec![String::from(
            "<the journal the service and the commands sent>"
        )],
        "GIT_PROXY_COMMAND is only where the plant put it: {proxy_places:?}"
    );
}

#[test]
fn green_the_services_push_searches_the_committing_shells_list_and_runs_its_stand_in() {
    let world: World = world("push-programs-end-to-end-green");
    let committed: std::process::Output = commit_a_pointer(&world, "one.bin", true, true, None);
    assert!(
        committed.status.success(),
        "the commit lands: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let commit: String = head_of(&world);
    wait_until("the service's push publishes the pointer commit", &|| {
        return origin_main(&world) == commit;
    });
    let runs: Vec<String> = runs(&world);
    assert!(
        !runs.is_empty(),
        "the stand-in ran: the carried list reached the service's push"
    );
    assert!(
        runs.iter().any(|run| {
            return run.contains("request-mark=set")
                && run.contains("service-mark=set")
                && run.contains("path-has-the-shell-folder=yes");
        }),
        "a run made by the service's push carried the request mark, the service mark and the shell's folder: {runs:?}"
    );
    assert!(
        runs.iter().any(|run| {
            return run.contains("ssh-command=the-fake")
                && run.contains("proxy-command=the-fake")
                && run.contains("git-ssh=the-fake");
        }),
        "the three transport values reached the stand-in, as classifications: {runs:?}"
    );
    // The service's own entries go to its standard error where it is not under the journal (the fixture's), and that stream is a
    //  file under the fixture root: the sweep reaches it only if it holds what the service said, so the line the service says
    //  for this push is the positive control that the log is in the sweep.
    wait_until(
        "the service's log holds the line it says for the push",
        &|| {
            return !holding(&world, "pushed branch=").is_empty();
        },
    );
    assert_nothing_written(&world);
    stop_the_service(&world.fixture);
    remove_settled(&world.fixture);
    std::fs::remove_dir_all(world.shell_folder.parent().expect("the stand-in's parent"))
        .expect("the stand-in's own folder goes");
}

#[test]
fn red_with_no_stand_in_on_the_shells_list_the_services_push_is_refused_naming_the_shells_list() {
    let world: World = world("push-programs-end-to-end-red");
    let committed: std::process::Output = commit_a_pointer(&world, "one.bin", false, true, None);
    assert!(
        committed.status.success(),
        "the commit lands: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let commit: String = head_of(&world);
    let notice: PathBuf = git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory(
        world.repo.join(".git").as_path(),
    );
    wait_until("the push records what stopped it", &|| {
        return std::fs::read_dir(notice.as_path()).is_ok_and(|entries| {
            return entries.flatten().next().is_some();
        });
    });
    // Before the next command takes the notice: the failure notice, the retry plan and the service's log are all on disk now.
    // What: The one value a refusal writes is the folder list it searched, and it reaches the person's notice and the service's
    //  own log alone.
    // Why:  The note a person reads must name the list whose program is missing, and the documentation states that this is the
    //  only value that reaches a file (`doc/troubleshooting/git-policy-cli-commit-service-cannot-find-the-shells-programs.md`).
    let marker_places: Vec<String> = holding(&world, RED_FOLDER_NAME);
    assert!(
        marker_places.iter().any(|place| {
            return place.contains("notices");
        }),
        "the refusal's own record names the shell's folder: {marker_places:?}"
    );
    assert!(
        marker_places.iter().all(|place| {
            return !place.ends_with("config")
                && !place.contains("work-items")
                && !place.contains("/lfs/");
        }),
        "the folder list reaches no configuration, work record or object store: {marker_places:?}"
    );
    for (name, value) in [
        ("GIT_SSH_COMMAND", FAKE_SSH_COMMAND),
        ("GIT_SSH", FAKE_GIT_SSH),
        ("GIT_EXEC_PATH (its alias)", EXEC_ALIAS_NAME),
    ] {
        assert!(
            holding(&world, value).is_empty(),
            "after a refusal, {name} reaches no file or journal line: {:?}",
            holding(&world, value)
        );
    }
    let proxy_places: Vec<String> = holding(&world, "FAKE_PROXY_PASSWORD_2a6f");
    assert!(
        proxy_places.is_empty(),
        "after a refusal, GIT_PROXY_COMMAND reaches no file or journal line: {proxy_places:?}"
    );
    let shown: Observed = observe_raw(&mut shell(&world, &["status"], false, true), b"");
    let words: String = stderr_of(&shown);
    assert_ne!(origin_main(&world), commit, "nothing reached the remote");
    assert!(runs(&world).is_empty(), "the stand-in never ran");
    assert!(
        words.contains("was not found"),
        "the refusal says the program was not found: {words}"
    );
    assert!(
        words.contains("`PATH` of the shell that asked for this push"),
        "and names the shell's list, which is what the service searched: {words}"
    );
    stop_the_service(&world.fixture);
    remove_settled(&world.fixture);
    std::fs::remove_dir_all(world.shell_folder.parent().expect("the stand-in's parent"))
        .expect("the stand-in's own folder goes");
}

/// What:
///  A push whose request's list is gone is refused,
///  the refusal names the service's own list and the command that pushes by hand,
///  and that command publishes the commit.
/// Why:
///   The request's list lives only in the memory of the service that received it,
/// so a push the service has to run after a restart searches the service's own list,
///  a folder this fixture built,
/// where no `git-lfs` answers,
/// and the person is handed the one command that sends the commit.
///  The scene the control names is made by the control,
///  never by a race:
/// the command is killed once its gate approved the push and before it promoted the record,
/// so the record waits in `held`,
/// which no round drains.
/// The service that holds the request ends while the record waits there,
/// and only then does the control take the step the killed command would have taken.
/// A push a service that still held the request ran would complete,
/// which removes the scene's premise rather than refuting anything:
/// the control would then wait out its bound for a refusal nothing had taken the list from.
#[test]
fn restart_a_push_of_a_pointer_with_no_transport_names_the_services_list_and_the_printed_command_runs()
 {
    let world: World = world("push-programs-end-to-end-restart");
    // A wrapper killed after its gate approved the push leaves the record held, and the service that landed the commit still
    //  holds the request's list in its memory.
    let killed: std::process::Output =
        commit_a_pointer(&world, "one.bin", true, false, Some(AFTER_THE_VERDICT));
    assert!(
        !killed.status.success(),
        "the wrapper was killed at the fault point"
    );
    let commit: String = head_of(&world);
    assert_ne!(origin_main(&world), commit, "the push has not been made");
    // The approved record is the one thing the killed command left behind, and no round lists the state it waits in.
    let work: PathBuf = work_directory(git_dir(&world).as_path());
    let held: Vec<String> = names_in(state_directory(work.as_path(), HELD).as_path());
    assert_eq!(
        held.len(),
        1,
        "the push the gate approved is the one record held: {held:?}"
    );
    // What the manager does when its service has gone: the service every wrapped command reached ends, and with the process
    //  its memory of the request's list.
    stop_the_service(&world.fixture);
    // What the killed command would have done next: the approved record becomes runnable while no service runs to take it.
    assert!(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote(
            work.as_path(),
            held[0].as_str()
        ),
        "the approved record is promoted"
    );
    assert!(
        names_in(state_directory(work.as_path(), HELD).as_path()).is_empty(),
        "the promoted record no longer waits where no round looks"
    );
    // The manager's next instance of this worktree, which holds nothing of the memory the last one had.
    serve_the_service(&world.fixture, git_dir(&world).as_path());
    let notice: PathBuf = git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory(
        world.repo.join(".git").as_path(),
    );
    wait_until("the push records what stopped it", &|| {
        return std::fs::read_dir(notice.as_path()).is_ok_and(|entries| {
            return entries.flatten().next().is_some();
        });
    });
    let shown: Observed = observe_raw(&mut shell(&world, &["status"], true, false), b"");
    let words: String = stderr_of(&shown);
    assert_ne!(origin_main(&world), commit, "nothing reached the remote");
    assert!(
        words.contains("searched the commit service's own `PATH`"),
        "the refusal names the service's own list: {words}"
    );
    assert!(
        words.contains("push by hand once from that shell (`git push`)"),
        "and the remedy is the shell's own push: {words}"
    );
    assert!(
        runs(&world).is_empty(),
        "the stand-in never ran in the service"
    );
    // The remedy the words name, run in the shell that holds the stand-in.
    let pushed: Observed = observe_raw(
        &mut shell(&world, &["push", "--quiet", "origin", "main"], true, false),
        b"",
    );
    assert_eq!(
        pushed.code,
        Some(0),
        "the shell's own push goes through: {}",
        stderr_of(&pushed)
    );
    assert_eq!(origin_main(&world), commit, "the commit is on the remote");
    let runs: Vec<String> = runs(&world);
    assert!(
        runs.iter().any(|run| {
            return run.contains("service-mark=")
                && !run.contains("service-mark=set")
                && run.contains("path-has-the-shell-folder=yes");
        }),
        "the stand-in ran from the shell, not the service: {runs:?}"
    );
    stop_the_service(&world.fixture);
    remove_settled(&world.fixture);
    std::fs::remove_dir_all(world.shell_folder.parent().expect("the stand-in's parent"))
        .expect("the stand-in's own folder goes");
}

#[test]
fn a7_a_value_only_the_service_holds_is_unset_for_a_push_that_carries_a_list_and_is_seen_when_none_came()
 {
    const SERVICE_SSH_COMMAND: &str = "ssh -i /nowhere/FAKE_SERVICE_OWN_SSH_COMMAND_33d0";
    // The service holds its own transport, and its own list reaches the stand-in too, so the stand-in runs in both arms.
    let world: World = world_with(
        "push-programs-end-to-end-a7",
        true,
        &[("GIT_SSH_COMMAND", SERVICE_SSH_COMMAND)],
    );
    // Arm one: the command's list came, the command chose no transport, so the service's own transport is unset for the push.
    let committed: std::process::Output = commit_a_pointer(&world, "one.bin", true, false, None);
    assert!(
        committed.status.success(),
        "the commit lands: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let first: String = head_of(&world);
    wait_until(
        "the service's push publishes the first pointer commit",
        &|| {
            return origin_main(&world) == first;
        },
    );
    let carried: Vec<String> = runs(&world);
    assert!(
        carried.iter().any(|run| {
            return run.contains("request-mark=set") && run.contains("ssh-command=unset");
        }),
        "the service's own GIT_SSH_COMMAND is not the push's: {carried:?}"
    );
    // Arm two, the positive control: no list reaches the service (a restart), so its own transport is what the push has,
    //  and the same stand-in reports it as another command line than the shell's.
    // The scene is formed as in the restart control above: the record waits in `held`, which no round drains, the service that
    //  holds the request ends, and the control promotes the record before the next instance starts.
    let killed: std::process::Output =
        commit_a_pointer(&world, "two.bin", true, false, Some(AFTER_THE_VERDICT));
    assert!(
        !killed.status.success(),
        "the wrapper was killed at the fault point"
    );
    let second: String = head_of(&world);
    let work: PathBuf = work_directory(git_dir(&world).as_path());
    let held: Vec<String> = names_in(state_directory(work.as_path(), HELD).as_path());
    assert_eq!(
        held.len(),
        1,
        "the second push the gate approved is the one record held: {held:?}"
    );
    stop_the_service(&world.fixture);
    assert!(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote(
            work.as_path(),
            held[0].as_str()
        ),
        "the approved record is promoted"
    );
    serve_the_service(&world.fixture, git_dir(&world).as_path());
    wait_until(
        "the restarted service's push publishes the second pointer commit",
        &|| {
            return origin_main(&world) == second;
        },
    );
    let all: Vec<String> = runs(&world);
    assert!(
        all.iter().any(|run| {
            return run.contains("request-mark=")
                && !run.contains("request-mark=set")
                && run.contains("service-list-mark=set")
                && run.contains("ssh-command=another");
        }),
        "with no list the push has the service's own transport, so the instrument can see one: {all:?}"
    );
    stop_the_service(&world.fixture);
    remove_settled(&world.fixture);
    std::fs::remove_dir_all(world.shell_folder.parent().expect("the stand-in's parent"))
        .expect("the stand-in's own folder goes");
}

/// What:
///  The lines of the fixture's service log that name `needle`.
/// Why:
///   The service says what it did with a record on its own stream,
///  which the fixture keeps in a file beside itself,
///  and a control quotes those words in a failure and prints them as evidence.
///  A copy of that stream lags behind the service,
///  so no wait and no verdict of a control rests on a line:
///  the queue's own state is what a control waits on.
fn service_lines_naming(
    world: &World,
    needle: &str,
) -> Vec<String> {
    return crate::support_fixture_service_log::service_log(world.fixture.root.as_path())
        .lines()
        .filter(|line| {
            return line.contains(needle);
        })
        .map(String::from)
        .collect();
}

/// What:
///  Wait until the wrapped command writes the marker of `phase` and stops there,
///  and fail with what the command came to when it ends instead.
/// Why:
///  The control owns the child,
/// so a command that fails before the marker must say so at once rather than leave the control waiting out its bound.
fn held_at_the_marker(
    child: &mut std::process::Child,
    markers: &Path,
    phase: &str,
    said: &Path,
) {
    let reached: PathBuf = markers.join(format!("{phase}.reached"));
    let began: Instant = Instant::now();
    while !reached.exists() {
        if let Some(status) = child
            .try_wait()
            .expect("the merge can be asked whether it ended")
        {
            panic!(
                "the merge ended ({status:?}) before it wrote its push record and was held: it left no marker in {}, and it said:\n{}",
                markers.display(),
                std::fs::read_to_string(said).unwrap_or_default()
            );
        }
        assert!(
            began.elapsed() < PATIENCE,
            "never happened: the merge wrote its push record and was held before the wake that carries its programs; it said:\n{}",
            std::fs::read_to_string(said).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///  A record of a kind no window of this control is about,
///  for the queue this control's push record waits in.
/// Why:
///  A look claims every record of the kinds it holds in one step,
///  so this record's claim is the service's own statement that a claim step ran over the queue;
///  its kind is upkeep,
///  which the round claims beside the pushes and which nothing of this control reads.
fn a_marker_record(
    world: &World,
    oid: &str,
) -> WorkItem {
    let git_dir: PathBuf = std::fs::canonicalize(git_dir(world)).expect("the Git directory");
    return WorkItem {
        kind: WorkKind::Maintenance,
        repository: world.repo.clone(),
        git_dir,
        branch_ref: String::from("refs/heads/main"),
        oid: String::from(oid),
        parent: String::new(),
        created: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
}

/// What:
///  This file's world with a branch whose merge moves `main`,
///  holding a file the push uploads,
///  and a command already run in it that woke the service.
/// Why:
///   The merge is the work the wrapper lands,
///  and a push that introduces a pointer runs `git-lfs`,
///  which is the instrument that says which list the push searched.
///   The service learns which repositories to look at from the wakes it was sent,
///  so a worktree no command of which has spoken to it yet is one its own look never visits.
///  An empty commit wakes it and its push lands before this control's scene begins,
///  so the queue the merge is held over is empty but for the record this control is about,
///  and the service's own look is what meets it.
fn a_world_whose_merge_moves_main(name: &str) -> World {
    let world: World = world(name);
    let landed: Observed = observe_raw(
        &mut shell(
            &world,
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                "--message=the base again",
            ],
            true,
            true,
        ),
        b"",
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the commit that wakes the service lands: {}",
        stderr_of(&landed)
    );
    let woken: String = head_of(&world);
    wait_until("the service pushed the commit that woke it", &|| {
        return origin_main(&world) == woken;
    });
    // The branch, its commit and its switch back are real Git's: the wrapper is what lands their merge, not their author.
    git(
        &world.fixture,
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    write_a_pointer(&world, "feature.bin");
    git(
        &world.fixture,
        world.repo.as_path(),
        &["add", "--", "feature.bin"],
    );
    git(
        &world.fixture,
        world.repo.as_path(),
        &["commit", "--quiet", "--message=the feature"],
    );
    git(
        &world.fixture,
        world.repo.as_path(),
        &["switch", "--quiet", "main"],
    );
    return world;
}

/// What:
///  A merge's push is never run by a round that claimed its record before that command's programs arrived,
///  and the push that lands afterwards searches and speaks as that command does.
/// Why:
///   The record is written before anything asks whether a service can be reached (issue 6332),
///  so a service that is running and looking can claim it in the window,
///  and the push then runs with the service's own list or stops with the words that say its transport settings are gone.
///  The window is made by the control and races nothing:
///  the merge is held at the marker between the record and the wake,
///  which `PHASE_SIGNAL_VARIABLE` arms,
///  the service's own look is waited for,
///  and the command is only then released to hand its programs over.
#[test]
fn a_merges_push_is_not_run_with_the_services_own_list_while_its_programs_travel() {
    let world: World = a_world_whose_merge_moves_main("push-programs-merge-window");
    let markers: PathBuf = world.fixture.root.join("merge-window-markers");
    std::fs::create_dir(markers.as_path()).expect("the marker directory");
    let said_path: PathBuf = world.fixture.root.join("the-merge-said");
    let phase: &str =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase::PushRecordWritten.name();
    let mut merging: Command = shell(
        &world,
        &[
            "merge",
            "--no-edit",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
        true,
        true,
    );
    merging
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE,
            format!("{phase}:pause:{}", markers.display()),
        )
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::from(
            std::fs::File::create(said_path.as_path()).expect("the file the merge's words go to"),
        ));
    // The merge is the control's child however the control ends, as every helper of this target is.
    let mut child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut merging).expect("the wrapped merge starts");
    // The merge waits for a file this control writes, which the supervisor's idle rule cannot tell from an endless wait.
    let idle: IdleHold = hold_idle_judgment(child.id());
    held_at_the_marker(&mut child, markers.as_path(), phase, said_path.as_path());
    // The record the merge left, named from the queue itself rather than from a guess at its id.
    let work: PathBuf = work_directory(git_dir(&world).as_path());
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    let record: String = names_in(pending.as_path())
        .into_iter()
        .find(|name| {
            return name.starts_with("push-");
        })
        .expect("the merge left one push record");
    // What: A record of another kind is queued beside it, and the look that claims that one has seen this queue.
    // Why:  A look claims every record of the kinds it holds in one step, so the marker leaving `pending` is the service's own
    //  statement that its claim step ran over the queue the merge's record was already in. A log line is no such statement:
    //  a copy of the service's stream lags behind it, so no verdict of a control rests on one.
    let marker: WorkItem = a_marker_record(&world, head_of(&world).as_str());
    let marker_id: String = marker.id();
    git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(work.as_path(), &marker)
        .expect("the marker record is queued");
    wait_until(
        "the service claimed the marker record of this queue",
        &|| {
            return !names_in(pending.as_path()).contains(&marker_id);
        },
    );
    let still_waiting: bool = names_in(pending.as_path()).contains(&record);
    // What: What the person's own next command says about the push while the merge still waits.
    // Why:  The record is the only place the state exists, so the line a command prints is the product's own account of it, and
    //  the arm that fails must quote that account beside the queue it was read from.
    // Run to its end without waiting for the after-commit work: the record this command is about is one no round may run yet.
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the command where its line's `timeout` does.
    let mut showing: Command = shell(&world, &["status"], true, true);
    let within: Duration = line_bound_of(&showing).kept;
    let shown: std::process::Output = output_of_within_bound(&mut showing, within)
        .expect("the command after the held merge runs");
    let words: String = String::from_utf8_lossy(shown.stderr.as_slice()).into_owned();
    let about_the_push: Vec<String> = words
        .lines()
        .filter(|line| {
            return line.contains("was not made")
                || line.contains("waits for the programs")
                || line.contains("is queued for its push")
                || line.trim_start().starts_with("Run this in ");
        })
        .map(String::from)
        .collect();
    assert!(
        still_waiting,
        "the service ran the merge's push before the command that asked for it could hand its programs over: the record {record} is not \
         queued, {} holds {:?}, {} holds {:?}, the person's next command said {about_the_push:?}, the service's lines about that \
         record are {:?}, and the programs of the command that asked reached no push: {:?}",
        pending.display(),
        names_in(pending.as_path()),
        state_directory(work.as_path(), "claimed").display(),
        names_in(state_directory(work.as_path(), "claimed").as_path()),
        service_lines_naming(&world, record.as_str()),
        runs(&world)
    );
    // The command is released to hand its programs over, which is the wake the record was written before.
    std::fs::write(markers.join(format!("{phase}.release")), "").expect("the pause is released");
    // The merge is this control's own child and has just been released, so its end is read where it stands: the bound
    //  is the one its command's line states (`COMMIT_BOUND_SECONDS`, through `shell`), read by the harness's own reader
    //  of that line, and the wait ends the merge where that line's `timeout` does.
    let merge_within: Duration = line_bound_of(&merging).kept;
    let ended: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            merge_within,
        )
        .expect("the merge ends");
    drop(idle);
    let said: String = std::fs::read_to_string(said_path.as_path()).unwrap_or_default();
    assert!(ended.success(), "the merge ran: {said}");
    let merged: String = head_of(&world);
    wait_until("the service's push publishes the merge", &|| {
        return origin_main(&world) == merged;
    });
    let ran: Vec<String> = runs(&world);
    assert!(
        ran.iter().any(|run| {
            return run.contains("request-mark=set")
                && run.contains("path-has-the-shell-folder=yes")
                && run.contains("ssh-command=the-fake");
        }),
        "the push searched the list the merge's own command gave, and spoke through its transport: {ran:?}"
    );
    assert!(
        !said.contains("was not made") && !words.contains("was not made"),
        "the merge and the command after it told the person no push had been stopped: {said} / {words}"
    );
    assert!(
        about_the_push
            .iter()
            .any(|line| return line.contains("waits for the programs")),
        "the command after the held merge named the push as waiting for its command's programs: {about_the_push:?}"
    );
    // What the service said about the record while it waited, printed as evidence of a run that passes.
    let evidence: Vec<String> = service_lines_naming(&world, record.as_str());
    assert!(
        !evidence.is_empty(),
        "the service wrote no line about the record it left; its log ends with {:?}",
        crate::support_fixture_service_log::service_log(world.fixture.root.as_path())
    );
    println!("a merge's push record waited for its programs: {evidence:?}");
    println!("the person's next command said about that push: {about_the_push:?}");
    stop_the_service(&world.fixture);
    remove_settled(&world.fixture);
    std::fs::remove_dir_all(world.shell_folder.parent().expect("the stand-in's parent"))
        .expect("the stand-in's own folder goes");
}

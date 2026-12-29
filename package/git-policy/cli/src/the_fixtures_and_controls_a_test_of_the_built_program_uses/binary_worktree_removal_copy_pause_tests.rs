//! What:
//!  What a typed `git worktree remove` through the built executable does while the commit
//!  service fills a worktree's Cargo build folders.
//! Why:
//!  A removal waits for the wrapper's own service at work in the worktree,
//!  and the service's copy of many package folders would keep the removal waiting for minutes
//!  unless the wait pauses it between two folders.
//!  A refused or killed removal must leave the copy to finish every folder.

use crate::support::{
    hermetic,
    put_bound,
    wrapper_first_path,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::PREWARM_REFERENCE;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OWN_SERVICE_RELINK_WAIT,
    WAITING_NOTICE_VARIABLE,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file,
    read_plain_text,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    state_directory,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a marker,
/// a process or a record.
const WAIT: Duration = Duration::from_secs(45);

/// The pause between two looks of a control's wait.
const PAUSE: Duration = Duration::from_millis(20);

/// How long the copy's first folder is held open while the removal starts.
const A_FOLDER_HELD_OPEN: &str = "1";

/// How many folders the copy fills before the removal pauses it.
const FOLDERS_BESIDE_A_REMOVAL: usize = 20;

/// How long each folder of the many-folder copy sleeps,
/// in whole seconds.
const EACH_FOLDERS_HOLD_SECONDS: u32 = 1;

/// How many folders a refused or killed removal leaves to the copy.
const FOLDERS_AFTER_A_STOPPED_REMOVAL: usize = 6;

/// How long a later folder of the copy sleeps,
/// in tenths of a second.
const A_LATER_FOLDERS_HOLD_TENTHS: u32 = 3;

/// What:
///  A fixture repository with one registered worktree,
///  a service and one prewarm record.
/// Why:
///  The three controls differ only in what happens to the removal while the copy fills folders.
struct CopyScene {
    /// The disposable fixture,
    /// removed when the control ends.
    fixture: Fixture,
    /// The repository the removal runs in.
    repo: PathBuf,
    /// The linked worktree the folder copy fills.
    worktree: PathBuf,
    /// The file the fake cargo appends each folder's staging name to when it starts.
    started: PathBuf,
    /// The pipe that holds the first folder open.
    fifo: PathBuf,
    /// The runtime directory of the fixture's service.
    runtime: PathBuf,
}

/// One folder's staging name is the line the fake cargo appends.
fn lines_of(path: &Path) -> Vec<String> {
    let text: String = read_plain_text(path).unwrap_or_default();
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(String::from)
        .collect();
}

/// Wait,
/// bounded,
/// until `condition` holds.
fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(
            began.elapsed() < WAIT,
            "never happened within {WAIT:?}: {what}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// Wait,
/// bounded,
/// for `file` to exist.
fn wait_for_file(file: &Path) {
    wait_until(format!("{} exists", file.display()).as_str(), &|| {
        return file.exists();
    });
}

/// Quote a path as one word of the stand-in shell script.
fn shell_quoted(path: &Path) -> String {
    let text: String = path.display().to_string();
    return format!("'{}'", text.replace('\'', "'\\''"));
}

/// Create one FIFO the first folder waits to read.
fn make_holding_fifo(path: &Path) {
    git_policy_cli::converting_the_main_checkout::subvolume_sync_attrs_fifo::make_fifo(path, 0o600)
        .expect("the stand-in's release pipe");
}

/// Release a stand-in reading the FIFO,
/// opening its writing end without blocking.
fn release_fifo(fifo: &Path) {
    use std::io::Write as _;
    let began: Instant = Instant::now();
    loop {
        match rustix::fs::open(
            fifo,
            rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        ) {
            Ok(descriptor) => {
                let mut writer: File = File::from(descriptor);
                writer
                    .write_all(b"\n")
                    .expect("the stand-in's release line");
                return;
            }
            Err(errno) => {
                let error: std::io::Error = std::io::Error::from(errno);
                if error.raw_os_error() == Some(libc::ENXIO) {
                    assert!(
                        began.elapsed() < WAIT,
                        "nothing opened {} for reading within {WAIT:?}",
                        fifo.display()
                    );
                    std::thread::sleep(PAUSE);
                } else {
                    panic!("{} cannot be opened for writing: {error}", fifo.display());
                }
            }
        }
    }
}

/// Write the stand-in cargo:
/// metadata names no packages,
/// and clean records its folder and holds the first one or sleeps.
fn write_cargo_stand_in(
    fixture: &Fixture,
    started: &Path,
    fifo: &Path,
    first_is_held: bool,
    hold_seconds: u32,
) {
    let first_marker: PathBuf = fixture.root.join("first-folder-started");
    let script: String = format!(
        "#!/bin/sh\n\
         case \" $* \" in\n\
         \x20 *\" metadata \"*)\n\
         \x20   printf '{{\"packages\":[]}}\\n'\n\
         \x20   exit 0\n\
         \x20   ;;\n\
         \x20 *\" clean \"*)\n\
         \x20   case \"$CARGO_BUILD_BUILD_DIR\" in\n\
         \x20     *.monochromatic-prewarm)\n\
         \x20       name=$(basename \"$CARGO_BUILD_BUILD_DIR\")\n\
         \x20       echo \"$name\" >> {started}\n\
         \x20       if [ {first_is_held} = yes ] && mkdir {first_marker} 2>/dev/null; then\n\
         \x20         IFS= read -r _line < {fifo}\n\
         \x20       elif [ {first_is_held} = yes ]; then\n\
         \x20         sleep 0.{hold_seconds}\n\
         \x20       else\n\
         \x20         sleep {hold_seconds}\n\
         \x20       fi\n\
         \x20       ;;\n\
         \x20   esac\n\
         \x20   exit 0\n\
         \x20   ;;\n\
         esac\n\
         exit 0\n",
        started = shell_quoted(started),
        fifo = shell_quoted(fifo),
        first_is_held = if first_is_held { "yes" } else { "no" },
        first_marker = shell_quoted(first_marker.as_path()),
        hold_seconds = hold_seconds,
    );
    executable(fixture.root.join("bin/cargo").as_path(), script.as_bytes());
}

/// Plant one prewarm record whose entries fill `folders` build folders under `worktree`.
fn plant_the_prewarm_record(
    repo: &Path,
    worktree: &Path,
    source: &Path,
    folders: usize,
) -> WorkItem {
    let mut entries: Vec<serde_json::Value> = Vec::new();
    for at in 0..folders {
        let mut fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
        fields.insert(
            String::from("root"),
            serde_json::Value::from(worktree.display().to_string()),
        );
        fields.insert(
            String::from("from"),
            serde_json::Value::from(source.display().to_string()),
        );
        fields.insert(
            String::from("to"),
            serde_json::Value::from(worktree.join(format!("build-{at}")).display().to_string()),
        );
        fields.insert(
            String::from("members"),
            serde_json::Value::from(vec![String::from("own")]),
        );
        entries.push(serde_json::Value::Object(fields));
    }
    let item: WorkItem = WorkItem {
        kind: WorkKind::Prewarm,
        repository: worktree.to_path_buf(),
        git_dir: repo.join(".git"),
        branch_ref: String::from(PREWARM_REFERENCE),
        oid: format!("{:040x}", 7),
        parent: serde_json::Value::Array(entries).to_string(),
        created: String::from("2026-12-29T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    let work: PathBuf = work_directory(item.git_dir.as_path());
    enqueue(work.as_path(), &item).expect("the prewarm record is queued");
    return item;
}

/// Build a fixture repository,
/// its linked worktree,
/// the service and the prewarm record.
fn a_copy_scene(
    name: &str,
    folders: usize,
    first_is_held: bool,
    hold_seconds: u32,
) -> CopyScene {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("the repository's file");
    std::fs::write(repo.join(".gitignore"), b"build-*\n").expect("the repository's ignore rule");
    git(&fixture, repo.as_path(), &["add", "a.txt", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let worktree: PathBuf = fixture.root.join("topic");
    let source: PathBuf = fixture.root.join("prewarm-source");
    std::fs::create_dir_all(source.join("debug/deps")).expect("the source build directory");
    std::fs::write(source.join("debug/deps/lib.rlib"), b"a dependency build")
        .expect("the source dependency");
    let started: PathBuf = fixture.root.join("folders-started");
    let fifo: PathBuf = fixture.root.join("first-folder-hold");
    make_holding_fifo(fifo.as_path());
    write_cargo_stand_in(
        &fixture,
        started.as_path(),
        fifo.as_path(),
        first_is_held,
        hold_seconds,
    );
    let _item: WorkItem = plant_the_prewarm_record(
        repo.as_path(),
        worktree.as_path(),
        source.as_path(),
        folders,
    );
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    let runtime: PathBuf = service.runtime.clone();
    *fixture.service.lock().expect("the fixture's service slot") = Some(service);
    return CopyScene {
        fixture,
        repo,
        worktree,
        started,
        fifo,
        runtime,
    };
}

/// Run a wrapped command in the scene's repository with its service runtime and time bound.
fn wrapped_in_scene(
    scene: &CopyScene,
    notice_seconds: Option<&str>,
    arguments: &[&str],
) -> Command {
    let mut command: Command = Command::new(scene.fixture.root.join("bin/git"));
    hermetic(
        &mut command,
        &scene.fixture,
        wrapper_first_path(&scene.fixture).as_os_str(),
    );
    put_bound(&mut command, super::commit::COMMIT_BOUND_SECONDS);
    command.env("XDG_RUNTIME_DIR", scene.runtime.as_path());
    if let Some(seconds) = notice_seconds {
        command.env(WAITING_NOTICE_VARIABLE, seconds);
    }
    command.current_dir(scene.repo.as_path()).args(arguments);
    return command;
}

/// Wake the service with one wrapped commit so it drains the prewarm record.
fn wake_the_service(scene: &CopyScene) {
    std::fs::write(scene.repo.join("wake.txt"), b"wake\n").expect("the wake file");
    git(&scene.fixture, scene.repo.as_path(), &["add", "wake.txt"]);
    let mut command: Command = wrapped_in_scene(
        scene,
        None,
        &["commit", "--quiet", "--message=wake", "--", "wake.txt"],
    );
    let observed: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
}

/// Start a typed removal with standard error kept in a file of the fixture.
fn start_removal(
    scene: &CopyScene,
    stderr_path: &Path,
) -> Child {
    let mut command: Command = wrapped_in_scene(
        scene,
        Some(A_FOLDER_HELD_OPEN),
        &["worktree", "remove", "../topic"],
    );
    let file: File = File::create(stderr_path).expect("the removal's stderr file");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(file));
    return spawn_owned(&mut command).expect("the removal starts");
}

/// Whether the prewarm record of `worktree` has settled in a finished state.
fn the_prewarm_settled(
    git_dir: &Path,
    worktree: &Path,
) -> bool {
    let work: PathBuf = work_directory(git_dir);
    for state in [DONE, FAILED] {
        let directory: PathBuf = state_directory(work.as_path(), state);
        let Ok(listing) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            let Ok(text) = read_plain_text(entry.path().as_path()) else {
                continue;
            };
            let Ok(item) = WorkItem::decode(text.as_str()) else {
                continue;
            };
            if item.kind == WorkKind::Prewarm && item.repository == worktree {
                return true;
            }
        }
    }
    return false;
}

/// Whether the removal's standard error says the wrapper's own service is at work.
fn removal_said_it_waits_for_the_service(stderr_path: &Path) -> bool {
    return read_plain_text(stderr_path)
        .unwrap_or_default()
        .contains("wrapper's own commit service");
}

/// The queue record of the prewarm item for `worktree`,
/// in whichever waiting or claimed state it stands.
fn the_prewarm_record_path(
    git_dir: &Path,
    worktree: &Path,
) -> Option<PathBuf> {
    let work: PathBuf = work_directory(git_dir);
    for state in [PENDING, CLAIMED, RECOVERING] {
        let directory: PathBuf = state_directory(work.as_path(), state);
        let Ok(listing) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            let Ok(text) = read_plain_text(entry.path().as_path()) else {
                continue;
            };
            let Ok(item) = WorkItem::decode(text.as_str()) else {
                continue;
            };
            if item.kind == WorkKind::Prewarm && item.repository == worktree {
                return Some(entry.path());
            };
        }
    }
    return None;
}

/// Wait until the removal holds the copy's queue record exclusively,
/// so the filling sees it and pauses before the next folder.
fn wait_until_the_removal_holds_the_copy_record(scene: &CopyScene) {
    let began: Instant = Instant::now();
    loop {
        if let Some(path) =
            the_prewarm_record_path(scene.repo.join(".git").as_path(), scene.worktree.as_path())
            && let Ok(file) = open_plain_file(path.as_path())
        {
            match file.try_lock_shared() {
                Ok(()) => {
                    let _released = file.unlock();
                }
                Err(std::fs::TryLockError::WouldBlock) => return,
                Err(std::fs::TryLockError::Error(_)) => {}
            }
        }
        assert!(
            began.elapsed() < WAIT,
            "the removal did not hold the copy record within {WAIT:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// Every destination folder holds the copied dependency after the copy finished.
fn assert_every_folder_is_filled(
    worktree: &Path,
    folders: usize,
) {
    for at in 0..folders {
        let copied: PathBuf = worktree.join(format!("build-{at}/debug/deps/lib.rlib"));
        assert_eq!(
            std::fs::read(copied.as_path()).expect("the filled folder's copy"),
            b"a dependency build",
            "every folder the copy fills holds the dependency file: {}",
            copied.display()
        );
    }
}

/// A removal beside a copy of many package folders goes through before the copy could end,
/// and the copy starts no further folder.
#[test]
fn a_removal_beside_the_copy_of_many_package_folders_goes_through_and_the_copy_starts_no_further_folder()
 {
    let scene: CopyScene = a_copy_scene(
        "removal-pauses-copy-many-folders",
        FOLDERS_BESIDE_A_REMOVAL,
        false,
        EACH_FOLDERS_HOLD_SECONDS,
    );
    wake_the_service(&scene);
    wait_for_file(scene.started.as_path());
    let stderr_path: PathBuf = scene.fixture.root.join("removal-stderr");
    let removal: Child = start_removal(&scene, stderr_path.as_path());
    let began: Instant = Instant::now();
    let status: ExitStatus =
        wait_within(removal, WAIT).expect("the removal ends after the current folder");
    let elapsed: Duration = began.elapsed();
    let said: String = read_plain_text(stderr_path.as_path()).unwrap_or_default();
    assert_eq!(status.code(), Some(0), "the removal goes through: {said}");
    assert!(
        elapsed < OWN_SERVICE_RELINK_WAIT,
        "the removal went through before the copy could fill its many folders ({elapsed:?}): {said}"
    );
    wait_until(
        "the prewarm record settles after the worktree is gone",
        &|| {
            return the_prewarm_settled(
                scene.repo.join(".git").as_path(),
                scene.worktree.as_path(),
            );
        },
    );
    let started: Vec<String> = lines_of(scene.started.as_path());
    assert_eq!(
        started.len(),
        1,
        "the copy started no further folder after the removal waited: {started:?}"
    );
    assert!(
        !scene.worktree.exists(),
        "the worktree is gone after the removal"
    );
    remove(&scene.fixture);
}

/// A removal refused for a foreign program leaves the copy to fill every folder.
#[test]
fn a_removal_refused_for_a_foreign_program_leaves_the_copy_to_fill_every_folder() {
    let scene: CopyScene = a_copy_scene(
        "removal-refused-for-foreign-leaves-copy",
        FOLDERS_AFTER_A_STOPPED_REMOVAL,
        true,
        A_LATER_FOLDERS_HOLD_TENTHS,
    );
    wake_the_service(&scene);
    wait_for_file(scene.started.as_path());
    let stderr_path: PathBuf = scene.fixture.root.join("removal-stderr");
    let removal: Child = start_removal(&scene, stderr_path.as_path());
    wait_until("the removal says it waits for the own service", &|| {
        return removal_said_it_waits_for_the_service(stderr_path.as_path());
    });
    wait_until_the_removal_holds_the_copy_record(&scene);
    let mut foreign: Child = {
        let mut command: Command = Command::new("sleep");
        command
            .arg("600")
            .current_dir(scene.worktree.as_path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        spawn_owned(&mut command).expect("the foreign stand-in starts")
    };
    let foreign_pid: u32 = foreign.id();
    let status: ExitStatus =
        wait_within(removal, WAIT).expect("the removal refuses while the foreign program runs");
    let said: String = read_plain_text(stderr_path.as_path()).unwrap_or_default();
    assert_eq!(
        status.code(),
        Some(1),
        "the foreign program keeps the refusal: {said}"
    );
    assert!(
        said.contains(format!("process {foreign_pid} is working in it").as_str()),
        "the refusal names the foreign program: {said}"
    );
    let _ended = foreign.kill();
    let _reaped = wait_within(foreign, WAIT).expect("the foreign helper is reaped");
    release_fifo(scene.fifo.as_path());
    wait_until("the prewarm record settles", &|| {
        return the_prewarm_settled(scene.repo.join(".git").as_path(), scene.worktree.as_path());
    });
    assert_every_folder_is_filled(scene.worktree.as_path(), FOLDERS_AFTER_A_STOPPED_REMOVAL);
    remove(&scene.fixture);
}

/// A removal killed while it waits leaves the copy to fill every folder.
#[test]
fn a_removal_killed_while_it_waits_leaves_the_copy_to_fill_every_folder() {
    let scene: CopyScene = a_copy_scene(
        "removal-killed-while-waiting-leaves-copy",
        FOLDERS_AFTER_A_STOPPED_REMOVAL,
        true,
        A_LATER_FOLDERS_HOLD_TENTHS,
    );
    wake_the_service(&scene);
    wait_for_file(scene.started.as_path());
    let stderr_path: PathBuf = scene.fixture.root.join("removal-stderr");
    let mut removal: Child = start_removal(&scene, stderr_path.as_path());
    wait_until("the removal says it waits for the own service", &|| {
        return removal_said_it_waits_for_the_service(stderr_path.as_path());
    });
    wait_until_the_removal_holds_the_copy_record(&scene);
    let _ended = removal.kill();
    let _reaped = wait_within(removal, WAIT).expect("the killed removal is reaped");
    release_fifo(scene.fifo.as_path());
    wait_until("the prewarm record settles", &|| {
        return the_prewarm_settled(scene.repo.join(".git").as_path(), scene.worktree.as_path());
    });
    assert_every_folder_is_filled(scene.worktree.as_path(), FOLDERS_AFTER_A_STOPPED_REMOVAL);
    assert_eq!(
        lines_of(scene.started.as_path()).len(),
        FOLDERS_AFTER_A_STOPPED_REMOVAL,
        "every folder of the copy was started after the removal died"
    );
    remove(&scene.fixture);
}

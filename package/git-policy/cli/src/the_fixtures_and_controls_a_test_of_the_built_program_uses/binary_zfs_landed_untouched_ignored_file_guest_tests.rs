//! What:
//!  Guest controls on a real ZFS clone:
//!  a landed worktree whose ignored file differs only because the main checkout changed it after the add is removed,
//!  and it stays where the file was changed in the worktree,
//!  while a file the main checkout deleted after the add no longer keeps it,
//!  and where the add did not bring the file it stays.
//! Why:
//!  The proof rests on what ZFS does with change times and on what the pool answers about the clone's snapshot,
//!  which no folder on a person's machine stands in for.
//!  They run where the add's guest controls run (`CLI_GIT_ZFS_ADD_GUEST` names the guest) and print `SKIP` elsewhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await add(name); changeMainsFile(name); await commitAndMerge(name); expect(exists(slot)).toBe(false);
//! ```

#![cfg(target_os = "linux")]

use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::zfs_add_guest::{
    Fixture,
    guest,
    output_of_the_started_child,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// How long the service may take to listen.
const STEP_CEILING: Duration = Duration::from_secs(120);

/// Longer than the rest of the second a file was written in,
/// so the snapshot's second is a later one.
const PAST_THE_NEXT_SECOND: Duration = Duration::from_millis(2100);

/// The commit service of the main checkout,
/// ended with the control however it ends.
struct Service(Option<Child>);

impl Drop for Service {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _killed = child.kill();
            let _reaped = wait_within(child, STEP_CEILING);
        }
    }
}

fn environment<'a>(
    fixture: &Fixture,
    command: &'a mut Command,
) -> &'a mut Command {
    return command
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", fixture.bin_folder().display()),
        )
        .env("HOME", fixture.home_folder())
        .env("XDG_RUNTIME_DIR", fixture.runtime_folder())
        .env(
            "CLI_GIT_TEST_ONLY_SESSION_RUNTIME_DIRECTORY",
            fixture.runtime_folder(),
        )
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
}

fn start_the_service(fixture: &Fixture) -> Service {
    let git_dir: PathBuf = std::fs::canonicalize(fixture.common()).expect("the common folder");
    let instance: String = instance_of(git_dir.as_path());
    std::fs::create_dir_all(
        fixture
            .runtime_folder()
            .join("monochromatic-git-policy-cli"),
    )
    .expect("the folder of the sockets");
    let address: Bind = socket_address_of(fixture.runtime_folder().as_path(), instance.as_str());
    let mut command: Command = Command::new(fixture.bin_folder().join("git"));
    environment(fixture, &mut command)
        .args(SERVICE_WORDS)
        .arg("--journal")
        .arg(fixture.home_folder().join("journal"));
    match &address {
        Bind::Path(path) => {
            command.arg("--path").arg(path);
        }
        Bind::Abstract(name) => {
            command.arg("--abstract").arg(name);
        }
        Bind::Inherited => panic!("the control names the address the service listens at"),
    }
    command
        .arg("--instance")
        .arg(instance.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    let service: Service = Service(Some(
        spawn_owned(&mut command).expect("the commit service starts"),
    ));
    let began: Instant = Instant::now();
    while !crate::support_fixture_service_readiness::service_is_serving(&address) {
        assert!(
            began.elapsed() < STEP_CEILING,
            "the commit service did not listen in time"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    return service;
}

/// Run one program to its end while the root handler is served,
/// and answer everything it printed.
fn served(
    fixture: &Fixture,
    program: &Path,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let mut command: Command = Command::new(program);
    environment(fixture, &mut command)
        .current_dir(directory)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child: Child = spawn_owned(&mut command).expect("the command starts");
    fixture.serve_the_real_handler_until_end(&child);
    let output = output_of_the_started_child(child);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{arguments:?} failed: {said}");
    return said;
}

/// Wait for the service's work while the root handler answers the unmounts it asks for.
fn settle_while_the_handler_serves(fixture: &Fixture) {
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_thread: Arc<AtomicBool> = Arc::clone(&stop);
    let serving: Fixture = <Fixture as std::clone::Clone>::clone(fixture);
    let handler = std::thread::spawn(move || {
        while !stop_thread.load(Ordering::SeqCst) {
            serving.run_the_real_handler();
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    settle_service_work(fixture.root.as_path());
    stop.store(true, Ordering::SeqCst);
    handler.join().expect("the handler serving thread joins");
}

/// What:
///  Add a ZFS clone whose branch is `name` while the main checkout holds `<name>.secret`,
///  run `after_the_add`,
///  land the branch,
///  and answer the slot and everything the merge and the next command said.
/// Why:
///  Every control differs only in what happens between the add and the landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [slot, said] = await landAWorktree(fixture, name, afterTheAdd);
/// ```
fn land_a_worktree(
    fixture: &Fixture,
    name: &str,
    after_the_add: impl FnOnce(&Fixture, &Path, &Path),
) -> (PathBuf, String) {
    let slot: PathBuf = fixture.slot(name);
    fixture.clear_the_slot(name);
    std::fs::write(fixture.common().join("info").join("exclude"), "*.secret\n")
        .expect("the ignore rule of this repository");
    let folder: String = format!("{name}-dir");
    std::fs::create_dir_all(fixture.root.join(&folder)).expect("the main checkout's folder");
    // What: a tracked file keeps Git listing the ignored files inside the folder one by one.
    // Why:  a whole ignored folder is never read by the proof, so a file inside one alone would never be judged.
    let tracked_in_folder: PathBuf = fixture.root.join(&folder).join("tracked.txt");
    std::fs::write(&tracked_in_folder, "tracked\n").expect("a tracked file in the folder");
    let _added = served(
        fixture,
        Path::new("/usr/bin/git"),
        fixture.root.as_path(),
        &["add", "--", &format!("{folder}/tracked.txt")],
    );
    let _committed = served(
        fixture,
        Path::new("/usr/bin/git"),
        fixture.root.as_path(),
        &["commit", "--quiet", "--message", &format!("{name} folder")],
    );
    let secret: PathBuf = fixture.root.join(&folder).join(format!("{name}.secret"));
    std::fs::write(&secret, "as at the add\n").expect("the main checkout's ignored file");
    std::thread::sleep(PAST_THE_NEXT_SECOND);
    let mut add: Command = fixture.add_command_making_a_branch(name, name);
    let child: Child = spawn_owned(&mut add).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let added = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert!(added.status.success(), "the add failed: {said}");
    assert!(said.contains("ZFS clone"), "the add made no clone: {said}");
    // What: a sibling name joins the folder in both checkouts after the add, as a package relink does.
    // Why:  it moves the folder's change time after the add, which kept the worktree before the repair.
    let sibling: PathBuf = slot.join(&folder).join("sibling.secret");
    std::fs::write(&sibling, "a later sibling\n").expect("the worktree's sibling");
    std::fs::write(secret.with_file_name("sibling.secret"), "a later sibling\n")
        .expect("the main checkout's sibling");
    after_the_add(fixture, secret.as_path(), slot.as_path());
    let tracked: String = format!("{name}.txt");
    std::fs::write(slot.join(&tracked), "work\n").expect("the branch's own file");
    let real_git: &Path = Path::new("/usr/bin/git");
    served(
        fixture,
        real_git,
        slot.as_path(),
        &["add", "--", tracked.as_str()],
    );
    served(
        fixture,
        real_git,
        slot.as_path(),
        &["commit", "--quiet", "--message", name],
    );
    let _service: Service = start_the_service(fixture);
    let wrapper: PathBuf = fixture.bin_folder().join("git");
    let merged: String = served(
        fixture,
        wrapper.as_path(),
        fixture.root.as_path(),
        &["merge", "--no-edit", name],
    );
    settle_while_the_handler_serves(fixture);
    let later: String = served(
        fixture,
        wrapper.as_path(),
        fixture.root.as_path(),
        &["status", "--short"],
    );
    println!("SAID {name}: {merged}{later}");
    return (slot, format!("{merged}{later}"));
}

fn change_mains(secret: &Path) {
    std::fs::write(secret, "changed in the main checkout after the add\n")
        .expect("the main checkout's file changes");
}

fn prepared() -> Fixture {
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    return fixture;
}

fn assert_kept(
    fixture: &Fixture,
    slot: &Path,
    name: &str,
    file: &str,
    said: &str,
) {
    assert!(slot.join(file).exists(), "the worktree stays: {said}");
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone stays: {said}"
    );
    assert!(
        said.contains("does not hold with the same bytes") && said.contains(file),
        "the reason names the file: {said}"
    );
}

fn assert_stays(
    fixture: &Fixture,
    slot: &Path,
    name: &str,
    said: &str,
) {
    assert!(slot.exists(), "the worktree stays: {said}");
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone stays: {said}"
    );
}

#[test]
fn a_clone_whose_file_only_main_changed_after_the_add_is_removed() {
    if !guest() {
        return;
    }
    let fixture: Fixture = prepared();
    let name: &str = "landed-only-main-changed";
    let (slot, said) = land_a_worktree(&fixture, name, |_fixture, secret, _slot| {
        change_mains(secret);
    });
    assert!(!slot.exists(), "the worktree goes: {said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone goes: {said}"
    );
}

#[test]
fn a_clone_whose_file_was_changed_in_it_with_its_time_set_back_stays() {
    if !guest() {
        return;
    }
    let fixture: Fixture = prepared();
    let name: &str = "landed-changed-in-the-worktree";
    let file: String = format!("{name}-dir/{name}.secret");
    let (slot, said) = land_a_worktree(&fixture, name, |_fixture, secret, slot| {
        change_mains(secret);
        let own: PathBuf = slot.join(&file);
        std::fs::write(&own, "the person's own\n").expect("the worktree's file changes");
        std::fs::File::options()
            .write(true)
            .open(&own)
            .expect("the file opens")
            .set_modified(SystemTime::UNIX_EPOCH)
            .expect("the modification time is set into the past");
    });
    assert_kept(&fixture, slot.as_path(), name, file.as_str(), said.as_str());
}

#[test]
fn a_clone_whose_file_main_deleted_after_the_add_is_removed() {
    if !guest() {
        return;
    }
    let fixture: Fixture = prepared();
    let name: &str = "landed-source-deleted";
    let (slot, said) = land_a_worktree(&fixture, name, |_fixture, secret, _slot| {
        std::fs::remove_file(secret).expect("the main checkout drops its file");
    });
    assert!(!slot.exists(), "the worktree goes: {said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone goes: {said}"
    );
}

#[test]
fn a_clone_with_a_file_the_add_did_not_bring_stays() {
    if !guest() {
        return;
    }
    let fixture: Fixture = prepared();
    let name: &str = "landed-file-added-later";
    let new_name: String = format!("{name}-later.secret");
    let folder: String = format!("{name}-dir");
    let file: String = format!("{folder}/{new_name}");
    let (slot, said) = land_a_worktree(&fixture, name, |_fixture, secret, slot| {
        std::fs::write(secret.with_file_name(&new_name), "main's\n").expect("main's file");
        std::fs::write(slot.join(&file), "the worktree's\n").expect("the worktree's file");
    });
    assert_kept(&fixture, slot.as_path(), name, file.as_str(), said.as_str());
}

#[test]
fn a_clone_whose_proof_cannot_be_read_stays() {
    if !guest() {
        return;
    }
    let fixture: Fixture = prepared();
    let name: &str = "landed-proof-unreadable";
    let (slot, said) = land_a_worktree(&fixture, name, |add_fixture, secret, _slot| {
        add_fixture.zfs_ok(&["promote", add_fixture.clone(name).as_str()]);
        change_mains(secret);
    });
    assert_stays(&fixture, slot.as_path(), name, said.as_str());
}

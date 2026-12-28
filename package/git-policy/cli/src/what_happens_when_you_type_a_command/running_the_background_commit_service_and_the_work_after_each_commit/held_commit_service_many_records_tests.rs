//! Control that several held records share one live-Git scan.
use super::*;
use super::support_tests::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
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
use std::sync::atomic::AtomicUsize;
use std::time::{
    Duration,
    Instant,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

/// Starts a blocking program named `git` in `repo`.
/// Why:
///  A copy of `/bin/sh` named `git` carries Git's command name and blocks reading a pipe this control keeps open;
///  a copy of `/usr/bin/sleep` named `git` would refuse its unknown program name on Ubuntu 26.04's uutils coreutils.
fn start_git_sleeper(
    root: &Path,
    repo: &Path,
) -> Child {
    let folder: PathBuf = root.join("stand-in-git");
    std::fs::create_dir_all(folder.as_path()).expect("the stand-in's folder");
    let program: PathBuf = folder.join("git");
    std::fs::copy("/bin/sh", program.as_path()).expect("a copy named git");
    let mut attempt: usize = 0;
    let child: Child = loop {
        attempt += 1;
        let mut command: Command = Command::new(program.as_path());
        command
            .args(["-c", "read _"])
            .current_dir(repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        match spawn_owned(&mut command) {
            Ok(started) => break started,
            Err(error)
                if attempt < 20 && error.kind() == std::io::ErrorKind::ExecutableFileBusy =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("the stand-in Git starts: {error}"),
        }
    };
    let pid: u32 = child.id();
    let began: Instant = Instant::now();
    while began.elapsed() < Duration::from_secs(2) {
        if std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .is_ok_and(|comm| return comm.trim() == "git")
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(150));
    return child;
}

fn scans_over_sixty_seconds(
    root: &Path,
    repo: &Path,
    context: &LandContext,
) -> usize {
    let mut sleeper: Child = start_git_sleeper(root, repo);
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let _ = hooks::take_events();
    let first: HeldWait = service.look(
        context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(first.has_waiting);
    let scans_first: usize = hooks::take_events()
        .iter()
        .filter(|event| return event.as_str() == "live-git-writer-scan")
        .count();
    let horizon: Duration = Duration::from_secs(60);
    let mut elapsed: Duration = Duration::ZERO;
    while elapsed < horizon {
        service.grow(true);
        service.pause_due();
        elapsed += service.fallback;
        let _looked: HeldWait = service.look(
            context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
    }
    let scans_later: usize = hooks::take_events()
        .iter()
        .filter(|event| return event.as_str() == "live-git-writer-scan")
        .count();
    let _ = sleeper.kill();
    let _ = wait_within(sleeper, Duration::from_secs(30));
    remove(root);
    return scans_first + scans_later;
}

#[test]
fn three_held_records_share_one_live_git_scan() {
    let (root_one, repo_one, context_one) = world("held-service-scan-one");
    let _one: Held = hold_a_commit(&context_one, repo_one.as_path(), 1, FIRST, HELD_ONE, "one");
    let scans_one: usize =
        scans_over_sixty_seconds(root_one.as_path(), repo_one.as_path(), &context_one);
    let (root_three, repo_three, context_three) = world("held-service-scan-three");
    let _first: Held = hold_a_commit(
        &context_three,
        repo_three.as_path(),
        1,
        FIRST,
        HELD_ONE,
        "one",
    );
    let _second: Held = hold_a_commit(
        &context_three,
        repo_three.as_path(),
        2,
        SECOND,
        HELD_TWO,
        "two",
    );
    let _third: Held = hold_a_commit(
        &context_three,
        repo_three.as_path(),
        3,
        FIRST,
        HELD_ONE,
        "three",
    );
    let scans_three: usize =
        scans_over_sixty_seconds(root_three.as_path(), repo_three.as_path(), &context_three);
    assert_eq!(
        scans_one, 1,
        "one held record scans the process table once over 60 s"
    );
    assert_eq!(
        scans_three, 1,
        "three held records share the one scan over 60 s"
    );
}

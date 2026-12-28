//! Controls for what a long wait costs:
//! a moved clock counts the looks and a holder death lands within the pause.
use super::*;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::{
    HELD_LOCK_POLL_FIRST,
    HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH,
    HELD_LOCK_POLL_LARGEST_WITH_WATCH,
};
use super::support_tests::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_tasks::HeldTasks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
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
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

/// Starts a blocking program named `git` in `repo` and waits until it is older than a lock written now.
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
    assert!(
        std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .is_ok_and(|comm| return comm.trim() == "git"),
        "the stand-in Git carries Git's command name"
    );
    // The lock's change time must be after the stand-in's start resolution.
    std::thread::sleep(Duration::from_millis(150));
    return child;
}

fn end_sleeper(mut child: Child) {
    let _ = child.kill();
    let _ = wait_within(child, Duration::from_secs(30));
}

fn pauses_for(
    horizon: Duration,
    watched: bool,
) -> usize {
    let largest: Duration = if watched {
        HELD_LOCK_POLL_LARGEST_WITH_WATCH
    } else {
        HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH
    };
    let mut fallback: Duration = HELD_LOCK_POLL_FIRST;
    let mut elapsed: Duration = Duration::ZERO;
    let mut looks: usize = 0;
    while elapsed < horizon {
        fallback = fallback.saturating_mul(2).min(largest);
        elapsed += fallback;
        looks += 1;
    }
    return looks;
}

#[test]
fn a_long_wait_counts_only_the_pause_schedule() {
    let (root, repo, context) = world("held-service-long-wait");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(first.has_waiting, "the living Git keeps the lock");
    let _ = hooks::take_events();
    let horizon: Duration = Duration::from_secs(300);
    let mut elapsed: Duration = Duration::ZERO;
    let mut looks: usize = 0;
    while elapsed < horizon {
        service.grow(true);
        service.pause_due();
        elapsed += service.fallback;
        let looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
        assert!(looked.has_waiting);
        assert_eq!(
            started_settlements(),
            0,
            "the same lock with the same holder starts no settlement"
        );
        looks += 1;
    }
    assert_eq!(looks, pauses_for(horizon, true));
    assert_eq!(
        HELD_LOCK_POLL_LARGEST_WITH_WATCH,
        Duration::from_secs(30),
        "a working watch lets the pause grow to thirty seconds"
    );
    assert_eq!(
        HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH,
        Duration::from_secs(2),
        "without a watch two seconds stay"
    );
    assert!(
        pauses_for(horizon, true) < pauses_for(horizon, false),
        "a working watch makes fewer looks over a long wait"
    );
    end_sleeper(sleeper);
    remove(root.as_path());
}

#[test]
fn the_death_of_a_holder_without_removing_its_lock_is_met_within_the_pause() {
    let (root, repo, context) = world("held-service-holder-death");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let (sender, _work_receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let (_queue_sender, mut receiver): (UnboundedSender<Job>, UnboundedReceiver<Job>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let git_dir: PathBuf = repo.join(".git");
    let mut tasks: HeldTasks<'_> = HeldTasks::start(
        &context,
        None,
        Some(git_dir.as_path()),
        &sender,
        &busy,
        &Vec::new(),
    );
    assert!(!subjects(repo.as_path()).contains("held one"));
    end_sleeper(sleeper);
    let began: Instant = Instant::now();
    let mut landed: bool = false;
    while began.elapsed() < Duration::from_secs(2) {
        if let Received::Item(Job::Activity) = tasks.receive(&mut receiver, Duration::from_secs(10))
        {
            tasks.look();
        }
        if subjects(repo.as_path()) == "base\nheld one" {
            landed = true;
            break;
        }
    }
    assert!(landed, "the death of the holder is met within the pause");
    assert!(!lock.exists(), "the dead lock is gone");
    remove(root.as_path());
}

/// What:
///  A Git that ended before the service's first look at the held commit:
///  the lock stands,
///  no process holds it,
///  and the commit lands within the pause.
/// Why:
///  The first look finds no holder then,
///  and the lock file never changes again,
///  so a look that waits for a known holder's death or for a change of the lock would leave the commit held
///  until somebody types a command.
///  It was met in a whole run of the suite on 2026-12-26,
///  where the Git ended between the hold and the first look.
/// In TS you'd write (pseudocode):
/// ```ts
/// hold(); writeLock(); const tasks = HeldTasks.start(); await pauses(tasks); expect(subjects()).toBe('base\nheld one');
/// ```
#[test]
fn a_holder_that_ended_before_the_first_look_is_met_within_the_pause() {
    let (root, repo, context) = world("held-service-holder-gone-first");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let (sender, _work_receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let (_queue_sender, mut receiver): (UnboundedSender<Job>, UnboundedReceiver<Job>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let git_dir: PathBuf = repo.join(".git");
    let mut tasks: HeldTasks<'_> = HeldTasks::start(
        &context,
        None,
        Some(git_dir.as_path()),
        &sender,
        &busy,
        &Vec::new(),
    );
    let began: Instant = Instant::now();
    let mut landed: bool = false;
    while began.elapsed() < Duration::from_secs(10) {
        if let Received::Item(Job::Activity) = tasks.receive(&mut receiver, Duration::from_secs(10))
        {
            tasks.look();
        }
        if subjects(repo.as_path()) == "base\nheld one" {
            landed = true;
            break;
        }
    }
    assert!(landed, "a lock nobody holds is met within the pause");
    assert!(!lock.exists(), "the dead lock is gone");
    remove(root.as_path());
}

/// What:
///  Measures one look at a waiting record while about 2,000 sleeping processes run.
/// Why:
///  The pause cost of a long wait must be known beside its constants;
///  the control is ignored and runs when a measurement asks for it,
///  with `LOOK_COST_LOOKS` the number of looks whose time and CPU it prints.
#[test]
#[ignore = "measurement control, run with LOOK_COST_LOOKS"]
fn look_cost_measurement() {
    let (root, repo, context) = world("held-service-cost");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let mut sleeping: Vec<Child> = Vec::new();
    for _ in 0..2000 {
        let mut command: Command = Command::new("/bin/sleep");
        command
            .arg("120")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Ok(child) = spawn_owned(&mut command) {
            sleeping.push(child);
        }
    }
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(first.has_waiting);
    let looks: usize = std::env::var("LOOK_COST_LOOKS")
        .ok()
        .and_then(|text| return text.parse().ok())
        .unwrap_or(0);
    let _ = hooks::take_events();
    // SAFETY: getrusage reads into a zeroed struct this process owns.
    let mut before: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: the struct is valid for the call.
    let _ = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut before) };
    let began: Instant = Instant::now();
    for _ in 0..looks {
        service.grow(true);
        service.pause_due();
        let looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
        assert!(looked.has_waiting);
    }
    let elapsed: Duration = began.elapsed();
    // SAFETY: the struct is valid for the call.
    let mut after: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: the struct is valid for the call.
    let _ = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut after) };
    let user_us: i64 = (after.ru_utime.tv_sec - before.ru_utime.tv_sec) * 1_000_000
        + (after.ru_utime.tv_usec - before.ru_utime.tv_usec);
    let sys_us: i64 = (after.ru_stime.tv_sec - before.ru_stime.tv_sec) * 1_000_000
        + (after.ru_stime.tv_usec - before.ru_stime.tv_usec);
    println!(
        "LOOK_COST looks={looks} processes={} elapsed_us={} user_us={} sys_us={} settlements={}",
        sleeping.len(),
        elapsed.as_micros(),
        user_us,
        sys_us,
        started_settlements()
    );
    assert_eq!(
        started_settlements(),
        0,
        "the same lock and holder start nothing"
    );
    for child in sleeping {
        end_sleeper(child);
    }
    end_sleeper(sleeper);
    remove(root.as_path());
}

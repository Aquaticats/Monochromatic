//! Controls for what a long wait costs:
//! a moved clock counts the looks and a holder death lands within the pause.
use super::*;
use super::support_tests::*;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_tasks::HeldTasks;
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Starts a sleeping program named `git` in `repo` and waits until it is older than a lock
/// written now.
fn start_git_sleeper(
    root: &Path,
    repo: &Path,
) -> Child {
    let folder: PathBuf = root.join("stand-in-git");
    std::fs::create_dir_all(folder.as_path()).expect("the stand-in's folder");
    let program: PathBuf = folder.join("git");
    std::fs::copy("/bin/sleep", program.as_path()).expect("a copy named git");
    let child: Child = Command::new(program.as_path())
        .arg("300")
        .current_dir(repo)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the stand-in Git starts");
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

fn end_sleeper(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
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
    let mut sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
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
    end_sleeper(&mut sleeper);
    remove(root.as_path());
}

#[test]
fn the_death_of_a_holder_without_removing_its_lock_is_met_within_the_pause() {
    let (root, repo, context) = world("held-service-holder-death");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let mut sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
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
    end_sleeper(&mut sleeper);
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
    let mut sleeper: Child = start_git_sleeper(root.as_path(), repo.as_path());
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock");
    let mut sleeping: Vec<Child> = Vec::new();
    for _ in 0..2000 {
        if let Ok(child) = Command::new("/bin/sleep")
            .arg("120")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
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
    for child in &mut sleeping {
        let _ = child.kill();
        let _ = child.wait();
    }
    end_sleeper(&mut sleeper);
    remove(root.as_path());
}

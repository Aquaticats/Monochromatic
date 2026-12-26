//! Unit tests of the one lock on a scope's launchers and links,
//! and of the lock a read-merge-write of the record of postinstall links takes:
//! the shipped wait,
//! the refusal that names the holder,
//! the wait that ends when the holder lets go,
//! the record a holder leaves,
//! and two runs that each add a link and lose neither addition.

use std::fs;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

use super::an_exclusive_lock::{
    AnExclusiveLock,
    THE_WAIT_FOR_THE_LOCK,
    take_the_links_and_launchers,
    take_the_record_of_postinstall_links,
};
use super::cargo_installs::current_link;
use super::fakes::{
    Rig,
    write_executable,
};
use super::model::{
    LockedTool,
    Postinstall,
    PostinstallLink,
};
use super::postinstall_links::{
    a_control_holds_the_record_between_its_read_and_its_write::holding_the_next_record,
    sync_postinstall_links,
};

/// The sample lock's tool that declares a postinstall link.
const LINKED: &str = "cargo:monochromatic-chromapm";

/// The program the link points at.
const PROGRAM: &str = "chromapm";

/// How long a control holds a lock before it lets go,
/// which is far below the shipped wait and far above the pause between two attempts.
const A_MOMENT: Duration = Duration::from_millis(200);

#[test]
fn the_shipped_wait_is_the_owners_ten_seconds() {
    assert_eq!(
        THE_WAIT_FOR_THE_LOCK,
        Duration::from_secs(10),
        "the owner's answer of 2026-11-15 is ten seconds, then refuse"
    );
}

#[test]
fn a_lock_held_by_another_run_is_refused_after_the_wait_and_the_refusal_names_the_holder() {
    let rig = Rig::new();
    let holder: AnExclusiveLock = take_the_links_and_launchers(&rig.scope, "a control")
        .expect("the control takes the lock the way another run does");
    // A second clock sleeps through the same wait beside this one:
    // a computer that stands still for some seconds makes both late,
    // and only a wait that goes on past the bound makes this one later than that one.
    let clock_beside_it: std::thread::JoinHandle<Duration> = std::thread::spawn(|| {
        let begun: Instant = Instant::now();
        std::thread::sleep(THE_WAIT_FOR_THE_LOCK);
        return begun.elapsed();
    });
    let started: Instant = Instant::now();
    let refusal = take_the_links_and_launchers(&rig.scope, "a second run");
    let waited: Duration = started.elapsed();
    let slept_beside_it: Duration = clock_beside_it.join().expect("the clock beside it ends");
    assert!(
        waited >= THE_WAIT_FOR_THE_LOCK,
        "the wait is the shipped ten seconds, and this one was {waited:?}"
    );
    assert!(
        waited < slept_beside_it + Duration::from_secs(5),
        "the wait ends at the bound, and this one was {waited:?} while a sleep of the same length took {slept_beside_it:?}"
    );
    let Err(error) = refusal else {
        panic!("a lock another run holds is never taken");
    };
    drop(holder);
    let said: String = error.text();
    assert!(
        said.contains(&format!("pid {}", std::process::id())) && said.contains("a control"),
        "the refusal names the holder and the work it is doing, and this one said: {said}"
    );
}

#[test]
fn a_lock_is_taken_once_the_holder_lets_go() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.launcher_dir).expect("make the launcher folder");
    let path: PathBuf = super::an_exclusive_lock::lock_path(&rig.scope);
    let other: fs::File = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .expect("open the lock file");
    other.lock().expect("hold the lock for a moment");
    let holder = std::thread::spawn(move || {
        std::thread::sleep(A_MOMENT);
        other.unlock().expect("let the lock go");
        return other;
    });
    let started: Instant = Instant::now();
    let taken: AnExclusiveLock = take_the_links_and_launchers(&rig.scope, "a control")
        .expect("the lock is free a moment later");
    let waited: Duration = started.elapsed();
    drop(taken);
    holder.join().expect("the holder finished");
    assert!(
        waited >= A_MOMENT,
        "the wait lasts until the holder lets go, and this one was {waited:?}"
    );
    assert!(
        waited < THE_WAIT_FOR_THE_LOCK,
        "and it ends well before the bound: {waited:?}"
    );
}

#[test]
fn the_record_a_holder_leaves_is_emptied_when_the_lock_is_released() {
    let rig = Rig::new();
    let file: PathBuf = rig.scope.launcher_dir.join(".postinstall-links.json");
    let path: PathBuf = super::an_exclusive_lock::lock_path_beside(&file);
    let held: AnExclusiveLock = take_the_record_of_postinstall_links(&file, "a control")
        .expect("the record's lock is free");
    let record: String = fs::read_to_string(&path).expect("the holder wrote its record");
    assert!(
        record.contains(&format!("pid {}", std::process::id())),
        "the record names the run that holds the lock: {record}"
    );
    drop(held);
    let after: String = fs::read_to_string(&path).expect("the lock file is still there");
    assert_eq!(after, "", "the record of a finished run is not left behind");
}

/// A rig whose linked tool has its program installed,
/// which is what makes a postinstall link possible at all.
fn rig_with_program() -> Rig {
    let rig = Rig::new();
    write_executable(
        &current_link(&rig.scope.toolchain_root, "monochromatic-chromapm")
            .join("bin")
            .join(PROGRAM),
    );
    return rig;
}

/// The linked tool of a rig's lock,
/// under the link name `name` and the id `id`.
fn a_linked_tool(
    rig: &Rig,
    id: &str,
    name: &str,
) -> LockedTool {
    let mut tool: LockedTool = rig
        .lock
        .tools
        .iter()
        .find(|tool| {
            return tool.declaration.id == LINKED;
        })
        .expect("the sample lock holds the tool")
        .clone();
    tool.declaration.id = id.to_string();
    let Some(Postinstall::Link(link)) = tool.declaration.options.postinstall.clone() else {
        panic!("the sample tool declares a postinstall link");
    };
    tool.declaration.options.postinstall = Some(Postinstall::Link(PostinstallLink {
        source_bin: link.source_bin,
        link_name: name.to_string(),
        link_dir: link.link_dir,
    }));
    return tool;
}

#[test]
fn the_record_is_locked_between_its_read_and_its_write() {
    let rig = rig_with_program();
    let tool: LockedTool = a_linked_tool(&rig, LINKED, "a-link");
    let record: PathBuf = rig.scope.launcher_dir.join(".postinstall-links.json");
    let lock: PathBuf = super::an_exclusive_lock::lock_path_beside(&record);
    let found = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = std::sync::Arc::clone(&found);
    let hold = holding_the_next_record(Box::new(move || {
        let second: fs::File = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&lock)
            .expect("a second run opens the record's lock file the same way");
        let answer: String = match second.try_lock() {
            Ok(()) => "the lock is free".to_string(),
            Err(std::fs::TryLockError::WouldBlock) => "the lock is held".to_string(),
            Err(std::fs::TryLockError::Error(error)) => format!("the lock answered {error}"),
        };
        seen.lock().expect("the control's own cell").push(answer);
    }));
    let tools: Vec<&LockedTool> = vec![&tool];
    let notices = sync_postinstall_links(&rig.context(), &tools).expect("the pass succeeds");
    drop(hold);
    assert!(
        notices.warnings.is_empty(),
        "the control's pass says nothing it did not do: {notices:?}"
    );
    let answers = found.lock().expect("the control's own cell").clone();
    assert_eq!(
        answers.len(),
        1,
        "the control stood in the instant once: {answers:?}"
    );
    assert_eq!(
        answers[0], "the lock is held",
        "a second run that read the record in this instant would read one this run is still changing"
    );
}

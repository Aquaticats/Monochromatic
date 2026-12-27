//! Tests of the wait for a folder that hangs,
//! is away,
//! comes back or is empty

/// Import the module under test.
use super::*;

/// Give a fresh folder path under the test scratch.
fn scratch(label: &str) -> PathBuf {
    let root: PathBuf = crate::test_scratch::scratch_root().join(format!(
        "mp_wait_{label}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder is created");
    return root;
}

/// Poll until the waiter tells something,
/// failing when the wait counts as a hang.
fn next(waiting: &mut Waiting) -> Heard {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        if let Some(heard) = waiting.poll() {
            return heard;
        }
        assert!(Instant::now() < deadline, "the waiter tells something");
        thread::park_timeout(Duration::from_millis(5));
    }
}

#[test]
fn a_folder_that_hangs_is_told_once_and_asked_by_one_look_only() {
    let (release, held) = mpsc::channel::<()>();
    let (asked, asks) = mpsc::channel::<()>();
    let mut waiting = Waiting::start(
        move || {
            let _ = asked.send(());
            let _ = held.recv_timeout(monochromatic_waiting_in_tests::A_HANG);
            return Looked::NothingToOpen;
        },
        Duration::from_millis(10),
        Duration::from_millis(50),
        thread::current(),
    );
    assert_eq!(
        waiting.poll(),
        None,
        "a look that has just begun is not yet worth telling"
    );
    assert_eq!(next(&mut waiting), Heard::NotAnswering);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(waiting.poll(), None, "silence is told once");
    assert_eq!(
        asks.try_iter().count(),
        1,
        "no second look is made while one is out"
    );
    let _ = release.send(());
    assert_eq!(next(&mut waiting), Heard::Answered(Looked::NothingToOpen));
}

#[test]
fn a_folder_that_is_away_is_told_once_and_found_when_it_comes_back() {
    let root = scratch("back").join("Music");
    let looked_at = root.clone();
    let mut waiting = Waiting::start(
        move || return look_at_saved_folder(&looked_at, true),
        Duration::from_millis(10),
        monochromatic_waiting_in_tests::A_HANG,
        thread::current(),
    );
    assert_eq!(next(&mut waiting), Heard::Answered(Looked::Away));
    thread::sleep(Duration::from_millis(60));
    assert_eq!(
        waiting.poll(),
        None,
        "a folder that stays away is told once"
    );
    std::fs::create_dir_all(&root).expect("the folder returns");
    std::fs::write(root.join("a.flac"), b"x").expect("with its file");
    assert_eq!(
        next(&mut waiting),
        Heard::Answered(Looked::Found {
            root,
            select: None
        })
    );
}

#[test]
fn dropping_the_wait_ends_its_looking() {
    let (asked, asks) = mpsc::channel::<()>();
    let waiting = Waiting::start(
        move || {
            let _ = asked.send(());
            return Looked::Away;
        },
        Duration::from_millis(10),
        monochromatic_waiting_in_tests::A_HANG,
        thread::current(),
    );
    asks.recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("a first look");
    drop(waiting);
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    // The closure and its sender go when the thread ends.
    while asks.recv_timeout(Duration::from_millis(50)) != Err(RecvTimeoutError::Disconnected) {
        assert!(Instant::now() < deadline, "the looking thread ends");
    }
}

#[test]
fn an_empty_folder_counts_as_away_only_when_a_place_is_saved_in_it() {
    let root = scratch("empty");
    assert_eq!(look_at_saved_folder(&root, true), Looked::Away);
    assert_eq!(
        look_at_saved_folder(&root, false),
        Looked::Found {
            root: root.clone(),
            select: None
        }
    );
}

#[test]
fn a_folder_the_system_denies_is_denied_and_not_away() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let root = scratch("denied");
    std::fs::create_dir_all(root.join("inner")).expect("a folder below");
    let _locked = crate::drive_answer::tests::Locked::new(&root);
    assert_eq!(look_at_saved_folder(&root, true), Looked::Denied);
    assert_eq!(
        look_at_saved_folder(&root.join("inner"), false),
        Looked::Denied,
        "denied from above"
    );
}

#[test]
fn a_file_where_the_folder_was_counts_as_away() {
    let file = scratch("file").join("Music");
    std::fs::write(&file, b"x").expect("a file stands there");
    assert_eq!(look_at_saved_folder(&file, false), Looked::Away);
}

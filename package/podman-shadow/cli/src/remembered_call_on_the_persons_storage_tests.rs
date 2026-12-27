//! Tests of remembering a call's checkout,
//! including that a checkout remembered within the day asks the manager nothing.

/// Import the owned operating-system text type.
use std::ffi::OsString;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the wall times the one-day rule uses.
use std::time::{
    Duration,
    SystemTime,
};

/// Import the remembering step and its storage facts.
use super::remember_call;
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the manager folders.
use crate::manager_xdg_folders::ManagerXdgFolders;
/// Import the record helpers.
use crate::remembered_checkouts::{
    read_remembered_checkouts,
    record_file_of,
};
/// Import the storage facts type.
use crate::storage_of_the_person::StorageFacts;

/// What:
/// `fn facts_with_home(home: &str) -> StorageFacts` is a call in `home` with the account's usual folders.
/// Why:
/// One argument says whether the storage is the person's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factsWithHome(home: string): StorageFacts
/// ```
fn facts_with_home(home: &str) -> StorageFacts {
    let account_home: PathBuf = PathBuf::from("/home/fixture");
    let home_matches: bool = home == "/home/fixture";
    let account: Option<PathBuf> = if home_matches {
        Some(account_home)
    } else {
        Some(PathBuf::from("/home/fixture"))
    };
    return StorageFacts {
        effective_uid: 1000,
        environment: vec![
            (OsString::from("HOME"), OsString::from(home)),
            (
                OsString::from("XDG_RUNTIME_DIR"),
                OsString::from("/run/user/1000"),
            ),
        ],
        account_home: account,
        in_initial_user_namespace: true,
    };
}

/// What:
/// `fn usual_manager() -> Option<ManagerXdgFolders>` is a manager that names no folder of its own.
/// Why:
/// The usual places are both sides' default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usualManager = (): ManagerXdgFolders => ({});
/// ```
fn usual_manager() -> Option<ManagerXdgFolders> {
    return Some(ManagerXdgFolders::default());
}

/// What:
/// `fn checkout_in(root: &Path, name: &str) -> PathBuf` makes a checkout folder and returns its resolved path.
/// Why:
/// A record names a resolved checkout folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutIn(root: string, name: string): string { mkdirSync(join(root, name, '.git'), { recursive: true }); return realpathSync(join(root, name)); }
/// ```
fn checkout_in(
    root: &Path,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = root.join(name);
    std::fs::create_dir_all(folder.join(".git")).expect("checkout");
    return folder.canonicalize().expect("resolved checkout");
}

#[test]
fn a_checkout_remembered_within_a_day_asks_the_manager_nothing() {
    let root: tempfile::TempDir = scratch();
    let state: PathBuf = root.path().join("state");
    let checkout: PathBuf = checkout_in(root.path(), "checkout");
    let facts: StorageFacts = facts_with_home("/home/fixture");
    let mut first_asks: usize = 0;
    let wrote: bool = remember_call(&state, &checkout, &["run", "alpine"], &facts, &mut |_uid| {
        first_asks += 1;
        return usual_manager();
    })
    .expect("remember the first call");
    assert!(wrote, "the first call was not written");
    assert_eq!(first_asks, 1, "the manager was not asked once");
    let record: PathBuf = record_file_of(&state, &checkout);
    let first_time: SystemTime = std::fs::metadata(&record)
        .expect("record")
        .modified()
        .expect("time");
    let mut second_asks: usize = 0;
    let wrote_again: bool =
        remember_call(&state, &checkout, &["run", "alpine"], &facts, &mut |_uid| {
            second_asks += 1;
            return usual_manager();
        })
        .expect("remember the second call");
    assert!(!wrote_again, "the second call wrote again");
    assert_eq!(
        second_asks, 0,
        "the manager was asked although the checkout was remembered today"
    );
    let second_time: SystemTime = std::fs::metadata(&record)
        .expect("record")
        .modified()
        .expect("time");
    assert_eq!(first_time, second_time, "the record was touched again");
    let records = read_remembered_checkouts(&state).expect("read records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].folder, checkout);
}

#[test]
fn a_checkout_remembered_within_a_day_is_not_asked_even_in_another_home() {
    let root: tempfile::TempDir = scratch();
    let state: PathBuf = root.path().join("state");
    let checkout: PathBuf = checkout_in(root.path(), "checkout");
    remember_call(
        &state,
        &checkout,
        &["run", "alpine"],
        &facts_with_home("/home/fixture"),
        &mut |_uid| return usual_manager(),
    )
    .expect("remember the first call");
    let mut asks: usize = 0;
    let wrote: bool = remember_call(
        &state,
        &checkout,
        &["run", "alpine"],
        &facts_with_home("/home/other"),
        &mut |_uid| {
            asks += 1;
            return usual_manager();
        },
    )
    .expect("the second call");
    assert!(!wrote);
    assert_eq!(
        asks, 0,
        "the manager was asked although the checkout was remembered today"
    );
}

#[test]
fn another_home_writes_nothing_and_asks_no_manager() {
    let root: tempfile::TempDir = scratch();
    let state: PathBuf = root.path().join("state");
    let checkout: PathBuf = checkout_in(root.path(), "checkout");
    let mut asks: usize = 0;
    let wrote: bool = remember_call(
        &state,
        &checkout,
        &["run", "alpine"],
        &facts_with_home("/home/other"),
        &mut |_uid| {
            asks += 1;
            return usual_manager();
        },
    )
    .expect("remember");
    assert!(!wrote);
    assert_eq!(
        asks, 0,
        "a refused storage must not cost a manager question"
    );
    assert!(
        read_remembered_checkouts(&state).expect("read").is_empty(),
        "a record was written for another home"
    );
}

#[test]
fn a_record_older_than_a_day_asks_again_and_is_rewritten() {
    let root: tempfile::TempDir = scratch();
    let state: PathBuf = root.path().join("state");
    let checkout: PathBuf = checkout_in(root.path(), "checkout");
    let facts: StorageFacts = facts_with_home("/home/fixture");
    remember_call(&state, &checkout, &["run", "alpine"], &facts, &mut |_uid| {
        return usual_manager();
    })
    .expect("first");
    let record: PathBuf = record_file_of(&state, &checkout);
    let old: SystemTime = SystemTime::now()
        .checked_sub(Duration::from_secs(2 * 86_400))
        .expect("two days ago");
    let file = std::fs::File::options()
        .write(true)
        .open(&record)
        .expect("record");
    file.set_times(std::fs::FileTimes::new().set_modified(old))
        .expect("old time");
    let mut asks: usize = 0;
    let wrote: bool = remember_call(&state, &checkout, &["run", "alpine"], &facts, &mut |_uid| {
        asks += 1;
        return usual_manager();
    })
    .expect("second");
    assert!(wrote, "a record older than a day is written again");
    assert_eq!(asks, 1, "an old record asks the manager again");
}

#[test]
fn a_manager_that_names_another_xdg_folder_keeps_the_checkout_unremembered() {
    let root: tempfile::TempDir = scratch();
    let state: PathBuf = root.path().join("state");
    let checkout: PathBuf = checkout_in(root.path(), "checkout");
    let mut facts: StorageFacts = facts_with_home("/home/fixture");
    facts.environment.push((
        OsString::from("XDG_STATE_HOME"),
        OsString::from("/home/fixture/state"),
    ));
    let wrote: bool = remember_call(&state, &checkout, &["run", "alpine"], &facts, &mut |_uid| {
        return Some(ManagerXdgFolders::default());
    })
    .expect("remember");
    assert!(!wrote);
    assert!(read_remembered_checkouts(&state).expect("read").is_empty());
}

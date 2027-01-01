//! What:
//! Locks on certificate folders and the removal of old folders.
//! Why:
//! A folder of a live door must stay,
//! and a folder whose door is gone must go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('locks and stale folders of certificates', () => {});
//! ```

/// What:
/// Files and folders.
/// Why:
/// Each test makes a folder base of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The rights of a file or folder as a number.
/// Why:
/// One test makes a folder that nothing can be taken out of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// The types for paths.
/// Why:
/// The base,
/// a folder and a marker have paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Starting a child and waiting for it.
/// Why:
/// A killed holder of a lock shows that the kernel drops the lock with its process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
};

/// What:
/// Lengths of time and moments of the clock.
/// Why:
/// A folder is made old beside the hour the sweep waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The tests must not share a folder base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions and constants under test.
/// Why:
/// The tests lock folders and run the sweep with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CERTIFICATE_FOLDER_NAME_BEGINNING, AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES, lockCertificateFolderForItsDoor, removeOldFoldersNobodyHolds } from './locks_and_stale_folders_of_certificates.ts';
/// ```
use super::{
    AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES,
    CERTIFICATE_FOLDER_NAME_BEGINNING,
    lock_certificate_folder_for_its_door,
    remove_old_folders_nobody_holds,
};

/// What:
/// The marker that tells the holder test it is the child process.
/// Why:
/// The parent starts the same test binary again for the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLDING = 'SECRET_STORE_TEST_HOLDS_A_CERTIFICATE_FOLDER';
/// ```
const HOLDING: &str = "SECRET_STORE_TEST_HOLDS_A_CERTIFICATE_FOLDER";

/// What:
/// The variable that names the marker file of the holder test.
/// Why:
/// The parent waits until the child has taken the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER = 'SECRET_STORE_TEST_LOCK_MARKER';
/// ```
const MARKER: &str = "SECRET_STORE_TEST_LOCK_MARKER";

/// What:
/// A folder named for a container.
/// Why:
/// The sweep looks at folders whose names begin like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderNamed = (base: string, number: number) => join(base, `${CERTIFICATE_FOLDER_NAME_BEGINNING}4294967295-${number}`);
/// ```
fn folder_named(
    base: &Path,
    number: u32,
) -> PathBuf {
    return base.join(format!(
        "{CERTIFICATE_FOLDER_NAME_BEGINNING}4294967295-{number}"
    ));
}

/// What:
/// Sets a folder's modification time before the sweep's hour.
/// Why:
/// The sweep only removes old folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utimesSync } from 'node:fs';
/// ```
fn make_old(folder: &Path) {
    // What:
    // An hour and a second of age.
    // Why:
    // One second past the hour shows that the boundary is passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES + 1000;
    // ```
    let age: Duration = AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES + Duration::from_secs(1);
    // What:
    // The moment that age before now.
    // Why:
    // The folder's modification time is set to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const old = new Date(Date.now() - age);
    // ```
    let old: SystemTime = SystemTime::now()
        .checked_sub(age)
        .expect("the clock is past the start of the computer");
    // What:
    // The open handle of the folder.
    // Why:
    // Its modification time is set through the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(folder, 'r');
    // ```
    let handle: fs::File = fs::File::open(folder).expect("the folder opens");
    handle.set_modified(old).expect("the folder time is set");
}

/// What:
/// The test name the harness lists.
/// Why:
/// `--exact` needs that whole name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTestName = (name: string) => `${modulePathWithoutCrate()}::${name}`;
/// ```
fn the_test_name(name: &str) -> String {
    let module: &str = module_path!();
    let without_crate: &str = match module.split_once("::") {
        Some((_, rest)) => rest,
        None => module,
    };
    return format!("{without_crate}::{name}");
}

/// What:
/// The child process of the holder test.
/// Why:
/// Each path of the parent ends the child,
/// also when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStartedHolder { child: Child; stop() { this.child.kill(); } }
/// ```
struct AStartedHolder {
    /// The child test process.
    child: Child,
}

/// What:
/// Ends the child process and waits for it.
/// Why:
/// No test may leave its child running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AStartedHolder.prototype[Symbol.dispose] = function () { this.child.kill(); this.child.wait(); };
/// ```
impl Drop for AStartedHolder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// Waits for a file to be there within a bound.
/// Why:
/// The child takes its lock before it writes the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFile(path: string, seconds: number): void { ... }
/// ```
fn wait_for_file(
    path: &Path,
    seconds: u64,
) {
    // What:
    // When the wait began.
    // Why:
    // The wait has a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = Date.now();
    // ```
    let started: Instant = Instant::now();
    while !path.exists() {
        assert!(
            started.elapsed() < Duration::from_secs(seconds),
            "the marker did not appear"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// An old folder with no lock and a young folder:
/// the sweep removes the old one and keeps the young one.
#[test]
fn an_old_folder_without_a_lock_is_removed_and_a_young_one_stays() {
    let base: PathBuf = fixture("locks-old-and-young");
    let old: PathBuf = folder_named(&base, 0);
    let young: PathBuf = folder_named(&base, 1);
    fs::create_dir(&old).expect("makes the old folder");
    fs::create_dir(&young).expect("makes the young folder");
    make_old(&old);
    assert_eq!(remove_old_folders_nobody_holds(&base), Vec::<String>::new());
    assert!(!old.exists(), "the old folder goes");
    assert!(young.exists(), "the young folder stays");
}

/// An old folder whose door holds its lock stays,
/// and a second door cannot take the lock.
#[test]
fn an_old_folder_whose_door_holds_the_lock_stays() {
    let base: PathBuf = fixture("locks-held-old");
    let old: PathBuf = folder_named(&base, 0);
    fs::create_dir(&old).expect("makes the old folder");
    make_old(&old);
    let lock: fs::File =
        lock_certificate_folder_for_its_door(&old).expect("the door takes the lock");
    assert!(
        lock_certificate_folder_for_its_door(&old).is_err(),
        "a second door cannot take the same lock"
    );
    assert_eq!(remove_old_folders_nobody_holds(&base), Vec::<String>::new());
    assert!(old.exists(), "the folder of a live door stays");
    drop(lock);
    assert_eq!(remove_old_folders_nobody_holds(&base), Vec::<String>::new());
    assert!(!old.exists(), "the folder goes once no door holds it");
}

/// An old folder whose holding process is killed goes at the next sweep.
#[test]
fn an_old_folder_whose_holder_was_killed_goes_at_the_next_sweep() {
    if let Ok(folder_text) = std::env::var(HOLDING) {
        let folder: PathBuf = PathBuf::from(folder_text);
        let marker: PathBuf = PathBuf::from(std::env::var(MARKER).expect("the marker is given"));
        let _lock: fs::File =
            lock_certificate_folder_for_its_door(&folder).expect("the holder takes the lock");
        fs::write(&marker, b"locked").expect("the marker is written");
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
    let base: PathBuf = fixture("locks-killed-holder");
    let old: PathBuf = folder_named(&base, 0);
    fs::create_dir(&old).expect("makes the old folder");
    make_old(&old);
    let marker: PathBuf = base.join("holder-is-holding");
    let name: String =
        the_test_name("an_old_folder_whose_holder_was_killed_goes_at_the_next_sweep");
    let holder: AStartedHolder = AStartedHolder {
        child: Command::new(std::env::current_exe().expect("the test binary has a path"))
            .args(["--exact", &name, "--nocapture"])
            .env(HOLDING, old.to_str().expect("a UTF-8 folder path"))
            .env(MARKER, marker.to_str().expect("a UTF-8 marker path"))
            .spawn()
            .expect("the holder starts"),
    };
    wait_for_file(&marker, 5);
    assert_eq!(remove_old_folders_nobody_holds(&base), Vec::<String>::new());
    assert!(old.exists(), "the folder stays while the holder lives");
    drop(holder);
    assert_eq!(remove_old_folders_nobody_holds(&base), Vec::<String>::new());
    assert!(!old.exists(), "the folder goes once the holder is killed");
}

/// What:
/// A folder that cannot be removed is named,
/// and the other old folders go all the same.
/// Why:
/// The sweep runs before every new container,
/// and one folder with something odd in it must not keep all of them from starting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(removeOldFoldersNobodyHolds(base)).toHaveLength(1); expect(existsSync(other)).toBe(false);
/// ```
#[test]
fn a_folder_that_cannot_be_removed_keeps_no_other_one() {
    let base: PathBuf = fixture("locks-cannot-be-removed");
    let stuck: PathBuf = folder_named(&base, 1);
    let inside: PathBuf = stuck.join("inside");
    let other: PathBuf = folder_named(&base, 2);
    fs::create_dir_all(&inside).expect("makes a folder in the first one");
    fs::write(inside.join("file"), "text").expect("puts a file into it");
    fs::create_dir(&other).expect("makes the second folder");
    // Nothing can be taken out of a folder that cannot be written to.
    fs::set_permissions(&inside, fs::Permissions::from_mode(0o500)).expect("locks the inner one");
    make_old(&stuck);
    make_old(&other);

    let problems: Vec<String> = remove_old_folders_nobody_holds(&base);

    fs::set_permissions(&inside, fs::Permissions::from_mode(0o700)).expect("unlocks it again");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains(&stuck.display().to_string()),
        "{problems:?}"
    );
    assert!(!other.exists(), "the other old folder goes");
}

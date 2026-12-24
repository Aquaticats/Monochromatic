//! The unit tests of the toolchain choice,
//! ported from `toolchain.unit.test.ts`.

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// The control that a lock nothing can read is refused rather than passed over makes a real read fail,
/// and a mode of `000` is how a file of this account's own is made to deny that read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs'
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::PathBuf;` imports the owned path type (sibling:
/// `&Path`,
/// a borrowed view of one).
/// Why:
/// The repository's lock and the locks these controls write are owned paths a test keeps across calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;

use crate::constants::TOOLCHAIN_LOCK_NAME;
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};
use crate::toolchain::{
    cargo_toolchain,
    pinned_toolchain,
    rust_toolchain_from_lock,
};

/// What:
/// `fn repository_lock() -> PathBuf` is the repository's own toolchain lock.
/// Why:
/// The tests follow the repository's real lock instead of a hand-kept date,
/// and the lock has one name,
/// so this is that file and a checkout that does not hold it is a state these tests must not pass over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryLock = (): string => { const folder = join(crateFolder(), '../../..'); const candidate = join(folder, TOOLCHAIN_LOCK_NAME); if (existsSync(candidate)) return candidate; throw new Error(`no ${TOOLCHAIN_LOCK_NAME} in ${folder}`); };
/// ```
fn repository_lock() -> PathBuf {
    let folder: PathBuf = crate::test_scratch::crate_folder().join("../../..");
    let candidate: PathBuf = folder.join(TOOLCHAIN_LOCK_NAME);
    if candidate.exists() {
        return candidate;
    }
    panic!(
        "the repository holds no {} in {}",
        TOOLCHAIN_LOCK_NAME,
        folder.display()
    );
}

/// The Rust toolchain the repository's own toolchain lock records,
/// read with `serde_json` alone (not the function
/// under test) so the tests follow the lock instead of a hand-kept date.
fn pinned() -> String {
    let lock_path = repository_lock();
    let lock = std::fs::read_to_string(&lock_path)
        .unwrap_or_else(|error| panic!("read {} ({error})", lock_path.display()));
    let parsed: serde_json::Value = serde_json::from_str(&lock)
        .unwrap_or_else(|error| panic!("parse {} ({error})", lock_path.display()));
    let toolchain = parsed
        .pointer("/tools/rust/version")
        .and_then(serde_json::Value::as_str)
        .expect("the lock records a Rust toolchain");
    return toolchain.to_string();
}

fn lock_text() -> String {
    return format!(
        "{{\"tools\":{{\"rust\":{{\"version\":\"{}\"}}}}}}",
        pinned()
    );
}

#[test]
fn the_rust_version_is_read_from_the_tools_table() {
    assert_eq!(rust_toolchain_from_lock(&lock_text()), Ok(pinned()));
}

#[test]
fn a_lock_without_a_rust_entry_pins_nothing() {
    assert_eq!(
        rust_toolchain_from_lock("{\"tools\":{}}"),
        Ok(String::new())
    );
    assert_eq!(rust_toolchain_from_lock("{}"), Ok(String::new()));
}

#[test]
fn text_that_is_not_json_is_an_error() {
    assert!(rust_toolchain_from_lock("{").is_err());
}

#[test]
fn the_repository_pin_wins_over_an_inherited_toolchain_and_says_so() {
    let root = scratch();
    // What: this control pins the repository's own toolchain in the lock's own file, the one the installer writes.
    // Why: the pin must win over the environment, and the warning must name the file a person can open.
    std::fs::write(root.path().join(TOOLCHAIN_LOCK_NAME), lock_text()).expect("write the lock");

    let (toolchain, warning) = cargo_toolchain(root.path(), "1.98.1").expect("choose");

    assert_eq!(toolchain, pinned());
    let said: String = warning.expect("a warning");
    assert!(said.contains("1.98.1"), "{said}");
    assert!(
        said.contains(TOOLCHAIN_LOCK_NAME),
        "the warning names the file it read: {said}"
    );
}

/// What:
/// `a_lock_under_a_name_nothing_writes_pins_nothing` is the control that the lock has one name.
/// Why:
/// The lean pass keeps every toolchain a pin file names and retires the rest,
/// so a file this pass read under a second name would keep a toolchain on the strength of a file no install made,
/// even if its contents would otherwise be valid.
#[test]
fn a_lock_under_a_name_nothing_writes_pins_nothing() {
    const A_NAME_NOTHING_WRITES: &str = "other.lock.json";
    let root = scratch();
    std::fs::write(
        root.path().join(A_NAME_NOTHING_WRITES),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-12-01\"}}}",
    )
    .expect("write the lock under the other name");

    let (toolchain, file) = pinned_toolchain(root.path()).expect("read");

    assert_eq!(toolchain, "", "a file of another name pins no toolchain");
    assert_eq!(file, None);
}

/// What:
/// `a_lock_this_run_cannot_read_is_refused` is the control that an unreadable lock is never passed over.
/// Why:
/// A lock that is there and denies the read may pin any toolchain,
/// and the lean pass retires what nothing pins,
/// so answering "no pin" there would retire the toolchain the file names:
/// the read is refused and the run stops.
#[test]
fn a_lock_this_run_cannot_read_is_refused() {
    let root = scratch();
    let lock: PathBuf = root.path().join(TOOLCHAIN_LOCK_NAME);
    std::fs::write(&lock, lock_text()).expect("write the lock");
    // What: `from_mode(0o000)` is a permission set with no bit for anybody, so a read of the file fails with `EACCES`.
    // Why: a real failing read is the state a person meets, and no failpoint has to stand in for it.
    std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o000)).expect("deny the read");
    // What: whether this account reads the mode-000 lock anyway occupies this control.
    // Why: a run as root does, and the lock is then read instead of refused (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(lock)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if std::fs::read(&lock).is_ok() {
        std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o600))
            .expect("allow the read again");
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so the lock cannot be shown unreadable",
        );
    }

    let refused: String =
        cargo_toolchain(root.path(), "1.98.1").expect_err("a lock that cannot be read is refused");

    assert!(
        refused.contains(TOOLCHAIN_LOCK_NAME),
        "the refusal names the file: {refused}"
    );
    assert!(
        refused.contains(&lock.display().to_string()),
        "the refusal names the path: {refused}"
    );
}

/// What:
/// `a_lock_that_is_not_json_is_refused` is the control of the reading's other refusal.
/// Why:
/// A file of the lock's name holding text that is not the lock's JSON is the state a half-written lock leaves,
/// and it is refused with its path rather than read as a lock that pins nothing.
#[test]
fn a_lock_that_is_not_json_is_refused() {
    let root = scratch();
    let lock: PathBuf = root.path().join(TOOLCHAIN_LOCK_NAME);
    std::fs::write(&lock, "{\"tools\":").expect("write the cut lock");

    let refused: String =
        pinned_toolchain(root.path()).expect_err("a lock that is not JSON is refused");

    assert!(
        refused.contains(&lock.display().to_string()),
        "the refusal names the file: {refused}"
    );
    assert!(
        refused.contains("not readable as JSON"),
        "the refusal says how the file could not be read: {refused}"
    );
}

#[test]
fn a_folder_that_holds_no_lock_pins_nothing() {
    let root = scratch();

    let (toolchain, file) = pinned_toolchain(root.path()).expect("read");

    assert_eq!(toolchain, "");
    assert_eq!(file, None);
}

#[test]
fn an_explicit_toolchain_applies_only_when_nothing_is_pinned() {
    let root = scratch();

    let (toolchain, warning) = cargo_toolchain(root.path(), "1.98.1").expect("choose");
    assert_eq!(toolchain, "1.98.1");
    assert_eq!(warning, None);

    let (empty, empty_warning) = cargo_toolchain(root.path(), "").expect("choose");
    assert_eq!(empty, "");
    assert!(empty_warning.is_some());
}

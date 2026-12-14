//! The unit tests of the toolchain choice,
//! ported from `toolchain.unit.test.ts`.

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// The control that a lock nothing can read is refused rather than passed over makes a real read fail,
/// and a mode of `000`
/// is how a file of this account's own is made to deny that read.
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

use crate::constants::TOOLCHAIN_LOCK_NAMES;
use crate::test_scratch::scratch;
use crate::toolchain::{
    cargo_toolchain,
    pinned_toolchain,
    rust_toolchain_from_lock,
};

/// What:
/// `fn repository_lock() -> PathBuf` is the repository's own toolchain lock under whichever of the lock's two names this checkout
/// holds.
/// Why:
/// The tests follow the repository's real lock instead of a hand-kept date,
/// and the lock is `toolchain.lock.json` until the rename reaches this checkout and `chromapm.lock.json` after it,
/// so a test that named one of them would be red on one side of the rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryLock = (): string => { const folder = join(crateFolder(), '../../..'); for (const name of TOOLCHAIN_LOCK_NAMES) { const candidate = join(folder, name); if (existsSync(candidate)) return candidate; } throw new Error(`no toolchain lock under either name in ${folder}`); };
/// ```
fn repository_lock() -> PathBuf {
    let folder: PathBuf = crate::test_scratch::crate_folder().join("../../..");
    // What: `for name in TOOLCHAIN_LOCK_NAMES` tries the current name and then the name an older install left, as the reader does.
    // Why: the answer is the file this checkout really holds, and no test may name a file the repository does not have.
    for name in TOOLCHAIN_LOCK_NAMES {
        let candidate: PathBuf = folder.join(name);
        if candidate.exists() {
            return candidate;
        }
    }
    panic!(
        "the repository holds a toolchain lock under neither name in {}",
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
    // What: `older` is the lock's name from before the rename, and this control pins the repository's own toolchain under it.
    // Why: a checkout an older install wrote holds only that name, and its pin must still win over the environment.
    let [_, older]: [&str; 2] = TOOLCHAIN_LOCK_NAMES;
    std::fs::write(root.path().join(older), lock_text()).expect("write the lock");

    let (toolchain, warning) = cargo_toolchain(root.path(), "1.98.1").expect("choose");

    assert_eq!(toolchain, pinned());
    let said: String = warning.expect("a warning");
    assert!(said.contains("1.98.1"), "{said}");
    assert!(
        said.contains(older),
        "the warning names the file it read: {said}"
    );
}

/// What:
/// `the_current_lock_name_is_read_when_a_checkout_holds_both` is the control of the order the two names are read in.
/// Why:
/// A checkout that has re-installed holds the current lock beside the older one it replaced,
/// and the ordinary operation has to answer from the current file rather than from the loosened one it left behind.
#[test]
fn the_current_lock_name_is_read_when_a_checkout_holds_both() {
    let root = scratch();
    let [current, older]: [&str; 2] = TOOLCHAIN_LOCK_NAMES;
    // What: the two files name different toolchains, so an answer says which file was read.
    // Why: the same text in both would pass whatever order the reader took.
    std::fs::write(
        root.path().join(current),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-12-01\"}}}",
    )
    .expect("write the current lock");
    std::fs::write(
        root.path().join(older),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-11-30\"}}}",
    )
    .expect("write the older lock");

    let (toolchain, file) = pinned_toolchain(root.path()).expect("choose");
    assert_eq!(toolchain, "nightly-2026-12-01");
    assert_eq!(file, Some(current));

    let (chosen, warning) = cargo_toolchain(root.path(), "1.98.1").expect("choose");
    assert_eq!(chosen, "nightly-2026-12-01");
    let said: String = warning.expect("a warning");
    assert!(
        said.contains(current),
        "the warning names the file it read: {said}"
    );
    assert!(
        !said.contains(older),
        "the warning names only the file it read: {said}"
    );
}

/// What:
/// `a_lock_this_run_cannot_read_is_refused_under_either_name` is the control that neither generation is passed over.
/// Why:
/// A lock that is there and denies the read may pin any toolchain,
/// so answering from the other name would answer from a state this run never saw.
#[test]
fn a_lock_this_run_cannot_read_is_refused_under_either_name() {
    for name in TOOLCHAIN_LOCK_NAMES {
        let root = scratch();
        let lock: PathBuf = root.path().join(name);
        std::fs::write(&lock, lock_text()).expect("write the lock");
        // What: `from_mode(0o000)` is a permission set with no bit for anybody, so a read of the file fails with `EACCES`.
        // Why: a real failing read is the state a person meets, and no failpoint has to stand in for it.
        std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o000))
            .expect("deny the read");

        let refused: String = cargo_toolchain(root.path(), "1.98.1")
            .expect_err("a lock that cannot be read is refused");

        assert!(
            refused.contains(name),
            "the refusal names the file: {refused}"
        );
        assert!(
            refused.contains(&lock.display().to_string()),
            "the refusal names the path: {refused}"
        );
    }
}

/// What:
/// `an_unreadable_current_lock_is_refused_rather_than_answered_from_the_older_one` is the control of the refusal's own order.
/// Why:
/// The read tries the current name first,
/// and a run that met an unreadable current file must say so rather than quietly answer
/// from the older file it could read.
#[test]
fn an_unreadable_current_lock_is_refused_rather_than_answered_from_the_older_one() {
    let root = scratch();
    let [current, older]: [&str; 2] = TOOLCHAIN_LOCK_NAMES;
    let unreadable: PathBuf = root.path().join(current);
    std::fs::write(
        &unreadable,
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-12-01\"}}}",
    )
    .expect("write the current lock");
    std::fs::write(
        root.path().join(older),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-11-30\"}}}",
    )
    .expect("write the older lock");
    std::fs::set_permissions(&unreadable, std::fs::Permissions::from_mode(0o000))
        .expect("deny the read");

    let refused: String = cargo_toolchain(root.path(), "").expect_err("a refusal");

    assert!(
        refused.contains(&unreadable.display().to_string()),
        "the refusal names the current file and not the older one: {refused}"
    );
}

/// What:
/// `a_lock_that_is_not_json_is_refused_under_either_name` is the control of the reading's other refusal.
/// Why:
/// A file of the right name holding text that is not the lock's JSON is the state a half-written lock leaves,
/// and it is refused with its path rather than read as a lock that pins nothing.
#[test]
fn a_lock_that_is_not_json_is_refused_under_either_name() {
    for name in TOOLCHAIN_LOCK_NAMES {
        let root = scratch();
        let lock: PathBuf = root.path().join(name);
        std::fs::write(&lock, "{\"tools\":").expect("write the cut lock");

        let refused: String =
            pinned_toolchain(root.path()).expect_err("a lock that is not JSON is refused");

        assert!(
            refused.contains(&lock.display().to_string()),
            "the refusal names the file {name}: {refused}"
        );
        assert!(
            refused.contains("not readable as JSON"),
            "the refusal says how the file could not be read: {refused}"
        );
    }
}

#[test]
fn a_folder_that_holds_the_lock_under_neither_name_pins_nothing() {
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

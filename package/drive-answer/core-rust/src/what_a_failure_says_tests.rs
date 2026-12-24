//! Tests of what a failure says:
//! made-up failures for the ones no real folder gives on demand,
//! and real folders for the rest.

/// Imports the answers under test.
use super::*;
/// Imports the folder of a test's own.
use crate::test_scratch::Scratch;

/// The numbers Unix gives an input or output error (EIO),
/// a lost connection (ENOTCONN),
/// a time that ran out (ETIMEDOUT) and a stale handle (ESTALE).
#[cfg(unix)]
const SILENT_NUMBERS: [i32; 4] = [libc::EIO, libc::ENOTCONN, libc::ETIMEDOUT, libc::ESTALE];
/// The numbers Windows gives the same failures:
/// `ERROR_IO_DEVICE`,
/// `ERROR_DEVICE_NOT_CONNECTED`,
/// `ERROR_SEM_TIMEOUT` and `ERROR_UNEXP_NET_ERR`.
#[cfg(windows)]
const SILENT_NUMBERS: [i32; 4] = [1117, 1167, 121, 59];
/// The numbers Unix gives a refusal:
/// EPERM,
/// what macOS privacy protection gives,
/// and EACCES,
/// what ordinary rights give.
#[cfg(unix)]
const DENIAL_NUMBERS: &[i32] = &[libc::EPERM, libc::EACCES];
/// The number Windows gives a refusal,
/// `ERROR_ACCESS_DENIED`.
#[cfg(windows)]
const DENIAL_NUMBERS: &[i32] = &[5];

// The failures that say nothing: an input or output error, a lost connection, a time that ran out, a stale handle.
#[test]
fn a_drive_that_fails_gives_no_answer() {
    let tree = Scratch::new("answer-errors");
    tree.write("a");
    for number in SILENT_NUMBERS {
        let error = Error::from_raw_os_error(number);
        assert_eq!(
            what_a_failure_says(&error, &tree.path("sub"), &tree.root),
            Failure::Silent,
            "{error}"
        );
        assert!(
            !failure_means_nothing_there(&error, &tree.path("sub"), &tree.root),
            "{error}"
        );
    }
}

#[test]
fn not_found_is_an_answer_only_below_an_opened_folder_that_answers() {
    let tree = Scratch::new("answer-kinds");
    tree.write("a");
    let below = tree.path("sub");
    for kind in [ErrorKind::NotFound, ErrorKind::NotADirectory] {
        let error = Error::from(kind);
        assert_eq!(
            what_a_failure_says(&error, &below, &tree.root),
            Failure::Gone,
            "{kind:?}"
        );
        assert!(
            failure_means_nothing_there(&error, &below, &tree.root),
            "{kind:?}"
        );
        assert_eq!(
            what_a_failure_says(&error, &tree.root, &tree.root),
            Failure::Silent,
            "opened folder: {kind:?}"
        );
        // The root vanished between the question below it and this one.
        let gone = tree.path("never-made");
        assert_eq!(
            what_a_failure_says(&error, &gone.join("sub"), &gone),
            Failure::Silent,
            "gone root: {kind:?}"
        );
    }
}

#[test]
fn a_refusal_by_rights_or_by_privacy_protection_is_a_denial_wherever_it_happens() {
    let tree = Scratch::new("answer-denial");
    tree.write("a");
    for &number in DENIAL_NUMBERS {
        let error = Error::from_raw_os_error(number);
        for path in [tree.path("sub"), tree.root.clone()] {
            assert_eq!(
                what_a_failure_says(&error, &path, &tree.root),
                Failure::Denied,
                "{error} at {path:?}"
            );
            assert!(
                !failure_means_nothing_there(&error, &path, &tree.root),
                "{error} at {path:?}"
            );
        }
    }
}

// An empty folder is what a mount point looks like after its drive went, so it counts as silent.
#[test]
fn an_opened_folder_answers_only_when_it_lists_an_entry() {
    let tree = Scratch::new("answer-opened");
    assert!(!opened_folder_answers(&tree.root), "empty");
    assert!(!opened_folder_answers(&tree.path("never-made")), "gone");
    tree.write(".hidden/a");
    assert!(
        opened_folder_answers(&tree.root),
        "a hidden entry is an entry"
    );
}

#[test]
fn a_folder_is_told_from_a_file_and_a_failure_is_handed_back() {
    let tree = Scratch::new("answer-is-folder");
    tree.write("sub/a");
    assert!(is_folder(&tree.path("sub")).expect("answered"));
    assert!(!is_folder(&tree.path("sub/a")).expect("answered"));
    let missing = is_folder(&tree.path("never-made")).expect_err("nothing is there");
    assert_eq!(missing.kind(), ErrorKind::NotFound);
}

// Unix only: the refusal is made with permission bits, and root passes it.
#[cfg(unix)]
#[test]
fn a_refused_folder_and_a_refused_file_are_named_as_denied() {
    use std::os::unix::fs::PermissionsExt;
    let tree = Scratch::new("answer-refused");
    tree.write("locked/a");
    tree.write("shut");
    let set_mode = |relative: &str, mode: u32| {
        std::fs::set_permissions(tree.path(relative), std::fs::Permissions::from_mode(mode))
            .expect("mode");
    };
    set_mode("locked", 0o000);
    set_mode("shut", 0o000);
    let passes: bool = std::fs::File::open(tree.path("shut")).is_ok();
    let listing: bool = system_denies_listing(&tree.path("locked"));
    let reading: bool = system_denies_reading(&tree.path("shut"));
    set_mode("locked", 0o700);
    set_mode("shut", 0o600);
    if passes {
        eprintln!("skipped: this account reads anything, as root does");
        return;
    }
    assert!(listing, "the folder is refused");
    assert!(reading, "the file is refused");
}

#[test]
fn what_is_readable_or_not_there_is_not_denied() {
    let tree = Scratch::new("answer-not-refused");
    tree.write("sub/a");
    for folder in [tree.path("sub"), tree.path("never-made")] {
        assert!(!system_denies_listing(&folder), "{folder:?}");
    }
    for read in [tree.path("sub/a"), tree.path("never-made")] {
        assert!(!system_denies_reading(&read), "{read:?}");
    }
}

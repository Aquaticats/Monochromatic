//! What:
//! The controls of the sudo identity transitions:
//! each granted transition asks for every ID of the target identity,
//! and every refused one still restores the caller.
//! Why:
//! An install that stops between identity changes still owes the caller its original identity,
//! and a fake identity check needs no root.

use super::*;

#[cfg(target_os = "linux")]
#[test]
fn a_package_install_launches_as_root_with_every_id() {
    assert_eq!(package_install_user_ids(), (0, 0, 0));
    assert_eq!(package_install_group_ids(), (0, 0, 0));
}

/// What:
/// Record the transitions an install attempts without changing the account running the test.
/// Why:
/// An install that stops between identity changes still owes the caller its original identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const events: string[] = [];
/// try { enter(); install(); } finally { restore(); }
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_refused_second_identity_change_still_restores_the_caller() {
    // RefCell permits each test callback to append to the same local event log.
    let steps = std::cell::RefCell::new(Vec::new());
    let result = with_install_identity(
        || {
            steps.borrow_mut().push("enter");
            return Ok(());
        },
        || {
            steps.borrow_mut().push("refusal");
            return Err("second change refused".to_owned());
        },
        || return steps.borrow_mut().push("restore"),
        || return steps.borrow_mut().push("installer"),
    );
    assert_eq!(result, Err("second change refused".to_owned()));
    assert_eq!(steps.into_inner(), ["enter", "refusal", "restore"]);
}

/// Each refusal names the affected identity,
/// and simultaneous failures keep both causes.
#[cfg(target_os = "linux")]
#[test]
fn neither_identity_can_be_skipped_when_returning_to_the_caller() {
    // The test passes ordinary return values and changes no process identity.
    use rustix::io::Errno;
    assert_eq!(check_restoration(Ok(()), Ok(())), Ok(()));
    let group = Err(Errno::PERM);
    let user = Err(Errno::INVAL);
    assert_eq!(
        check_restoration(group, Ok(())),
        Err(format!("group: {}", Errno::PERM))
    );
    assert_eq!(
        check_restoration(Ok(()), user),
        Err(format!("user: {}", Errno::INVAL))
    );
    assert_eq!(
        check_restoration(group, user),
        Err(format!("group: {}, user: {}", Errno::PERM, Errno::INVAL))
    );
}

/// A failed first change leaves the original identity intact and never runs the installer.
#[cfg(target_os = "linux")]
#[test]
fn a_refused_first_identity_change_never_runs_an_install() {
    let result = with_install_identity(
        || return Err("first change refused".to_owned()),
        || panic!("second change attempted"),
        || panic!("nothing changed"),
        || panic!("installer ran"),
    );
    assert_eq!(result, Err("first change refused".to_owned()));
}

/// Even when a package manager reports failure,
/// its caller gets the outcome after restoration.
#[cfg(target_os = "linux")]
#[test]
fn restoring_the_caller_precedes_returning_the_package_managers_outcome() {
    // A Cell lets the callbacks inspect a single flag without borrowing it exclusively.
    let restored = std::cell::Cell::new(false);
    let outcome = with_install_identity(
        || return Ok(()),
        || return Ok(()),
        || return restored.set(true),
        || {
            assert!(!restored.get());
            return "package unavailable";
        },
    );
    assert!(restored.get());
    assert_eq!(outcome, Ok("package unavailable"));
}

#[test]
fn a_sudo_caller_is_the_two_decimal_ids_together() {
    assert_eq!(
        parse_sudo_caller(Some("1000"), Some("1001")),
        Some(SudoCaller {
            uid: 1000,
            gid: 1001
        })
    );
    for (uid, gid) in [
        (None, Some("1")),
        (Some("1"), None),
        (Some("1e3"), Some("1")),
        (Some("1"), Some("")),
        (Some("-1"), Some("1")),
        (Some("4294967296"), Some("1")),
    ] {
        assert_eq!(parse_sudo_caller(uid, gid), None, "{uid:?} {gid:?}");
    }
}

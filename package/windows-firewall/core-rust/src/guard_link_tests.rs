//! Tests for `system_root_containing` — the check that replaced `--follow-links`.
//!
//! Junctions are always followed now,
//! so this predicate is the only thing
//! standing between a watch and the operating system's binaries.
//! It has to be
//! narrow enough not to refuse ordinary installs and wide enough to catch the
//! genuinely dangerous target.

use super::*;

#[test]
fn a_link_into_the_windows_directory_is_caught() {
    for p in [
        r"C:\Windows",
        r"C:\Windows\System32",
        r"c:\windows\system32\drivers",
        r"C:\WINDOWS\SysWOW64",
    ] {
        assert!(
            system_root_containing(Path::new(p)).is_some(),
            "{p} should be refused"
        );
    }
}

#[test]
fn a_link_into_a_drive_root_is_caught() {
    for p in [r"C:\", r"D:\", r"\\server\share"] {
        assert!(
            system_root_containing(Path::new(p)).is_some(),
            "{p} should be refused"
        );
    }
}

#[test]
fn ordinary_install_locations_are_not_refused() {
    // The important half. Version-managed toolchains install under AppData, so
    // refusing links into `C:\Users` — which IS a forbidden watch *root* — would
    // break the single most common real case, the one that motivated removing
    // the flag in the first place.
    for p in [
        r"C:\Users\user\AppData\Local\mise\http-tarballs\44e9\claude.exe",
        r"C:\Users\user\scoop\apps\node\current",
        r"C:\ProgramData\chocolatey\lib",
        r"C:\Program Files\Mozilla Firefox",
        r"D:\Games\Steam",
    ] {
        assert_eq!(
            system_root_containing(Path::new(p)),
            None,
            "{p} should be allowed"
        );
    }
}

#[test]
fn a_sibling_of_the_windows_directory_is_not_caught() {
    // Component-wise comparison, not string prefix.
    assert_eq!(
        system_root_containing(Path::new(r"C:\Windows Defender")),
        None
    );
    assert_eq!(system_root_containing(Path::new(r"C:\WindowsApps")), None);
}

#[test]
fn the_forbidden_root_reasons_are_specific_to_each_root() {
    // A shared message would be inaccurate for most of them, and an inaccurate
    // warning is one users learn to ignore.
    let users = judge_root(Path::new(r"C:\Users"));
    let windows = judge_root(Path::new(r"C:\Windows"));

    match (&users, &windows) {
        (RootVerdict::Forbidden(u), RootVerdict::Forbidden(w)) => {
            assert!(
                u.contains("profile"),
                "C:\\Users reason should be about profiles: {u}"
            );
            assert!(
                !u.contains("operating system's own binaries"),
                "C:\\Users does not hold OS binaries: {u}"
            );
            assert!(w.contains("operating system"), "got {w}");
        }
        other => panic!("both should be forbidden, got {other:?}"),
    }
}

#[test]
fn being_inside_the_user_profile_is_not_even_a_warning() {
    // Nearly every application a user installs lives here. Warning about it would
    // be noise on the most common case, which is how warnings get ignored.
    assert_eq!(
        judge_root(Path::new(
            r"C:\Users\user\AppData\Local\mise\installs\claude"
        )),
        RootVerdict::Ok
    );
    assert_eq!(
        judge_root(Path::new(r"C:\Users\user\Downloads")),
        RootVerdict::Ok
    );
}

#[test]
fn being_inside_the_windows_directory_still_warns() {
    assert!(matches!(
        judge_root(Path::new(r"C:\Windows\System32")),
        RootVerdict::Warn(_)
    ));
}

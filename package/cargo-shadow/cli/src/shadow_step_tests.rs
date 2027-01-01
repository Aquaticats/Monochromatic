//! The unit tests of the fallback after a failed install step:
//! `--locked` is added to the user's command,
//! once,
//! before `--`.

use std::ffi::OsString;

use crate::shadow_step::{
    with_locked,
    wrapper_offline,
};

fn arguments(words: &[&str]) -> Vec<OsString> {
    return words.iter().map(OsString::from).collect();
}

#[test]
fn locked_is_added_after_the_command_words() {
    assert_eq!(
        with_locked(&arguments(&["check", "-q"])),
        arguments(&["check", "-q", "--locked"])
    );
}

#[test]
fn locked_goes_before_a_double_dash() {
    assert_eq!(
        with_locked(&arguments(&["run", "--", "--flag"])),
        arguments(&["run", "--locked", "--", "--flag"])
    );
}

#[test]
fn a_user_who_already_asked_for_locked_or_frozen_gets_nothing_added() {
    for option in ["--locked", "--frozen"] {
        let given: Vec<OsString> = arguments(&["check", option]);
        assert_eq!(with_locked(&given), given, "{option}");
    }
}

#[test]
fn a_locked_after_the_double_dash_belongs_to_the_program_and_does_not_count() {
    assert_eq!(
        with_locked(&arguments(&["run", "--", "--locked"])),
        arguments(&["run", "--locked", "--", "--locked"])
    );
}

#[test]
fn the_users_own_offline_option_is_kept_when_locked_is_added() {
    assert_eq!(
        with_locked(&arguments(&["check", "--offline"])),
        arguments(&["check", "--offline", "--locked"])
    );
}

#[test]
fn an_explicit_offline_request_keeps_the_wrappers_own_cargo_calls_offline_in_ci() {
    assert!(
        wrapper_offline(false, false),
        "a local run keeps its update and verification calls offline"
    );
    assert!(
        !wrapper_offline(false, true),
        "a CI run may fetch the index it lacks"
    );
    assert!(
        wrapper_offline(true, true),
        "a CI run whose own command asked offline must not fetch either"
    );
    assert!(wrapper_offline(true, false));
}

/// The owner's rule of 2026-11-03:
/// a local policy refusal that no older release can settle stops the command,
/// an operational failure (and a frozen refusal) still warns and runs it with `--locked`,
/// and everything else runs it as typed.
#[test]
fn a_refusal_stops_the_command_and_a_failure_runs_it_locked() {
    use crate::install_step::StepOutcome;
    use crate::shadow_step::{
        Preflight,
        preflight_of,
    };

    // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
    // Why:      Absence is a value the caller must check; there is no `null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Some(value) is  value
    // // None        is  undefined
    // ```
    // What:     `.to_string()` (also `.to_owned()`, `String::from`) copies borrowed or displayable text into a new owned `String` (sibling: `&str`, a borrowed view that owns nothing).
    // Why:      A struct field or a returned value must own its text because it may outlive the place the text came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // String(value)  // JS strings are always owned values
    // ```
    // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
    // Why:      Text building and printing are written as one call instead of string concatenation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `..${x}..`   // template literal
    // console.error(text);   // eprintln!
    // [a, b]            // vec![a, b]
    // ```
    assert_eq!(
        preflight_of(StepOutcome::Refused("dep@1.0.1 refused".to_string()), true),
        Some(Preflight::Refused("dep@1.0.1 refused".to_string()))
    );
    // `Some`: the present or the absent value of an `Option`.
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        preflight_of(StepOutcome::Failed("no network".to_string()), true),
        Some(Preflight::Failed("no network".to_string()))
    );
    // `None`: the present or the absent value of an `Option`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(preflight_of(StepOutcome::Passed, true), None);
    // `None`: the present or the absent value of an `Option`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(preflight_of(StepOutcome::FastPath, true), None);
}

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::journal_replace::{
    Seams,
    no_hook,
};
use crate::shadow_step_manifest_change::{
    Snapshot,
    read_snapshot,
    restore_snapshot,
};
use crate::test_scratch::scratch;

fn kept_dir(root: &Path) -> std::path::PathBuf {
    return root.join("kept");
}

#[test]
fn a_manifest_edited_during_the_check_is_left_as_the_person_wrote_it() {
    let root = scratch();
    let path = root.path().join("Cargo.toml");
    fs::write(&path, "old = 1\n").expect("old manifest");
    let before: Snapshot = read_snapshot(&path);
    fs::write(&path, "cargo = 1\n").expect("what cargo wrote");
    let after: Snapshot = read_snapshot(&path);
    fs::write(&path, "edited = 1\n").expect("the person's edit during the check");

    let restored: bool = restore_snapshot(
        &path,
        &before,
        &after,
        false,
        &kept_dir(root.path()),
        ".manifest.displaced",
        None,
    )
    .expect("restore runs");

    assert!(!restored, "a manifest edited during the check was put back");
    assert_eq!(
        fs::read_to_string(&path).expect("read"),
        "edited = 1\n",
        "the person's edit was lost"
    );
}

#[test]
fn an_unreadable_file_is_not_absent_and_a_manifest_is_never_deleted() {
    let root = scratch();
    let directory = root.path().join("Cargo.toml");
    fs::create_dir(&directory).expect("folder in the manifest's place");
    let directory_state: Snapshot = read_snapshot(&directory);
    assert!(
        matches!(directory_state, Snapshot::Unreadable),
        "a folder in the manifest's place was read as {directory_state:?}"
    );
    let restored: bool = restore_snapshot(
        &directory,
        &Snapshot::Unreadable,
        &Snapshot::Present("cargo = 1\n".to_string()),
        false,
        &kept_dir(root.path()),
        ".manifest.displaced",
        None,
    )
    .expect("restore runs");
    assert!(!restored, "an unreadable manifest was put back");
    assert!(directory.is_dir(), "an unreadable manifest was deleted");

    let absent_manifest = root.path().join("absent-Cargo.toml");
    fs::write(&absent_manifest, "cargo = 1\n").expect("what cargo wrote");
    let restored_manifest: bool = restore_snapshot(
        &absent_manifest,
        &Snapshot::Absent,
        &Snapshot::Present("cargo = 1\n".to_string()),
        false,
        &kept_dir(root.path()),
        ".manifest.displaced",
        None,
    )
    .expect("restore runs");
    assert!(!restored_manifest, "a manifest absent before was removed");
    assert!(
        absent_manifest.is_file(),
        "a manifest absent before was deleted"
    );

    let absent_lock = root.path().join("Cargo.lock");
    fs::write(&absent_lock, "cargo = 1\n").expect("what cargo wrote");
    let removed: bool = restore_snapshot(
        &absent_lock,
        &Snapshot::Absent,
        &Snapshot::Present("cargo = 1\n".to_string()),
        true,
        &kept_dir(root.path()),
        ".lockfile.displaced",
        None,
    )
    .expect("restore runs");
    assert!(removed, "a lockfile absent before was not removed");
    assert!(
        !absent_lock.exists(),
        "the lockfile written by cargo stayed"
    );
}

#[test]
fn putting_a_file_back_keeps_its_permissions_and_a_failed_swap_leaves_it_whole() {
    let root = scratch();
    let path = root.path().join("Cargo.toml");
    fs::write(&path, "cargo = 1\n").expect("what cargo wrote");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).expect("mode");
    let restored: bool = restore_snapshot(
        &path,
        &Snapshot::Present("old = 1\n".to_string()),
        &Snapshot::Present("cargo = 1\n".to_string()),
        false,
        &kept_dir(root.path()),
        ".manifest.displaced",
        None,
    )
    .expect("restore runs");
    assert!(restored, "the file was not put back");
    assert_eq!(fs::read_to_string(&path).expect("read"), "old = 1\n");
    assert_eq!(
        fs::metadata(&path).expect("meta").permissions().mode() & 0o777,
        0o640,
        "the permissions of the file that stood there were lost"
    );

    let seam_path = root.path().join("seam-Cargo.toml");
    fs::write(&seam_path, "cargo = 1\n").expect("what cargo wrote");
    let fail_swap = |_: &Path, _: &Path| -> std::io::Result<()> {
        return Err(std::io::Error::other("killed before the exchange"));
    };
    let ok_link = |_: &Path, _: &Path| -> std::io::Result<()> { return Ok(()) };
    let ok_sync = |_: &Path| -> std::io::Result<()> { return Ok(()) };
    let seams = Seams {
        between: &no_hook,
        after_exchange: &no_hook,
        swap: &fail_swap,
        link: &ok_link,
        sync_file: &ok_sync,
        sync_dir: &ok_sync,
    };
    let outcome: Result<bool, String> = restore_snapshot(
        &seam_path,
        &Snapshot::Present("old = 1\n".to_string()),
        &Snapshot::Present("cargo = 1\n".to_string()),
        false,
        &kept_dir(root.path()),
        ".manifest.displaced",
        Some(&seams),
    );
    assert!(
        outcome.is_err(),
        "a failed swap was not reported: {outcome:?}"
    );
    assert_eq!(
        fs::read_to_string(&seam_path).expect("read"),
        "cargo = 1\n",
        "a killed swap left a half-written file"
    );
}

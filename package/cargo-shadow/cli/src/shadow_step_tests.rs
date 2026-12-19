//! The unit tests of the fallback after a failed install step:
//! `--locked` is added to the user's command,
//! once,
//! before `--`.

use std::ffi::OsString;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

use crate::constants::{
    CATALOG_MARKER,
    LOCKFILE_NAME,
};
use crate::shadow_step::{
    prepare,
    with_locked,
    wrapper_offline,
};
use crate::stamp::{
    record,
    stamp_file,
};
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
use crate::test_scratch::scratch;

/// The catalog of the ignore-guard fixture:
/// trustLockfile is off,
/// so `prepare` starts no Git for the base choice.
const CATALOG: &str = "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n";
/// The manifest before and after a change that invalidates the stamp.
const MANIFEST_BEFORE: &str = "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[workspace]\n";
const MANIFEST_AFTER: &str = "[package]\nname = \"y\"\nversion = \"0.2.0\"\n\n[workspace]\n";
/// The variable that carries the fixture root from the outer half to the child half.
const FIXTURE_FOLDER_VARIABLE: &str = "CARGO_SHADOW_IGNORE_GUARD_FIXTURE";

/// Counts how many times the stand-in Git was started by appending one line per call.
fn git_calls(log: &Path) -> usize {
    return fs::read_to_string(log).unwrap_or_default().lines().count();
}

/// The child half:
/// asks `prepare` for the fixture crate and checks when it consults the stand-in Git.
fn prepare_guard_checks() {
    let root: PathBuf =
        PathBuf::from(std::env::var(FIXTURE_FOLDER_VARIABLE).expect("the fixture root"));
    let crate_dir: PathBuf = root.join("package/x/y");
    let manifest: PathBuf = crate_dir.join("Cargo.toml");
    let lock: PathBuf = crate_dir.join(LOCKFILE_NAME);
    let log: PathBuf = root.join("git-calls.log");
    let exit_code: PathBuf = root.join("git-exit-code");
    let arguments: Vec<OsString> = vec![
        OsString::from("build"),
        OsString::from("--manifest-path"),
        manifest.clone().into_os_string(),
    ];

    let first = prepare(&arguments).expect("prepare");
    assert!(first.is_some(), "the crate was not seen inside the catalog");
    assert_eq!(
        git_calls(&log),
        1,
        "prepare did not ask Git whether the unstamped crate is ignored"
    );

    record(
        &stamp_file(&root, "package/x/y"),
        &lock,
        std::slice::from_ref(&manifest),
    );
    let second = prepare(&arguments).expect("prepare");
    assert!(
        second.is_some(),
        "the stamped crate was not seen inside the catalog"
    );
    assert_eq!(
        git_calls(&log),
        1,
        "prepare started Git again while the stamp was fresh"
    );

    fs::write(&manifest, MANIFEST_AFTER).expect("rewrite the manifest");
    let third = prepare(&arguments).expect("prepare");
    assert!(
        third.is_some(),
        "the crate stopped being inside the catalog"
    );
    assert_eq!(
        git_calls(&log),
        2,
        "prepare did not ask Git again after a manifest changed the stamp"
    );

    record(
        &stamp_file(&root, "package/x/y"),
        &lock,
        std::slice::from_ref(&manifest),
    );
    fs::write(&lock, "# changed\nversion = 4\n").expect("rewrite the lockfile");
    let fourth = prepare(&arguments).expect("prepare");
    assert!(
        fourth.is_some(),
        "the crate stopped being inside the catalog"
    );
    assert_eq!(
        git_calls(&log),
        3,
        "prepare did not ask Git again after the lockfile changed the stamp"
    );

    fs::write(&exit_code, "0").expect("make the stand-in Git report ignored");
    let fifth = prepare(&arguments).expect("prepare");
    assert!(
        fifth.is_none(),
        "a crate whose directory Git reports ignored was treated as inside the catalog"
    );
    assert_eq!(
        git_calls(&log),
        4,
        "the ignored crate did not reach the Git check"
    );
}

/// The ignore check runs only while the lockfile's stamp is not fresh,
/// and is not trusted when the lockfile or a manifest changes.
/// Why:
/// The check used to start the repository's Git for every cargo command;
/// a fresh stamp keeps that off the fast path,
/// and a changed input must bring it back.
#[test]
fn prepare_asks_git_whether_a_crate_is_ignored_only_while_its_stamp_is_not_fresh() {
    if is_the_child() {
        prepare_guard_checks();
        return;
    }
    let root = scratch();
    fs::write(root.path().join(CATALOG_MARKER), CATALOG).expect("catalog");
    let crate_dir: PathBuf = root.path().join("package/x/y");
    fs::create_dir_all(&crate_dir).expect("crate dir");
    fs::write(crate_dir.join("Cargo.toml"), MANIFEST_BEFORE).expect("manifest");
    fs::write(crate_dir.join(LOCKFILE_NAME), "# satisfied\nversion = 4\n").expect("lock");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(&bin).expect("bin dir");
    let log: PathBuf = root.path().join("git-calls.log");
    let exit_code: PathBuf = root.path().join("git-exit-code");
    fs::write(&exit_code, "1").expect("stand-in Git answers not ignored");
    let git: PathBuf = bin.join("git");
    fs::write(
        &git,
        format!(
            "#!/bin/sh\nprintf 'called\\n' >> '{}'\nexit \"$(cat '{}')\"\n",
            log.display(),
            exit_code.display()
        ),
    )
    .expect("stand-in Git");
    fs::set_permissions(&git, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("executable Git stand-in");
    let cargo: PathBuf = bin.join("cargo");
    fs::write(&cargo, "#!/bin/sh\nexit 0\n").expect("stand-in cargo");
    fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("executable cargo stand-in");
    let path: String = format!("{}:/usr/bin:/bin", bin.display());
    let _heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                FIXTURE_FOLDER_VARIABLE,
                root.path().to_str().expect("utf8 fixture root"),
            ),
        ],
    );
}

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
        "a local run keeps its checks offline"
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
        preflight_of(StepOutcome::Refused("dep@1.0.1 refused".to_string())),
        Some(Preflight::Refused("dep@1.0.1 refused".to_string()))
    );
    // `Some`: the present or the absent value of an `Option`.
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        preflight_of(StepOutcome::Failed("no network".to_string())),
        Some(Preflight::Failed("no network".to_string()))
    );
    // `None`: the present or the absent value of an `Option`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(preflight_of(StepOutcome::Passed), None);
    // `None`: the present or the absent value of an `Option`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(preflight_of(StepOutcome::FastPath), None);
}

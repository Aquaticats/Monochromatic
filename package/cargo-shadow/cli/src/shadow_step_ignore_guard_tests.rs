//! What:
//! The controls of when `prepare` asks Git whether a crate directory is ignored.
//! Why:
//! The ignore question must be asked before any call that can run policy or rewrite lockfiles,
//! and skipped only on the true fast path.
//! These controls drive a stand-in Git and real Git objects in a child process,
//! because `prepare` reads the process environment and starts its child programs from the search path.

use std::ffi::OsString;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Duration;

use monochromatic_dependency_catalog::{
    CatalogDocument,
    parse_catalog,
};

use crate::constants::{
    CATALOG_MARKER,
    LOCKFILE_NAME,
};
use crate::crates::LockSnapshot;
use crate::install_verify::verification_scope;
use crate::shadow_step::prepare;
use crate::shadow_update::run_update_command;
use crate::stamp::{
    record,
    stamp_file,
};
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
use crate::test_scratch::scratch;
use crate::verify::mark_verified;

/// The catalog without a trust base,
/// so the control asks no Git question for the base.
const CATALOG_WITHOUT_BASE: &str =
    "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n";
/// The catalog with a trust base,
/// so a moved base makes the remembered pass stale.
const CATALOG_WITH_BASE: &str =
    "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n";
/// The manifest every fixture crate declares.
const MANIFEST: &str = "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[workspace]\n";
/// The manifest after a same-shape change that makes the stamp stale.
const MANIFEST_AFTER: &str = "[package]\nname = \"y\"\nversion = \"0.2.0\"\n\n[workspace]\n";
/// The satisfied lockfile every fixture records.
const LOCK: &str = "# satisfied\nversion = 4\n";
/// The variable that carries the fixture root from the outer half to the child half.
const FIXTURE_FOLDER_VARIABLE: &str = "CARGO_SHADOW_IGNORE_GUARD_FIXTURE";
/// The variable that carries the first base commit to the child half.
const BASE_ONE_VARIABLE: &str = "CARGO_SHADOW_IGNORE_GUARD_BASE_ONE";
/// The variable that carries the second base commit to the child half.
const BASE_TWO_VARIABLE: &str = "CARGO_SHADOW_IGNORE_GUARD_BASE_TWO";
/// The system Git a control uses to build a throwaway repository's commit objects.
const SYSTEM_GIT: &str = "/usr/bin/git";

/// One fixture world:
/// a catalog repository and the stand-ins its child process finds on `PATH`.
struct GuardWorld {
    /// Holds the scratch folder alive.
    _folder: tempfile::TempDir,
    /// The catalog root.
    root: PathBuf,
    /// The search path folder holding the stand-in programs.
    bin: PathBuf,
    /// The file holding the exit code the stand-in Git returns for `check-ignore`.
    exit_code: PathBuf,
    /// A disposable home folder,
    /// so no user Git configuration changes the base choice.
    home: PathBuf,
}

/// Builds a fixture with a crate at `package/x/y`,
/// a catalog and stand-in `git` and `cargo` programs.
fn make_guard_world(catalog: &str) -> GuardWorld {
    let folder = scratch();
    let root: PathBuf = folder.path().to_path_buf();
    fs::write(root.join(CATALOG_MARKER), catalog).expect("write the catalog");
    let crate_dir: PathBuf = root.join("package/x/y");
    fs::create_dir_all(&crate_dir).expect("make the crate folder");
    fs::write(crate_dir.join("Cargo.toml"), MANIFEST).expect("write the manifest");
    fs::write(crate_dir.join(LOCKFILE_NAME), LOCK).expect("write the lockfile");
    let bin: PathBuf = root.join("bin");
    fs::create_dir_all(&bin).expect("make the stand-in folder");
    let log: PathBuf = root.join("git-calls.log");
    let exit_code: PathBuf = root.join("git-exit-code");
    fs::write(&exit_code, "1").expect("stand-in Git answers not ignored");
    let git: PathBuf = bin.join("git");
    fs::write(
        &git,
        format!(
            "#!/bin/sh\ncase \"$1\" in\n  check-ignore)\n    printf 'check-ignore\\n' >> '{}'\n    exit \"$(cat '{}')\"\n    ;;\n  var)\n    printf '/dev/null\\n'\n    exit 0\n    ;;\n  *)\n    printf 'unexpected git call: %s\\n' \"$*\" >&2\n    exit 128\n    ;;\nesac\n",
            log.display(),
            exit_code.display()
        ),
    )
    .expect("write the stand-in Git");
    fs::set_permissions(&git, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make stand-in Git executable");
    let cargo: PathBuf = bin.join("cargo");
    fs::write(&cargo, "#!/bin/sh\nexit 0\n").expect("write the stand-in cargo");
    fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make stand-in cargo executable");
    let home: PathBuf = root.join("home");
    fs::create_dir_all(&home).expect("make the disposable home");
    return GuardWorld {
        _folder: folder,
        root,
        bin,
        exit_code,
        home,
    };
}

/// Runs the stand-in system Git in a fixture folder and returns its standard output.
fn system_git(
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output = Command::new(SYSTEM_GIT)
        .args([
            "-c",
            "user.name=tester",
            "-c",
            "user.email=tester@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(arguments)
        .current_dir(directory)
        .env(
            "GIT_CONFIG_GLOBAL",
            monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("start the system Git");
    assert!(
        output.status.success(),
        "git {arguments:?} in {} failed: {}",
        directory.display(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Adds two commits to the fixture repository and points `origin/main` at the first.
/// Answers the first and second commit names.
fn two_base_commits(world: &GuardWorld) -> (String, String) {
    system_git(&world.root, &["init", "--quiet"]);
    system_git(
        &world.root,
        &[
            "add",
            "--",
            CATALOG_MARKER,
            "package/x/y/Cargo.toml",
            "package/x/y/Cargo.lock",
        ],
    );
    system_git(&world.root, &["commit", "--quiet", "--message", "base one"]);
    let base_one: String = system_git(&world.root, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    fs::write(world.root.join("a-note"), "second base\n").expect("write the second commit's note");
    system_git(&world.root, &["add", "--", "a-note"]);
    system_git(&world.root, &["commit", "--quiet", "--message", "base two"]);
    let base_two: String = system_git(&world.root, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    system_git(
        &world.root,
        &["update-ref", "refs/remotes/origin/main", &base_one],
    );
    return (base_one, base_two);
}

/// Counts the `check-ignore` calls the stand-in Git logged under a fixture root.
fn git_calls(root: &Path) -> usize {
    return fs::read_to_string(root.join("git-calls.log"))
        .unwrap_or_default()
        .lines()
        .count();
}

/// Runs the child half of a guard control with the fixture's search path and disposable home.
fn run_child(
    world: &GuardWorld,
    extra: &[(&str, &str)],
) -> String {
    let path: String = format!("{}:/usr/bin:/bin", world.bin.display());
    let home: String = world.home.to_string_lossy().to_string();
    let root: String = world.root.to_string_lossy().to_string();
    let mut environment: Vec<(&str, &str)> = vec![
        ("PATH", path.as_str()),
        ("HOME", home.as_str()),
        ("CI", ""),
        ("CARGO_SHADOW_TRUST_BASE", ""),
        (FIXTURE_FOLDER_VARIABLE, root.as_str()),
    ];
    environment.extend_from_slice(extra);
    return the_same_test_in_a_child(Duration::from_secs(180), &environment);
}

/// Reads the fixture root and the absolute manifest path inside it.
fn fixture_paths() -> (PathBuf, PathBuf) {
    let root: PathBuf =
        PathBuf::from(std::env::var(FIXTURE_FOLDER_VARIABLE).expect("the fixture root"));
    let manifest: PathBuf = root.join("package/x/y/Cargo.toml");
    return (root, manifest);
}

/// Writes a fresh stamp for the fixture crate.
fn stamp_only(root: &Path) {
    let crate_dir: PathBuf = root.join("package/x/y");
    let manifest: PathBuf = crate_dir.join("Cargo.toml");
    let lock: PathBuf = crate_dir.join(LOCKFILE_NAME);
    record(
        &stamp_file(root, "package/x/y"),
        &lock,
        std::slice::from_ref(&manifest),
    );
}

/// Writes a fresh stamp and a remembered policy pass for one base.
fn stamp_and_verify(
    root: &Path,
    settings: &monochromatic_dependency_catalog::Settings,
    base: &str,
) {
    stamp_only(root);
    let snapshot: LockSnapshot = LockSnapshot {
        crate_dir: "package/x/y".to_string(),
        source: LOCK.to_string(),
    };
    let scope: String = verification_scope(settings, false, base);
    mark_verified(root, &snapshot, settings, &scope);
}

/// Parses the fixture catalog's settings.
fn settings_of(root: &Path) -> monochromatic_dependency_catalog::Settings {
    let text: String = fs::read_to_string(root.join(CATALOG_MARKER)).expect("read the catalog");
    let document: CatalogDocument = parse_catalog(&text, CATALOG_MARKER).expect("parse catalog");
    return document.settings;
}

/// The child half of the moved-base control.
fn moved_base_child() {
    let (root, manifest) = fixture_paths();
    let base_one: String = std::env::var(BASE_ONE_VARIABLE).expect("base one");
    let base_two: String = std::env::var(BASE_TWO_VARIABLE).expect("base two");
    let settings = settings_of(&root);
    stamp_and_verify(&root, &settings, &base_one);
    let arguments: Vec<OsString> = vec![
        OsString::from("build"),
        OsString::from("--manifest-path"),
        manifest.into_os_string(),
    ];
    let first = prepare(&arguments).expect("prepare");
    let first_prepared = first.expect("the true fast path was treated as outside the catalog");
    assert_eq!(
        first_prepared.trust_base, base_one,
        "the fixture base was not the first commit"
    );
    assert_eq!(
        git_calls(&root),
        0,
        "the true fast path asked Git whether the crate is ignored"
    );

    fs::write(
        root.join(".git/refs/remotes/origin/main"),
        format!("{base_two}\n"),
    )
    .expect("move origin/main");
    fs::write(root.join("git-exit-code"), "0").expect("the crate becomes ignored");
    let second = prepare(&arguments).expect("prepare");
    assert!(
        second.is_none(),
        "a crate that became ignored before a moved-base check was treated as inside the catalog"
    );
    let calls: String = fs::read_to_string(root.join("git-calls.log")).unwrap_or_default();
    assert_eq!(
        calls.lines().count(),
        1,
        "the moved-base call did not ask Git whether the crate is ignored: {calls}"
    );
}

/// The child half of the first-question-fails control.
fn failed_first_check_child() {
    let (root, manifest) = fixture_paths();
    let arguments: Vec<OsString> = vec![
        OsString::from("build"),
        OsString::from("--manifest-path"),
        manifest.into_os_string(),
    ];
    let first = prepare(&arguments).expect("prepare");
    assert!(
        first.is_some(),
        "a failed first Git check treated the crate as ignored"
    );
    assert_eq!(
        git_calls(&root),
        1,
        "the unstamped crate did not ask Git whether it is ignored"
    );

    stamp_only(&root);
    fs::write(root.join("git-exit-code"), "0").expect("the crate becomes ignored");
    let second = prepare(&arguments).expect("prepare");
    assert!(
        second.is_none(),
        "a failed first ignore question pinned the crate as inside the catalog before a policy call"
    );
    let calls: String = fs::read_to_string(root.join("git-calls.log")).unwrap_or_default();
    assert_eq!(
        calls.lines().count(),
        2,
        "the call without a remembered pass did not ask Git again after the first question failed: {calls}"
    );
}

/// The child half of the manifest and lockfile change control.
fn changed_inputs_child() {
    let (root, manifest) = fixture_paths();
    let settings = settings_of(&root);
    stamp_and_verify(&root, &settings, "");
    let arguments: Vec<OsString> = vec![
        OsString::from("build"),
        OsString::from("--manifest-path"),
        manifest.clone().into_os_string(),
    ];
    assert!(prepare(&arguments).expect("prepare").is_some());
    assert_eq!(git_calls(&root), 0, "the true fast path asked Git");

    fs::write(&manifest, MANIFEST_AFTER).expect("rewrite the manifest");
    assert!(prepare(&arguments).expect("prepare").is_some());
    assert_eq!(
        git_calls(&root),
        1,
        "a manifest change did not make the ignore guard run"
    );

    stamp_and_verify(&root, &settings, "");
    assert!(prepare(&arguments).expect("prepare").is_some());
    assert_eq!(
        git_calls(&root),
        1,
        "a fresh stamp after the rewrite did not take the true fast path"
    );

    fs::write(
        root.join("package/x/y").join(LOCKFILE_NAME),
        "# changed\nversion = 4\n",
    )
    .expect("rewrite the lockfile");
    assert!(prepare(&arguments).expect("prepare").is_some());
    assert_eq!(
        git_calls(&root),
        2,
        "a lockfile change did not make the ignore guard run"
    );

    fs::write(root.join("git-exit-code"), "0").expect("the crate is ignored");
    let ignored = prepare(&arguments).expect("prepare");
    assert!(
        ignored.is_none(),
        "an ignored crate with a stale stamp was treated as inside the catalog"
    );
    assert_eq!(
        git_calls(&root),
        3,
        "the stale ignored crate skipped the guard"
    );
}

/// The child half of the update-command control.
fn update_command_child() {
    let (root, manifest) = fixture_paths();
    let settings = settings_of(&root);
    stamp_and_verify(&root, &settings, "");
    fs::write(root.join("git-exit-code"), "0").expect("the crate is ignored");
    let build_arguments: Vec<OsString> = vec![
        OsString::from("build"),
        OsString::from("--manifest-path"),
        manifest.clone().into_os_string(),
    ];
    let build = prepare(&build_arguments).expect("prepare");
    assert!(
        build.is_some(),
        "the true fast path treated the crate as outside the catalog"
    );
    assert_eq!(
        git_calls(&root),
        0,
        "the true fast path asked Git whether the crate is ignored"
    );

    let update_arguments: Vec<OsString> = vec![
        OsString::from("update"),
        OsString::from("--manifest-path"),
        manifest.into_os_string(),
    ];
    let update = run_update_command(&update_arguments);
    assert!(
        update.is_none(),
        "an update command treated an ignored copy as inside the catalog on a fresh stamp"
    );
    let calls: String = fs::read_to_string(root.join("git-calls.log")).unwrap_or_default();
    assert_eq!(
        calls.lines().count(),
        1,
        "the update command did not ask Git whether the crate is ignored: {calls}"
    );
}

/// A manifest or lockfile change runs the ignore guard again,
/// and an ignored copy with a stale stamp is left to cargo.
#[test]
fn a_manifest_or_lockfile_change_asks_git_again_and_an_ignored_copy_is_left_to_cargo() {
    if is_the_child() {
        changed_inputs_child();
        return;
    }
    let world = make_guard_world(CATALOG_WITHOUT_BASE);
    let _heard: String = run_child(&world, &[]);
}

/// A crate that becomes ignored after its stamp is asked about again when the base moves.
#[test]
fn a_crate_that_becomes_ignored_after_its_stamp_is_asked_again_when_the_base_moves() {
    if is_the_child() {
        moved_base_child();
        return;
    }
    let world = make_guard_world(CATALOG_WITH_BASE);
    let (base_one, base_two) = two_base_commits(&world);
    let _heard: String = run_child(
        &world,
        &[
            (BASE_ONE_VARIABLE, base_one.as_str()),
            (BASE_TWO_VARIABLE, base_two.as_str()),
        ],
    );
}

/// A failed first `git check-ignore` is not pinned before a call that lacks a remembered pass.
#[test]
fn a_failed_first_git_check_ignore_is_not_pinned_before_a_policy_call() {
    if is_the_child() {
        failed_first_check_child();
        return;
    }
    let world = make_guard_world(CATALOG_WITHOUT_BASE);
    fs::write(&world.exit_code, "128").expect("the stand-in Git fails its first answer");
    let _heard: String = run_child(&world, &[]);
}

/// `cargo update` asks Git whether the crate is ignored even when a build would take the true fast path.
#[test]
fn cargo_update_asks_git_whether_the_crate_is_ignored_on_a_fresh_stamp() {
    if is_the_child() {
        update_command_child();
        return;
    }
    let world = make_guard_world(CATALOG_WITHOUT_BASE);
    let _heard: String = run_child(&world, &[]);
}

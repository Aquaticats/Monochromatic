//! Real invocations of the built Rust `mvm` for `scan-a-branch`,
//! with no Node on PATH.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan-a-branch.test.ts: run mvm scan-a-branch with a trap node and throwaway Git repositories.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, symlinks and executable permissions use Unix calls.
// In TS: `if (process.platform === 'win32') process.exit(0);`
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that build the trap and the throwaway repository.
use std::fs;
/// Import `PermissionsExt` to make the trap script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the symlink call that offers `git` beside the trap `node`.
use std::os::unix::fs::symlink;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts the built program and Git.
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The exit status a handed-over call would end with through the trap Node.
const TRAP_EXIT_STATUS: i32 = 77;

/// One disposable folder with a trap `node`,
/// a linked `git` and a marker path.
struct Trap {
    /// The folder kept alive while the test runs.
    _root: TempDir,
    /// The file the trap `node` writes when started.
    marker: PathBuf,
    /// The folder holding the trap `node` and the linked `git`.
    bin: PathBuf,
}

/// Find the `git` program on the inherited PATH.
fn git_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find git");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate = folder.join("git");
        if candidate.is_file() {
            return candidate;
        }
    }
    panic!("no git on PATH");
}

/// Make one disposable folder with a trap `node` and a linked `git`.
fn make_trap() -> Trap {
    let root = Builder::new()
        .prefix("mvm-scan-a-branch-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the trap folder must be creatable");
    let bin = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let marker = root.path().join("node-started");
    let script = bin.join("node");
    fs::write(script.as_path(), "#!/bin/sh\n: > \"$MARKER\"\nexit 77\n")
        .expect("the trap script must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap script must be executable");
    symlink(git_on_path().as_path(), bin.join("git").as_path())
        .expect("git must be linkable into the trap folder");
    return Trap {
        _root: root,
        marker,
        bin,
    };
}

/// Run the built program with only the trap folder on PATH.
fn run_mvm(
    trap: &Trap,
    args: &[&str],
    cwd: &Path,
) -> Output {
    let mut command = Command::new(BIN);
    command.args(args);
    command.current_dir(cwd);
    command.env_clear();
    command.env("PATH", trap.bin.as_os_str());
    command.env("MARKER", trap.marker.as_os_str());
    command.env("HOME", trap._root.path().as_os_str());
    return command.output().expect("the built mvm must start");
}

/// Run one Git command in a folder and return its standard output.
fn git_in(
    folder: &Path,
    args: &[&str],
) -> String {
    let output = Command::new(git_on_path())
        .arg("-C")
        .arg(folder)
        .args(args)
        .env_remove("GIT_CONFIG_GLOBAL")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git must start");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// Join parts into one made-up value so this file holds no shape whole.
fn joined(
    parts: &[&str],
    separator: &str,
) -> String {
    return parts.join(separator);
}

/// Make a throwaway repository with a base commit and a second commit.
fn make_repository(
    trap: &Trap,
    with_findings: bool,
) -> TempDir {
    let root = Builder::new()
        .prefix("mvm-scan-repository-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the repository folder must be creatable");
    let folder = root.path();
    git_in(folder, &["init", "--quiet"]);
    git_in(folder, &["config", "user.email", "control@example.invalid"]);
    git_in(folder, &["config", "user.name", "a control"]);
    fs::write(folder.join("base.txt"), "the base of the branch\n")
        .expect("the base file must be writable");
    let kept_label = if with_findings {
        "the label zz-live-one stays in this file\n"
    } else {
        "nothing here names a machine\n"
    };
    fs::create_dir_all(folder.join("doc")).expect("the doc folder must be creatable");
    fs::write(folder.join("doc/kept.txt"), kept_label).expect("the kept file must be writable");
    git_in(folder, &["add", "--", "base.txt", "doc/kept.txt"]);
    git_in(
        folder,
        &[
            "commit",
            "--quiet",
            "--message",
            "the base commit",
            "--",
            "base.txt",
            "doc/kept.txt",
        ],
    );
    if with_findings {
        let address = joined(&["111", "222", "33", "44"], ".");
        let digest_body = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789+/";
        let digest = joined(&["SHA256:", digest_body, "AbCd"], "");
        fs::write(
            folder.join("doc/evidence.txt"),
            format!("the build ran on the rented machine\nand it answered on {address}\nwith the key {digest}\n"),
        )
        .expect("the evidence file must be writable");
        fs::write(
            folder.join("doc/zz-live-one-guest-build.log.txt"),
            "the arm passed\n",
        )
        .expect("the named file must be writable");
        git_in(
            folder,
            &[
                "add",
                "--",
                "doc/evidence.txt",
                "doc/zz-live-one-guest-build.log.txt",
            ],
        );
        git_in(
            folder,
            &[
                "commit",
                "--quiet",
                "--message",
                "the build ran",
                "--",
                "doc/evidence.txt",
                "doc/zz-live-one-guest-build.log.txt",
            ],
        );
    } else {
        fs::write(folder.join("doc/plain.txt"), "a plain line\n")
            .expect("the plain file must be writable");
        git_in(folder, &["add", "--", "doc/plain.txt"]);
        git_in(
            folder,
            &[
                "commit",
                "--quiet",
                "--message",
                "a plain commit",
                "--",
                "doc/plain.txt",
            ],
        );
    }
    let _ = trap;
    return root;
}

/// Write a listing file beside a repository and answer its path.
fn write_listing(root: &TempDir) -> PathBuf {
    let path = root.path().join("listing.txt");
    fs::write(path.as_path(), "# a stand-in listing\nzz-live-one\n")
        .expect("the listing must be writable");
    return path;
}

/// A wrong word is refused by the Rust program with its own status and names no Node.
#[test]
fn refuses_a_wrong_option_with_status_two_without_node() {
    let trap = make_trap();
    let output = run_mvm(&trap, &["scan-a-branch", "--bogus"], trap._root.path());
    assert!(!trap.marker.exists(), "the refusal must not start Node");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let said = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        said.contains("Unknown option '--bogus'"),
        "unexpected refusal: {said}"
    );
}

/// Help is printed without Node.
#[test]
fn answers_help_without_node() {
    let trap = make_trap();
    let output = run_mvm(&trap, &["scan-a-branch", "--help"], trap._root.path());
    assert!(!trap.marker.exists(), "help must not start Node");
    assert_eq!(output.status.code(), Some(0));
    let said = String::from_utf8_lossy(output.stdout.as_slice());
    assert!(said.contains("mvm scan-a-branch: scan what a branch adds"));
    assert!(said.contains("--live-listing"));
}

/// A missing listing is a refusal with status two and names no Node.
#[test]
fn refuses_a_missing_listing_with_status_two_without_node() {
    let trap = make_trap();
    let repo = make_repository(&trap, false);
    let missing = repo.path().join("no-such-listing.txt");
    let output = run_mvm(
        &trap,
        &[
            "scan-a-branch",
            "--base",
            "HEAD~1",
            "--live-listing",
            missing.to_str().expect("the path is UTF-8"),
        ],
        repo.path(),
    );
    assert!(!trap.marker.exists(), "the refusal must not start Node");
    assert_eq!(output.status.code(), Some(2));
    let said = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        said.contains("no listing could be read at"),
        "unexpected refusal: {said}"
    );
}

/// A branch with findings prints their places and classes,
/// masks live labels and starts no Node.
#[test]
fn reports_findings_from_a_handed_listing_without_node() {
    let trap = make_trap();
    let repo = make_repository(&trap, true);
    let listing = write_listing(&repo);
    let output = run_mvm(
        &trap,
        &[
            "scan-a-branch",
            "--base",
            "HEAD~1",
            "--live-listing",
            listing.to_str().expect("the path is UTF-8"),
        ],
        repo.path(),
    );
    assert!(!trap.marker.exists(), "the scan must not start Node");
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let printed = String::from_utf8_lossy(output.stdout.as_slice());
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines.contains(&"doc/evidence.txt:2\taddress"),
        "got: {printed}"
    );
    assert!(lines.contains(&"doc/evidence.txt:3\tkey"), "got: {printed}");
    assert!(
        lines.contains(
            &"doc/[a live machine's label]-guest-build.log.txt\tlive-machine-label\tnew file name"
        ),
        "got: {printed}"
    );
    assert!(
        lines.contains(&"doc/kept.txt:1\tlive-machine-label\tin the tree"),
        "got: {printed}"
    );
    assert!(!printed.contains("zz-live-one"));
    let address = joined(&["111", "222", "33", "44"], ".");
    assert!(!printed.contains(address.as_str()));
    let said = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        said.contains("1 machine alive in the listing it read"),
        "got: {said}"
    );
    assert!(said.contains("branch-scan: 4 added lines"), "got: {said}");
}

/// A clean branch exits zero and prints no finding.
#[test]
fn exits_clean_without_node_when_nothing_is_found() {
    let trap = make_trap();
    let repo = make_repository(&trap, false);
    let listing = write_listing(&repo);
    let output = run_mvm(
        &trap,
        &[
            "scan-a-branch",
            "--base",
            "HEAD~1",
            "--live-listing",
            listing.to_str().expect("the path is UTF-8"),
        ],
        repo.path(),
    );
    assert!(!trap.marker.exists(), "the scan must not start Node");
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    let said = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        said.contains("branch-scan: nothing of a refusing class"),
        "got: {said}"
    );
}

/// A scan that is handed no listing still hands the call over to Node,
/// which asks the provider.
#[test]
fn hands_over_a_scan_with_no_listing_to_node() {
    let trap = make_trap();
    let repo = make_repository(&trap, false);
    let output = run_mvm(&trap, &["scan-a-branch", "--base", "HEAD~1"], repo.path());
    assert!(
        trap.marker.exists(),
        "a scan needing a provider listing must start Node"
    );
    assert_eq!(output.status.code(), Some(TRAP_EXIT_STATUS));
}

/// A Git read that fails shows Git's own words and ends with the refusal status.
#[test]
fn reports_gits_own_words_when_a_read_fails() {
    let trap = make_trap();
    let repo = make_repository(&trap, false);
    let listing = write_listing(&repo);
    let output = run_mvm(
        &trap,
        &[
            "scan-a-branch",
            "--base",
            "no-such-ref",
            "--live-listing",
            listing.to_str().expect("the path is UTF-8"),
        ],
        repo.path(),
    );
    assert!(!trap.marker.exists(), "a failing scan must not start Node");
    assert_eq!(output.status.code(), Some(2));
    let said = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        said.contains("Command exited with status 128: git -C "),
        "got: {said}"
    );
    assert!(said.contains("no-such-ref"), "got: {said}");
    assert!(said.contains("fatal:"), "got: {said}");
}

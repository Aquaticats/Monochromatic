//! What:
//!  Unit checks of the package commands a try adds for changed files.
//! Why:
//!  A changed library package must be formatted and linted with the options GitHub's Rust lint job
//!  uses for it,
//!  and a branch that touches only the wrapper must add no package check.

use crate::remote_try_guest_script::{
    guest_script_of,
    guest_script_with_packages_of,
};
use crate::remote_try_package_checks::{
    PackageCheck,
    package_checks_of,
};
use crate::remote_try_reds::TryStep;
use crate::rented_commit_git_query::PlainGit;
use std::path::{
    Path,
    PathBuf,
};

/// The library package whose change first needs the new check.
const LIBRARY_PACKAGE: &str = "package/fix-packages-after-copying-a-folder/core-rust";
/// The test package whose findings stopped a landing after a green try.
const CONTAINER_TESTS_PACKAGE: &str = "package/git-policy/cli.container-tests";
/// The sidecar a whole try checks with its own loop.
const FUZZ_PACKAGE: &str = "package/git-policy/cli.fuzz";

/// The repository root holding the packages and their `BUILD` files.
fn repository_root() -> String {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    return std::fs::canonicalize(root.as_path())
        .expect("the repository root")
        .to_string_lossy()
        .into_owned();
}

/// Read the plans of the named packages.
fn plans_for(packages: &[&str]) -> Vec<PackageCheck> {
    let root: String = repository_root();
    let owned: Vec<String> = packages
        .iter()
        .map(|package| return String::from(*package))
        .collect();
    return package_checks_of(&PlainGit::new(), root.as_str(), "HEAD", owned.as_slice())
        .expect("the package check plans read");
}

#[test]
fn a_library_package_plan_takes_its_clippy_commands_from_its_build_target() {
    let plans: Vec<PackageCheck> = plans_for(&[LIBRARY_PACKAGE, CONTAINER_TESTS_PACKAGE]);
    assert_eq!(plans.len(), 2, "{plans:?}");
    let library: &PackageCheck = plans
        .iter()
        .find(|plan| return plan.package == LIBRARY_PACKAGE)
        .expect("the library plan");
    assert_eq!(
        library.clippy_commands,
        vec![
            vec![
                String::from("clippy"),
                String::from("--all-targets"),
                String::from("--"),
                String::from("-D"),
                String::from("warnings"),
            ],
            vec![
                String::from("clippy"),
                String::from("--lib"),
                String::from("--features"),
                String::from("test-only-switches"),
                String::from("--"),
                String::from("-D"),
                String::from("warnings"),
            ],
        ],
        "{library:?}"
    );
    let container_tests: &PackageCheck = plans
        .iter()
        .find(|plan| return plan.package == CONTAINER_TESTS_PACKAGE)
        .expect("the container-tests plan");
    assert_eq!(
        container_tests.clippy_commands,
        vec![vec![
            String::from("clippy"),
            String::from("--all-targets"),
            String::from("--locked"),
            String::from("--offline"),
            String::from("--"),
            String::from("-D"),
            String::from("warnings"),
        ]],
        "{container_tests:?}"
    );
}

#[test]
fn a_compile_script_checks_each_changed_package_once_and_names_it() {
    let plans: Vec<PackageCheck> = plans_for(&[LIBRARY_PACKAGE, CONTAINER_TESTS_PACKAGE]);
    let script: String = guest_script_with_packages_of(&TryStep::Compile, plans.as_slice());
    for package in [LIBRARY_PACKAGE, CONTAINER_TESTS_PACKAGE] {
        let format_line: String = format!("echo \"FMT $s {package}\"");
        let clippy_line: String = format!("echo \"CLIPPY $s {package}\"");
        assert_eq!(
            script.matches(format_line.as_str()).count(),
            1,
            "{package} format line in {script}"
        );
        assert_eq!(
            script.matches(clippy_line.as_str()).count(),
            1,
            "{package} clippy line in {script}"
        );
        assert!(
            script.contains(
                format!("cargo fmt --manifest-path {package}/Cargo.toml -- --check").as_str()
            ),
            "{package} format command in {script}"
        );
    }
    assert!(
        script.contains(
            format!("cargo fmt --manifest-path {LIBRARY_PACKAGE}/Cargo.toml -- --check").as_str()
        ),
        "{script}"
    );
    assert!(
        script.contains("cargo clippy --all-targets -- -D warnings"),
        "{script}"
    );
    assert!(
        script.contains("cargo clippy --lib --features test-only-switches -- -D warnings"),
        "{script}"
    );
    assert!(
        script.contains("cargo clippy --all-targets --locked --offline -- -D warnings"),
        "{script}"
    );
}

#[test]
fn a_wrapper_only_try_adds_no_changed_package_check() {
    let script: String = guest_script_of(&TryStep::Compile);
    assert!(!script.contains("changed_checks"), "{script}");
    assert!(
        !script.contains("echo \"FMT $s package/"),
        "the wrapper-only script adds no package format line: {script}"
    );
    assert!(
        !script.contains("echo \"CLIPPY $s package/"),
        "the wrapper-only script adds no package clippy line: {script}"
    );
}

#[test]
fn the_wrapper_clippy_runs_the_github_command_and_the_test_targets_with_switches() {
    let script: String = guest_script_of(&TryStep::Compile);
    assert!(
        script.contains("cargo clippy --locked --offline --all-targets -- -D warnings"),
        "{script}"
    );
    assert!(
        script.contains(
            "cargo clippy --locked --offline --tests --features test-only-switches -- -D warnings"
        ),
        "{script}"
    );
}

#[test]
fn a_whole_try_formats_a_changed_sidecar_but_leaves_its_green_clippy_to_the_sidecar_loop() {
    let plans: Vec<PackageCheck> = plans_for(&[FUZZ_PACKAGE]);
    let script: String = guest_script_with_packages_of(&TryStep::Whole, plans.as_slice());
    assert!(
        script.contains(format!("echo \"FMT $s {FUZZ_PACKAGE}\"").as_str()),
        "{script}"
    );
    assert!(
        !script.contains(format!("echo \"CLIPPY $s {FUZZ_PACKAGE}\"").as_str()),
        "{script}"
    );
}

//! The built program's own command line,
//! under its `lean` subcommand.
//! Only dry runs:
//! a removing pass would judge this computer's own pause processes;
//! whole passes are tested over stand-ins in `src/lean/pass_tests.rs`.

use monochromatic_empty_home as _;

use std::process::{
    Command,
    Output,
};

/// A folder of this test's own under the build folder.
fn folder_of_this_test() -> tempfile::TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("folder");
}

/// The built program with the variables a pass reads pointed into a folder of the test's own and nothing on its
/// search path.
fn run(
    arguments: &[&str],
    folder: &std::path::Path,
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_podman-shadow"))
        .arg("lean")
        .args(arguments)
        .env("PATH", folder)
        .env("XDG_STATE_HOME", folder)
        .current_dir(folder)
        .output()
        .expect("start podman-shadow lean");
}

#[test]
fn help_says_first_what_the_program_removes_and_what_each_exit_status_means() {
    let folder: tempfile::TempDir = folder_of_this_test();
    let output: Output = run(&["--help"], folder.path());
    let text: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        text.starts_with("Removes what Podman leaves behind"),
        "{text}"
    );
    for wanted in [
        "--dry-run",
        "--deadline-minutes",
        "--repository",
        "end-pause-process",
        "Exit status",
    ] {
        assert!(text.contains(wanted), "{wanted}: {text}");
    }
    assert!(
        !text.contains("service-install"),
        "service-install is gone: {text}"
    );
}

#[test]
fn the_removed_service_install_is_refused_with_status_two() {
    let folder: tempfile::TempDir = folder_of_this_test();
    let output: Output = run(&["service-install"], folder.path());
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn version_names_the_program() {
    let folder: tempfile::TempDir = folder_of_this_test();
    let output: Output = run(&["--version"], folder.path());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("podman-shadow-lean {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn a_mistyped_option_is_refused_with_status_two() {
    let folder: tempfile::TempDir = folder_of_this_test();
    let output: Output = run(&["--dry"], folder.path());
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn a_dry_run_on_a_computer_without_podman_says_so_once_and_ends_with_one() {
    let folder: tempfile::TempDir = folder_of_this_test();
    let output: Output = run(&["--dry-run"], folder.path());
    let text: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert_eq!(text.matches("it cannot be used").count(), 1, "{text}");
    assert!(text.starts_with("podman-lean: "), "{text}");
}

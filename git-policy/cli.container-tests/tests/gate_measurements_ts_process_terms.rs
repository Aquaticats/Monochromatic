//! What:
//!  Rust tests named from the terms of `native-gate-container-processes.unit.test.ts`.
//! Why:
//!  Process names and heaviest-first readings must keep every TypeScript term.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::gate_measurements_processes::{
    container_processes,
    process_label_of,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Make one disposable directory under the package target folder.
fn scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

#[test]
fn names_the_test_a_nextest_process_runs_from_the_exact_filter_that_process_was_started_with() {
    let argv: Vec<String> = vec![
        String::from(
            "/work/package/git-policy/cli/target/debug/build/monochromatic-git-policy-cli/85367b807f819bb5/out/git_policy_cli-85367b807f819bb5",
        ),
        String::from("--exact"),
        String::from(
            "reading_what_git_saved_on_disk::reading_git_settings_from_files::typed_configuration_values::tests::an_empty_value_over_every_documented_key_declines_or_equals_git",
        ),
        String::from("--nocapture"),
    ];
    assert_eq!(
        process_label_of(argv.as_slice()),
        Some(String::from(
            "reading_what_git_saved_on_disk::reading_git_settings_from_files::typed_configuration_values::tests::an_empty_value_over_every_documented_key_declines_or_equals_git"
        ))
    );
}

#[test]
fn names_any_other_program_by_its_own_name_and_first_argument_so_a_fixtures_git_is_told_from_a_test()
 {
    let argv: Vec<String> = vec![
        String::from("/usr/bin/git"),
        String::from("diff-tree"),
        String::from("--root"),
        String::from("--no-commit-id"),
    ];
    assert_eq!(
        process_label_of(argv.as_slice()),
        Some(String::from("git diff-tree"))
    );
}

#[test]
fn names_a_program_with_no_argument_by_its_own_name_alone() {
    let argv: Vec<String> = vec![String::from("/usr/bin/cat")];
    assert_eq!(process_label_of(argv.as_slice()), Some(String::from("cat")));
}

#[test]
fn answers_nothing_for_a_process_whose_command_line_is_empty_which_a_zombie_or_a_kernel_thread_is()
{
    assert_eq!(process_label_of(&[]), None);
}

#[test]
fn names_and_charges_the_processes_the_containers_cgroup_lists_heaviest_first() {
    let tree = scratch("processes-this-");
    let scope: PathBuf = tree.path().join("processes.scope");
    fs::create_dir_all(scope.as_path()).expect("scope directory is made");
    let own_pid: u32 = std::process::id();
    fs::write(scope.join("cgroup.procs"), format!("{own_pid}\n")).expect("process list writes");
    let processes = container_processes(scope.as_path(), 1).expect("own process reads");
    assert_eq!(processes.len(), 1);
    assert_eq!(processes[0].pid, u64::from(own_pid));
    assert!(processes[0].rss_bytes > 0);
    assert!(!processes[0].label.is_empty());
}

#[test]
fn narrows_to_the_heaviest_processes_when_the_container_holds_more() {
    let tree = scratch("processes-count-");
    let scope: PathBuf = tree.path().join("processes.scope");
    fs::create_dir_all(scope.as_path()).expect("scope directory is made");
    let own_pid: u32 = std::process::id();
    fs::write(
        scope.join("cgroup.procs"),
        format!("{own_pid}\n999999999\n"),
    )
    .expect("process list writes");
    let processes = container_processes(scope.as_path(), 1).expect("own process reads");
    assert_eq!(processes.len(), 1);
}

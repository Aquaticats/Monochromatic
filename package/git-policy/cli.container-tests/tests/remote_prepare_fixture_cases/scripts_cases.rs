//! Captured script,
//! constant and downloaded-release line case comparisons.

use super::support::fetched_commit_from;
use super::support::field;
use super::support::load_fixture;
use super::support::string_list;
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::*;
use git_policy_cli_container_tests::remote_prepare_downloaded_release_lines::*;
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::{
    GATE_PREPARATION_ALREADY_LINE,
    gate_preparation_script_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    ACCOUNT_WORDS,
    CHECK_END_MARK,
    CHECK_PROGRAM_WORDS,
    CHECK_TASK_PACKAGE_PREFIX,
    GATE_END_MARK,
    GATE_PROGRAM_WORDS,
    LAUNCHER_PATH_NODE_SCRIPT,
    RENTED_GATE_CHECK_TASKS,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
    STAMP_FILTER,
    check_source_name_of,
    line_as_the_account,
};
use git_policy_cli_container_tests::remote_prepare_gate_scripts::{
    checks_script_of,
    gate_script_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_snapshot::GATE_SNAPSHOT_ARCHIVE;
use git_policy_cli_container_tests::remote_prepare_gate_tree_lines::gate_tree_lines_of;
use git_policy_cli_container_tests::remote_prepare_machine_constants::*;
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
use git_policy_cli_container_tests::remote_prepare_pid_control_words::PID_NAMESPACE_CONTROLS;
use git_policy_cli_container_tests::remote_prepare_prepare_script::prepare_script_of;
use git_policy_cli_container_tests::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
use git_policy_cli_container_tests::remote_prepare_snapshot_entries::{
    SIDECAR_CRATE,
    SNAPSHOT_ARCHIVE,
};
use serde_json::Value;

/// Build the pinned releases from one fixture JSON object.
pub fn pins_from_value(value: &Value) -> RentedMachinePins {
    let release_from = |key: &str| -> DownloadedRelease {
        let item = &value[key];
        return DownloadedRelease {
            release: field(item, "release").to_owned(),
            tarball_url: field(item, "tarballUrl").to_owned(),
            tarball_sha256: field(item, "tarballSha256").to_owned(),
        };
    };
    return RentedMachinePins {
        rust: field(value, "rust").to_owned(),
        nextest: field(value, "nextest").to_owned(),
        pnpm: release_from("pnpm"),
        node: release_from("node"),
        lint: release_from("lint"),
        pants: release_from("pants"),
    };
}

#[test]
fn script_constants_and_lines_match_the_committed_fixture() {
    let fixture: Value = load_fixture("scripts.json");
    let constants: &Value = &fixture["constants"];
    let downloaded: &Value = &constants["downloaded"];
    assert_eq!(
        field(downloaded, "RENTED_MACHINE_ACCOUNT"),
        RENTED_MACHINE_ACCOUNT
    );
    assert_eq!(
        field(downloaded, "RENTED_ACCOUNT_HOME"),
        RENTED_ACCOUNT_HOME
    );
    assert_eq!(
        field(downloaded, "RENTED_MACHINE_ROOT"),
        RENTED_MACHINE_ROOT
    );
    assert_eq!(field(downloaded, "RENTED_GIT_RELEASE"), RENTED_GIT_RELEASE);
    assert_eq!(
        field(downloaded, "RENTED_GIT_TARBALL_URL"),
        RENTED_GIT_TARBALL_URL
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_TARBALL_SHA256"),
        RENTED_GIT_TARBALL_SHA256
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_MANPAGES_TARBALL_URL"),
        RENTED_GIT_MANPAGES_TARBALL_URL
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_MANPAGES_TARBALL_SHA256"),
        RENTED_GIT_MANPAGES_TARBALL_SHA256
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_MANPAGES_DIRECTORY"),
        RENTED_GIT_MANPAGES_DIRECTORY
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_LFS_RELEASE"),
        RENTED_GIT_LFS_RELEASE
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_LFS_PREFIX"),
        RENTED_GIT_LFS_PREFIX
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_LFS_TARBALL_URL"),
        RENTED_GIT_LFS_TARBALL_URL
    );
    assert_eq!(
        field(downloaded, "RENTED_GIT_LFS_TARBALL_SHA256"),
        RENTED_GIT_LFS_TARBALL_SHA256
    );
    assert_eq!(field(downloaded, "RENTED_PNPM_PREFIX"), RENTED_PNPM_PREFIX);
    assert_eq!(
        field(downloaded, "RENTED_PANTS_PREFIX"),
        RENTED_PANTS_PREFIX
    );
    assert_eq!(
        field(downloaded, "RENTED_LAUNCHER_PATH"),
        RENTED_LAUNCHER_PATH
    );
    assert_eq!(
        field(downloaded, "RENTED_ENVIRONMENT_LAUNCHER_ENTRY"),
        RENTED_ENVIRONMENT_LAUNCHER_ENTRY
    );
    assert_eq!(
        field(downloaded, "RENTED_OPENSSH_PREFIX"),
        RENTED_OPENSSH_PREFIX
    );
    assert_eq!(
        field(downloaded, "RENTED_OPENSSH_PRIVSEP_PATH"),
        RENTED_OPENSSH_PRIVSEP_PATH
    );
    assert_eq!(
        field(downloaded, "RENTED_OPENSSH_RELEASE"),
        RENTED_OPENSSH_RELEASE
    );
    assert_eq!(
        field(downloaded, "RENTED_OPENSSH_TARBALL_URL"),
        RENTED_OPENSSH_TARBALL_URL
    );
    assert_eq!(
        field(downloaded, "RENTED_OPENSSH_TARBALL_SHA256"),
        RENTED_OPENSSH_TARBALL_SHA256
    );
    let prepare_constants: &Value = &constants["prepare"];
    assert_eq!(
        field(prepare_constants, "RENTED_BTRFS_ROOT"),
        RENTED_BTRFS_ROOT
    );
    assert_eq!(
        field(prepare_constants, "RENTED_BTRFS_IMAGE"),
        RENTED_BTRFS_IMAGE
    );
    assert_eq!(
        field(prepare_constants, "RENTED_BTRFS_IMAGE_SIZE"),
        RENTED_BTRFS_IMAGE_SIZE
    );
    assert_eq!(
        field(prepare_constants, "RENTED_BTRFS_MODULES_ROOT"),
        RENTED_BTRFS_MODULES_ROOT
    );
    assert_eq!(
        field(prepare_constants, "RENTED_KERNEL_SOURCE_SITE"),
        RENTED_KERNEL_SOURCE_SITE
    );
    assert_eq!(
        field(prepare_constants, "RENTED_GIT_PREFIX"),
        RENTED_GIT_PREFIX
    );
    assert_eq!(
        field(prepare_constants, "RUSTUP_INIT_RELEASE"),
        RUSTUP_INIT_RELEASE
    );
    assert_eq!(field(prepare_constants, "RUSTUP_INIT_URL"), RUSTUP_INIT_URL);
    assert_eq!(
        field(prepare_constants, "RUSTUP_INIT_SHA256"),
        RUSTUP_INIT_SHA256
    );
    assert_eq!(
        field(prepare_constants, "NEXTEST_DOWNLOAD_URL"),
        NEXTEST_DOWNLOAD_URL
    );
    assert_eq!(
        field(prepare_constants, "RENTED_NODE_PREFIX"),
        RENTED_NODE_PREFIX
    );
    assert_eq!(
        field(prepare_constants, "RENTED_LINTER_PREFIX"),
        RENTED_LINTER_PREFIX
    );
    assert_eq!(
        field(prepare_constants, "RENTED_PODMAN_RELEASE"),
        RENTED_PODMAN_RELEASE
    );
    assert_eq!(
        field(prepare_constants, "RENTED_PODMAN_TARBALL_URL"),
        RENTED_PODMAN_TARBALL_URL
    );
    assert_eq!(
        field(prepare_constants, "RENTED_PODMAN_TARBALL_SHA256"),
        RENTED_PODMAN_TARBALL_SHA256
    );
    assert_eq!(
        string_list(&prepare_constants["RENTED_MACHINE_PACKAGES"]),
        RENTED_MACHINE_PACKAGES.to_vec()
    );
    assert_eq!(
        field(&constants["gatePrepare"], "GATE_PREPARATION_ALREADY_LINE"),
        GATE_PREPARATION_ALREADY_LINE
    );
    assert_eq!(
        field(&constants["worktreeSnapshot"], "SNAPSHOT_ARCHIVE"),
        SNAPSHOT_ARCHIVE
    );
    assert_eq!(
        field(&constants["worktreeSnapshot"], "sidecarCrate"),
        SIDECAR_CRATE
    );
    assert_eq!(
        field(&constants["gateSnapshot"], "GATE_SNAPSHOT_ARCHIVE"),
        GATE_SNAPSHOT_ARCHIVE
    );
    let gate_script: &Value = &constants["gateScript"];
    assert_eq!(
        string_list(&gate_script["ACCOUNT_WORDS"]),
        ACCOUNT_WORDS.to_vec()
    );
    assert_eq!(
        field(gate_script, "LAUNCHER_PATH_NODE_SCRIPT"),
        LAUNCHER_PATH_NODE_SCRIPT
    );
    assert_eq!(
        string_list(&gate_script["GATE_PROGRAM_WORDS"]),
        GATE_PROGRAM_WORDS.to_vec()
    );
    assert_eq!(field(gate_script, "CHECK_END_MARK"), CHECK_END_MARK);
    assert_eq!(
        string_list(&gate_script["CHECK_PROGRAM_WORDS"]),
        CHECK_PROGRAM_WORDS.to_vec()
    );
    assert_eq!(
        string_list(&gate_script["RENTED_GATE_CHECK_TASKS"]),
        RENTED_GATE_CHECK_TASKS.to_vec()
    );
    assert_eq!(
        field(gate_script, "CHECK_TASK_PACKAGE_PREFIX"),
        CHECK_TASK_PACKAGE_PREFIX
    );
    assert_eq!(field(gate_script, "RENTED_GATE_LOG"), RENTED_GATE_LOG);
    assert_eq!(
        field(gate_script, "RENTED_GATE_CHECKS_LOG"),
        RENTED_GATE_CHECKS_LOG
    );
    assert_eq!(
        field(gate_script, "RENTED_GATE_TIMELINE"),
        RENTED_GATE_TIMELINE
    );
    assert_eq!(
        field(gate_script, "RENTED_GATE_SAMPLES_FILE"),
        RENTED_GATE_SAMPLES_FILE
    );
    assert_eq!(field(gate_script, "GATE_END_MARK"), GATE_END_MARK);
    assert_eq!(field(gate_script, "STAMP_FILTER"), STAMP_FILTER);
    assert_eq!(
        PID_NAMESPACE_CONTROLS.len(),
        constants["pidNamespace"]["PID_NAMESPACE_CONTROLS"]
            .as_array()
            .expect("rows")
            .len()
    );

    let pins: RentedMachinePins = pins_from_value(&fixture["fixturePins"]);
    let lines: &Value = &fixture["downloadedReleaseLines"];
    assert_eq!(
        git_manual_pages_lines_of(),
        string_list(&lines["gitManualPagesLines"])
    );
    assert_eq!(git_lfs_lines_of(), string_list(&lines["gitLfsLines"]));
    assert_eq!(pnpm_lines_of(&pins.pnpm), string_list(&lines["pnpmLines"]));
    assert_eq!(
        pants_lines_of(&pins.pants),
        string_list(&lines["pantsLines"])
    );
    assert_eq!(launcher_lines_of(), string_list(&lines["launcherLines"]));
    assert_eq!(openssh_lines_of(), string_list(&lines["opensshLines"]));
    assert_eq!(prepare_script_of(&pins), field(&fixture, "prepareScript"));
    assert_eq!(
        gate_preparation_script_of(&pins),
        field(&fixture, "gatePreparationScript")
    );
    let lock_pins: RentedMachinePins =
        repository_rented_machine_pins().expect("repository lock is readable");
    assert!(!lock_pins.lint.release.is_empty());
}

#[test]
fn script_function_cases_match_the_committed_fixture() {
    let fixture: Value = load_fixture("scripts.json");
    for case in fixture["lineAsTheAccountCases"]
        .as_array()
        .expect("line cases")
    {
        let line: &str = case["input"].as_str().expect("line input");
        assert_eq!(line_as_the_account(line), field(case, "expected"));
    }
    for case in fixture["checkSourceNameCases"]
        .as_array()
        .expect("name cases")
    {
        assert_eq!(
            check_source_name_of(case["input"].as_str().expect("task input")),
            field(case, "expected")
        );
    }
    for case in fixture["gateTreeCases"].as_array().expect("tree cases") {
        let input: &Value = &case["input"];
        let archive_path: &str = field(input, "archivePath");
        let fetched = fetched_commit_from(input);
        assert_eq!(
            gate_tree_lines_of(archive_path, fetched.as_ref()),
            string_list(&case["expected"]),
            "{}",
            field(case, "name")
        );
    }
    for case in fixture["gateScriptCases"]
        .as_array()
        .expect("gate script cases")
    {
        let input: &Value = &case["input"];
        let archive_path: &str = field(input, "archivePath");
        let deadline: u64 = input["checksDeadlineSeconds"].as_u64().expect("deadline");
        let fetched = fetched_commit_from(input);
        assert_eq!(
            gate_script_of(archive_path, deadline, fetched.as_ref()),
            field(case, "expected"),
            "{}",
            field(case, "name")
        );
    }
    for case in fixture["checksScriptCases"]
        .as_array()
        .expect("checks script cases")
    {
        let input: &Value = &case["input"];
        let archive_path: &str = field(input, "archivePath");
        let deadline: u64 = input["checksDeadlineSeconds"].as_u64().expect("deadline");
        let fetched = fetched_commit_from(input);
        assert_eq!(
            checks_script_of(archive_path, deadline, fetched.as_ref()),
            field(case, "expected"),
            "{}",
            field(case, "name")
        );
    }
}

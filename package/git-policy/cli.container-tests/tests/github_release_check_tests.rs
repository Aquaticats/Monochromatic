//! Tests of the GitHub runner release-check scripts and verdict helpers.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::gate_verdict_check_answer_names::answers_directory_of;
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;
use git_policy_cli_container_tests::github_release_check_checks::{
    CHECKS_TASK_PARTS,
    check_checks_parts,
    checks_tasks_of_part,
};
use git_policy_cli_container_tests::github_release_check_shares::{
    GATE_LOG_FILE_NAME,
    GATE_SHARE_ARTIFACT_PREFIX,
    GATE_TEST_LIST_FILE_NAME,
    check_gate_shares,
};
use git_policy_cli_container_tests::github_release_check_verdict::{
    GithubVerdictInput,
    append_gate_exit_status_to,
    gate_final_status_of,
    prepare_answers_of,
    run_github_verdict,
};
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::GATE_PREPARATION_ALREADY_LINE;
use git_policy_cli_container_tests::remote_prepare_gate_runner_scripts::{
    checks_script_on_a_runner_for_tasks_of,
    checks_script_on_a_runner_of,
    gate_script_on_a_runner_of,
    gate_script_on_a_runner_with_suite_partition_of,
    gate_script_on_a_runner_without_suite_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    check_source_name_of,
};
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
use git_policy_cli_container_tests::remote_prepare_runner_prepare_script::runner_prepare_script_of;
use git_policy_cli_container_tests::remote_verdict_program_bounds::{
    host_pwsh_suite_arguments,
    suite_pwsh_host_of,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::RENTED_GATE_TEST_LIST;
use git_policy_cli_container_tests::suite_test_list::{
    read_suite_test_list,
    suite_test_names_from_nextest_list_json,
    write_suite_test_list,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("github-release-check-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder");
}

fn green_gate_log() -> String {
    return String::from(
        "1798363000 stage suite: 62 s, status 0\n\
         1798363001 PID NAMESPACE CONTROLS RAN: 4 of 4\n\
         1798363002 GATE-PODMAN-SHADOW=/home/ubuntu/.local/bin/podman RESOLVED=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-0.1.0-alpha.4-x86_64-unknown-linux-gnu/podman-shadow VERSION=0.1.0-alpha.4 PODMAN_VERSION=6.2.1\n\
         1798363003 GATE-SHELLS=asked\n\
         1798363003 GATE-SHELL=bash VERSION=GNU bash 5.2\n\
         1798363003 GATE-SHELL=zsh VERSION=zsh 5.9\n\
         1798363003 GATE-SHELL=ksh VERSION=ksh 93u\n\
         1798363003 GATE-SHELL=fish VERSION=fish 3.7\n\
         1798363003 GATE-SHELL=pwsh VERSION=pwsh 7.7.1\n\
         1798363004 Summary [  1.0s] 10 tests run: 10 passed, 0 skipped\n\
         gate-exit-status=0\n",
    );
}

fn checks_log_for(
    commit: &str,
    statuses: &[(&str, &str)],
) -> String {
    let mut text: String = format!("1798363010 CHECKS-COMMIT: {commit}\n");
    for (index, (task, status)) in statuses.iter().enumerate() {
        let name: String = check_source_name_of(task);
        text.push_str(
            format!(
                "{} {CHECK_END_MARK} {name} {status}\n",
                1_796_363_100 + index
            )
            .as_str(),
        );
    }
    return text;
}

#[test]
fn runner_preparation_shares_the_rented_lines_and_links_the_checkout() {
    let pins = repository_rented_machine_pins().expect("pins read");
    let script: String = runner_prepare_script_of(
        &pins,
        "/home/runner/work/repo",
        Some("/home/runner/work/repo/target/gate_program"),
        "runner",
    );
    assert!(!script.contains("useradd"));
    assert!(script.contains("HOME=/home/runner"));
    assert!(!script.contains("chown --recursive runner:runner /home/runner/work/repo"));
    assert!(script.contains("btrfs-progs"));
    assert!(script.contains(&pins.node.tarball_url));
    assert!(script.contains(&pins.pants.tarball_url));
    assert!(script.contains(&pins.pwsh.tarball_url));
    assert!(script.contains(&pins.lint.tarball_url));
    assert!(script.contains("git-2.56.1"));
    assert!(!script.contains("openssh-10.6p2"));
    assert!(script.contains("podman-shadow"));
    assert!(script.contains(GATE_PREPARATION_ALREADY_LINE));
    assert!(script.contains("ln --force --symbolic '/home/runner/work/repo' /home/ubuntu/git-policy-cli-rented/repository"));
    assert!(script.contains(
        "/home/ubuntu/git-policy-cli-rented/ready-built/run_remote_verification_program"
    ));
    assert!(
        script
            .contains("install --directory --owner=runner --group=runner --mode=0755 /home/ubuntu")
    );
    assert!(script.contains("Authorization: Bearer %s"));
    assert!(script.contains("curl --config -"));
    assert!(script.contains("export CONTAINER_LIMIT_DISK_WEIGHT=off"));
    assert!(script.contains("free --mebi"));
    assert!(script.contains("df --human-readable /"));
    assert!(!script.contains("gcloud"));
    assert!(!script.contains("MVM_"));
}

#[test]
fn runner_gate_script_skips_the_fetch_and_keeps_the_stages() {
    let script: String = gate_script_on_a_runner_of(Some("/ready/program"), "runner");
    assert!(script.contains("repository-ready"));
    assert!(script.contains("export CONTAINER_LIMIT_DISK_WEIGHT=off"));
    assert!(script.contains("GATE-PODMAN-SHADOW="));
    assert!(script.contains("GATE-SHELL="));
    assert!(script.contains("GATE-END="));
    assert!(script.contains("/ready/program"));
    assert!(!script.contains("gate-subject.tar.gz"));
    assert!(!script.contains("CHECKS-END:"));
    assert!(!script.contains("gcloud"));
}

#[test]
fn runner_checks_script_runs_every_recorded_check_and_names_the_commit() {
    let script: String = checks_script_on_a_runner_of(900, "deadbeef", "runner");
    for task in RECORDED_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        assert!(
            script.contains(&format!("{CHECK_END_MARK} {name} 0$")),
            "missing {name}"
        );
    }
    assert!(script.contains("CHECKS-COMMIT:"));
    assert!(script.contains("export CONTAINER_LIMIT_DISK_WEIGHT=off"));
    assert!(script.contains("'deadbeef'"));
    assert!(script.contains("exit \"$checks_failed\""));
    assert!(
        script.contains("cargo fetch --locked --manifest-path package/git-policy/cli/Cargo.toml")
    );
    assert!(!script.contains("gate-subject.tar.gz"));
    assert!(!script.contains("gcloud"));
}

#[test]
fn gate_final_status_requires_every_proof_and_stage() {
    let green: String = green_gate_log();
    assert_eq!(gate_final_status_of(green.as_str(), 0), 0);
    assert_eq!(gate_final_status_of(green.as_str(), 1), 1);
    let no_controls: String = green.replace("PID NAMESPACE CONTROLS RAN: 4 of 4\n", "");
    assert_eq!(
        gate_final_status_of(no_controls.as_str(), 0),
        1,
        "missing process controls"
    );
    let no_shadow: String = green
        .lines()
        .filter(|line| return !line.contains("GATE-PODMAN-SHADOW="))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        gate_final_status_of(no_shadow.as_str(), 0),
        1,
        "missing podman proof"
    );
    let no_pwsh: String = green
        .lines()
        .filter(|line| return !line.contains("GATE-SHELL=pwsh"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        gate_final_status_of(no_pwsh.as_str(), 0),
        1,
        "missing shell version"
    );
    let unacknowledged: String =
        format!("{green}1798363005     BTRFS CONTROL NOT RUN: some_control\n");
    assert_eq!(
        gate_final_status_of(unacknowledged.as_str(), 0),
        1,
        "Btrfs skip nobody acknowledged"
    );
    let acknowledged: String = format!(
        "{green}1798363005     BTRFS CONTROL NOT RUN: some_control (fixture root /b is on Tmpfs; this control needs a filesystem that is not btrfs)\n"
    );
    assert_eq!(gate_final_status_of(acknowledged.as_str(), 0), 0);
}

#[test]
fn answers_from_a_checks_log_make_the_verdict_read_them() {
    let scratch = scratch_dir("answers-");
    let gate_log_path = scratch.path().join("rented-gate.log");
    let checks_log_path = scratch.path().join("rented-checks.log");
    let gate_log: String = green_gate_log();
    let statuses: Vec<(&str, &str)> = RECORDED_CHECK_TASKS
        .iter()
        .map(|task| return (*task, "0"))
        .collect();
    let checks_log: String = checks_log_for("deadbeef", statuses.as_slice());
    fs::write(gate_log_path.as_path(), gate_log.as_str()).expect("gate log");
    fs::write(checks_log_path.as_path(), checks_log.as_str()).expect("checks log");
    let gate_log_text: String = gate_log_path.to_string_lossy().into_owned();
    let checks_log_text: String = checks_log_path.to_string_lossy().into_owned();
    prepare_answers_of(
        gate_log_text.as_str(),
        Some(checks_log.as_str()),
        "deadbeef",
        900.0,
    )
    .expect("answers written");
    let answers_dir: String = answers_directory_of(gate_log_text.as_str());
    let started: String =
        fs::read_to_string(Path::new(&answers_dir).join("started.json")).expect("started record");
    assert!(started.contains("git-wrapper-release-check"));
    assert!(started.contains("deadbeef"));
    let named = git_policy_cli_container_tests::gate_verdict_check_answer_names::named_checks(
        &RECORDED_CHECK_TASKS
            .iter()
            .map(|task| return (*task).to_string())
            .collect::<Vec<_>>(),
    )
    .expect("named checks");
    for check in named {
        let record: String =
            fs::read_to_string(Path::new(&answers_dir).join(format!("{}.json", check.label)))
                .expect("answer record");
        assert!(record.contains("\"passed\": true"), "{record}");
    }
    let ended: String =
        fs::read_to_string(Path::new(&answers_dir).join("ended.json")).expect("ended record");
    assert!(ended.contains("\"status\": 0"), "{ended}");
    let status: i32 = run_github_verdict(&GithubVerdictInput {
        gate_log: gate_log_text.as_str(),
        checks_log: checks_log_text.as_str(),
        commit: "deadbeef",
        gate_result_ok: true,
        checks_result_ok: true,
        checks_deadline_seconds: 900.0,
    });
    assert_eq!(status, 0);
}

#[test]
fn another_commit_or_a_missing_check_makes_the_verdict_red() {
    let scratch = scratch_dir("answers-red-");
    let gate_log_path = scratch.path().join("rented-gate.log");
    let checks_log_path = scratch.path().join("rented-checks.log");
    fs::write(gate_log_path.as_path(), green_gate_log().as_str()).expect("gate log");
    let gate_log_text: String = gate_log_path.to_string_lossy().into_owned();
    let checks_log_text: String = checks_log_path.to_string_lossy().into_owned();
    let one_missing: Vec<(&str, &str)> = RECORDED_CHECK_TASKS
        .iter()
        .skip(1)
        .map(|task| return (*task, "0"))
        .collect();
    let checks_log: String = checks_log_for("deadbeef", one_missing.as_slice());
    fs::write(checks_log_path.as_path(), checks_log.as_str()).expect("checks log");
    prepare_answers_of(
        gate_log_text.as_str(),
        Some(checks_log.as_str()),
        "deadbeef",
        900.0,
    )
    .expect("answers written");
    let status_red_check: i32 = run_github_verdict(&GithubVerdictInput {
        gate_log: gate_log_text.as_str(),
        checks_log: checks_log_text.as_str(),
        commit: "deadbeef",
        gate_result_ok: true,
        checks_result_ok: true,
        checks_deadline_seconds: 900.0,
    });
    assert_eq!(status_red_check, 2, "missing check");
    let wrong_commit: String = checks_log_for("other", one_missing.as_slice());
    fs::write(checks_log_path.as_path(), wrong_commit.as_str()).expect("checks log");
    prepare_answers_of(
        gate_log_text.as_str(),
        Some(wrong_commit.as_str()),
        "deadbeef",
        900.0,
    )
    .expect("answers cleared");
    assert!(
        !Path::new(&answers_directory_of(gate_log_text.as_str()))
            .join("started.json")
            .exists(),
        "another commit"
    );
    let status_wrong_commit: i32 = run_github_verdict(&GithubVerdictInput {
        gate_log: gate_log_text.as_str(),
        checks_log: checks_log_text.as_str(),
        commit: "deadbeef",
        gate_result_ok: true,
        checks_result_ok: true,
        checks_deadline_seconds: 900.0,
    });
    assert_eq!(status_wrong_commit, 2, "another commit");
}

#[test]
fn a_red_gate_result_or_missing_verdict_makes_the_final_status_red() {
    let scratch = scratch_dir("verdict-red-");
    let gate_log_path = scratch.path().join("rented-gate.log");
    let checks_log_path = scratch.path().join("rented-checks.log");
    let statuses: Vec<(&str, &str)> = RECORDED_CHECK_TASKS
        .iter()
        .map(|task| return (*task, "0"))
        .collect();
    let checks_log: String = checks_log_for("deadbeef", statuses.as_slice());
    fs::write(checks_log_path.as_path(), checks_log.as_str()).expect("checks log");
    let checks_log_text: String = checks_log_path.to_string_lossy().into_owned();
    let gate_last: String = format!("{}{}", green_gate_log(), "gate-exit-status=1\n");
    fs::write(gate_log_path.as_path(), gate_last.as_str()).expect("gate log");
    let gate_log_text: String = gate_log_path.to_string_lossy().into_owned();
    let status_red_gate: i32 = run_github_verdict(&GithubVerdictInput {
        gate_log: gate_log_text.as_str(),
        checks_log: checks_log_text.as_str(),
        commit: "deadbeef",
        gate_result_ok: false,
        checks_result_ok: true,
        checks_deadline_seconds: 900.0,
    });
    assert_eq!(status_red_gate, 1, "red gate result");
    fs::write(gate_log_path.as_path(), "").expect("empty gate log");
    let status_no_verdict: i32 = run_github_verdict(&GithubVerdictInput {
        gate_log: gate_log_text.as_str(),
        checks_log: checks_log_text.as_str(),
        commit: "deadbeef",
        gate_result_ok: true,
        checks_result_ok: true,
        checks_deadline_seconds: 900.0,
    });
    assert_eq!(status_no_verdict, 1, "missing verdict");
    append_gate_exit_status_to(gate_log_text.as_str(), 1).expect("status appended");
    let appended: String = fs::read_to_string(gate_log_path.as_path()).expect("log reads");
    assert!(appended.ends_with("gate-exit-status=1\n"));
}

#[test]
fn a_real_pwsh_in_its_own_folder_is_mounted_last_on_path() {
    let scratch = scratch_dir("pwsh-own-".to_owned().as_str());
    let real = scratch.path().join("powershell-real");
    fs::create_dir_all(real.as_path()).expect("real folder");
    let real_pwsh = real.join("pwsh");
    fs::write(
        real_pwsh.as_path(),
        "#!/bin/sh
echo pwsh 7.7.1
",
    )
    .expect("real pwsh");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("PATH"), real.to_string_lossy().into_owned());
    let arguments: Vec<String> = host_pwsh_suite_arguments(Some(&environment));
    assert_eq!(arguments[0], "--volume");
    assert_eq!(
        arguments[1],
        format!("{}:/opt/pwsh:ro", real.to_string_lossy())
    );
    let path_argument: &String = arguments
        .iter()
        .find(|item| return item.starts_with("PATH="))
        .expect("PATH argument");
    assert!(path_argument.ends_with(":/opt/pwsh"), "{path_argument}");
}

#[test]
fn a_symlinked_pwsh_mounts_the_folder_of_the_file_it_really_is() {
    let scratch = scratch_dir("pwsh-links-");
    let real = scratch.path().join("powershell-real");
    fs::create_dir_all(real.as_path()).expect("real folder");
    let real_pwsh = real.join("pwsh");
    fs::write(
        real_pwsh.as_path(),
        "#!/bin/sh
echo pwsh 7.7.1
",
    )
    .expect("real pwsh");
    let middle = scratch.path().join("middle");
    fs::create_dir_all(middle.as_path()).expect("middle folder");
    std::os::unix::fs::symlink(real_pwsh.as_path(), middle.join("pwsh")).expect("middle link");
    let bin = scratch.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("bin folder");
    std::os::unix::fs::symlink(middle.join("pwsh"), bin.join("pwsh")).expect("bin link");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("PATH"), bin.to_string_lossy().into_owned());
    let arguments: Vec<String> = host_pwsh_suite_arguments(Some(&environment));
    assert_eq!(
        arguments[1],
        format!("{}:/opt/pwsh:ro", real.to_string_lossy())
    );
    let path_argument: &String = arguments
        .iter()
        .find(|item| return item.starts_with("PATH="))
        .expect("PATH argument");
    assert!(path_argument.ends_with(":/opt/pwsh"), "{path_argument}");
}

#[test]
fn a_real_pwsh_in_a_system_folder_is_not_mounted_and_says_what_is_missing() {
    let host = suite_pwsh_host_of(std::path::Path::new("/usr/bin/pwsh"));
    assert!(
        !host.arguments.iter().any(|item| return item == "--volume"),
        "{:?}",
        host.arguments
    );
    let note: String = host.note.expect("note");
    assert!(note.contains("/usr/bin"), "{note}");
    assert!(note.contains("missing"), "{note}");
    let path_argument: &String = host
        .arguments
        .iter()
        .find(|item| return item.starts_with("PATH="))
        .expect("PATH argument");
    assert!(!path_argument.contains("/opt/pwsh"), "{path_argument}");
}

#[test]
fn the_runner_gate_script_asks_for_host_network_on_the_base_image_build() {
    let script: String = gate_script_on_a_runner_of(Some("/ready/program"), "runner");
    assert!(script.contains("export GATE_BUILD_NETWORK_HOST=1"));
}

fn write_share(
    shares: &Path,
    index: usize,
    log_text: &str,
    list: &[&str],
) {
    let folder: std::path::PathBuf = shares.join(format!("{GATE_SHARE_ARTIFACT_PREFIX}{index}"));
    fs::create_dir_all(folder.as_path()).expect("share folder");
    fs::write(folder.join(GATE_LOG_FILE_NAME), log_text).expect("share log");
    let listed: Vec<String> = list.iter().map(|name| return format!("{name}\n")).collect();
    fs::write(folder.join(GATE_TEST_LIST_FILE_NAME), listed.concat()).expect("share list");
    let beside_folder: std::path::PathBuf = shares.join("gate-beside");
    if !beside_folder.join(GATE_LOG_FILE_NAME).is_file() {
        write_beside(
            shares,
            beside_log(&[
                ("base image", "0"),
                ("compile", "0"),
                ("pid-namespace controls", "0"),
                ("clippy", "0"),
            ])
            .as_str(),
        );
    }
}

fn share_gate_log(
    passed: &[&str],
    extra: &str,
    exit_status: i32,
) -> String {
    let mut text: String = String::new();
    for stage in ["base image", "compile", "suite"] {
        text.push_str(format!("1798363000 stage {stage}: 1 s, status 0\n").as_str());
    }
    text.push_str(
        "1798363002 GATE-PODMAN-SHADOW=/x RESOLVED=/x/podman-shadow VERSION=1 PODMAN_VERSION=2\n",
    );
    for shell in [
        "GATE-SHELLS=asked\n",
        "GATE-SHELL=bash VERSION=GNU bash 5.2\n",
        "GATE-SHELL=zsh VERSION=zsh 5.9\n",
        "GATE-SHELL=ksh VERSION=ksh 93u\n",
        "GATE-SHELL=fish VERSION=fish 3.7\n",
        "GATE-SHELL=pwsh VERSION=pwsh 7.7.1\n",
    ] {
        text.push_str(format!("1798363003 {shell}").as_str());
    }
    for (index, name) in passed.iter().enumerate() {
        text.push_str(
            format!(
                "1798363004         PASS [   0.010s] (  {}/1) monochromatic-git-policy-cli {name}\n",
                index + 1
            )
            .as_str(),
        );
    }
    text.push_str(
        format!(
            "1798363004     Summary [  1.000s] {} tests run: {} passed, 0 skipped\n",
            passed.len(),
            passed.len()
        )
        .as_str(),
    );
    text.push_str(extra);
    text.push_str(format!("gate-exit-status={exit_status}\n").as_str());
    return text;
}

#[test]
fn release_check_suite_list_reads_only_matching_tests() {
    let json: &str = r#"{"rust-suites":{"a":{"testcases":{"two::b":{"ignored":false,"filter-match":{"status":"matches"}},"one::a":{"ignored":false,"filter-match":{"status":"matches"}}}},"b":{"testcases":{"skipped::c":{"ignored":true,"filter-match":{"status":"mismatch","reason":"ignored"}}}}}}"#;
    let names: Vec<String> = suite_test_names_from_nextest_list_json(json).expect("list parses");
    assert_eq!(names, vec![String::from("one::a"), String::from("two::b")]);
    assert!(
        suite_test_names_from_nextest_list_json("not json")
            .expect_err("refuses")
            .contains("not JSON")
    );
    assert!(
        suite_test_names_from_nextest_list_json(r#"{"rust-suites":{}}"#)
            .expect_err("refuses empty")
            .contains("no test")
    );
    let scratch = scratch_dir("list-file-");
    let path: std::path::PathBuf = scratch.path().join("list.txt");
    let path_text: String = path.to_string_lossy().into_owned();
    write_suite_test_list(path_text.as_str(), names.as_slice()).expect("list writes");
    assert_eq!(
        read_suite_test_list(path_text.as_str()).expect("list reads"),
        names
    );
}

#[test]
fn release_check_green_shares_cover_the_union_of_the_list() {
    let scratch = scratch_dir("shares-green-");
    let list: [&str; 3] = ["module::one", "module::two", "module::three"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one", "module::two"], "", 0).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_gate_log(&["module::three"], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 0, "{:?}", checked.problems);
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    assert!(checked.log_text.contains("gate-exit-status=0"));
}

#[test]
fn release_check_missing_share_log_is_named_red() {
    let scratch = scratch_dir("shares-missing-");
    let list: [&str; 1] = ["module::one"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one"], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("share 2") && line.contains("missing")),
        "{:?}",
        checked.problems
    );
    assert!(checked.log_text.contains("gate-exit-status=1"));
}

#[test]
fn release_check_missing_test_in_union_is_named_red() {
    let scratch = scratch_dir("shares-missing-test-");
    let list: [&str; 2] = ["module::one", "module::two"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one"], "", 0).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_gate_log(&[], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("never ran") && line.contains("module::two")),
        "{:?}",
        checked.problems
    );
}

/// The runner prints each passed test again beside its output once the summary is out.
#[test]
fn release_check_a_passed_test_printed_again_with_its_output_counts_once() {
    let scratch = scratch_dir("shares-printed-again-");
    let list: [&str; 2] = ["module::one", "module::two"];
    let again: &str = "1798363005         PASS [   0.010s] (  1/1) monochromatic-git-policy-cli module::one\n1798363005     test module::one ... ok\n";
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one"], again, 0).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_gate_log(&["module::two"], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 0, "{:?}", checked.problems);
}

#[test]
fn release_check_test_in_two_shares_is_named_red() {
    let scratch = scratch_dir("shares-twice-");
    let list: [&str; 1] = ["module::one"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one"], "", 0).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_gate_log(&["module::one"], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked.problems.iter().any(|line| return line.contains("more than one share") && line.contains("module::one")),
        "{:?}",
        checked.problems
    );
}

#[test]
fn release_check_test_outside_list_is_named_red() {
    let scratch = scratch_dir("shares-unknown-");
    let list: [&str; 1] = ["module::one"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one", "module::extra"], "", 0).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(1, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("not in the test list")
                && line.contains("module::extra")),
        "{:?}",
        checked.problems
    );
}

#[test]
fn release_check_red_test_and_failed_share_are_named_in_the_merged_log() {
    let scratch = scratch_dir("shares-red-");
    let list: [&str; 1] = ["module::one"];
    let failure: &str =
        "1798363005         FAIL [   0.020s] (  1/1) monochromatic-git-policy-cli module::one\n";
    write_share(
        scratch.path(),
        1,
        share_gate_log(&[], failure, 1).as_str(),
        &list,
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(1, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("failed test") && line.contains("module::one")),
        "{:?}",
        checked.problems
    );
    assert!(checked.log_text.contains("FAIL [") && checked.log_text.contains("module::one"));
    assert!(checked.log_text.contains("gate-exit-status=1"));
}

#[test]
fn release_check_missing_or_red_stage_is_named_red() {
    let scratch = scratch_dir("shares-stage-");
    let list: [&str; 1] = ["module::one"];
    let log: String = share_gate_log(&["module::one"], "", 0)
        .replace(
            "stage compile: 1 s, status 0",
            "stage compile: 1 s, status 1",
        )
        .replace("1798363000 stage base image: 1 s, status 0\n", "");
    write_share(scratch.path(), 1, log.as_str(), &list);
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(1, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("missing stage base image")),
        "{:?}",
        checked.problems
    );
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("stage compile") && line.contains("status 0")),
        "{:?}",
        checked.problems
    );
}

#[test]
fn release_check_missing_or_different_list_is_named_red() {
    let scratch = scratch_dir("shares-list-");
    let list: [&str; 2] = ["module::one", "module::two"];
    write_share(
        scratch.path(),
        1,
        share_gate_log(&["module::one"], "", 0).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_gate_log(&["module::two"], "", 0).as_str(),
        &["module::two"],
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("share 2") && line.contains("list")),
        "{:?}",
        checked.problems
    );
    fs::remove_file(
        scratch
            .path()
            .join(format!("{GATE_SHARE_ARTIFACT_PREFIX}2"))
            .join(GATE_TEST_LIST_FILE_NAME),
    )
    .expect("remove list");
    let checked_missing = check_gate_shares(2, shares.as_str());
    assert_eq!(checked_missing.status, 1);
    assert!(
        checked_missing
            .problems
            .iter()
            .any(|line| return line.contains("share 2") && line.contains("test list")),
        "{:?}",
        checked_missing.problems
    );
}

#[test]
fn release_check_missing_gate_status_is_red() {
    let scratch = scratch_dir("shares-status-");
    let list: [&str; 1] = ["module::one"];
    let log: String = share_gate_log(&["module::one"], "", 0).replace("gate-exit-status=0\n", "");
    write_share(scratch.path(), 1, log.as_str(), &list);
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(1, shares.as_str());
    assert_eq!(checked.status, 1);
    assert!(
        checked
            .problems
            .iter()
            .any(|line| return line.contains("gate-exit-status")),
        "{:?}",
        checked.problems
    );
}

#[test]
fn release_check_gate_script_with_partition_passes_it_and_the_list_path() {
    let plain: String = gate_script_on_a_runner_of(Some("/ready/program"), "runner");
    assert!(!plain.contains("--suite-partition"));
    let share: String = gate_script_on_a_runner_with_suite_partition_of(
        Some("/ready/program"),
        "runner",
        Some("hash:1/4"),
    );
    assert!(share.contains("--suite-partition 'hash:1/4'"), "{share}");
    assert!(share.contains(RENTED_GATE_TEST_LIST), "{share}");
    assert!(share.contains("--suite-test-list-file"), "{share}");
}

/// What:
///  one share's script skips the PID-namespace controls and Clippy that run once in the whole check.
/// Why:
///  four shares that repeat them make each share wait for work another job does once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(share).toContain('--without-pid-namespace-controls');
/// expect(share).toContain('--without-clippy');
/// ```
#[test]
fn release_check_share_script_skips_the_once_only_stages() {
    let share: String = gate_script_on_a_runner_with_suite_partition_of(
        Some("/ready/program"),
        "runner",
        Some("hash:1/4"),
    );
    assert!(
        share.contains("--without-pid-namespace-controls"),
        "{share}"
    );
    assert!(share.contains("--without-clippy"), "{share}");
    assert!(!share.contains("--without-suite"), "{share}");
}

/// One share log without the two stages the beside job owns.
fn share_log_without_once_stages(passed: &[&str]) -> String {
    let full: String = share_gate_log(passed, "", 0);
    let mut kept: Vec<String> = Vec::new();
    for line in full.lines() {
        if line.contains("stage pid-namespace controls:")
            || line.contains("stage clippy:")
            || line.contains("PID NAMESPACE CONTROLS RAN:")
        {
            continue;
        }
        kept.push(line.to_string());
    }
    return kept.join("\n") + "\n";
}

/// The log the beside job writes when its stages all pass.
fn beside_log(statuses: &[(&str, &str)]) -> String {
    let mut text: String = String::new();
    for (stage, status) in statuses {
        text.push_str(format!("1798363000 stage {stage}: 1 s, status {status}\n").as_str());
    }
    if statuses
        .iter()
        .any(|(stage, status)| return *stage == "pid-namespace controls" && *status == "0")
    {
        text.push_str("1798363001 PID NAMESPACE CONTROLS RAN: 4 of 4\n");
    }
    text.push_str(
        "1798363002 GATE-PODMAN-SHADOW=/x RESOLVED=/x/podman-shadow VERSION=1 PODMAN_VERSION=2\n",
    );
    for shell in [
        "GATE-SHELLS=asked\n",
        "GATE-SHELL=bash VERSION=GNU bash 5.2\n",
        "GATE-SHELL=zsh VERSION=zsh 5.9\n",
        "GATE-SHELL=ksh VERSION=ksh 93u\n",
        "GATE-SHELL=fish VERSION=fish 3.7\n",
        "GATE-SHELL=pwsh VERSION=pwsh 7.7.1\n",
    ] {
        text.push_str(format!("1798363003 {shell}").as_str());
    }
    text.push_str("gate-exit-status=0\n");
    return text;
}

fn write_beside(
    shares: &Path,
    log_text: &str,
) {
    let folder: std::path::PathBuf = shares.join("gate-beside");
    fs::create_dir_all(folder.as_path()).expect("beside folder");
    fs::write(folder.join(GATE_LOG_FILE_NAME), log_text).expect("beside log");
}

/// What:
///  the beside job's log holds the PID controls and Clippy,
///  and the shares need not repeat them.
/// Why:
///  a green run must read the once-only stages from the log of the job that ran them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkGateShares(2, shares).status).toBe(0);
/// ```
#[test]
fn release_check_beside_job_log_holds_controls_and_clippy() {
    let scratch = scratch_dir("shares-beside-green-");
    let list: [&str; 2] = ["module::one", "module::two"];
    write_share(
        scratch.path(),
        1,
        share_log_without_once_stages(&["module::one"]).as_str(),
        &list,
    );
    write_share(
        scratch.path(),
        2,
        share_log_without_once_stages(&["module::two"]).as_str(),
        &list,
    );
    write_beside(
        scratch.path(),
        beside_log(&[
            ("base image", "0"),
            ("compile", "0"),
            ("pid-namespace controls", "0"),
            ("clippy", "0"),
        ])
        .as_str(),
    );
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let checked = check_gate_shares(2, shares.as_str());
    assert_eq!(checked.status, 0, "{:?}", checked.problems);
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
}

/// What:
///  a missing beside log and a red beside stage are both red and named as the beside job's.
/// Why:
///  a run that forgets the once-only job or lets it fail must not read green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkGateShares(1, shares).problems.some((p) => p.includes('beside'))).toBe(true);
/// ```
#[test]
fn release_check_beside_log_missing_or_red_stage_is_named_beside_the_shares() {
    let scratch = scratch_dir("shares-beside-missing-");
    let list: [&str; 1] = ["module::one"];
    write_share(
        scratch.path(),
        1,
        share_log_without_once_stages(&["module::one"]).as_str(),
        &list,
    );
    let _ = fs::remove_dir_all(scratch.path().join("gate-beside"));
    let shares: String = scratch.path().to_string_lossy().into_owned();
    let missing = check_gate_shares(1, shares.as_str());
    assert_eq!(missing.status, 1);
    assert!(
        missing
            .problems
            .iter()
            .any(|line| return line.contains("beside") && line.contains("missing")),
        "{:?}",
        missing.problems
    );
    write_beside(
        scratch.path(),
        beside_log(&[
            ("base image", "0"),
            ("compile", "0"),
            ("pid-namespace controls", "0"),
            ("clippy", "1"),
        ])
        .as_str(),
    );
    let red = check_gate_shares(1, shares.as_str());
    assert_eq!(red.status, 1);
    assert!(
        red.problems
            .iter()
            .any(|line| return line.contains("beside") && line.contains("clippy")),
        "{:?}",
        red.problems
    );
}

/// What:
///  split checks parts merge into one checks log the verdict reads.
/// Why:
///  two machines that do not wait for each other write one part each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run('merge-checks', ...).status).toBe(0);
/// expect(merged).toContain('CHECKS-END:');
/// ```
#[test]
fn release_check_checks_parts_merge_into_one_checks_log() {
    let scratch = scratch_dir("checks-parts-merge-");
    let commit: &str = "deadbeef";
    for (part, tasks) in [
        (1, &RECORDED_CHECK_TASKS[..3]),
        (2, &RECORDED_CHECK_TASKS[3..]),
    ] {
        let folder: std::path::PathBuf = scratch.path().join(format!("checks-part-{part}"));
        fs::create_dir_all(folder.as_path()).expect("part folder");
        let mut text: String = format!("1798363010 CHECKS-COMMIT: {commit}\n");
        for (index, task) in tasks.iter().enumerate() {
            let name: String = check_source_name_of(task);
            text.push_str(
                format!("{} {CHECK_END_MARK} {name} 0\n", 1_796_363_100 + index).as_str(),
            );
        }
        fs::write(folder.join("rented-checks.log"), text).expect("part log");
    }
    let merged_path: std::path::PathBuf = scratch.path().join("merged.log");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_run_github_release_check"))
        .args([
            "merge-checks",
            "--part-count",
            "2",
            "--parts-dir",
            &scratch.path().to_string_lossy(),
            "--commit",
            commit,
            "--checks-log",
            &merged_path.to_string_lossy(),
        ])
        .output()
        .expect("run the merge command");
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let merged: String = fs::read_to_string(merged_path.as_path()).expect("merged log");
    assert!(merged.contains("CHECKS-COMMIT: deadbeef"), "{merged}");
    for task in RECORDED_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        assert!(
            merged.contains(format!("{CHECK_END_MARK} {name} 0").as_str()),
            "missing {name} in {merged}"
        );
    }
}

/// What:
///  the beside job's script skips only the suite stage and still runs its controls and Clippy.
/// Why:
///  the once-only stages must not be skipped in the job that owes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).toContain('--without-suite');
/// expect(script).not.toContain('--without-clippy');
/// ```
#[test]
fn release_check_beside_script_runs_the_once_only_stages() {
    let script: String = gate_script_on_a_runner_without_suite_of(Some("/ready/program"), "runner");
    assert!(script.contains("--without-suite"), "{script}");
    assert!(
        !script.contains("--without-pid-namespace-controls"),
        "{script}"
    );
    assert!(!script.contains("--without-clippy"), "{script}");
    assert!(!script.contains("--suite-partition"), "{script}");
}

/// What:
///  every recorded check stands in exactly one of the two checks parts.
/// Why:
///  a missing or repeated task in the split would leave a check unrun or run twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parts.flat()).toEqual(recordedCheckTasks);
/// ```
#[test]
fn release_check_checks_parts_cover_each_recorded_check_once() {
    let all: Vec<&str> = checks_tasks_of_part(1, 1).expect("one part holds all tasks");
    assert_eq!(all, RECORDED_CHECK_TASKS);
    let mut seen: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (index, part) in CHECKS_TASK_PARTS.iter().enumerate() {
        let tasks: Vec<&str> =
            checks_tasks_of_part(index + 1, CHECKS_TASK_PARTS.len()).expect("part tasks");
        assert_eq!(tasks, *part);
        for task in tasks {
            assert!(
                seen.insert(task, index + 1).is_none(),
                "{task} appears twice"
            );
        }
    }
    for &task in RECORDED_CHECK_TASKS {
        assert!(seen.contains_key(task), "{task} is in no part");
    }
    assert!(checks_tasks_of_part(3, 2).is_err());
}

/// The workflow starts one machine for each part,
/// and both its commands name the same count.
#[test]
fn release_check_the_workflow_starts_every_checks_part() {
    let workflow: String = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.github/workflows/git-wrapper-release-check.yml"),
    )
    .expect("the workflow of the release check");
    let parts: Vec<String> = (1..=CHECKS_TASK_PARTS.len())
        .map(|part| return part.to_string())
        .collect();
    assert!(workflow.contains(format!("part: [{}]", parts.join(", ")).as_str()));
    let counted: String = format!("--part-count {}", CHECKS_TASK_PARTS.len());
    assert_eq!(workflow.matches("--part-count ").count(), 2);
    assert_eq!(workflow.matches(counted.as_str()).count(), 2);
}

/// What:
///  one checks part's script starts and requires only that part's tasks.
/// Why:
///  each checks job runs its own subset on its own machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).toContain(task);
/// expect(script).not.toContain(otherTask);
/// ```
#[test]
fn release_check_checks_part_script_runs_only_its_part() {
    let script: String =
        checks_script_on_a_runner_for_tasks_of(900, "deadbeef", "runner", CHECKS_TASK_PARTS[0]);
    for task in CHECKS_TASK_PARTS[0] {
        let name: String = check_source_name_of(task);
        assert!(script.contains(task), "missing task {task}");
        assert!(
            script.contains(format!("{CHECK_END_MARK} {name} 0$").as_str()),
            "missing mark check for {name}"
        );
    }
    for part in &CHECKS_TASK_PARTS[1..] {
        for task in *part {
            assert!(!script.contains(task), "other part's task {task} ran here");
        }
    }
    assert!(script.contains("CHECKS-COMMIT:"));
    assert!(script.contains("'deadbeef'"));
}

fn write_checks_part_log(
    root: &Path,
    part: usize,
    text: &str,
) {
    let folder: std::path::PathBuf = root.join(format!("checks-part-{part}"));
    fs::create_dir_all(folder.as_path()).expect("part folder");
    fs::write(folder.join("rented-checks.log"), text).expect("part log");
}

fn part_statuses<'a>(
    tasks: &'a [&'a str],
    status: &'a str,
) -> Vec<(&'a str, &'a str)> {
    let mut statuses: Vec<(&str, &str)> = Vec::new();
    for task in tasks {
        statuses.push((*task, status));
    }
    return statuses;
}

/// What:
///  missing,
///  red,
///  duplicated and wrong-commit checks parts are all red and name the fault.
/// Why:
///  the merge must never let an absent or red check read green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkChecksParts(2, dir, commit).status).toBe(1);
/// ```
#[test]
fn release_check_checks_parts_missing_red_and_duplicate_are_named() {
    let commit: &str = "deadbeef";
    let scratch_missing = scratch_dir("checks-parts-missing-");
    let first: Vec<(&str, &str)> = part_statuses(CHECKS_TASK_PARTS[0], "0");
    write_checks_part_log(
        scratch_missing.path(),
        1,
        checks_log_for(commit, first.as_slice()).as_str(),
    );
    let shares_missing: String = scratch_missing.path().to_string_lossy().into_owned();
    let missing = check_checks_parts(2, shares_missing.as_str(), commit);
    assert_eq!(missing.status, 1);
    assert!(
        missing
            .problems
            .iter()
            .any(|line| return line.contains("checks part 2") && line.contains("missing")),
        "{:?}",
        missing.problems
    );

    let scratch_red = scratch_dir("checks-parts-red-");
    let mut red_statuses: Vec<(&str, &str)> = part_statuses(CHECKS_TASK_PARTS[0], "0");
    red_statuses[0] = (red_statuses[0].0, "1");
    let second: Vec<(&str, &str)> = part_statuses(CHECKS_TASK_PARTS[1], "0");
    write_checks_part_log(
        scratch_red.path(),
        1,
        checks_log_for(commit, red_statuses.as_slice()).as_str(),
    );
    write_checks_part_log(
        scratch_red.path(),
        2,
        checks_log_for(commit, second.as_slice()).as_str(),
    );
    let shares_red: String = scratch_red.path().to_string_lossy().into_owned();
    let red = check_checks_parts(2, shares_red.as_str(), commit);
    assert_eq!(red.status, 1);
    assert!(
        red.problems
            .iter()
            .any(|line| return line.contains("exited 1 in checks part 1")),
        "{:?}",
        red.problems
    );

    let scratch_duplicate = scratch_dir("checks-parts-duplicate-");
    let all: Vec<(&str, &str)> = part_statuses(RECORDED_CHECK_TASKS, "0");
    write_checks_part_log(
        scratch_duplicate.path(),
        1,
        checks_log_for(commit, all.as_slice()).as_str(),
    );
    let repeated: Vec<(&str, &str)> = part_statuses(&RECORDED_CHECK_TASKS[..1], "0");
    write_checks_part_log(
        scratch_duplicate.path(),
        2,
        checks_log_for(commit, repeated.as_slice()).as_str(),
    );
    let shares_duplicate: String = scratch_duplicate.path().to_string_lossy().into_owned();
    let duplicate = check_checks_parts(2, shares_duplicate.as_str(), commit);
    assert_eq!(duplicate.status, 1);
    assert!(
        duplicate
            .problems
            .iter()
            .any(|line| return line.contains("answered more than once")),
        "{:?}",
        duplicate.problems
    );

    let scratch_commit = scratch_dir("checks-parts-commit-");
    write_checks_part_log(
        scratch_commit.path(),
        1,
        checks_log_for("other", all.as_slice()).as_str(),
    );
    write_checks_part_log(
        scratch_commit.path(),
        2,
        checks_log_for(commit, &[]).as_str(),
    );
    let shares_commit: String = scratch_commit.path().to_string_lossy().into_owned();
    let wrong_commit = check_checks_parts(2, shares_commit.as_str(), commit);
    assert_eq!(wrong_commit.status, 1);
    assert!(
        wrong_commit
            .problems
            .iter()
            .any(|line| return line.contains("checked commit other")),
        "{:?}",
        wrong_commit.problems
    );
}

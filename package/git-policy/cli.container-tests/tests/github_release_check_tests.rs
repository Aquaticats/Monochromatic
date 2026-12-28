//! Tests of the GitHub runner release-check scripts and verdict helpers.

use git_policy_cli_container_tests::gate_verdict_check_answer_names::answers_directory_of;
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;
use git_policy_cli_container_tests::github_release_check_verdict::{
    GithubVerdictInput,
    append_gate_exit_status_to,
    gate_final_status_of,
    prepare_answers_of,
    run_github_verdict,
};
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::GATE_PREPARATION_ALREADY_LINE;
use git_policy_cli_container_tests::remote_prepare_gate_runner_scripts::{
    checks_script_on_a_runner_of,
    gate_script_on_a_runner_of,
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
    assert!(script.contains("openssh-10.6p2"));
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

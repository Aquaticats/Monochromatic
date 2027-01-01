//! Negative and branch controls beyond the captured fixture cases.

use crate::base_image_command_support::fixtures::{
    read_fixture_json,
    string_list,
};
use crate::base_image_command_support::standin::Standin;
use git_policy_cli_container_tests::base_image_command_error::BaseImageCommandError;
use git_policy_cli_container_tests::base_image_command_fuzz::FuzzBaseImageDeadlines;
use git_policy_cli_container_tests::base_image_command_process::{
    CommandRequest,
    run_command,
};
use git_policy_cli_container_tests::base_image_command_resolver::{
    ALPINE_IMAGE,
    BaseImageKind,
    BaseImageResolution,
    CachyosLevel,
    detect_cachyos_level,
    resolve_base_image_with,
};
use git_policy_cli_container_tests::container_image_base_image_constants::{
    CACHYOS_IMAGE_PLAIN,
    CACHYOS_IMAGE_V3,
    CACHYOS_IMAGE_V4,
};
use serde_json::Value;
use std::process::Command;
use std::time::Duration;

fn resolve_with_loader(
    arch: &str,
    alpine_variant: bool,
    loader_output: &str,
) -> Result<BaseImageResolution, BaseImageCommandError> {
    let mut reader = || return Ok(loader_output.to_owned());
    return resolve_base_image_with("git-policy-cli-fuzz", alpine_variant, arch, &mut reader);
}

pub fn resolver_covers_every_cpu_level_and_fallback() {
    let v4: BaseImageResolution =
        resolve_with_loader("x64", false, "  x86-64-v4 (supported, searched)\n")
            .expect("v4 resolution succeeds");
    assert_eq!(v4.image, CACHYOS_IMAGE_V4, "v4 image");
    assert_eq!(v4.kind, BaseImageKind::CachyosV4, "v4 kind");
    assert_eq!(
        v4.reason, "the loader reports x86-64-v4 (supported, searched)",
        "v4 reason"
    );
    let v3: BaseImageResolution = resolve_with_loader(
        "x64",
        false,
        "x86-64-v4 (supported, not searched)\nx86-64-v3 (supported, searched)\n",
    )
    .expect("v3 resolution succeeds");
    assert_eq!(v3.image, CACHYOS_IMAGE_V3, "v3 image");
    assert_eq!(v3.kind, BaseImageKind::CachyosV3, "v3 kind");
    assert_eq!(
        v3.reason, "the loader reports x86-64-v3 (supported, searched) and not x86-64-v4",
        "v3 reason"
    );
    let levels_only: BaseImageResolution =
        resolve_with_loader("x64", false, "x86-64-v2 (supported, searched)\n")
            .expect("plain resolution succeeds");
    assert_eq!(levels_only.image, CACHYOS_IMAGE_PLAIN, "plain image");
    assert_eq!(levels_only.kind, BaseImageKind::Cachyos, "plain kind");
    assert_eq!(
        levels_only.reason,
        "the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched",
        "plain level reason"
    );
    let no_lines: BaseImageResolution =
        resolve_with_loader("x64", false, "no levels\n").expect("plain resolution succeeds");
    assert_eq!(
        no_lines.reason, "the loader printed no x86-64 level lines",
        "no level lines reason"
    );
    let detection = detect_cachyos_level("x86-64-v4 (supported, searched)");
    assert_eq!(detection.level, CachyosLevel::V4, "detected level");
}

pub fn resolver_falls_back_when_loader_is_unavailable() {
    let mut reader = || {
        return Err(BaseImageCommandError::loader_unavailable(String::from(
            "No glibc loader produced an x86-64 level report: none",
        )));
    };
    let resolved = resolve_base_image_with("git-policy-cli-fuzz", false, "x64", &mut reader)
        .expect("missing loader falls back to plain");
    assert_eq!(resolved.image, CACHYOS_IMAGE_PLAIN, "fallback image");
    assert_eq!(resolved.kind, BaseImageKind::Cachyos, "fallback kind");
    assert_eq!(
        resolved.reason,
        "no glibc loader ran, so the CPU level is unknown (No glibc loader produced an x86-64 level report: none)",
        "fallback reason"
    );
}

pub fn resolver_refuses_non_x86_64_without_alpine_variant() {
    let refused = resolve_with_loader("arm64", false, "")
        .expect_err("non-x64 host without Alpine variant is refused");
    assert_eq!(refused.name(), "NoAlpineVariantError", "refusal class");
    assert!(
        refused
            .message()
            .contains("\"git-policy-cli-fuzz\" on a \"arm64\" host"),
        "refusal names image and architecture: {}",
        refused.message()
    );
    let alpine = resolve_with_loader("arm64", true, "").expect("Alpine variant resolves");
    assert_eq!(alpine.image, ALPINE_IMAGE, "Alpine image");
    assert_eq!(alpine.kind, BaseImageKind::Alpine, "Alpine kind");
}

pub fn fuzz_deadline_defaults_are_the_captured_constants() {
    let measured: FuzzBaseImageDeadlines = FuzzBaseImageDeadlines::measured();
    assert_eq!(measured.pull, Duration::from_millis(120_000), "pull bound");
    assert_eq!(
        measured.inspect,
        Duration::from_millis(60_000),
        "inspect bound"
    );
    assert_eq!(measured.pull_milliseconds, 120_000, "printed pull bound");
    assert_eq!(
        measured.inspect_milliseconds, 60_000,
        "printed inspect bound"
    );
}

pub fn build_test_image_rejects_invalid_limit_values() {
    let standin = Standin::new(&Value::Null);
    let output = Command::new(env!("CARGO_BIN_EXE_build_test_image"))
        .args(["--memory", "huge"])
        .current_dir(standin.cwd.as_path())
        .env_clear()
        .envs(standin.environment())
        .output()
        .expect("build test image binary runs");
    assert_eq!(output.status.code(), Some(1), "invalid memory status");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr,
        "CargoMutantsToolingError: --memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got huge.\n",
        "invalid memory diagnostic"
    );
    assert!(standin.read_calls().is_empty(), "no podman call ran");
}

pub fn build_test_image_repeated_limit_options_use_the_last_value() {
    let fixture: Value = read_fixture_json("cases/build-test-image.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let cached = cases
        .iter()
        .find(|case| {
            return case["name"].as_str() == Some("build-test-image-uses-cached-derived-image");
        })
        .expect("cached case exists");
    let standin = Standin::new(&cached["config"]);
    let output = Command::new(env!("CARGO_BIN_EXE_build_test_image"))
        .args([
            "--memory",
            "1g",
            "--memory",
            "4g",
            "--cpus",
            "2",
            "--pids-limit",
            "300",
        ])
        .current_dir(standin.cwd.as_path())
        .env_clear()
        .envs(standin.environment())
        .output()
        .expect("build test image binary runs");
    assert_eq!(output.status.code(), Some(0), "repeated options status");
    let calls: Vec<Vec<String>> = standin.read_calls();
    let run_call: &Vec<String> = calls
        .iter()
        .find(|call| return call.first().map(String::as_str) == Some("run"))
        .expect("one run call was recorded");
    assert!(
        run_call.contains(&String::from("--memory=4g")),
        "last memory wins"
    );
    assert!(run_call.contains(&String::from("--cpus=2")), "cpus bound");
    assert!(
        run_call.contains(&String::from("--pids-limit=300")),
        "process bound"
    );
}

pub fn command_start_failure_names_the_step() {
    let args: Vec<String> = Vec::new();
    let request = CommandRequest {
        program: "/nonexistent-base-image-command-program",
        args: args.as_slice(),
        capture: true,
        allow_failure: false,
        environment: None,
        deadline: None,
    };
    let error: BaseImageCommandError =
        run_command(&request).expect_err("missing program fails to start");
    assert_eq!(error.name(), "NativeVerificationError", "start error class");
    assert_eq!(
        error.message(),
        "/nonexistent-base-image-command-program could not start or its output could not be read.",
        "start error sentence"
    );
}

/// How long a process that got the kill signal may take to be gone.
/// The signal is sent before the call returns,
/// and the kernel ends the process a moment later;
/// one that ignores its deadline is still there after this.
const TIME_TO_BE_GONE: Duration = Duration::from_secs(10);

/// The processes whose command line holds `text`.
fn processes_naming(text: &str) -> Vec<i32> {
    let mut found: Vec<i32> = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let pid: i32 = match name.parse::<i32>() {
                Ok(value) => value,
                Err(_error) => continue,
            };
            let cmdline: Vec<u8> =
                std::fs::read(format!("/proc/{pid}/cmdline").as_str()).unwrap_or_default();
            if String::from_utf8_lossy(cmdline.as_slice()).contains(text) {
                found.push(pid);
            }
        }
    }
    return found;
}

pub fn deadline_stops_the_stand_in_and_its_child() {
    let config: Value = serde_json::from_str(
        r#"{"pull":{"stdout":"","stderr":"","status":0,"holds":true,"child":true}}"#,
    )
    .expect("tree control config is JSON");
    let standin = Standin::new(&config);
    let environment = standin.environment();
    let args: Vec<String> = string_list(&serde_json::Value::Array(vec![
        Value::String(String::from("pull")),
        Value::String(String::from("--quiet")),
    ]));
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(100)),
    };
    let error: BaseImageCommandError =
        run_command(&request).expect_err("held pull ends at its deadline");
    assert!(error.was_stopped_at_deadline(), "deadline flag is set");
    let log_text: String = standin.log_path.to_string_lossy().into_owned();
    let begin: std::time::Instant = std::time::Instant::now();
    let mut survivors: Vec<i32> = processes_naming(log_text.as_str());
    while !survivors.is_empty() && begin.elapsed() < TIME_TO_BE_GONE {
        std::thread::sleep(Duration::from_millis(10));
        survivors = processes_naming(log_text.as_str());
    }
    if !survivors.is_empty() {
        for pid in &survivors {
            if let Some(raw) = rustix::process::Pid::from_raw(*pid) {
                let _killed = rustix::process::kill_process(raw, rustix::process::Signal::KILL);
            }
        }
        panic!("processes {survivors:?} outlived the deadline stop for {log_text}");
    }
}

/// What:
///  Asks the Podman stand-in for a CachyOS latest image at another CPU level than the record names.
/// Why:
///  The capture stored one host-resolved reference under its literal name,
///  so any x86-64 CPU level must consume that answer.
pub fn stand_in_uses_the_recorded_cachyos_answer_for_another_cpu_level() {
    let config: Value = serde_json::from_str(
        r#"{"inspect":{"docker.io/cachyos/cachyos-v4:latest":{"stdout":"sha256:recorded","stderr":"","status":0},"default":{"stdout":"","stderr":"Error: image not known","status":125}}}"#,
    )
    .expect("stand-in config is JSON");
    let standin = Standin::new(&config);
    let output = Command::new(env!("CARGO_BIN_EXE_base_image_command_podman_stand_in"))
        .args([
            "image",
            "inspect",
            "docker.io/cachyos/cachyos-v3:latest",
            "--format",
            "{{.Id}}",
        ])
        .env_clear()
        .envs(standin.environment())
        .output()
        .expect("podman stand-in runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the recorded CachyOS answer is used"
    );
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "sha256:recorded\n",
        "the recorded CachyOS answer prints"
    );
}

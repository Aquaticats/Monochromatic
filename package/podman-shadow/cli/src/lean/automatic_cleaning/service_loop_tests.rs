//! What:
//! Tests of the hourly pass schedule and of the manager request that starts the service.
//! Why:
//! The schedule must make up missed hours with one pass,
//! and the unit must carry the measured limits,
//! `KillMode=process`,
//! and only the manager's own environment.

/// Import the spans and wall clock of a schedule case.
use std::time::{
    Duration,
    SystemTime,
};

/// Import the pass schedule under test.
use super::service_loop::pass_is_due;
/// Import the arguments builder of the transient unit.
use super::start_of_the_service::{
    manager_socket,
    systemd_run_arguments,
    unit_name_of,
};
/// Import the measured limits of the old installed unit.
use crate::lean::age_bars::PASS_INTERVAL_SECONDS;
use crate::lean::service_units::{
    DISK_WEIGHT,
    KILL_MODE,
    MEMORY_MAXIMUM_BYTES,
    NICE_LEVEL,
    PROCESSOR_QUOTA_PERCENT,
    TASKS_MAXIMUM,
};

/// One text list of the arguments.
fn words(arguments: &[std::ffi::OsString]) -> Vec<String> {
    return arguments
        .iter()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
}

#[test]
fn a_pass_is_due_when_no_record_or_the_last_pass_is_an_hour_old() {
    assert!(pass_is_due(None, 10_000, None));
    assert!(pass_is_due(
        Some(10_000 - PASS_INTERVAL_SECONDS),
        10_000,
        None
    ));
    assert!(pass_is_due(
        Some(10_000 - 4 * PASS_INTERVAL_SECONDS),
        10_000,
        None
    ));
    assert!(!pass_is_due(Some(10_000 - 10), 10_000, None));
    assert!(pass_is_due(Some(20_000), 10_000, None));
}

#[test]
fn a_failed_pass_waits_one_hour_before_the_next_attempt() {
    let just_now: Duration = Duration::from_secs(10);
    assert!(!pass_is_due(None, 10_000, Some(just_now)));
    assert!(pass_is_due(None, 10_000, Some(Duration::from_secs(3_600))));
}

#[test]
fn the_unit_carries_the_measured_limits_kill_mode_and_no_caller_environment() {
    let arguments: Vec<std::ffi::OsString> = systemd_run_arguments(
        std::path::Path::new("/repo/.cache/chromapm-bin/podman-shadow"),
        "podman-shadow-lean-1-2.service",
    )
    .expect("arguments");
    let text: Vec<String> = words(&arguments);
    for wanted in [
        String::from("--user"),
        String::from("--no-ask-password"),
        String::from("--no-block"),
        String::from("--collect"),
        String::from("--unit=podman-shadow-lean-1-2.service"),
        format!("--property=KillMode={KILL_MODE}"),
        format!("--property=MemoryMax={MEMORY_MAXIMUM_BYTES}"),
        format!("--property=TasksMax={TASKS_MAXIMUM}"),
        format!("--property=CPUQuota={PROCESSOR_QUOTA_PERCENT}%"),
        format!("--property=IOWeight={DISK_WEIGHT}"),
        format!("--property=Nice={NICE_LEVEL}"),
        String::from("--property=IOSchedulingClass=idle"),
        String::from("--expand-environment=no"),
        String::from("--"),
        String::from("/repo/.cache/chromapm-bin/podman-shadow"),
        String::from("lean"),
        String::from("service-run"),
    ] {
        assert!(text.contains(&wanted), "{wanted}: {text:?}");
    }
    assert!(
        !text.iter().any(|word| {
            return word.starts_with("--setenv") || word.starts_with("--property=Environment=");
        }),
        "{text:?}"
    );
}

#[test]
fn two_starts_get_different_unit_names_so_an_end_race_finds_a_free_name() {
    let now: SystemTime = SystemTime::now();
    let first: String = unit_name_of(100, now);
    let second: String = unit_name_of(100, now + std::time::Duration::from_nanos(1));
    assert_ne!(first, second);
    assert!(first.starts_with("podman-shadow-lean-"));
    assert!(first.ends_with(".service"));
}

#[test]
fn the_manager_socket_names_the_runtime_folder_of_the_account() {
    assert_eq!(
        manager_socket(1000),
        std::path::PathBuf::from("/run/user/1000/systemd/private")
    );
}

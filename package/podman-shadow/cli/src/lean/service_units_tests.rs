//! The tests of the unit texts:
//! when a pass runs,
//! what ends it,
//! its limits,
//! and a folder whose name systemd would read as something else.

use std::path::Path;

use crate::lean::age_bars::PASS_DEADLINE_SECONDS;
use crate::lean::service_units::{
    MEASURED_PEAK_MEMORY_BYTES,
    MEASURED_PEAK_TASKS,
    MEMORY_MAXIMUM_BYTES,
    TASKS_MAXIMUM,
    quoted,
    render_service,
    render_timer,
};

/// The service for a repository at `/repo`.
fn service_text() -> String {
    return render_service(
        Path::new("/repo/.cache/chromapm-bin/podman-shadow"),
        Path::new("/repo"),
    )
    .expect("a service");
}

/// The value of one key of a unit text.
fn value_of(
    unit: &str,
    key: &str,
) -> String {
    return unit
        .lines()
        .find_map(|line| {
            return line.strip_prefix(&format!("{key}=")).map(str::to_string);
        })
        .unwrap_or_else(|| panic!("no {key}= line:\n{unit}"));
}

#[test]
fn the_service_runs_one_pass_of_the_named_program_over_the_named_repository() {
    let service: String = service_text();
    assert_eq!(
        value_of(&service, "ExecStart"),
        ":\"/repo/.cache/chromapm-bin/podman-shadow\" lean --repository \"/repo\""
    );
    assert_eq!(value_of(&service, "Type"), "oneshot");
    assert!(value_of(&service, "Environment").starts_with("PATH="));
    assert!(
        !service.contains("[Install]"),
        "the timer is enabled, never the service:\n{service}"
    );
    assert!(!service.contains("Restart="), "{service}");
}

#[test]
fn ending_the_service_leaves_the_pause_process_podman_started() {
    assert_eq!(value_of(&service_text(), "KillMode"), "process");
}

#[test]
fn the_unit_bounds_a_pass_above_the_pass_s_own_deadline() {
    let bound: u64 = value_of(&service_text(), "TimeoutStartSec")
        .parse()
        .expect("seconds");
    assert!(bound > PASS_DEADLINE_SECONDS, "{bound}");
}

/// The limits leave room above what was measured.
const _: () = assert!(MEMORY_MAXIMUM_BYTES > 4 * MEASURED_PEAK_MEMORY_BYTES);
/// The same for the tasks.
const _: () = assert!(TASKS_MAXIMUM > 4 * MEASURED_PEAK_TASKS);

#[test]
fn the_service_carries_every_limit() {
    let service: String = service_text();
    assert_eq!(
        value_of(&service, "MemoryMax"),
        MEMORY_MAXIMUM_BYTES.to_string()
    );
    assert_eq!(value_of(&service, "TasksMax"), TASKS_MAXIMUM.to_string());
    assert!(value_of(&service, "CPUQuota").ends_with('%'));
}

#[test]
fn the_timer_runs_hourly_and_makes_up_missed_hours_once() {
    let timer: String = render_timer();
    assert_eq!(value_of(&timer, "OnCalendar"), "hourly");
    assert_eq!(value_of(&timer, "Persistent"), "true");
    assert_eq!(value_of(&timer, "WantedBy"), "timers.target");
    assert!(
        !timer.contains("OnUnitActiveSec") && !timer.contains("OnBootSec"),
        "{timer}"
    );
}

#[test]
fn a_folder_name_systemd_would_read_is_escaped() {
    assert_eq!(
        quoted(Path::new("/a b/100% \"$HOME\" \\ ;")).expect("quoted"),
        "\"/a b/100%% \\\"$HOME\\\" \\\\ ;\""
    );
}

#[test]
fn a_folder_name_with_a_line_break_is_refused() {
    let refusal: String = quoted(Path::new("/a\nExecStart=/bin/false")).expect_err("refused");
    assert!(refusal.contains("control character"), "{refusal}");
}

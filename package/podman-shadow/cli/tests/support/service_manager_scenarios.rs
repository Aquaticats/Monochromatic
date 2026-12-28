//! What:
//! Scenarios of the automatic cleaning inside the container's own user manager:
//! the call-side step starts the transient unit and its first pass,
//! the missed hours run one pass,
//! the pass does not count as a use,
//! the service ends three hours after its last use,
//! and a call in the moment of the end leaves one service.
//! Why:
//! These are the one result the brief asks for,
//! shown against a real manager that is not this computer's.

/// Import the duration and wall clock of a use and of the end bar.
use std::time::{
    Duration,
    SystemTime,
};

/// Import the shared fixture of the contained scenarios.
use crate::fixture::{
    MOST_SECONDS,
    age_last_use,
    binary,
    clear_fake_calls,
    fake_calls,
    fresh_state_with_checkout,
    pass_count,
    stop_all_services,
    systemctl,
    unit_is_active,
    wait_until,
    write_old_clock,
};
/// Import the state functions of the automatic cleaning.
use podman_shadow::lean::automatic_cleaning::service_state::last_use_age;
/// Import the call-side step under test.
use podman_shadow::lean::automatic_cleaning::start_of_the_service::after_a_call_that_leaves_things;

/// What:
/// `run_all_scenarios` runs the start,
/// schedule,
/// end and end-race scenarios in order.
/// Why:
/// One container and one own user manager serve them all,
/// and each starts from its own state folder and stops its service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runAllScenarios();
/// ```
pub fn run_all_scenarios() {
    stop_all_services();
    let state = fresh_state_with_checkout();
    clear_fake_calls();
    write_old_clock(&state, 5 * 3_600);
    let use_time: SystemTime = SystemTime::now() - Duration::from_secs(1_800);
    let unit: String = after_a_call_that_leaves_things(&state, true, &binary(), use_time)
        .expect("the call-side step starts the service");
    wait_until("the service unit is active", MOST_SECONDS, || {
        return unit_is_active(&unit);
    });
    wait_until("the first pass ran", MOST_SECONDS, || {
        return pass_count() >= 1;
    });
    wait_until("the first pass finished its listings", MOST_SECONDS, || {
        return fake_calls()
            .iter()
            .any(|line| return line.starts_with("volume ls"));
    });
    let age: Duration = last_use_age(&state, SystemTime::now()).expect("last use age");
    assert!(
        age >= Duration::from_secs(1_700),
        "the pass counted as a use: age {age:?}"
    );
    let environment: String = std::fs::read_to_string("/tmp/fake-podman-env").unwrap_or_default();
    let first_line: &str = environment.lines().next().unwrap_or("");
    assert_eq!(
        first_line, "absent|/home/tester",
        "the unit took the caller's environment: {environment}"
    );
    let shown = systemctl(&[
        "show",
        "--property=KillMode",
        "--property=MemoryMax",
        "--property=TasksMax",
        "--property=IOWeight",
        "--property=Nice",
        unit.as_str(),
    ]);
    let properties: String = String::from_utf8_lossy(&shown.stdout).to_string();
    for wanted in [
        "KillMode=process",
        "MemoryMax=2147483648",
        "TasksMax=512",
        "IOWeight=5",
        "Nice=15",
    ] {
        assert!(properties.contains(wanted), "{wanted}: {properties}");
    }
    let before: Vec<String> = crate::fixture::active_services();
    let again: Option<String> =
        after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now());
    assert_eq!(again, None, "a call while a service runs asked for another");
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(crate::fixture::active_services(), before);
    std::thread::sleep(Duration::from_millis(1_200));
    assert_eq!(pass_count(), 1, "missed hours made a second pass");
    age_last_use(&state, 4 * 3_600);
    wait_until(
        "the service ends after three idle hours",
        MOST_SECONDS,
        || {
            return !unit_is_active(&unit);
        },
    );
    clear_fake_calls();
    let first: String = after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now())
        .expect("a new service starts after the end");
    wait_until("the new service is active", MOST_SECONDS, || {
        return unit_is_active(&first);
    });
    age_last_use(&state, 4 * 3_600);
    let second: Option<String> =
        after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now());
    wait_until(
        "exactly one service stands after the end race",
        MOST_SECONDS,
        || {
            return crate::fixture::active_services().len() == 1;
        },
    );
    let active: Vec<String> = crate::fixture::active_services();
    assert_eq!(active.len(), 1, "{active:?}");
    if let Some(unit_name) = second {
        assert_ne!(unit_name, first, "a fresh unit keeps the old name");
    }
    stop_all_services();
}

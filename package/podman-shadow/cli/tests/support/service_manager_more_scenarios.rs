//! What:
//! The remaining scenarios inside the container's own user manager:
//! the old installed units are taken away once,
//! two passes at once do no harm,
//! and stopping the service leaves the pause process of its first podman alive.
//! Why:
//! The reader of the package asked for these three,
//! and each is shown against a real manager that is not this computer's.

/// Import the file-system calls of the scenarios.
use std::fs;
/// Import the process command of the manual pass.
use std::process::Command;
/// Import the wall clock of the pauses.
use std::time::SystemTime;

/// Import the shared fixture of the contained scenarios.
use crate::fixture::{
    MOST_SECONDS,
    age_last_use,
    binary,
    clear_fake_calls,
    fake_calls,
    fresh_state_with_checkout,
    home,
    process_exists,
    read_pid,
    remove_marker,
    stop_all_services,
    systemctl,
    unit_is_active,
    wait_until,
};
/// Import the call-side step under test.
use podman_shadow::lean::automatic_cleaning::start_of_the_service::after_a_call_that_leaves_things;
/// Import the old unit files and their first lines.
use podman_shadow::lean::service_units::{
    OLD_SERVICE_NAME,
    OLD_TIMER_NAME,
};

/// The first line the old installed service file carried.
const OLD_SERVICE_FIRST_LINE: &str =
    "# One pass of podman-lean: it removes what Podman leaves behind after its age.\n";
/// The first line the old installed timer file carried.
const OLD_TIMER_FIRST_LINE: &str =
    "# Starts podman-lean.service each hour. Written by `podman-lean service-install`.\n";

/// What:
/// `run_all_more_scenarios` runs the old units,
/// two passes and pause process scenarios in order.
/// Why:
/// One container serves them all and each starts from a fresh state folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runAllMoreScenarios();
/// ```
pub fn run_all_more_scenarios() {
    a_start_takes_the_old_installed_units_away();
    two_passes_at_once_leave_the_work_to_the_first();
    a_stop_of_the_service_leaves_the_pause_process_of_its_first_podman();
}

/// What:
/// `a_start_takes_the_old_installed_units_away` checks that matching old unit files are removed at the first start.
/// Why:
/// An old timer beside the service would start a second pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(oldService, OLD_SERVICE_FIRST_LINE); fs.writeFileSync(oldTimer, OLD_TIMER_FIRST_LINE); callSideStep(); waitUntil(!existsSync(oldService) && !existsSync(oldTimer));
/// ```
fn a_start_takes_the_old_installed_units_away() {
    stop_all_services();
    let state = fresh_state_with_checkout();
    age_last_use(&state, 0);
    let units = home().join(".config/systemd/user");
    fs::create_dir_all(&units).expect("the unit folder");
    let service = units.join(OLD_SERVICE_NAME);
    let timer = units.join(OLD_TIMER_NAME);
    fs::write(
        &timer,
        format!("{OLD_TIMER_FIRST_LINE}[Unit]\nDescription=old timer\n"),
    )
    .expect("the old timer file");
    let old_service_script: &str =
        "[Service]\nType=oneshot\nExecStart=/bin/sh -c 'sleep 1; touch /tmp/old-pass-finished'\n";
    fs::write(
        &service,
        format!("{OLD_SERVICE_FIRST_LINE}[Unit]\nDescription=old service\n{old_service_script}"),
    )
    .expect("the old service file");
    remove_marker("/tmp/old-pass-finished");
    let started = systemctl(&["start", "--no-block", OLD_SERVICE_NAME]);
    assert!(
        started.status.success(),
        "old service start: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    let _unit: String = after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now())
        .expect("the service starts");
    wait_until("the old unit files are gone", MOST_SECONDS, || {
        return !service.exists() && !timer.exists();
    });
    assert!(
        std::path::Path::new("/tmp/old-pass-finished").exists(),
        "the old pass that was running was cut"
    );
    stop_all_services();
}

/// What:
/// `two_passes_at_once_leave_the_work_to_the_first` runs a manual pass while the service's pass holds the lock.
/// Why:
/// Two passes at once must not both ask for the same removals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync('/tmp/podman-slow-pass', ''); callSideStep(); waitUntil(fakeCalls includes 'images --all'); const out = spawnSync(binary, ['lean', '--repository', repo]); assert(out.stdout.includes('another pass is running'));
/// ```
fn two_passes_at_once_leave_the_work_to_the_first() {
    stop_all_services();
    let state = fresh_state_with_checkout();
    age_last_use(&state, 0);
    clear_fake_calls();
    fs::write("/tmp/podman-slow-pass", "").expect("the slow marker");
    let unit: String = after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now())
        .expect("the service starts");
    wait_until("the service unit is active", MOST_SECONDS, || {
        return unit_is_active(&unit);
    });
    wait_until(
        "the service pass is in its slow listing",
        MOST_SECONDS,
        || {
            return fake_calls()
                .iter()
                .any(|line| return line.starts_with("images --all"));
        },
    );
    let output = Command::new(binary())
        .args(["lean", "--repository"])
        .arg(home().join("repo"))
        .env("HOME", "/home/tester")
        .env("XDG_RUNTIME_DIR", "/run/user/1000")
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus")
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .output()
        .expect("start the manual pass");
    let text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        text.contains("another pass is running"),
        "the second pass did nothing: {text}"
    );
    remove_marker("/tmp/podman-slow-pass");
    stop_all_services();
}

/// What:
/// `a_stop_of_the_service_leaves_the_pause_process_of_its_first_podman` stops the unit mid first podman call and
/// checks the pause process the call started is still alive.
/// Why:
/// `KillMode=process` leaves processes Podman starts in the service's control group alive on a stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync('/tmp/podman-pause-mode', ''); callSideStep(); waitForPid('/tmp/fake-pause-pid'); systemctl(['stop', unit]); assert(processExists(pid));
/// ```
fn a_stop_of_the_service_leaves_the_pause_process_of_its_first_podman() {
    stop_all_services();
    let state = fresh_state_with_checkout();
    age_last_use(&state, 0);
    clear_fake_calls();
    remove_marker("/tmp/fake-pause-pid");
    fs::write("/tmp/podman-pause-mode", "").expect("the pause marker");
    let unit: String = after_a_call_that_leaves_things(&state, true, &binary(), SystemTime::now())
        .expect("the service starts");
    wait_until(
        "the first podman call started its pause process",
        MOST_SECONDS,
        || {
            return std::path::Path::new("/tmp/fake-pause-pid").exists();
        },
    );
    let pid: u32 = read_pid("/tmp/fake-pause-pid");
    assert!(process_exists(pid), "the pause process did not start");
    assert!(unit_is_active(&unit), "the service ended too early");
    let stopped = systemctl(&["stop", unit.as_str()]);
    assert!(
        stopped.status.success(),
        "{}",
        String::from_utf8_lossy(&stopped.stderr)
    );
    assert!(
        process_exists(pid),
        "the stop cut the pause process of the first podman"
    );
    remove_marker("/tmp/podman-pause-mode");
    remove_marker("/tmp/fake-pause-pid");
    wait_until("the pause process ends on its own", MOST_SECONDS, || {
        return !process_exists(pid);
    });
    stop_all_services();
}

//! Tests for `launcher`:
//! a missing session bus is logged and leaves the launcher disabled.

/// What:
/// `a_missing_session_bus_is_logged_and_leaves_the_launcher_disabled` points the session bus at a socket that is
/// not there,
/// builds a launcher and reads what was logged.
/// Why:
/// a person whose KDE taskbar progress never appears needs a log line saying the session bus could not be reached.
#[cfg(target_os = "linux")]
#[test]
fn a_missing_session_bus_is_logged_and_leaves_the_launcher_disabled() {
    // What: `std::env::set_var` changes a process variable, which is unsafe in the 2024 edition when other threads
    //       may read it; nextest runs each test in its own process, so no other test sees this value.
    // Why: point zbus at a path where no session bus listens.
    unsafe {
        std::env::set_var(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/music-player-test-bus",
        );
    }
    let records: String = crate::logging::log_capture::capture_records(Some("debug"), || {
        let launcher: super::Launcher = super::Launcher::new();
        assert!(
            launcher.connection.is_none(),
            "no connection is kept without a bus"
        );
    });
    assert!(
        records.contains("no session bus"),
        "the failed session-bus connection is logged; got {records:?}"
    );
}
